//! Development checks for the Hexward repository.
//!
//! Run `cargo xtask check` before opening a pull request; CI runs the same command.
//! Each check reports findings as what is wrong, where, and what to do next.

mod crates;
mod error;
mod finding;
mod links;
mod markdown;
mod specs;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use error::XtaskError;
use finding::Finding;

const USAGE: &str = "usage: cargo xtask check [specs|crates|links|markdown]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(findings) if findings.is_empty() => {
            println!("xtask check: all checks passed");
            ExitCode::SUCCESS
        }
        Ok(findings) => {
            for finding in &findings {
                eprintln!("{finding}");
            }
            eprintln!("xtask check: {} problem(s) found", findings.len());
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("xtask: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<Vec<Finding>, XtaskError> {
    let root = workspace_root()?;
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["check"] => check_all(&root),
        ["check", "specs"] => specs::check(&root),
        ["check", "crates"] => crates::check(&root),
        ["check", "links"] => links::check(&root),
        ["check", "markdown"] => markdown::check(&root),
        _ => Err(XtaskError::Usage {
            got: args.join(" "),
            usage: USAGE,
        }),
    }
}

/// Runs every check against the repository at `root`.
pub fn check_all(root: &Path) -> Result<Vec<Finding>, XtaskError> {
    let mut findings = check_in_process(root)?;
    findings.extend(markdown::check(root)?);
    Ok(findings)
}

/// The checks xtask runs itself, without another program: everything but the
/// Markdown lint, which needs rumdl installed.
fn check_in_process(root: &Path) -> Result<Vec<Finding>, XtaskError> {
    let mut findings = specs::check(root)?;
    findings.extend(crates::check(root)?);
    findings.extend(links::check(root)?);
    Ok(findings)
}

/// The repository root: the parent of this crate's manifest directory.
fn workspace_root() -> Result<PathBuf, XtaskError> {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| XtaskError::NoWorkspaceRoot {
            manifest_dir: manifest_dir.to_path_buf(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_passes_every_in_process_check() {
        // The Markdown lint needs rumdl installed, so `cargo test` leaves it to
        // `cargo xtask check`, which CI's docs job runs with rumdl installed.
        let root = workspace_root().unwrap();
        let findings = check_in_process(&root).unwrap();
        let report: Vec<String> = findings.iter().map(ToString::to_string).collect();
        assert!(findings.is_empty(), "findings:\n{}", report.join("\n"));
    }

    #[test]
    fn unknown_command_is_a_usage_error() {
        let error = run(&["lint".to_string()]).unwrap_err();
        assert!(matches!(error, XtaskError::Usage { .. }));
    }
}
