mod plan;
mod prompts;
mod runner;

use std::collections::{BTreeMap, HashMap};

use anyhow::{Context, Result, bail};
use comet_core::github::{
    PlannedAsset, format_bytes, glob_match, match_asset, match_asset_excluding, normalize_version,
    plan_assets,
};
use comet_core::inspect::{
    ArtifactMetadata, check_loader_compatibility, inspect_jar_bytes, sha256_hex,
};
use comet_core::{
    CliConfig, CometClient, GitHubClient, PublishFile, PublishResultItem, ReleaseAsset,
    ReleaseInfo, TargetConfig, VersionType,
};
use serde::Serialize;

use crate::cli::PublishArgs;
use crate::ui;

type TargetAssets = Vec<(TargetConfig, Vec<PlannedAsset>)>;

#[derive(Serialize)]
struct PublishJsonReport {
    repo: String,
    tag: String,
    asset: String,
    sha256: Option<String>,
    dry_run: bool,
    total: usize,
    succeeded: usize,
    failed: usize,
    results: Vec<PublishResultItem>,
}

pub async fn run(args: PublishArgs) -> Result<()> {
    let config = CliConfig::load()?;
    let token = config.resolve_token()?;
    let api_url = config.resolve_api_url();
    let theme = ui::theme();
    let quiet = args.json;
    let non_interactive = args.yes || args.json;

    let pb = if quiet {
        None
    } else {
        Some(ui::spinner("Loading projects from Comet..."))
    };
    let client = CometClient::new(&api_url, &token);
    let workspace = client.fetch_workspace().await?;
    if let Some(bar) = pb {
        bar.finish_and_clear();
    }

    if workspace.projects.is_empty() {
        bail!("no projects configured on Comet; add a repository on the web dashboard first");
    }

    let project = prompts::select_project(&workspace.projects, args.repo.as_deref())?;
    let enabled_targets: Vec<TargetConfig> = project
        .targets
        .iter()
        .filter(|t| t.enabled)
        .cloned()
        .collect();
    if enabled_targets.is_empty() {
        bail!(
            "no active publish targets for {} (enable one in Toggle targets)",
            project.repo_full_name
        );
    }

    let Some(selected_targets) = prompts::select_targets(&theme, non_interactive, enabled_targets)?
    else {
        if !quiet {
            ui::print_warn("No targets selected. Publish cancelled.");
        }
        return Ok(());
    };

    let gh_token = std::env::var("GITHUB_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty())
        .or(workspace.github_token);
    let gh = GitHubClient::new(gh_token);

    let override_patterns: Vec<String> = selected_targets
        .iter()
        .flat_map(|t| t.loader_assets.iter().map(|a| a.pattern.clone()))
        .collect();

    let (release, main_asset, local_pool, commit_changelog) = if args.file.is_empty() {
        if !quiet {
            ui::print_step(&format!("Resolving release for {}", project.repo_full_name));
        }
        let pb = if quiet {
            None
        } else {
            Some(ui::spinner("Querying GitHub Releases & commits..."))
        };
        let release = match args.tag.as_deref() {
            Some(tag) => {
                gh.fetch_release_by_tag(&project.repo_full_name, tag)
                    .await?
            }
            None => gh.fetch_latest_release(&project.repo_full_name).await?,
        };
        let commit_changelog = gh
            .fetch_commit_changelog(&project.repo_full_name, &release.tag_name)
            .await;
        if let Some(bar) = pb {
            bar.finish_and_clear();
        }

        let main_asset =
            match match_asset_excluding(&release, &project.asset_pattern, &override_patterns) {
                Ok(asset) => asset.clone(),
                Err(_) => match_asset(&release, &project.asset_pattern)
                    .with_context(|| format!("asset pattern '{}'", project.asset_pattern))?
                    .clone(),
            };

        if !quiet {
            ui::print_substep_ok(&format!(
                "{}  ·  {} ({})",
                release.tag_name,
                main_asset.name,
                format_bytes(main_asset.size)
            ));
            println!();
        }

        (release, main_asset, None, commit_changelog)
    } else {
        let mut pool: HashMap<String, Vec<u8>> = HashMap::new();
        let mut assets: Vec<ReleaseAsset> = Vec::new();
        for (idx, path) in args.file.iter().enumerate() {
            let bytes = std::fs::read(path)
                .with_context(|| format!("failed to read local artifact {}", path.display()))?;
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
        let tag = args
            .tag
            .clone()
            .or_else(|| {
                meta.version
                    .as_ref()
                    .map(|v| format!("v{}", normalize_version(v)))
            })
            .ok_or_else(|| {
                anyhow::anyhow!("could not detect version from artifact; pass --tag <VERSION>")
            })?;

        let synthetic_release = ReleaseInfo {
            tag_name: tag.clone(),
            name: tag.clone(),
            body: String::new(),
            prerelease: tag.contains('-'),
            draft: false,
            html_url: format!("https://github.com/{}", project.repo_full_name),
            assets,
        };

        if !quiet {
            ui::print_step("Using local artifacts");
            for asset in &synthetic_release.assets {
                ui::print_substep_ok(&format!(
                    "{}  ·  {} ({})",
                    synthetic_release.tag_name,
                    asset.name,
                    format_bytes(asset.size)
                ));
            }
            println!();
        }

        (synthetic_release, main_asset, Some(pool), None)
    };

    let plans: TargetAssets = selected_targets
        .into_iter()
        .map(|target| {
            let planned = plan_assets(&target, &release, &main_asset)?;
            Ok((target, planned))
        })
        .collect::<comet_core::Result<_>>()?;

    let auto_changelog = if args.auto_changelog {
        let from = crate::git::latest_tag();
        crate::git::read_commits(from.as_deref(), "HEAD", 100)
            .ok()
            .map(|commits| comet_core::changelog::render_markdown(&commits, None, false))
            .filter(|md| !md.trim().is_empty())
    } else {
        None
    };

    let (changelog_source, base_changelog) = match auto_changelog {
        Some(generated) => ("auto-git", generated),
        None => prompts::select_changelog(
            &theme,
            non_interactive,
            commit_changelog.as_deref(),
            &release.body,
            project.default_changelog.as_deref(),
        )?,
    };

    if !quiet {
        plan::print_release_plan(
            project,
            &release,
            &main_asset,
            changelog_source,
            &base_changelog,
            &plans,
            args.dry_run,
        );
    }

    if args.dry_run {
        if args.json {
            let sha256 = local_pool
                .as_ref()
                .and_then(|pool| pool.get(&main_asset.name))
                .map(|bytes| sha256_hex(bytes));
            let report = PublishJsonReport {
                repo: project.repo_full_name.clone(),
                tag: release.tag_name.clone(),
                asset: main_asset.name.clone(),
                sha256,
                dry_run: true,
                total: plans.len(),
                succeeded: 0,
                failed: 0,
                results: plans
                    .iter()
                    .map(|(t, _)| PublishResultItem {
                        kind: t.kind.to_string(),
                        external_project_id: t.external_project_id.clone(),
                        status: "planned".to_string(),
                        url: None,
                        error: None,
                    })
                    .collect(),
            };
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            ui::print_ok("Dry run complete. Nothing was uploaded.");
        }
        return Ok(());
    }

    if !non_interactive && !prompts::confirm_publish(&theme)? {
        ui::print_warn("Publish cancelled.");
        return Ok(());
    }

    let mut needed: BTreeMap<String, ReleaseAsset> = BTreeMap::new();
    for (_, planned) in &plans {
        for item in planned {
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
        if !quiet {
            ui::print_step(&format!("Downloading {name}"));
        }
        let dl_bar = if quiet {
            None
        } else {
            Some(ui::progress_bar(asset.size, "Fetching artifact"))
        };
        let bytes = gh
            .download_asset_with_progress(&project.repo_full_name, asset, |done, total| {
                if let Some(bar) = &dl_bar {
                    if total > 0 && bar.length() != Some(total) {
                        bar.set_length(total);
                    }
                    bar.set_position(done);
                }
            })
            .await?;
        if let Some(bar) = dl_bar {
            bar.finish_and_clear();
        }
        if !quiet {
            ui::print_substep_ok(&format!("Downloaded {}", format_bytes(bytes.len() as u64)));
        }
        pool.insert(name.clone(), bytes);
    }

    let sha256 = pool.get(&main_asset.name).map(|b| sha256_hex(b));
    if !quiet {
        if let Some(digest) = &sha256 {
            ui::print_substep_info(&format!("SHA-256  {digest}"));
        }
        warn_loader_mismatches(&pool, &plans);
        println!();
    }

    let target_plans: Vec<runner::TargetPlan> = plans
        .into_iter()
        .map(|(target, planned)| runner::TargetPlan {
            target,
            files: planned
                .into_iter()
                .map(|item| PublishFile {
                    bytes: pool.get(&item.asset.name).cloned().unwrap_or_default(),
                    name: item.asset.name,
                    loaders: item.loaders,
                })
                .collect(),
        })
        .collect();

    let version_number = normalize_version(&release.tag_name);
    let version_type = if release.prerelease {
        VersionType::Beta
    } else {
        VersionType::Release
    };

    let outcome = runner::execute_targets(runner::ExecutionContext {
        client: &client,
        theme: &theme,
        project,
        release: &release,
        asset_name: &main_asset.name,
        version_number: &version_number,
        version_type,
        base_changelog: &base_changelog,
        targets: target_plans,
        non_interactive,
        sequential: args.sequential,
        json_output: args.json,
    })
    .await?;

    if args.json {
        let report = PublishJsonReport {
            repo: project.repo_full_name.clone(),
            tag: release.tag_name.clone(),
            asset: main_asset.name.clone(),
            sha256,
            dry_run: false,
            total: outcome.total,
            succeeded: outcome.succeeded,
            failed: outcome.failed,
            results: outcome.results,
        };
        println!("{}", serde_json::to_string_pretty(&report)?);
        if outcome.failed > 0 {
            bail!("{} target(s) failed to publish", outcome.failed);
        }
        return Ok(());
    }

    println!();
    if outcome.failed == 0 {
        ui::print_ok(&format!(
            "Published to {}/{} target(s).",
            outcome.succeeded, outcome.total
        ));
    } else {
        ui::print_warn(&format!(
            "Finished: {}/{} succeeded, {} failed.",
            outcome.succeeded, outcome.total, outcome.failed
        ));
    }

    Ok(())
}

fn warn_loader_mismatches(pool: &HashMap<String, Vec<u8>>, plans: &TargetAssets) {
    let mut metas: HashMap<&str, Option<ArtifactMetadata>> = HashMap::new();
    for (target, planned) in plans {
        for item in planned {
            let name = item.asset.name.as_str();
            let meta = metas.entry(name).or_insert_with(|| {
                pool.get(name)
                    .and_then(|bytes| inspect_jar_bytes(name, bytes).ok())
            });
            let Some(meta) = meta else {
                continue;
            };
            if let Some(warning) = check_loader_compatibility(meta, &item.loaders) {
                ui::print_substep_warn(&format!(
                    "{} ({}) · {name}: {warning}",
                    target.kind, target.external_project_id
                ));
            }
        }
    }
}
