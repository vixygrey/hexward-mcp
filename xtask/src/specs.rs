//! Traceability between the overview, the specs, the design, and the issues that build them.
//!
//! Enforces the invariants listed in AGENTS.md that can be checked mechanically: every
//! capability is named by a spec; every requirement has a `Test:`, or a `Check:` that names
//! the issue whose work shows it; a property test not yet written is planned in one issue,
//! whichever `Check:` names it; every reference points to something that exists; and no
//! document names a task by its number, since `docs/tasks.md` is retired. Which milestone an
//! issue belongs to lives on GitHub, so it is checked in review.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::error::{XtaskError, pattern, read};
use crate::finding::{Check, Finding};

const SPECS: &str = "docs/specs";
/// The design files; each is checked for references.
const DESIGN_DIR: &str = "docs/design";
const OVERVIEW: &str = "docs/overview.md";
/// Files in the specs folder that aren't specs.
const NOT_SPECS: [&str; 2] = ["README.md", "_template.md"];

/// Reads the specs, the design, the overview, and every other Markdown file under `root`,
/// and checks them.
pub fn check(root: &Path) -> Result<Vec<Finding>, XtaskError> {
    let folder = root.join(SPECS);
    let unreadable = |source| XtaskError::Read {
        path: folder.clone(),
        source,
    };
    let mut specs = Vec::new();
    for entry in std::fs::read_dir(&folder).map_err(unreadable)? {
        let entry = entry.map_err(unreadable)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".md") && !NOT_SPECS.contains(&name.as_str()) {
            specs.push((format!("{SPECS}/{name}"), read(&entry.path())?));
        }
    }
    specs.sort();
    let design_folder = root.join(DESIGN_DIR);
    let unreadable_design = |source| XtaskError::Read {
        path: design_folder.clone(),
        source,
    };
    let mut designs = Vec::new();
    for entry in std::fs::read_dir(&design_folder).map_err(unreadable_design)? {
        let entry = entry.map_err(unreadable_design)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{DESIGN_DIR}/{name}");
        if name.ends_with(".md") && name != "README.md" {
            designs.push((path, read(&entry.path())?));
        }
    }
    designs.sort();
    let mut files = Vec::new();
    crate::links::collect_markdown(root, &mut files)?;
    let mut prose = Vec::new();
    for file in files {
        let path = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        let checked_already = specs.iter().chain(&designs).any(|(p, _)| *p == path);
        if !checked_already {
            prose.push((path, read(&file)?));
        }
    }
    prose.sort();
    let docs = Documents {
        specs,
        designs,
        overview: read(&root.join(OVERVIEW))?,
        prose,
    };
    check_documents(&docs)
}

/// The text of the documents the check reads.
pub struct Documents {
    /// Each spec's path, from the repository root, and its text.
    pub specs: Vec<(String, String)>,
    /// Every design file's path, from the repository root, and its text.
    pub designs: Vec<(String, String)>,
    pub overview: String,
    /// Every other Markdown file's path, from the repository root, and its text; these are
    /// checked only for task numbers.
    pub prose: Vec<(String, String)>,
}

/// A spec and what it contains.
#[derive(Debug)]
struct Spec {
    path: String,
    capabilities: Vec<String>,
    requirements: Vec<Requirement>,
}

/// One requirement in a spec.
#[derive(Debug)]
struct Requirement {
    prefix: String,
    number: u32,
    line: usize,
    /// The requirement's `Check:` line and its line number; a `Test:` line names a test
    /// instead, which Hedgewitch checks against the test list.
    check: Option<(usize, String)>,
    tested: bool,
}

impl Requirement {
    fn id(&self) -> String {
        format!("{}-{}", self.prefix, self.number)
    }
}

