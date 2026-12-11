#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Splash,
    Auth,
    Overview,
    Project(String),
    Publish,
    Tools(ToolTab),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectTab {
    Targets,
    Releases,
    History,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolTab {
    Inspect,
    Changelog,
    Validate,
    History,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishSource {
    GitHubRelease,
    LocalFiles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangelogMode {
    ReleaseNotes,
    AutoGit,
    Custom,
}
