//! Traceability between the overview, the requirement areas, the design, and the tasks.
//!
//! Enforces the invariants listed in AGENTS.md that can be checked mechanically:
//! every capability is named by a requirement area, every requirement is covered by a
//! task and names the check that shows it, every property is identical in the design
//! and the tasks, every reference points to something that exists, and no task group
//! depends on a later milestone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::error::{XtaskError, pattern, read};
use crate::finding::{Check, Finding};

const REQUIREMENTS: &str = "docs/requirements";
/// The design file that defines the correctness properties.
const DESIGN: &str = "docs/design/correctness-properties.md";
/// The design files; each is checked for references.
const DESIGN_DIR: &str = "docs/design";
const TASKS: &str = "docs/tasks.md";
const OVERVIEW: &str = "docs/overview.md";
/// Files in the requirements folder that aren't areas.
const NOT_AREAS: [&str; 2] = ["README.md", "_template.md"];

/// Reads the requirement areas and the other three documents under `root`, and checks them.
pub fn check(root: &Path) -> Result<Vec<Finding>, XtaskError> {
    let folder = root.join(REQUIREMENTS);
    let unreadable = |source| XtaskError::Read {
        path: folder.clone(),
        source,
    };
    let mut areas = Vec::new();
    for entry in std::fs::read_dir(&folder).map_err(unreadable)? {
        let entry = entry.map_err(unreadable)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".md") && !NOT_AREAS.contains(&name.as_str()) {
            areas.push((format!("{REQUIREMENTS}/{name}"), read(&entry.path())?));
        }
    }
    areas.sort();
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
        if name.ends_with(".md") && name != "README.md" && path != DESIGN {
            designs.push((path, read(&entry.path())?));
        }
    }
    designs.sort();
    let docs = Documents {
        areas,
        design: read(&root.join(DESIGN))?,
        designs,
        tasks: read(&root.join(TASKS))?,
        overview: read(&root.join(OVERVIEW))?,
    };
    check_documents(&docs)
}

/// The text of the documents the check reads.
pub struct Documents {
    /// Each requirement area's path, from the repository root, and its text.
    pub areas: Vec<(String, String)>,
    /// The design file that defines the correctness properties.
    pub design: String,
    /// Every other design file's path, from the repository root, and its text.
    pub designs: Vec<(String, String)>,
    pub tasks: String,
    pub overview: String,
}

/// A requirement area and what it contains.
#[derive(Debug)]
struct Area {
    path: String,
    capabilities: Vec<String>,
    requirements: Vec<Requirement>,
}

/// One requirement in an area.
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

/// A correctness property as written in one document.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Property {
    title: String,
    validates: Vec<String>,
    line: usize,
}

/// A top-level task group.
#[derive(Debug)]
struct Group {
    number: u32,
    milestone: Option<u8>,
    retired: bool,
    depends: Option<Vec<u32>>,
    line: usize,
}

/// Every requirement ID the tasks cite: the citing task, the ID, and the line.
struct TaskReference {
    task: Option<String>,
    id: String,
    line: usize,
}

/// Every check, on already-loaded documents.
pub fn check_documents(docs: &Documents) -> Result<Vec<Finding>, XtaskError> {
    let areas = docs
        .areas
        .iter()
        .map(|(path, text)| parse_area(path, text))
        .collect::<Result<Vec<_>, _>>()?;
    let capabilities = parse_capabilities(&docs.overview)?;
    let design_properties = parse_design_properties(&docs.design)?;
    let task_properties = parse_task_properties(&docs.tasks)?;
    let task_refs = parse_task_references(&docs.tasks)?;
    let groups = parse_groups(&docs.tasks)?;

    let mut findings = Vec::new();
    let ids = check_ids(&areas, &mut findings);
    check_capabilities(&areas, &capabilities, &mut findings);
    check_coverage(&areas, &ids, &task_refs, &mut findings);
    check_properties(&design_properties, &task_properties, &ids, &mut findings);
    check_requirement_checks(&areas, &design_properties, &task_refs, &mut findings)?;
    let prefixes: BTreeSet<&str> = areas
        .iter()
        .flat_map(|a| a.requirements.iter().map(|r| r.prefix.as_str()))
        .collect();
    let mut documents: Vec<(&str, &str)> = docs
        .areas
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    documents.push((DESIGN, &docs.design));
    documents.extend(
        docs.designs
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str())),
    );
    documents.push((TASKS, &docs.tasks));
    for (path, text) in documents {
        check_prose_references(
            path,
            text,
            &prefixes,
            &ids,
            &design_properties,
            &mut findings,
        )?;
    }
    check_groups(&groups, &mut findings);
    Ok(findings)
}