/// Every check, on already-loaded documents.
pub fn check_documents(docs: &Documents) -> Result<Vec<Finding>, XtaskError> {
    let specs = docs
        .specs
        .iter()
        .map(|(path, text)| parse_spec(path, text))
        .collect::<Result<Vec<_>, _>>()?;
    let capabilities = parse_capabilities(&docs.overview)?;

    let mut findings = Vec::new();
    let ids = check_ids(&specs, &mut findings);
    check_capabilities(&specs, &capabilities, &mut findings);
    check_coverage(&specs, &mut findings)?;
    check_planned_tests(&specs, &mut findings)?;
    let prefixes: BTreeSet<&str> = specs
        .iter()
        .flat_map(|a| a.requirements.iter().map(|r| r.prefix.as_str()))
        .collect();
    let retired = retired_ids(&docs.specs)?;
    let no_retired = BTreeSet::new();
    for (path, text) in &docs.specs {
        // Only a spec's History may name a retired ID.
        check_prose_references(path, text, &prefixes, &ids, &retired, &mut findings)?;
    }
    for (path, text) in &docs.designs {
        check_prose_references(path, text, &prefixes, &ids, &no_retired, &mut findings)?;
    }
    for (path, text) in docs.specs.iter().chain(&docs.designs).chain(&docs.prose) {
        check_task_numbers(path, text, &mut findings)?;
    }
    Ok(findings)
}

fn parse_spec(path: &str, text: &str) -> Result<Spec, XtaskError> {
    let item = pattern(r"^- \*\*([A-Z][A-Z0-9]*)-(\d+):\*\* ")?;
    let check_line = pattern(r"^\s+(Check|Test): (.*)$")?;
    let capability_line = pattern(r"^\*\*Capabilities:\*\* (.*)$")?;
    let capability = pattern(r"F\d\d")?;
    let mut spec = Spec {
        path: path.to_string(),
        capabilities: Vec::new(),
        requirements: Vec::new(),
    };
    // Whether the lines being read still belong to the last requirement.
    let mut open = false;
    for (index, line) in text.lines().enumerate() {
        if let Some(caps) = capability_line.captures(line) {
            spec.capabilities = capability
                .find_iter(&caps[1])
                .map(|m| m.as_str().to_string())
                .collect();
        } else if let Some(caps) = item.captures(line) {
            spec.requirements.push(Requirement {
                prefix: caps[1].to_string(),
                number: number(&caps[2]),
                line: index + 1,
                check: None,
                tested: false,
            });
            open = true;
        } else if !line.starts_with(' ') {
            open = false;
        } else if let (true, Some(requirement), Some(caps)) = (
            open,
            spec.requirements.last_mut(),
            check_line.captures(line),
        ) {
            if &caps[1] == "Test" {
                requirement.tested = true;
            } else if requirement.check.is_none() {
                requirement.check = Some((index + 1, caps[2].to_string()));
            }
        }
    }
    Ok(spec)
}

/// Capability ids in the overview's tables, mapped to whether they are retired.
fn parse_capabilities(text: &str) -> Result<BTreeMap<String, bool>, XtaskError> {
    let row = pattern(r"^\| (F\d\d) \| ([^|]*) \|")?;
    Ok(text
        .lines()
        .filter_map(|line| row.captures(line))
        .map(|caps| (caps[1].to_string(), caps[2].contains("Retired")))
        .collect())
}

/// Checks each spec's IDs, and returns every requirement ID that exists.
fn check_ids(specs: &[Spec], findings: &mut Vec<Finding>) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let mut owners: BTreeMap<&str, &str> = BTreeMap::new();
    for spec in specs {
        if spec.requirements.is_empty() {
            findings.push(Finding::new(
                Check::Specs,
                spec.path.clone(),
                "the spec has no requirements",
                "add requirements written as `- **PREFIX-1:** …`, or remove the spec",
            ));
        }
        let mut previous: Option<u32> = None;
        for requirement in &spec.requirements {
            let location = format!("{}:{}", spec.path, requirement.line);
            let id = requirement.id();
            let first = &spec.requirements[0].prefix;
            if requirement.prefix != *first {
                findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("{id} doesn't use the spec's prefix, {first}"),
                    "give every requirement in a spec the same prefix",
                ));
            }
            match owners.get(requirement.prefix.as_str()) {
                Some(owner) if *owner != spec.path => findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("the prefix {} is also used by {owner}", requirement.prefix),
                    "give each spec its own prefix",
                )),
                Some(_) => {}
                None => {
                    owners.insert(requirement.prefix.as_str(), spec.path.as_str());
                }
            }
            if previous.is_some_and(|p| requirement.number <= p) {
                findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("{id} doesn't come after the ID before it"),
                    "number requirements in ascending order, append new ones, and never reuse a number",
                ));
            }
            previous = Some(requirement.number);
            if !ids.insert(id.clone()) {
                findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("{id} is used twice"),
                    "use each ID once",
                ));
            }
            if requirement.check.is_none() && !requirement.tested {
                findings.push(Finding::new(
                    Check::Specs,
                    location,
                    format!("{id} has no Check: or Test: line"),
                    "add an indented `Test:` line naming the test that shows it, or a `Check:` naming the issue whose work shows it",
                ));
            }
        }
    }
    ids
}

