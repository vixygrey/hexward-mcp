//! Markdown lint: runs rumdl over the repository with `.markdownlint.jsonc`'s rules.
//!
//! rumdl is a separate program, so this check needs it installed at the version
//! CI pins: `cargo install rumdl --locked --version 0.4.2`.

use std::path::Path;
use std::process::Command;

use crate::error::{self, XtaskError};
use crate::finding::{Check, Finding};

/// The rumdl release this check expects, and CI installs. A test keeps CI's rumdl
/// action at the same version.
pub const RUMDL_VERSION: &str = "0.4.2";

/// Lints every Markdown file in the repository, honoring `.gitignore`.
pub fn check(root: &Path) -> Result<Vec<Finding>, XtaskError> {
    let version = run_rumdl(root, &["--version"])?;
    let found = version
        .stdout
        .trim()
        .trim_start_matches("rumdl ")
        .to_string();
    if found != RUMDL_VERSION {
        return Err(XtaskError::ToolVersion {
            tool: "rumdl",
            found,
            expected: RUMDL_VERSION,
        });
    }

    let output = run_rumdl(root, &["check", "--no-cache", "."])?;
    if output.success {
        return Ok(Vec::new());
    }
    let findings = parse(&output.stdout)?;
    if findings.is_empty() {
        // rumdl failed without reporting an issue: a configuration or usage error.
        return Err(XtaskError::ToolFailed {
            tool: "rumdl",
            output: format!("{}{}", output.stdout, output.stderr),
        });
    }
    Ok(findings)
}

struct ToolOutput {
    success: bool,
    stdout: String,
    stderr: String,
}

fn run_rumdl(root: &Path, args: &[&str]) -> Result<ToolOutput, XtaskError> {
    let output = Command::new("rumdl")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|source| XtaskError::ToolMissing {
            tool: "rumdl",
            install: "cargo install rumdl --locked --version 0.4.2",
            source,
        })?;
    Ok(ToolOutput {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

/// Turns rumdl's `path:line:column: [MDnnn] message` lines into findings.
fn parse(stdout: &str) -> Result<Vec<Finding>, XtaskError> {
    let line_pattern = error::pattern(r"^(.+?:\d+:\d+): \[(MD\d+)\] (.+?)(?: \[\*\])?$")?;
    Ok(stdout
        .lines()
        .filter_map(|line| line_pattern.captures(line))
        .map(|captures| {
            let rule = &captures[2];
            Finding::new(
                Check::Markdown,
                &captures[1],
                format!("{rule}: {}", &captures[3]),
                format!(
                    "fix it by hand, or run `rumdl fmt` on the file; the rule is described at https://rumdl.dev/{}/",
                    rule.to_lowercase()
                ),
            )
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rumdl_issues_become_findings() {
        let stdout = "docs/a.md:3:1: [MD076] Missing blank line between list items [*]\n\
                      README.md:1:1: [MD041] First line in file should be a level 1 heading\n\
                      Issues: Found 2 issues in 2 files (1ms)\n";
        let findings = parse(stdout).unwrap();
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].location, "docs/a.md:3:1");
        assert_eq!(
            findings[0].problem,
            "MD076: Missing blank line between list items"
        );
        assert!(findings[0].fix.contains("https://rumdl.dev/md076/"));
        assert_eq!(findings[1].location, "README.md:1:1");
    }

    #[test]
    fn ci_installs_the_rumdl_release_this_check_expects() {
        // Dependabot moves the action's SHA and version comment, never its `version`
        // input or this constant, so all three must agree.
        let workflow = include_str!("../../.github/workflows/ci.yml");
        let action = workflow
            .lines()
            .find_map(|line| line.trim().strip_prefix("uses: rvben/rumdl@"))
            .expect("CI installs rumdl with its action");
        let (sha, tag) = action
            .split_once(" # v")
            .expect("the action names its version");
        assert!(
            sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
            "{sha}"
        );
        let version = workflow
            .lines()
            .find_map(|line| line.trim().strip_prefix("version: "))
            .expect("the rumdl action is given a version");
        assert_eq!(tag, RUMDL_VERSION, "the action's tag");
        assert_eq!(
            version,
            format!("\"{RUMDL_VERSION}\""),
            "the action's version input"
        );
    }
}