fn parse_area(path: &str, text: &str) -> Result<Area, XtaskError> {
    let item = pattern(r"^- \*\*([A-Z][A-Z0-9]*)-(\d+):\*\* ")?;
    let check_line = pattern(r"^\s+(Check|Test): (.*)$")?;
    let capability_line = pattern(r"^\*\*Capabilities:\*\* (.*)$")?;
    let capability = pattern(r"F\d\d")?;
    let mut area = Area {
        path: path.to_string(),
        capabilities: Vec::new(),
        requirements: Vec::new(),
    };
    // Whether the lines being read still belong to the last requirement.
    let mut open = false;
    for (index, line) in text.lines().enumerate() {
        if let Some(caps) = capability_line.captures(line) {
            area.capabilities = capability
                .find_iter(&caps[1])
                .map(|m| m.as_str().to_string())
                .collect();
        } else if let Some(caps) = item.captures(line) {
            area.requirements.push(Requirement {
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
            area.requirements.last_mut(),
            check_line.captures(line),
        ) {
            if &caps[1] == "Test" {
                requirement.tested = true;
            } else if requirement.check.is_none() {
                requirement.check = Some((index + 1, caps[2].to_string()));
            }
        }
    }
    Ok(area)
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

/// Requirement IDs in a list such as "ANCHOR-1, ANCHOR-4".
fn ids_in(text: &str) -> Result<Vec<String>, XtaskError> {
    let id = pattern(r"\b[A-Z][A-Z0-9]*-\d+\b")?;
    Ok(id.find_iter(text).map(|m| m.as_str().to_string()).collect())
}

fn parse_design_properties(text: &str) -> Result<BTreeMap<u32, Property>, XtaskError> {
    let heading = pattern(r"^#{2,3} Property (\d+): (.*)$")?;
    let validates = pattern(r"^\*\*Validates:\*\* (.*)$")?;
    let mut properties = BTreeMap::new();
    let mut current: Option<(u32, Property)> = None;
    for (index, line) in text.lines().enumerate() {
        if let Some(caps) = heading.captures(line) {
            if let Some((n, p)) = current.take() {
                properties.insert(n, p);
            }
            current = Some((
                number(&caps[1]),
                Property {
                    title: caps[2].trim().to_string(),
                    validates: Vec::new(),
                    line: index + 1,
                },
            ));
        } else if line.starts_with("## ") || line.starts_with("### ") {
            if let Some((n, p)) = current.take() {
                properties.insert(n, p);
            }
        } else if let (Some((_, property)), Some(caps)) =
            (current.as_mut(), validates.captures(line))
        {
            property.validates = ids_in(&caps[1])?;
        }
    }
    if let Some((n, p)) = current.take() {
        properties.insert(n, p);
    }
    Ok(properties)
}

fn parse_task_properties(text: &str) -> Result<BTreeMap<u32, Vec<Property>>, XtaskError> {
    let task = pattern(r"\*\*Property (\d+): (.*?)\*\*")?;
    let validates = pattern(r"^\s*- _Validates: ([^_]*)_")?;
    let lines: Vec<&str> = text.lines().collect();
    let mut properties: BTreeMap<u32, Vec<Property>> = BTreeMap::new();
    for (index, line) in lines.iter().enumerate() {
        let Some(caps) = task.captures(line) else {
            continue;
        };
        let listed = match lines
            .get(index + 1)
            .and_then(|next| validates.captures(next))
        {
            Some(v) => ids_in(&v[1])?,
            None => Vec::new(),
        };
        properties
            .entry(number(&caps[1]))
            .or_default()
            .push(Property {
                title: caps[2].trim().to_string(),
                validates: listed,
                line: index + 1,
            });
    }
    Ok(properties)
}

/// Every requirement ID a task cites, with the leaf task that cites it and the line.
fn parse_task_references(text: &str) -> Result<Vec<TaskReference>, XtaskError> {
    let leaf = pattern(r"^\s*- \[[ x]\] (\d+\.\d+) ")?;
    let group = pattern(r"^- ")?;
    let cited = pattern(r"_(?:Requirements|Validates): ([^_]*)_")?;
    let mut references = Vec::new();
    let mut task: Option<String> = None;
    for (index, line) in text.lines().enumerate() {
        if let Some(caps) = leaf.captures(line) {
            task = Some(caps[1].to_string());
        } else if group.is_match(line) {
            task = None;
        }
        for caps in cited.captures_iter(line) {
            for id in ids_in(&caps[1])? {
                references.push(TaskReference {
                    task: task.clone(),
                    id,
                    line: index + 1,
                });
            }
        }
    }
    Ok(references)
}

fn parse_groups(text: &str) -> Result<Vec<Group>, XtaskError> {
    let active = pattern(r"^- \[[ x]\] (\d+)\. .*\(M(\d)\)\s*$")?;
    let retired = pattern(r"^- ~~(\d+)\.")?;
    let depends = pattern(r"^\s+- Depends on: (.*)$")?;
    let parenthesized = pattern(r"\([^)]*\)")?;
    let group_number = pattern(r"\d+")?;
    let lines: Vec<&str> = text.lines().collect();
    let mut groups = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if let Some(caps) = active.captures(line) {
            let listed = lines.get(index + 1).and_then(|next| depends.captures(next));
            let depends = listed.map(|caps| {
                if caps[1].trim() == "nothing" {
                    Vec::new()
                } else {
                    let without_notes = parenthesized.replace_all(&caps[1], "");
                    group_number
                        .find_iter(&without_notes)
                        .map(|m| number(m.as_str()))
                        .collect()
                }
            });
            groups.push(Group {
                number: number(&caps[1]),
                milestone: caps[2].parse().ok(),
                retired: false,
                depends,
                line: index + 1,
            });
        } else if let Some(caps) = retired.captures(line) {
            groups.push(Group {
                number: number(&caps[1]),
                milestone: None,
                retired: true,
                depends: None,
                line: index + 1,
            });
        }
    }
    Ok(groups)
}

/// Checks each area's IDs, and returns every requirement ID that exists.
fn check_ids(areas: &[Area], findings: &mut Vec<Finding>) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let mut owners: BTreeMap<&str, &str> = BTreeMap::new();
    for area in areas {
        if area.requirements.is_empty() {
            findings.push(Finding::new(
                Check::Specs,
                area.path.clone(),
                "the area has no requirements",
                "add requirements written as `- **PREFIX-1:** …`, or remove the area",
            ));
        }
        let mut previous: Option<u32> = None;
        for requirement in &area.requirements {
            let location = format!("{}:{}", area.path, requirement.line);
            let id = requirement.id();
            let first = &area.requirements[0].prefix;
            if requirement.prefix != *first {
                findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("{id} doesn't use the area's prefix, {first}"),
                    "give every requirement in an area the same prefix",
                ));
            }
            match owners.get(requirement.prefix.as_str()) {
                Some(owner) if *owner != area.path => findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("the prefix {} is also used by {owner}", requirement.prefix),
                    "give each area its own prefix",
                )),
                Some(_) => {}
                None => {
                    owners.insert(requirement.prefix.as_str(), area.path.as_str());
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
                    "add an indented `Check:` line naming the properties that validate it, or the tasks that cite it",
                ));
            }
        }
    }
    ids
}