fn check_capabilities(
    specs: &[Spec],
    capabilities: &BTreeMap<String, bool>,
    findings: &mut Vec<Finding>,
) {
    let mut named = BTreeSet::new();
    for spec in specs {
        if spec.capabilities.is_empty() {
            findings.push(Finding::new(
                Check::Specs,
                spec.path.clone(),
                "the spec names no capability",
                "add a **Capabilities:** line naming the overview capabilities it implements",
            ));
        }
        for id in &spec.capabilities {
            named.insert(id.clone());
            match capabilities.get(id) {
                None => findings.push(Finding::new(
                    Check::Specs,
                    spec.path.clone(),
                    format!("the spec names {id}, which the overview does not define"),
                    format!("add {id} to {OVERVIEW} or fix the capability id"),
                )),
                Some(true) => findings.push(Finding::new(
                    Check::Specs,
                    spec.path.clone(),
                    format!("the spec names retired capability {id}"),
                    "remove the retired capability from the spec",
                )),
                Some(false) => {}
            }
        }
    }
    for (id, retired) in capabilities {
        if !retired && !named.contains(id) {
            findings.push(Finding::new(
                Check::Specs,
                OVERVIEW,
                format!("capability {id} is not named by any spec"),
                "name it in the **Capabilities:** line of the spec that implements it",
            ));
        }
    }
}

/// Each requirement without a `Test:` has a `Check:` that names an issue, `#N`, whose work
/// shows it. A requirement with neither line is reported by `check_ids`.
fn check_coverage(specs: &[Spec], findings: &mut Vec<Finding>) -> Result<(), XtaskError> {
    let issue = pattern(r"#\d+\b")?;
    for spec in specs {
        for requirement in spec.requirements.iter().filter(|r| !r.tested) {
            let Some((line, text)) = &requirement.check else {
                continue;
            };
            if !issue.is_match(text) {
                let id = requirement.id();
                findings.push(Finding::new(
                    Check::Specs,
                    format!("{}:{line}", spec.path),
                    format!("{id} has no Test: line, and its Check: names no issue"),
                    "name the issue whose work shows it, as `Check: inspection, in the review of #N.`, or name the test that shows it on a `Test:` line",
                ));
            }
        }
    }
    Ok(())
}

/// Each property test a `Check:` names carries the issue that writes it, as
/// `` `name` in #N ``, and every `Check:` that names the same test names the same issue.
fn check_planned_tests(specs: &[Spec], findings: &mut Vec<Finding>) -> Result<(), XtaskError> {
    let named = pattern(r"`([a-z0-9_]+)`(?: in #(\d+)\b)?")?;
    // Each planned test, with the first issue and location that named it.
    let mut planned: BTreeMap<String, (u32, String)> = BTreeMap::new();
    for spec in specs {
        for requirement in &spec.requirements {
            let Some((line, text)) = &requirement.check else {
                continue;
            };
            let location = format!("{}:{line}", spec.path);
            for caps in named.captures_iter(text) {
                let test = &caps[1];
                let Some(issue) = caps.get(2) else {
                    findings.push(Finding::new(
                        Check::Specs,
                        location.clone(),
                        format!(
                            "{}'s Check: names the property test {test} without the issue that writes it",
                            requirement.id()
                        ),
                        format!("write it as the property test `{test}` in #N, where #N is the issue that writes it"),
                    ));
                    continue;
                };
                let issue = number(issue.as_str());
                match planned.get(test) {
                    Some((first, at)) if *first != issue => findings.push(Finding::new(
                        Check::Specs,
                        location.clone(),
                        format!("the property test {test} is planned in #{issue} here, but in #{first} at {at}"),
                        "name the one issue that writes the test in every Check: that names it",
                    )),
                    Some(_) => {}
                    None => {
                        planned.insert(test.to_string(), (issue, location.clone()));
                    }
                }
            }
        }
    }
    Ok(())
}

