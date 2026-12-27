pub mod api;
pub mod changelog;
pub mod config;
pub mod error;
pub mod github;
pub mod history;
pub(crate) mod http;
pub mod inspect;
pub mod models;
pub mod pipeline;
pub mod providers;
pub mod retry;
pub mod validate;

pub use api::{
    CliTokenInfo, CloudPublishRecord, CometClient, CreatedProject, WhoamiResponse, WorkspacePayload,
};
pub use changelog::{
    CommitEntry, GeneratedChangelog, detect_github_repo, generate_from_git, latest_git_tag,
    read_git_commits,
};
pub use config::CliConfig;
pub use error::{CometError, Result};
pub use github::{GitHubClient, GitHubRepoSummary, PlannedAsset};
pub use history::{LocalHistoryStore, LocalPublishRecord};
pub use inspect::{ArtifactMetadata, inspect_file, inspect_jar_bytes};
pub use models::{
    CreateTargetRequest, LoaderAsset, MinecraftLoaders, MinecraftMeta, ProjectConfig, PublishFile,
    PublishRequest, PublishResult, PublishResultItem, RecordHistoryRequest, ReleaseAsset,
    ReleaseInfo, TargetConfig, TargetDependency, TargetKind, UpdateProjectRequest,
    UpdateTargetRequest, VersionType,
};
pub use pipeline::{
    PublishEvent, PublishOptions, PublishOutcome, PublishSource, TargetAssetPlan, execute_publish,
    execute_publish_with_registry,
};
pub use providers::{
    CurseForgePublisher, HangarPublisher, ModrinthPublisher, ProviderProjectOption, Publisher,
    PublisherRegistry, fetch_latest_dependencies, fetch_provider_projects,
};
pub use retry::{RetryPolicy, retry_async};
pub use validate::{
    DiagnosticItem, DoctorReport, ProjectValidation, TargetValidation, ValidationSeverity,
    run_doctor, validate_project, validate_target, validate_target_with_client,
};
