use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use serde::Serialize;
use tokio::task::JoinSet;

use crate::api::CometClient;
use crate::error::{CometError, Result};
use crate::github::{
    GitHubClient, PlannedAsset, glob_match, match_asset, match_asset_excluding, normalize_version,
    plan_assets,
};
use crate::history::{LocalHistoryStore, LocalPublishRecord};
use crate::inspect::{ArtifactMetadata, check_loader_compatibility, inspect_jar_bytes, sha256_hex};
use crate::models::{
    ProjectConfig, PublishFile, PublishRequest, PublishResultItem, RecordHistoryRequest,
    ReleaseAsset, ReleaseInfo, TargetConfig, TargetKind, VersionType,
};
use crate::providers::PublisherRegistry;
use crate::retry::{RetryPolicy, retry_async};

#[derive(Debug, Clone)]
pub enum PublishSource {
    GitHubRelease {
        tag: Option<String>,
    },
    ExistingRelease(ReleaseInfo),
    LocalFiles {
        paths: Vec<PathBuf>,
        tag: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct PublishOptions {
    pub project: ProjectConfig,
    pub targets: Vec<TargetConfig>,
    pub source: PublishSource,
    pub changelog: String,
    pub version_type: Option<VersionType>,
    pub sequential: bool,
    pub dry_run: bool,
    pub record_history: bool,
    pub source_label: String,
}

#[derive(Debug, Clone, Serialize)]
pub enum PublishEvent {
    ResolvingRelease {
        repo: String,
    },
    ReleaseResolved {
        tag: String,
        asset_name: String,
        asset_size: u64,
    },
    DownloadingAsset {
        asset_name: String,
        downloaded: u64,
        total: u64,
    },
    AssetDownloaded {
        asset_name: String,
        size: u64,
        sha256: String,
    },
    LoaderWarning {
        target: TargetKind,
        external_project_id: String,
        asset_name: String,
        message: String,
    },
    TargetStarted {
        target: TargetKind,
        external_project_id: String,
    },
    TargetSucceeded {
        target: TargetKind,
        external_project_id: String,
        version_id: String,
        url: Option<String>,
    },
    TargetFailed {
        target: TargetKind,
        external_project_id: String,
        error: String,
    },
    HistoryRecorded {
        discord_sent: bool,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct TargetAssetPlan {
    pub target: TargetConfig,
    pub assets: Vec<PlannedAsset>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublishOutcome {
    pub repo_full_name: String,
    pub tag_name: String,
    pub asset_name: String,
    pub sha256: Option<String>,
    pub dry_run: bool,
    pub total: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub discord_sent: bool,
    pub plans: Vec<TargetAssetPlan>,
    pub results: Vec<PublishResultItem>,
}

pub async fn execute_publish<F>(
    client: Option<&CometClient>,
    gh: Option<&GitHubClient>,
    options: PublishOptions,
    on_event: F,
) -> Result<PublishOutcome>
where
    F: Fn(PublishEvent) + Send + Sync + 'static,
{
    execute_publish_with_registry(
        client,
        gh,
        Arc::new(PublisherRegistry::default()),
        options,
        on_event,
    )
    .await
}

pub async fn execute_publish_with_registry<F>(
    client: Option<&CometClient>,
    gh: Option<&GitHubClient>,
    registry: Arc<PublisherRegistry>,
    options: PublishOptions,
    on_event: F,
) -> Result<PublishOutcome>
where
    F: Fn(PublishEvent) + Send + Sync + 'static,
{
    if options.targets.is_empty() {
        return Err(CometError::Config(
            "no targets selected for publish".to_string(),
        ));
    }

    let emit = Arc::new(on_event);
    let override_patterns: Vec<String> = options
        .targets
        .iter()
        .flat_map(|t| t.loader_assets.iter().map(|a| a.pattern.clone()))
        .collect();

    let (release, main_asset, local_pool) = resolve_source(
        &options.project,
        &options.source,
        &override_patterns,
        gh,
        &emit,
    )
    .await?;

    let plans: Vec<TargetAssetPlan> = options
        .targets
        .iter()
        .map(|target| {
            let assets = plan_assets(target, &release, &main_asset)?;
            Ok(TargetAssetPlan {
                target: target.clone(),
                assets,
            })
        })
        .collect::<Result<_>>()?;

    if options.dry_run {
        let sha256 = local_pool
            .as_ref()
            .and_then(|pool| pool.get(&main_asset.name))
            .map(|bytes| sha256_hex(bytes));
        let results = plans
            .iter()
            .map(|p| PublishResultItem {
                kind: p.target.kind.to_string(),
                external_project_id: p.target.external_project_id.clone(),
                status: "planned".to_string(),
                url: None,
                error: None,
            })
            .collect();
        return Ok(PublishOutcome {
            repo_full_name: options.project.repo_full_name,
            tag_name: release.tag_name,
            asset_name: main_asset.name,
            sha256,
            dry_run: true,
            total: plans.len(),
            succeeded: 0,
            failed: 0,
            discord_sent: false,
            plans,
            results,
        });
    }

    let mut needed: BTreeMap<String, ReleaseAsset> = BTreeMap::new();
    for plan in &plans {
        for item in &plan.assets {
            needed
                .entry(item.asset.name.clone())
                .or_insert_with(|| item.asset.clone());
        }
    }

    let mut pool = local_pool.unwrap_or_default();
    for (name, asset) in &needed {
        if pool.contains_key(name) {
            continue;
        }
        let gh_client = gh.ok_or_else(|| {
            CometError::Config("GitHub client is required to download release assets".to_string())
        })?;
        let emit_dl = Arc::clone(&emit);
        let asset_name = name.clone();
        let bytes = gh_client
            .download_asset_with_progress(
                &options.project.repo_full_name,
                asset,
                move |downloaded, total| {
                    emit_dl(PublishEvent::DownloadingAsset {
                        asset_name: asset_name.clone(),
                        downloaded,
                        total,
                    });
                },
            )
            .await?;
        let digest = sha256_hex(&bytes);
        emit(PublishEvent::AssetDownloaded {
            asset_name: name.clone(),
            size: bytes.len() as u64,
            sha256: digest,
        });
        pool.insert(name.clone(), bytes);
    }

    let sha256 = pool.get(&main_asset.name).map(|b| sha256_hex(b));
    emit_loader_warnings(&pool, &plans, &emit);

    let version_number = normalize_version(&release.tag_name);
    let version_type = options.version_type.unwrap_or(if release.prerelease {
        VersionType::Beta
    } else {
        VersionType::Release
    });

    let prepared: Vec<(TargetConfig, PublishRequest)> = plans
        .iter()
        .map(|plan| {
            let changelog = plan
                .target
                .description_override
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| options.changelog.clone());
            let files = plan
                .assets
                .iter()
                .map(|item| PublishFile {
                    bytes: pool.get(&item.asset.name).cloned().unwrap_or_default(),
                    name: item.asset.name.clone(),
                    loaders: item.loaders.clone(),
                })
                .collect();
            let req = PublishRequest {
                repo_full_name: options.project.repo_full_name.clone(),
                release: release.clone(),
                files,
                version_number: version_number.clone(),
                version_type,
                changelog,
                target: plan.target.clone(),
            };
            (plan.target.clone(), req)
        })
        .collect();

    let total = prepared.len();
    let results = if total > 1 && !options.sequential {
        run_parallel(prepared, registry, &emit).await
    } else {
        run_sequential(prepared, registry, &emit).await
    };

    let succeeded = results.iter().filter(|r| r.status == "success").count();
    let failed = results.len().saturating_sub(succeeded);

    let mut discord_sent = false;
    if options.record_history && !results.is_empty() {
        let _ = LocalHistoryStore::append(LocalPublishRecord::now(
            &options.project.repo_full_name,
            &release.tag_name,
            &main_asset.name,
            results.clone(),
        ));
        if let Some(comet) = client {
            let source = if options.source_label.trim().is_empty() {
                "cli".to_string()
            } else {
                options.source_label.clone()
            };
            if let Ok(sent) = comet
                .record_history(&RecordHistoryRequest {
                    project_id: options.project.id.clone(),
                    release_tag: release.tag_name.clone(),
                    asset_name: main_asset.name.clone(),
                    source,
                    results: results.clone(),
                })
                .await
            {
                discord_sent = sent;
                emit(PublishEvent::HistoryRecorded { discord_sent });
            }
        }
    }

    Ok(PublishOutcome {
        repo_full_name: options.project.repo_full_name,
        tag_name: release.tag_name,
        asset_name: main_asset.name,
        sha256,
        dry_run: false,
        total,
        succeeded,
        failed,
        discord_sent,
        plans,
        results,
    })
}

async fn resolve_source<F>(
    project: &ProjectConfig,
    source: &PublishSource,
    override_patterns: &[String],
    gh: Option<&GitHubClient>,
    emit: &Arc<F>,
) -> Result<(ReleaseInfo, ReleaseAsset, Option<HashMap<String, Vec<u8>>>)>
where
    F: Fn(PublishEvent) + Send + Sync + 'static,
{
    match source {
        PublishSource::GitHubRelease { tag } => {
            let gh_client = gh.ok_or_else(|| {
                CometError::Config("GitHub client is required to resolve releases".to_string())
            })?;
            emit(PublishEvent::ResolvingRelease {
                repo: project.repo_full_name.clone(),
            });
            let release = match tag.as_deref().filter(|t| !t.trim().is_empty()) {
                Some(t) => {
                    gh_client
                        .fetch_release_by_tag(&project.repo_full_name, t)
                        .await?
                }
                None => {
                    gh_client
                        .fetch_latest_release(&project.repo_full_name)
                        .await?
                }
            };
            let main_asset =
                select_main_asset(&release, &project.asset_pattern, override_patterns)?;
            emit(PublishEvent::ReleaseResolved {
                tag: release.tag_name.clone(),
                asset_name: main_asset.name.clone(),
                asset_size: main_asset.size,
            });
            Ok((release, main_asset, None))
        }
        PublishSource::ExistingRelease(release) => {
            let main_asset = select_main_asset(release, &project.asset_pattern, override_patterns)?;
            emit(PublishEvent::ReleaseResolved {
                tag: release.tag_name.clone(),
                asset_name: main_asset.name.clone(),
                asset_size: main_asset.size,
            });
            Ok((release.clone(), main_asset, None))
        }
        PublishSource::LocalFiles { paths, tag } => {
            if paths.is_empty() {
                return Err(CometError::Config(
                    "at least one local artifact file is required".to_string(),
                ));
            }
            let mut pool: HashMap<String, Vec<u8>> = HashMap::new();
            let mut assets: Vec<ReleaseAsset> = Vec::with_capacity(paths.len());
            for (idx, path) in paths.iter().enumerate() {
                let bytes = std::fs::read(path)?;
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("artifact.jar")
                    .to_string();
                assets.push(ReleaseAsset {
                    id: idx as u64,
                    name: name.clone(),
                    size: bytes.len() as u64,
                    browser_download_url: path.display().to_string(),
                });
                pool.insert(name, bytes);
            }

            let main_asset = assets
                .iter()
                .find(|a| !override_patterns.iter().any(|p| glob_match(p, &a.name)))
                .unwrap_or(&assets[0])
                .clone();

            let meta = inspect_jar_bytes(&main_asset.name, &pool[&main_asset.name])?;
            let resolved_tag = tag
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .or_else(|| {
                    meta.version
                        .as_ref()
                        .map(|v| format!("v{}", normalize_version(v)))
                })
                .ok_or_else(|| {
                    CometError::Config(
                        "could not detect version from artifact; specify a version tag".to_string(),
                    )
                })?;

            let release = ReleaseInfo {
                tag_name: resolved_tag.clone(),
                name: resolved_tag.clone(),
                body: String::new(),
                prerelease: resolved_tag.contains('-'),
                draft: false,
                html_url: format!("https://github.com/{}", project.repo_full_name),
                assets,
            };

            emit(PublishEvent::ReleaseResolved {
                tag: release.tag_name.clone(),
                asset_name: main_asset.name.clone(),
                asset_size: main_asset.size,
            });
            Ok((release, main_asset, Some(pool)))
        }
    }
}

fn select_main_asset(
    release: &ReleaseInfo,
    pattern: &str,
    override_patterns: &[String],
) -> Result<ReleaseAsset> {
    match match_asset_excluding(release, pattern, override_patterns) {
        Ok(asset) => Ok(asset.clone()),
        Err(_) => match_asset(release, pattern).cloned(),
    }
}

fn emit_loader_warnings<F>(
    pool: &HashMap<String, Vec<u8>>,
    plans: &[TargetAssetPlan],
    emit: &Arc<F>,
) where
    F: Fn(PublishEvent) + Send + Sync + 'static,
{
    let mut metas: HashMap<&str, Option<ArtifactMetadata>> = HashMap::new();
    for plan in plans {
        for item in &plan.assets {
            let name = item.asset.name.as_str();
            let meta = metas.entry(name).or_insert_with(|| {
                pool.get(name)
                    .and_then(|bytes| inspect_jar_bytes(name, bytes).ok())
            });
            let Some(meta) = meta else {
                continue;
            };
            if let Some(warning) = check_loader_compatibility(meta, &item.loaders) {
                emit(PublishEvent::LoaderWarning {
                    target: plan.target.kind,
                    external_project_id: plan.target.external_project_id.clone(),
                    asset_name: name.to_string(),
                    message: warning,
                });
            }
        }
    }
}

async fn run_parallel<F>(
    prepared: Vec<(TargetConfig, PublishRequest)>,
    registry: Arc<PublisherRegistry>,
    emit: &Arc<F>,
) -> Vec<PublishResultItem>
where
    F: Fn(PublishEvent) + Send + Sync + 'static,
{
    let mut set = JoinSet::new();
    for (idx, (target, req)) in prepared.into_iter().enumerate() {
        let reg = Arc::clone(&registry);
        let emit_task = Arc::clone(emit);
        set.spawn(async move {
            let item = run_single_target(&target, &req, &reg, &emit_task).await;
            (idx, item)
        });
    }

    let mut completed = Vec::new();
    while let Some(joined) = set.join_next().await {
        if let Ok(item) = joined {
            completed.push(item);
        }
    }
    completed.sort_by_key(|(idx, _)| *idx);
    completed.into_iter().map(|(_, item)| item).collect()
}

async fn run_sequential<F>(
    prepared: Vec<(TargetConfig, PublishRequest)>,
    registry: Arc<PublisherRegistry>,
    emit: &Arc<F>,
) -> Vec<PublishResultItem>
where
    F: Fn(PublishEvent) + Send + Sync + 'static,
{
    let mut results = Vec::with_capacity(prepared.len());
    for (target, req) in prepared {
        results.push(run_single_target(&target, &req, &registry, emit).await);
    }
    results
}

async fn run_single_target<F>(
    target: &TargetConfig,
    req: &PublishRequest,
    registry: &PublisherRegistry,
    emit: &Arc<F>,
) -> PublishResultItem
where
    F: Fn(PublishEvent) + Send + Sync + 'static,
{
    emit(PublishEvent::TargetStarted {
        target: target.kind,
        external_project_id: target.external_project_id.clone(),
    });

    let policy = RetryPolicy::default();
    let res = match registry.get(target.kind) {
        Ok(publisher) => retry_async(&policy, |_| publisher.publish(req)).await,
        Err(err) => Err(err),
    };

    match res {
        Ok(published) => {
            emit(PublishEvent::TargetSucceeded {
                target: target.kind,
                external_project_id: target.external_project_id.clone(),
                version_id: published.version_id,
                url: published.url.clone(),
            });
            PublishResultItem {
                kind: target.kind.to_string(),
                external_project_id: target.external_project_id.clone(),
                status: "success".to_string(),
                url: published.url,
                error: None,
            }
        }
        Err(err) => {
            let err_msg = err.to_string();
            emit(PublishEvent::TargetFailed {
                target: target.kind,
                external_project_id: target.external_project_id.clone(),
                error: err_msg.clone(),
            });
            PublishResultItem {
                kind: target.kind.to_string(),
                external_project_id: target.external_project_id.clone(),
                status: "failed".to_string(),
                url: None,
                error: Some(err_msg),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;

    use super::*;
    use crate::models::PublishResult;
    use crate::providers::Publisher;

    struct MockPublisher {
        kind: TargetKind,
        fail: bool,
    }

    #[async_trait]
    impl Publisher for MockPublisher {
        fn kind(&self) -> TargetKind {
            self.kind
        }

        async fn publish(&self, _req: &PublishRequest) -> Result<PublishResult> {
            if self.fail {
                return Err(CometError::Publish {
                    target: self.kind.to_string(),
                    reason: "rejected".to_string(),
                });
            }
            Ok(PublishResult {
                target: self.kind,
                version_id: "ver-123".to_string(),
                url: Some(format!("https://example.com/{}", self.kind)),
            })
        }
    }

    fn sample_target(kind: TargetKind) -> TargetConfig {
        TargetConfig {
            id: format!("id-{kind}"),
            kind,
            enabled: true,
            external_project_id: format!("proj-{kind}"),
            token: "tok".to_string(),
            game_versions: vec!["1.21.4".to_string()],
            loaders: vec!["paper".to_string()],
            dependencies: vec![],
            loader_assets: vec![],
            platform_versions: HashMap::new(),
            channel: None,
            description_override: None,
        }
    }

    fn sample_project(targets: Vec<TargetConfig>) -> ProjectConfig {
        ProjectConfig {
            id: "proj-1".to_string(),
            repo_full_name: "fraiocc/test-plugin".to_string(),
            display_name: "Test Plugin".to_string(),
            asset_pattern: "*.jar".to_string(),
            default_changelog: None,
            discord_webhook_url: None,
            targets,
        }
    }

    fn sample_release() -> ReleaseInfo {
        ReleaseInfo {
            tag_name: "v1.0.0".to_string(),
            name: "v1.0.0".to_string(),
            body: "Release notes".to_string(),
            prerelease: false,
            draft: false,
            html_url: "https://github.com/fraiocc/test-plugin/releases/tag/v1.0.0".to_string(),
            assets: vec![ReleaseAsset {
                id: 1,
                name: "test-plugin-1.0.0.jar".to_string(),
                size: 128,
                browser_download_url: "https://example.com/test.jar".to_string(),
            }],
        }
    }

    #[tokio::test]
    async fn dry_run_plans_without_uploading() {
        let targets = vec![
            sample_target(TargetKind::Modrinth),
            sample_target(TargetKind::Hangar),
        ];
        let project = sample_project(targets.clone());
        let events = Arc::new(Mutex::new(Vec::new()));
        let events_cb = Arc::clone(&events);

        let outcome = execute_publish_with_registry(
            None,
            None,
            Arc::new(PublisherRegistry::default()),
            PublishOptions {
                project,
                targets,
                source: PublishSource::ExistingRelease(sample_release()),
                changelog: "Changelog".to_string(),
                version_type: None,
                sequential: false,
                dry_run: true,
                record_history: false,
                source_label: "desktop".to_string(),
            },
            move |ev| events_cb.lock().unwrap().push(ev),
        )
        .await
        .expect("dry run should succeed");

        assert!(outcome.dry_run);
        assert_eq!(outcome.total, 2);
        assert_eq!(outcome.results[0].status, "planned");
        assert_eq!(outcome.results[1].status, "planned");
    }

    #[tokio::test]
    async fn executes_local_publish_with_live_events_and_partial_failure() {
        let dir =
            std::env::temp_dir().join(format!("comet-core-pipeline-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let jar_path = dir.join("test-plugin-1.0.0.jar");
        std::fs::write(&jar_path, b"not-a-real-jar").expect("write temp jar");

        let mut registry = PublisherRegistry::default();
        registry.register(Arc::new(MockPublisher {
            kind: TargetKind::Modrinth,
            fail: false,
        }));
        registry.register(Arc::new(MockPublisher {
            kind: TargetKind::Hangar,
            fail: true,
        }));

        let targets = vec![
            sample_target(TargetKind::Modrinth),
            sample_target(TargetKind::Hangar),
        ];
        let project = sample_project(targets.clone());
        let events = Arc::new(Mutex::new(Vec::new()));
        let events_cb = Arc::clone(&events);

        let outcome = execute_publish_with_registry(
            None,
            None,
            Arc::new(registry),
            PublishOptions {
                project,
                targets,
                source: PublishSource::LocalFiles {
                    paths: vec![jar_path.clone()],
                    tag: Some("v1.0.0".to_string()),
                },
                changelog: "Initial release".to_string(),
                version_type: Some(VersionType::Release),
                sequential: false,
                dry_run: false,
                record_history: false,
                source_label: "desktop".to_string(),
            },
            move |ev| events_cb.lock().unwrap().push(ev),
        )
        .await
        .expect("pipeline should return outcome");

        let _ = std::fs::remove_file(&jar_path);
        let _ = std::fs::remove_dir(&dir);

        assert!(!outcome.dry_run);
        assert_eq!(outcome.total, 2);
        assert_eq!(outcome.succeeded, 1);
        assert_eq!(outcome.failed, 1);
        assert_eq!(outcome.results[0].status, "success");
        assert_eq!(outcome.results[1].status, "failed");
        assert!(outcome.sha256.is_some());

        let captured = events.lock().unwrap();
        assert!(captured.iter().any(|e| matches!(
            e,
            PublishEvent::TargetSucceeded {
                target: TargetKind::Modrinth,
                ..
            }
        )));
        assert!(captured.iter().any(|e| matches!(
            e,
            PublishEvent::TargetFailed {
                target: TargetKind::Hangar,
                ..
            }
        )));
    }
}