/// The IDs a spec's History retires, as `retired VERIFY-12, now …` (Muniment's
/// requirement-ids): the lowercase word `retired`, a space, and the ID. What follows is
/// not checked, since an ID can be retired with nothing in its place.
fn retired_ids(specs: &[(String, String)]) -> Result<BTreeSet<String>, XtaskError> {
    let retired = pattern(r"\bretired ([A-Z][A-Z0-9]*-\d+)\b")?;
    let mut ids = BTreeSet::new();
    for (_, text) in specs {
        for line in history_lines(text) {
            ids.extend(retired.captures_iter(line).map(|caps| caps[1].to_string()));
        }
    }
    Ok(ids)
}

/// Whether each line of `text` is in its History section, which runs from a line that
/// is exactly `## History` to the next heading of level 1 or 2.
fn in_history(text: &str) -> Vec<bool> {
    let mut inside = false;
    text.lines()
        .map(|line| {
            let line = line.trim_end();
            if line.starts_with("# ") || line.starts_with("## ") {
                inside = line == "## History";
            }
            inside
        })
        .collect()
}

fn history_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .zip(in_history(text))
        .filter_map(|(line, inside)| inside.then_some(line))
}

/// References such as "ANCHOR-8" in prose, numbered property references, which no longer
/// exist, and requirement citations that still use the former `N.M` numbering. The
/// History section may name an ID in `retired`; nothing else may.
fn check_prose_references(
    path: &str,
    text: &str,
    prefixes: &BTreeSet<&str>,
    ids: &BTreeSet<String>,
    retired: &BTreeSet<String>,
    findings: &mut Vec<Finding>,
) -> Result<(), XtaskError> {
    let id = pattern(r"\b([A-Z][A-Z0-9]*)-\d+\b")?;
    let former = pattern(r"\bRequirements?:?\s+\d")?;
    let numbered_property = pattern(r"\bPropert(?:y|ies)\s+\d+")?;
    let history = in_history(text);
    for (index, line) in text.lines().enumerate() {
        let location = format!("{path}:{}", index + 1);
        for caps in id.captures_iter(line) {
            let whole = caps.get(0).map_or("", |m| m.as_str());
            let recorded = history[index] && retired.contains(whole);
            if prefixes.contains(&caps[1]) && !ids.contains(whole) && !recorded {
                findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("reference to {whole}, which does not exist"),
                    "point the reference at an existing requirement",
                ));
            }
        }
        if former.is_match(line) {
            findings.push(Finding::new(
                Check::Specs,
                location.clone(),
                "a requirement is cited by its former number",
                "cite it by its requirement ID; the Former IDs table in docs/specs/README.md maps the numbers",
            ));
        }
        if let Some(found) = numbered_property.find(line) {
            findings.push(Finding::new(
                Check::Specs,
                location.clone(),
                format!(
                    "reference to {}, but properties are no longer numbered",
                    found.as_str()
                ),
                "name the property test, as the requirements it shows do",
            ));
        }
    }
    Ok(())
}

/// Task numbers such as `task 2.1`, which name items of the retired `docs/tasks.md`.
fn check_task_numbers(
    path: &str,
    text: &str,
    findings: &mut Vec<Finding>,
) -> Result<(), XtaskError> {
    let task = pattern(r"(?i)\btasks?\s+\d+\.\d+")?;
    for (index, line) in text.lines().enumerate() {
        if let Some(found) = task.find(line) {
            findings.push(Finding::new(
                Check::Specs,
                format!("{path}:{}", index + 1),
                format!(
                    "names {}, but docs/tasks.md is retired, and its task numbers with it",
                    found.as_str()
                ),
                "name the issue that tracks the work instead, as #N",
            ));
        }
    }
    Ok(())
}

