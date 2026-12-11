use std::path::Path;
use std::process::Command;

use serde::Serialize;

use crate::error::{CometError, Result};

#[derive(Debug, Clone, Serialize)]
pub struct GeneratedChangelog {
    pub from_ref: Option<String>,
    pub to_ref: String,
    pub commit_count: usize,
    pub markdown: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommitEntry {
    pub sha: String,
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitKind {
    Feat,
    Fix,
    Perf,
    Refactor,
    Docs,
    Chore,
    Other,
}

#[derive(Debug, Clone)]
pub struct ParsedCommit {
    pub kind: CommitKind,
    pub scope: Option<String>,
    pub description: String,
    pub short_sha: String,
    pub breaking: bool,
}

pub fn parse_commit(entry: &CommitEntry) -> ParsedCommit {
    let short_sha = entry.sha.chars().take(7).collect::<String>();
    let subject = entry.subject.trim();
    let body_breaking =
        entry.body.contains("BREAKING CHANGE:") || entry.body.contains("BREAKING-CHANGE:");

    if let Some((prefix, rest)) = subject.split_once(": ") {
        let (prefix_no_bang, bang) = match prefix.strip_suffix('!') {
            Some(stripped) => (stripped, true),
            None => (prefix, false),
        };

        let (raw_type, scope) = if let Some(open) = prefix_no_bang.find('(')
            && let Some(stripped) = prefix_no_bang.strip_suffix(')')
        {
            let ty = &stripped[..open];
            let sc = stripped[open + 1..].trim();
            let scope = if sc.is_empty() {
                None
            } else {
                Some(sc.to_string())
            };
            (ty, scope)
        } else {
            (prefix_no_bang, None)
        };

        let kind = match raw_type.trim().to_ascii_lowercase().as_str() {
            "feat" | "feature" => CommitKind::Feat,
            "fix" | "bugfix" => CommitKind::Fix,
            "perf" => CommitKind::Perf,
            "refactor" => CommitKind::Refactor,
            "docs" | "doc" => CommitKind::Docs,
            "chore" | "ci" | "build" | "style" | "test" => CommitKind::Chore,
            _ => CommitKind::Other,
        };

        return ParsedCommit {
            kind,
            scope,
            description: rest.trim().to_string(),
            short_sha,
            breaking: bang || body_breaking,
        };
    }

    ParsedCommit {
        kind: CommitKind::Other,
        scope: None,
        description: subject.to_string(),
        short_sha,
        breaking: body_breaking,
    }
}

pub fn is_noise_commit(subject: &str) -> bool {
    let lower = subject.trim().to_ascii_lowercase();
    lower.starts_with("merge pull request ")
        || lower.starts_with("merge branch ")
        || lower.starts_with("merge remote-tracking branch ")
        || lower.starts_with("chore: release v")
        || lower.starts_with("chore(release):")
}

pub fn render_markdown(
    commits: &[CommitEntry],
    heading: Option<&str>,
    include_chores: bool,
) -> String {
    let mut breaking = Vec::new();
    let mut feats = Vec::new();
    let mut fixes = Vec::new();
    let mut perf = Vec::new();
    let mut refactors = Vec::new();
    let mut docs = Vec::new();
    let mut others = Vec::new();

    for entry in commits {
        if !include_chores && is_noise_commit(&entry.subject) {
            continue;
        }
        let parsed = parse_commit(entry);
        if parsed.breaking {
            breaking.push(parsed.clone());
        }
        match parsed.kind {
            CommitKind::Feat => feats.push(parsed),
            CommitKind::Fix => fixes.push(parsed),
            CommitKind::Perf => perf.push(parsed),
            CommitKind::Refactor => refactors.push(parsed),
            CommitKind::Docs => docs.push(parsed),
            CommitKind::Chore if include_chores => others.push(parsed),
            CommitKind::Chore => {}
            CommitKind::Other => others.push(parsed),
        }
    }

    let mut sections: Vec<(&str, &[ParsedCommit])> = Vec::new();
    if !breaking.is_empty() {
        sections.push(("Breaking Changes", &breaking));
    }
    if !feats.is_empty() {
        sections.push(("Features", &feats));
    }
    if !fixes.is_empty() {
        sections.push(("Fixes", &fixes));
    }
    if !perf.is_empty() {
        sections.push(("Performance", &perf));
    }
    if !refactors.is_empty() {
        sections.push(("Refactoring", &refactors));
    }
    if !docs.is_empty() {
        sections.push(("Documentation", &docs));
    }
    if !others.is_empty() {
        sections.push(("Other Changes", &others));
    }

    let mut out = String::new();
    if let Some(title) = heading
        && !title.trim().is_empty()
    {
        out.push_str(&format!("## {}\n\n", title.trim()));
    }

    for (idx, (name, items)) in sections.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        out.push_str(&format!("### {name}\n"));
        for item in *items {
            let line = match &item.scope {
                Some(scope) => format!(
                    "- **{scope}:** {} (`{}`)\n",
                    item.description, item.short_sha
                ),
                None => format!("- {} (`{}`)\n", item.description, item.short_sha),
            };
            out.push_str(&line);
        }
    }

    out.trim_end().to_string()
}

fn git_command(repo_dir: Option<&Path>) -> Command {
    let mut cmd = Command::new("git");
    if let Some(dir) = repo_dir {
        cmd.current_dir(dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

pub fn parse_github_remote(remote: &str) -> Option<String> {
    let trimmed = remote.trim().trim_end_matches(".git").trim_end_matches('/');

    let path = if let Some(rest) = trimmed.strip_prefix("git@github.com:") {
        rest
    } else {
        let idx = trimmed.find("github.com/")?;
        &trimmed[idx + "github.com/".len()..]
    };

    let mut parts = path.split('/');
    let owner = parts.next()?.trim();
    let repo = parts.next()?.trim();
    if owner.is_empty() || repo.is_empty() || parts.next().is_some() {
        return None;
    }

    Some(format!("{owner}/{repo}"))
}

pub fn detect_github_repo(repo_dir: Option<&Path>) -> Option<String> {
    let output = git_command(repo_dir)
        .args(["remote", "get-url", "origin"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let raw = String::from_utf8(output.stdout).ok()?;
    parse_github_remote(raw.trim())
}

pub fn latest_git_tag(repo_dir: Option<&Path>) -> Option<String> {
    let output = git_command(repo_dir)
        .args(["describe", "--tags", "--abbrev=0"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let tag = String::from_utf8(output.stdout).ok()?.trim().to_string();
    if tag.is_empty() { None } else { Some(tag) }
}

pub fn read_git_commits(
    repo_dir: Option<&Path>,
    from: Option<&str>,
    to: &str,
    max: usize,
) -> Result<Vec<CommitEntry>> {
    let to_ref = if to.trim().is_empty() {
        "HEAD"
    } else {
        to.trim()
    };
    let range = match from {
        Some(base) if !base.trim().is_empty() => format!("{}..{}", base.trim(), to_ref),
        _ => to_ref.to_string(),
    };
    let max_arg = format!("--max-count={}", max.clamp(1, 500));
    let output = git_command(repo_dir)
        .args([
            "log",
            &range,
            &max_arg,
            "--pretty=format:%H%x1f%s%x1f%b%x1e",
        ])
        .output()
        .map_err(CometError::Io)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(CometError::Config(format!(
            "git log failed: {}",
            stderr.trim()
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut commits = Vec::new();
    for record in stdout.split('\x1e') {
        let trimmed = record.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut fields = trimmed.split('\x1f');
        let sha = fields.next().unwrap_or("").trim().to_string();
        let subject = fields.next().unwrap_or("").trim().to_string();
        let body = fields.next().unwrap_or("").trim().to_string();
        if !sha.is_empty() && !subject.is_empty() {
            commits.push(CommitEntry { sha, subject, body });
        }
    }

    Ok(commits)
}

pub fn generate_from_git(
    repo_dir: Option<&Path>,
    from: Option<&str>,
    to: &str,
    max: usize,
    heading: Option<&str>,
    include_chores: bool,
) -> Result<GeneratedChangelog> {
    let resolved_from = from
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| latest_git_tag(repo_dir));
    let to_ref = if to.trim().is_empty() {
        "HEAD".to_string()
    } else {
        to.trim().to_string()
    };
    let commits = read_git_commits(repo_dir, resolved_from.as_deref(), &to_ref, max)?;
    let markdown = render_markdown(&commits, heading, include_chores);
    Ok(GeneratedChangelog {
        from_ref: resolved_from,
        to_ref,
        commit_count: commits.len(),
        markdown,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(sha: &str, subject: &str, body: &str) -> CommitEntry {
        CommitEntry {
            sha: sha.to_string(),
            subject: subject.to_string(),
            body: body.to_string(),
        }
    }

    #[test]
    fn parses_scoped_and_breaking_conventional_commits() {
        let c = parse_commit(&commit(
            "abcdef123456",
            "feat(cli)!: add local file publish",
            "",
        ));
        assert_eq!(c.kind, CommitKind::Feat);
        assert_eq!(c.scope.as_deref(), Some("cli"));
        assert_eq!(c.description, "add local file publish");
        assert_eq!(c.short_sha, "abcdef1");
        assert!(c.breaking);
    }

    #[test]
    fn renders_grouped_markdown_and_filters_noise() {
        let entries = vec![
            commit("1111111aaa", "feat(core): add retry backoff", ""),
            commit("2222222bbb", "fix(github): fallback on 401", ""),
            commit("3333333ccc", "chore: release v0.4.2", ""),
            commit("4444444ddd", "Merge pull request #12 from org/branch", ""),
        ];

        let md = render_markdown(&entries, Some("v0.5.0"), false);
        assert!(md.contains("## v0.5.0"));
        assert!(md.contains("### Features"));
        assert!(md.contains("- **core:** add retry backoff (`1111111`)"));
        assert!(md.contains("### Fixes"));
        assert!(md.contains("- **github:** fallback on 401 (`2222222`)"));
        assert!(!md.contains("release v0.4.2"));
        assert!(!md.contains("Merge pull request"));
    }

    #[test]
    fn detects_body_breaking_change() {
        let c = parse_commit(&commit(
            "9999999",
            "refactor(api): rename field",
            "BREAKING CHANGE: old field removed",
        ));
        assert!(c.breaking);
        assert_eq!(c.kind, CommitKind::Refactor);
    }

    #[test]
    fn parses_github_remotes() {
        assert_eq!(
            parse_github_remote("https://github.com/fraiocc/comet.git"),
            Some("fraiocc/comet".to_string())
        );
        assert_eq!(
            parse_github_remote("git@github.com:fraiocc/comet.git"),
            Some("fraiocc/comet".to_string())
        );
        assert_eq!(parse_github_remote("https://gitlab.com/a/b.git"), None);
    }
}