fn check_capabilities(
    areas: &[Area],
    capabilities: &BTreeMap<String, bool>,
    findings: &mut Vec<Finding>,
) {
    let mut named = BTreeSet::new();
    for area in areas {
        if area.capabilities.is_empty() {
            findings.push(Finding::new(
                Check::Specs,
                area.path.clone(),
                "the area names no capability",
                "add a **Capabilities:** line naming the overview capabilities it implements",
            ));
        }
        for id in &area.capabilities {
            named.insert(id.clone());
            match capabilities.get(id) {
                None => findings.push(Finding::new(
                    Check::Specs,
                    area.path.clone(),
                    format!("the area names {id}, which the overview does not define"),
                    format!("add {id} to {OVERVIEW} or fix the capability id"),
                )),
                Some(true) => findings.push(Finding::new(
                    Check::Specs,
                    area.path.clone(),
                    format!("the area names retired capability {id}"),
                    "remove the retired capability from the area",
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
                format!("capability {id} is not named by any requirement area"),
                "name it in the **Capabilities:** line of the area that implements it",
            ));
        }
    }
}

fn check_coverage(
    areas: &[Area],
    ids: &BTreeSet<String>,
    task_refs: &[TaskReference],
    findings: &mut Vec<Finding>,
) {
    let covered: BTreeSet<&str> = task_refs.iter().map(|r| r.id.as_str()).collect();
    for area in areas {
        for requirement in &area.requirements {
            let id = requirement.id();
            if !covered.contains(id.as_str()) {
                findings.push(Finding::new(
                    Check::Specs,
                    format!("{}:{}", area.path, requirement.line),
                    format!("requirement {id} is not covered by any task"),
                    format!(
                        "cite {id} in a task's _Requirements:_ or _Validates:_ line in {TASKS}"
                    ),
                ));
            }
        }
    }
    for reference in task_refs {
        if !ids.contains(&reference.id) {
            findings.push(Finding::new(
                Check::Specs,
                format!("{TASKS}:{}", reference.line),
                format!(
                    "task cites requirement {}, which does not exist",
                    reference.id
                ),
                "cite an existing requirement, or remove the reference",
            ));
        }
    }
}

fn check_properties(
    design: &BTreeMap<u32, Property>,
    tasks: &BTreeMap<u32, Vec<Property>>,
    ids: &BTreeSet<String>,
    findings: &mut Vec<Finding>,
) {
    for (n, property) in design {
        let retired = property.title == "Retired";
        let in_tasks = tasks.get(n);
        let location = format!("{DESIGN}:{}", property.line);
        match (retired, in_tasks) {
            (true, None) => continue,
            (true, Some(_)) => findings.push(Finding::new(
                Check::Specs,
                location,
                format!("Property {n} is retired in the design but still has a task"),
                "remove the property task, or restore the property in the design",
            )),
            (false, None) => findings.push(Finding::new(
                Check::Specs,
                location,
                format!("Property {n} has no property-test task"),
                format!(
                    "add a task `Property test: **Property {n}: {}**` in {TASKS}",
                    property.title
                ),
            )),
            (false, Some(entries)) => {
                if entries.len() > 1 {
                    findings.push(Finding::new(
                        Check::Specs,
                        format!("{TASKS}:{}", entries[1].line),
                        format!("Property {n} has {} property-test tasks", entries.len()),
                        "keep exactly one property-test task per property",
                    ));
                }
                for entry in entries {
                    if entry.title != property.title || entry.validates != property.validates {
                        findings.push(Finding::new(
                            Check::Specs,
                            format!("{TASKS}:{}", entry.line),
                            format!(
                                "Property {n} differs from the design: task has \"{}\" validating {:?}, design has \"{}\" validating {:?}",
                                entry.title, entry.validates, property.title, property.validates
                            ),
                            "make the title and Validates list identical in the design and the tasks",
                        ));
                    }
                }
            }
        }
        if !retired && property.validates.is_empty() {
            findings.push(Finding::new(
                Check::Specs,
                format!("{DESIGN}:{}", property.line),
                format!("Property {n} has no **Validates:** line"),
                "list the requirements the property validates",
            ));
        }
        for id in &property.validates {
            if !ids.contains(id) {
                findings.push(Finding::new(
                    Check::Specs,
                    format!("{DESIGN}:{}", property.line),
                    format!("Property {n} validates {id}, which does not exist"),
                    "validate an existing requirement",
                ));
            }
        }
    }
    for (n, entries) in tasks {
        if !design.contains_key(n) {
            for entry in entries {
                findings.push(Finding::new(
                    Check::Specs,
                    format!("{TASKS}:{}", entry.line),
                    format!("task tests Property {n}, which the design does not define"),
                    format!("add Property {n} to {DESIGN} or fix the number"),
                ));
            }
        }
    }
}

/// Each `Check:` names every property that validates its requirement, or, when none does,
/// tasks that cite it.
fn check_requirement_checks(
    areas: &[Area],
    design: &BTreeMap<u32, Property>,
    task_refs: &[TaskReference],
    findings: &mut Vec<Finding>,
) -> Result<(), XtaskError> {
    let property_list = pattern(r"Propert(?:y|ies)\s+(\d+(?:(?:,\s*(?:and\s+)?|\s+and\s+)\d+)*)")?;
    let task_list = pattern(r"\btasks?\s+(\d+\.\d+(?:(?:,\s*(?:and\s+)?|\s+and\s+)\d+\.\d+)*)")?;
    let digits = pattern(r"\d+(?:\.\d+)?")?;
    for area in areas {
        for requirement in &area.requirements {
            let Some((line, text)) = &requirement.check else {
                continue;
            };
            let id = requirement.id();
            let location = format!("{}:{line}", area.path);
            let named_properties: BTreeSet<u32> = property_list
                .captures_iter(text)
                .flat_map(|caps| {
                    digits
                        .find_iter(caps.get(1).map_or("", |m| m.as_str()))
                        .map(|m| number(m.as_str()))
                        .collect::<Vec<_>>()
                })
                .collect();
            let named_tasks: BTreeSet<String> = task_list
                .captures_iter(text)
                .flat_map(|caps| {
                    digits
                        .find_iter(caps.get(1).map_or("", |m| m.as_str()))
                        .map(|m| m.as_str().to_string())
                        .collect::<Vec<_>>()
                })
                .collect();
            let validating: BTreeSet<u32> = design
                .iter()
                .filter(|(_, p)| p.title != "Retired" && p.validates.contains(&id))
                .map(|(n, _)| *n)
                .collect();
            if !validating.is_empty() {
                if named_properties != validating || !named_tasks.is_empty() {
                    findings.push(Finding::new(
                        Check::Specs,
                        location,
                        format!(
                            "{id}'s Check: names properties {named_properties:?} and tasks {named_tasks:?}, but properties {validating:?} validate it"
                        ),
                        "name exactly the properties whose Validates line lists the requirement",
                    ));
                }
                continue;
            }
            if !named_properties.is_empty() || named_tasks.is_empty() {
                findings.push(Finding::new(
                    Check::Specs,
                    location,
                    format!(
                        "{id}'s Check: must name the tasks that cite it, since no property validates it"
                    ),
                    "name the tasks, such as `Check: review of task 2.1.`, or add a property that validates it",
                ));
                continue;
            }
            for task in &named_tasks {
                let cites = task_refs
                    .iter()
                    .any(|r| r.task.as_deref() == Some(task.as_str()) && r.id == id);
                if !cites {
                    findings.push(Finding::new(
                        Check::Specs,
                        location.clone(),
                        format!("{id}'s Check: names task {task}, which does not cite {id}"),
                        "name a task whose _Requirements:_ line cites the requirement",
                    ));
                }
            }
        }
    }
    Ok(())
}

/// References such as "ANCHOR-8" and "Property 23" in prose, and requirement citations
/// that still use the former `N.M` numbering.
fn check_prose_references(
    path: &str,
    text: &str,
    prefixes: &BTreeSet<&str>,
    ids: &BTreeSet<String>,
    properties: &BTreeMap<u32, Property>,
    findings: &mut Vec<Finding>,
) -> Result<(), XtaskError> {
    let id = pattern(r"\b([A-Z][A-Z0-9]*)-\d+\b")?;
    let former = pattern(r"\bRequirements?:?\s+\d")?;
    let property_list = pattern(r"Propert(?:y|ies)\s+(\d+(?:\s*(?:,|and|–)\s*\d+)*)")?;
    let item = pattern(r"\d+")?;
    for (index, line) in text.lines().enumerate() {
        let location = format!("{path}:{}", index + 1);
        for caps in id.captures_iter(line) {
            let whole = caps.get(0).map_or("", |m| m.as_str());
            if prefixes.contains(&caps[1]) && !ids.contains(whole) {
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
                "cite it by its area ID; the Former IDs table in docs/requirements/README.md maps the numbers",
            ));
        }
        for caps in property_list.captures_iter(line) {
            for m in item.find_iter(&caps[1]) {
                if !properties.contains_key(&number(m.as_str())) {
                    findings.push(Finding::new(
                        Check::Specs,
                        location.clone(),
                        format!(
                            "reference to Property {}, which the design does not define",
                            m.as_str()
                        ),
                        "point the reference at an existing property",
                    ));
                }
            }
        }
    }
    Ok(())
}