/// Parses digits the patterns already matched. Values outside `u32` cannot occur in the
/// documents; if one did, it maps to `u32::MAX`, which never matches a real item and is
/// reported as a missing reference.
fn number(digits: &str) -> u32 {
    digits.parse().unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OVERVIEW_OK: &str = "| F01 | Daemon | M0 | x |\n| F02 | *Retired* | n/a | x |\n";
    const SPEC_OK: &str = "\
---
spec: daemon
paths: [crates/hexward-daemon/**]
anchored: true
---

# Daemon

## Purpose

As a Developer, I want a daemon.

**Capabilities:** F01

## Requirements

- **DAEMON-1:** THE Daemon MUST run.
  Check: inspection, until the property test `daemon_runs` in #7 passes.
- **DAEMON-2:** THE Daemon MUST stop (DAEMON-1).
  Check: inspection, until the property tests `daemon_runs` in #7 and `daemon_stops` in #8 pass.
- **DAEMON-3:** THE Daemon MUST log.
  Check: inspection, in the review of #5.
- **DAEMON-4:** THE Daemon MUST exit.
  Test: `daemon::tests::exits`

## Non-goals

- None.
";
    const DESIGN_OK: &str = "# Daemon\n\nThe daemon runs.\n";
    const PROSE_OK: &str = "# Contributing\n\nEach task has an issue.\n";

    fn docs(spec: &str, design: &str, overview: &str) -> Documents {
        Documents {
            specs: vec![("docs/specs/daemon.md".to_string(), spec.to_string())],
            designs: vec![("docs/design/daemon.md".to_string(), design.to_string())],
            overview: overview.to_string(),
            prose: vec![("CONTRIBUTING.md".to_string(), PROSE_OK.to_string())],
        }
    }

    fn problems(d: &Documents) -> Vec<String> {
        check_documents(d)
            .unwrap()
            .into_iter()
            .map(|f| f.problem)
            .collect()
    }

    fn assert_found(found: &[String], text: &str) {
        assert!(
            found.iter().any(|p| p.contains(text)),
            "{text:?} not in {found:?}"
        );
    }

    #[test]
    fn consistent_documents_pass() {
        let found = problems(&docs(SPEC_OK, DESIGN_OK, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_retired_id_may_be_named_only_in_a_history() {
        let history = "\n## History\n\n- 2026-12-25: retired DAEMON-5, now DAEMON-3, because it moved (#1).\n";
        let spec = format!("{SPEC_OK}{history}");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
        let design = format!("{DESIGN_OK}See DAEMON-5.\n");
        let found = problems(&docs(&spec, &design, OVERVIEW_OK));
        assert_found(&found, "reference to DAEMON-5, which does not exist");
        let unretired = format!("{SPEC_OK}\n## History\n\n- 2026-12-25: DAEMON-5 moved (#1).\n");
        let found = problems(&docs(&unretired, DESIGN_OK, OVERVIEW_OK));
        assert_found(&found, "reference to DAEMON-5, which does not exist");
        let body = spec.replace(
            "THE Daemon MUST log.",
            "THE Daemon MUST log, as DAEMON-5 did.",
        );
        let found = problems(&docs(&body, DESIGN_OK, OVERVIEW_OK));
        assert_found(&found, "reference to DAEMON-5, which does not exist");
        let design = format!("{DESIGN_OK}\n## History\n\nDAEMON-5.\n");
        let found = problems(&docs(&spec, &design, OVERVIEW_OK));
        assert_found(&found, "reference to DAEMON-5, which does not exist");
        let after = format!("{spec}\n## Notes\n\nDAEMON-5.\n");
        let found = problems(&docs(&after, DESIGN_OK, OVERVIEW_OK));
        assert_found(&found, "reference to DAEMON-5, which does not exist");
        let elsewhere =
            format!("{SPEC_OK}\n## Notes\n\nretired DAEMON-5\n\n## History\n\n- DAEMON-5 moved.\n");
        let found = problems(&docs(&elsewhere, DESIGN_OK, OVERVIEW_OK));
        assert_found(&found, "reference to DAEMON-5, which does not exist");
    }

    #[test]
    fn a_check_that_names_no_issue_is_reported() {
        let spec = SPEC_OK.replace(
            "Check: inspection, in the review of #5.",
            "Check: inspection, by hand.",
        );
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert_found(
            &found,
            "DAEMON-3 has no Test: line, and its Check: names no issue",
        );
    }

    #[test]
    fn a_test_line_needs_no_issue() {
        let spec = SPEC_OK.replace(
            "  Check: inspection, in the review of #5.\n",
            "  Test: `daemon::tests::logs`\n",
        );
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_planned_test_named_with_two_issues_is_reported() {
        let spec = SPEC_OK.replace("`daemon_runs` in #7 and", "`daemon_runs` in #9 and");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert_found(
            &found,
            "the property test daemon_runs is planned in #9 here, but in #7 at docs/specs/daemon.md:18",
        );
    }

    #[test]
    fn a_planned_test_named_without_its_issue_is_reported() {
        let spec = SPEC_OK.replace("`daemon_stops` in #8 pass", "`daemon_stops` pass");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert_found(
            &found,
            "DAEMON-2's Check: names the property test daemon_stops without the issue that writes it",
        );
    }

    #[test]
    fn task_numbers_are_reported_anywhere() {
        let spec = SPEC_OK.replace("in the review of #5.", "in the review of #5 and task 1.1.");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert_found(&found, "names task 1.1, but docs/tasks.md is retired");
        let design = DESIGN_OK.replace("The daemon runs.", "Tasks 2.1 and 2.2 run it.");
        let found = problems(&docs(SPEC_OK, &design, OVERVIEW_OK));
        assert_found(&found, "names Tasks 2.1, but docs/tasks.md is retired");
        let mut d = docs(SPEC_OK, DESIGN_OK, OVERVIEW_OK);
        d.prose[0].1.push_str("See task 3.4.\n");
        let found = problems(&d);
        assert_found(&found, "names task 3.4, but docs/tasks.md is retired");
    }

    #[test]
    fn numbered_property_reference_is_reported() {
        let design = DESIGN_OK.replace("The daemon runs.", "The daemon runs (Property 1).");
        let found = problems(&docs(SPEC_OK, &design, OVERVIEW_OK));
        assert_found(&found, "properties are no longer numbered");
    }

    #[test]
    fn unnamed_capability_is_reported() {
        let overview = format!("{OVERVIEW_OK}| F03 | New | M0 | x |\n");
        let found = problems(&docs(SPEC_OK, DESIGN_OK, &overview));
        assert_found(&found, "capability F03 is not named");
    }

    #[test]
    fn retired_capability_in_spec_is_reported() {
        let spec = SPEC_OK.replace("**Capabilities:** F01", "**Capabilities:** F01, F02");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert_found(&found, "retired capability F02");
    }

    #[test]
    fn dangling_prose_reference_is_reported() {
        let spec = SPEC_OK.replace("(DAEMON-1)", "(DAEMON-7)");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert_found(&found, "reference to DAEMON-7");
    }

    #[test]
    fn unknown_prefixes_are_not_references() {
        let spec = SPEC_OK.replace("(DAEMON-1)", "(DAEMON-1, as UTF-8)");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn former_numbering_is_reported() {
        let design = DESIGN_OK.replace("The daemon runs.", "The daemon runs (Requirement 1.1).");
        let found = problems(&docs(SPEC_OK, &design, OVERVIEW_OK));
        assert_found(&found, "cited by its former number");
    }

    #[test]
    fn repeated_or_descending_ids_are_reported() {
        let spec = SPEC_OK.replace("**DAEMON-3:**", "**DAEMON-2:**");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert_found(&found, "DAEMON-2 doesn't come after the ID before it");
        assert_found(&found, "DAEMON-2 is used twice");
    }

    #[test]
    fn gaps_in_ids_are_allowed() {
        let spec = SPEC_OK.replace("**DAEMON-4:**", "**DAEMON-6:**");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn mixed_prefix_is_reported() {
        let spec = SPEC_OK.replace("**DAEMON-3:**", "**DMN-3:**");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert_found(&found, "DMN-3 doesn't use the spec's prefix");
    }

    #[test]
    fn prefix_shared_by_two_specs_is_reported() {
        let mut d = docs(SPEC_OK, DESIGN_OK, OVERVIEW_OK);
        let other = SPEC_OK
            .replace("DAEMON-1:", "DAEMON-5:")
            .replace("DAEMON-2:", "DAEMON-6:")
            .replace("DAEMON-3:", "DAEMON-7:")
            .replace("DAEMON-4:", "DAEMON-8:")
            .replace("(DAEMON-1)", "(DAEMON-5)");
        d.specs.push(("docs/specs/other.md".to_string(), other));
        let found = problems(&d);
        assert_found(
            &found,
            "the prefix DAEMON is also used by docs/specs/daemon.md",
        );
    }

    #[test]
    fn requirement_without_check_is_reported() {
        let spec = SPEC_OK.replace("  Check: inspection, in the review of #5.\n", "");
        let found = problems(&docs(&spec, DESIGN_OK, OVERVIEW_OK));
        assert_found(&found, "DAEMON-3 has no Check: or Test: line");
    }
}
