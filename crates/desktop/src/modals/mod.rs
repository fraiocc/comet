pub mod cli_tokens;
pub mod confirm_delete;
pub mod new_project;
pub mod target_editor;

use comet_core::TargetKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveModal {
    NewProject,
    TargetEditor,
    CliTokens,
    ConfirmDeleteTarget {
        project_id: String,
        target_id: String,
        kind: TargetKind,
        external_project_id: String,
    },
    ConfirmDeleteProject {
        project_id: String,
        display_name: String,
        repo_full_name: String,
    },
}