fn check_groups(groups: &[Group], findings: &mut Vec<Finding>) {
    let by_number: BTreeMap<u32, &Group> = groups.iter().map(|g| (g.number, g)).collect();
    for group in groups.iter().filter(|g| !g.retired) {
        let location = format!("{TASKS}:{}", group.line);
        let Some(depends) = &group.depends else {
            findings.push(Finding::new(
                Check::Specs,
                location,
                format!("task group {} has no \"Depends on:\" line", group.number),
                "add `  - Depends on: …` directly under the group, or `nothing`",
            ));
            continue;
        };
        for dependency in depends {
            match by_number.get(dependency) {
                None => findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("task group {} depends on group {dependency}, which does not exist", group.number),
                    "fix the group number",
                )),
                Some(dep) if dep.retired => findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!("task group {} depends on retired group {dependency}", group.number),
                    "remove the dependency on the retired group",
                )),
                Some(dep) if dep.milestone > group.milestone => findings.push(Finding::new(
                    Check::Specs,
                    location.clone(),
                    format!(
                        "task group {} (M{}) depends on group {dependency} from a later milestone (M{})",
                        group.number,
                        group.milestone.unwrap_or_default(),
                        dep.milestone.unwrap_or_default()
                    ),
                    "move the work, or depend only on groups from the same or an earlier milestone",
                )),
                Some(_) => {}
            }
        }
    }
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
    const AREA_OK: &str = "\
---
area: daemon
paths: [crates/hexward-daemon/**]
anchored: false
---

# Daemon

## Purpose

As a Developer, I want a daemon.

**Capabilities:** F01

## Requirements

- **DAEMON-1:** THE Daemon MUST run.
  Check: the test for Property 1.
- **DAEMON-2:** THE Daemon MUST stop (DAEMON-1).
  Check: the test for Property 1.
- **DAEMON-3:** THE Daemon MUST log.
  Check: review of task 1.1.

## Non-goals

- None.
";
    const DESIGN_OK: &str = "\
### Property 1: Daemon runs

_For any_ start, it runs.

**Validates:** DAEMON-1, DAEMON-2

### Property 2: Retired

Retired.
";
    const TASKS_OK: &str = "\
- [ ] 1. Daemon (M0)
  - Depends on: nothing
  - [ ] 1.1 Implement it
    - _Requirements: DAEMON-1, DAEMON-2, DAEMON-3_
  - [ ] 1.2 Property test: **Property 1: Daemon runs**
    - _Validates: DAEMON-1, DAEMON-2_
- ~~2. Old~~ Retired.
- [ ] 3. Later (M1)
  - Depends on: 1
";

    fn docs(area: &str, design: &str, tasks: &str, overview: &str) -> Documents {
        Documents {
            areas: vec![("docs/requirements/daemon.md".to_string(), area.to_string())],
            design: design.to_string(),
            designs: Vec::new(),
            tasks: tasks.to_string(),
            overview: overview.to_string(),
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
        let found = problems(&docs(AREA_OK, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn uncovered_requirement_is_reported() {
        let tasks = TASKS_OK.replace(
            "_Requirements: DAEMON-1, DAEMON-2, DAEMON-3_",
            "_Requirements: DAEMON-1, DAEMON-2_",
        );
        let found = problems(&docs(AREA_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert_found(&found, "requirement DAEMON-3 is not covered");
    }

    #[test]
    fn missing_requirement_reference_is_reported() {
        let tasks = TASKS_OK.replace("DAEMON-2, DAEMON-3_", "DAEMON-2, DAEMON-3, DAEMON-9_");
        let found = problems(&docs(AREA_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert_found(&found, "requirement DAEMON-9, which does not exist");
    }

    #[test]
    fn property_title_mismatch_is_reported() {
        let tasks = TASKS_OK.replace(
            "**Property 1: Daemon runs**",
            "**Property 1: Daemon starts**",
        );
        let found = problems(&docs(AREA_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert_found(&found, "Property 1 differs from the design");
    }

    #[test]
    fn property_validates_mismatch_is_reported() {
        let tasks = TASKS_OK.replace(
            "_Validates: DAEMON-1, DAEMON-2_",
            "_Validates: DAEMON-2, DAEMON-1_",
        );
        let found = problems(&docs(AREA_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert_found(&found, "Property 1 differs from the design");
    }

    #[test]
    fn properties_under_a_level_two_heading_are_read() {
        let design = DESIGN_OK.replace("### Property", "## Property");
        let found = problems(&docs(AREA_OK, &design, TASKS_OK, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn property_without_task_is_reported() {
        let design = format!("{DESIGN_OK}\n### Property 3: Extra\n\n**Validates:** DAEMON-3\n");
        let found = problems(&docs(AREA_OK, &design, TASKS_OK, OVERVIEW_OK));
        assert_found(&found, "Property 3 has no property-test task");
    }

    #[test]
    fn unnamed_capability_is_reported() {
        let overview = format!("{OVERVIEW_OK}| F03 | New | M0 | x |\n");
        let found = problems(&docs(AREA_OK, DESIGN_OK, TASKS_OK, &overview));
        assert_found(&found, "capability F03 is not named");
    }

    #[test]
    fn retired_capability_in_area_is_reported() {
        let area = AREA_OK.replace("**Capabilities:** F01", "**Capabilities:** F01, F02");
        let found = problems(&docs(&area, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert_found(&found, "retired capability F02");
    }

    #[test]
    fn dangling_prose_reference_is_reported() {
        let area = AREA_OK.replace("(DAEMON-1)", "(DAEMON-7 and Property 7)");
        let found = problems(&docs(&area, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert_found(&found, "reference to DAEMON-7");
        assert_found(&found, "Property 7");
    }

    #[test]
    fn unknown_prefixes_are_not_references() {
        let area = AREA_OK.replace("(DAEMON-1)", "(DAEMON-1, as UTF-8)");
        let found = problems(&docs(&area, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn former_numbering_is_reported() {
        let design = DESIGN_OK.replace("it runs.", "it runs (Requirement 1.1).");
        let found = problems(&docs(AREA_OK, &design, TASKS_OK, OVERVIEW_OK));
        assert_found(&found, "cited by its former number");
    }

    #[test]
    fn repeated_or_descending_ids_are_reported() {
        let area = AREA_OK.replace("**DAEMON-3:**", "**DAEMON-2:**");
        let found = problems(&docs(&area, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert_found(&found, "DAEMON-2 doesn't come after the ID before it");
        assert_found(&found, "DAEMON-2 is used twice");
    }

    #[test]
    fn gaps_in_ids_are_allowed() {
        let area = AREA_OK.replace("**DAEMON-3:**", "**DAEMON-4:**");
        let tasks = TASKS_OK.replace("DAEMON-2, DAEMON-3_", "DAEMON-2, DAEMON-4_");
        let found = problems(&docs(&area, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn mixed_prefix_is_reported() {
        let area = AREA_OK.replace("**DAEMON-3:**", "**DMN-3:**");
        let found = problems(&docs(&area, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert_found(&found, "DMN-3 doesn't use the area's prefix");
    }

    #[test]
    fn prefix_shared_by_two_areas_is_reported() {
        let mut d = docs(AREA_OK, DESIGN_OK, TASKS_OK, OVERVIEW_OK);
        let other = AREA_OK
            .replace("DAEMON-1:", "DAEMON-4:")
            .replace("DAEMON-2:", "DAEMON-5:")
            .replace("DAEMON-3:", "DAEMON-6:");
        d.areas
            .push(("docs/requirements/other.md".to_string(), other));
        let found = problems(&d);
        assert_found(
            &found,
            "the prefix DAEMON is also used by docs/requirements/daemon.md",
        );
    }

    #[test]
    fn requirement_without_check_is_reported() {
        let area = AREA_OK.replace("  Check: review of task 1.1.\n", "");
        let found = problems(&docs(&area, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert_found(&found, "DAEMON-3 has no Check: or Test: line");
    }

    #[test]
    fn test_line_stands_in_for_check() {
        let area = AREA_OK.replace(
            "  Check: review of task 1.1.\n",
            "  Test: `daemon::tests::logs`\n",
        );
        let found = problems(&docs(&area, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn check_missing_a_validating_property_is_reported() {
        let area = AREA_OK.replacen(
            "Check: the test for Property 1.",
            "Check: review of task 1.1.",
            1,
        );
        let found = problems(&docs(&area, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert_found(&found, "but properties {1} validate it");
    }

    #[test]
    fn check_naming_a_task_that_does_not_cite_it_is_reported() {
        let area = AREA_OK.replace("Check: review of task 1.1.", "Check: review of task 1.2.");
        let found = problems(&docs(&area, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert_found(&found, "names task 1.2, which does not cite DAEMON-3");
    }

    #[test]
    fn check_without_property_or_task_is_reported() {
        let area = AREA_OK.replace("Check: review of task 1.1.", "Check: by hand.");
        let found = problems(&docs(&area, DESIGN_OK, TASKS_OK, OVERVIEW_OK));
        assert_found(&found, "must name the tasks that cite it");
    }

    #[test]
    fn dependency_on_later_milestone_is_reported() {
        let tasks = TASKS_OK.replace("  - Depends on: nothing", "  - Depends on: 3");
        let found = problems(&docs(AREA_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert_found(&found, "from a later milestone");
    }

    #[test]
    fn dependency_on_retired_group_is_reported() {
        let tasks = TASKS_OK.replace("  - Depends on: 1\n", "  - Depends on: 1, 2\n");
        let found = problems(&docs(AREA_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert_found(&found, "retired group 2");
    }

    #[test]
    fn missing_depends_line_is_reported() {
        let tasks = TASKS_OK.replace("  - Depends on: 1\n", "");
        let found = problems(&docs(AREA_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert_found(&found, "no \"Depends on:\" line");
    }

    #[test]
    fn dependency_notes_in_parentheses_are_ignored() {
        let tasks = TASKS_OK.replace("  - Depends on: 1\n", "  - Depends on: 1 (3.1–3.4)\n");
        let found = problems(&docs(AREA_OK, DESIGN_OK, &tasks, OVERVIEW_OK));
        assert!(found.is_empty(), "{found:?}");
    }
}
