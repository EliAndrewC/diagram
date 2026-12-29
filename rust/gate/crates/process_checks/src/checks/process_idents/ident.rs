// An ident's directory and its `ident.json`: the required files of its layout, the old or the new, and no file of another name; its
// label, one of five; its values' fields; its triggers' forms; its two declarations, each checked on its own; a new-layout ident's
// measure and the runs of it; and what a retirement points to.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::{place, Reach, DIR};
use crate::checks::process_coverage::ledger::ident_form;
use karo_gate_process_claims::process::{each::each, NEW_LAYOUT, OLD_LAYOUT};

// The files an ident's directory must hold in either layout, beside its layout's decision files.
const REQUIRED: [&str; 2] = ["ident.json", "history.md"];
// The files and directories it may hold where they apply.
const OPTIONAL: &[&str] = &[
    "measurements.jsonl",
    super::history::PARTS,
    "measurements",
    "declined.md",
    "self-assessment.md",
    "criteria.md",
    "assessments",
];
// The labels: how the decision's value is known.
const LABELS: [&str; 5] = ["MEASURED", "RULED", "CONVENTION", "GUESS", "UNMEASURED"];
// An enforcement's or self-assessment's kinds. When a decision needs another, add it here.
const KINDS: [&str; 3] = ["tool", "checklist", "reviewer"];
// A value's fields.
const VALUE: [&str; 5] = ["name", "value", "date", "measurement", "at"];

// A retired ident's pointer to what replaced it: no ident, one, or each of those a split made.
pub(super) struct Retired {
    pub date: String,
    pub replaced_by: Vec<String>,
}

// An ident as the owed listing reads it.
pub(super) struct Ident {
    pub triggers: Vec<Value>,
    pub retired: Option<Retired>,
    // Its summary, where its `ident.json` holds a well-formed one.
    pub summary: Option<String>,
    // Whether its `refs.json` is another text than its generator would write now ([`super::refs::stale`]); false in the old layout.
    pub unwritten: bool,
}

pub(super) fn date_form(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
}

// Each directory of `docs/process/`: an ident where its name is of an ident's form, refused where another name holds an `ident.json`.
// `cited` is the tree's citations, read once a run and handed in, since each new-layout ident's references need them. Where `reach` is
// one ident, that one alone is judged, the others read for what a citation of them is held to.
pub(super) fn read(
    root: &Path,
    cited: &[super::cite::Citation],
    reach: Reach<'_>,
    problems: &mut Vec<String>,
) -> BTreeMap<String, Ident> {
    let (only, change, moves) = match reach {
        Reach::Tree => (None, None, None),
        Reach::One(one) => (Some(one.name), None, None),
        Reach::Change(files, moves) => (None, Some(files), Some(moves)),
    };
    // whether its own files are judged, not only what a changed file says of it
    let inside = |n: &String| moves.is_none_or(|m| m.inside.contains(n));
    // whether an ident is judged, not only read for what the citations of it are held to
    let asked =
        |n: &String| only.is_none_or(|o| o == n) && moves.is_none_or(|m| m.judged.contains(n));
    let mut names: Vec<String> = std::fs::read_dir(root.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut parsed = Vec::new();
    for name in names {
        let dir = root.join(DIR).join(&name);
        if !ident_form(&name) {
            if dir.join("ident.json").exists() {
                problems.push(format!("{DIR}/{name}/ holds an ident.json but its name is not an ident's form - upper snake case, two words or more, at most 40 characters, no word all digits (plan D8)"));
            }
            continue;
        }
        super::format::name(&name, problems);
        let new = if inside(&name) {
            files(&name, &dir, problems)
        } else {
            of_new(&dir)
        };
        let Ok(raw) = std::fs::read_to_string(dir.join("ident.json")) else {
            continue;
        };
        match serde_json::from_str::<Value>(&raw) {
            Err(e) => problems.push(format!("{}ident.json does not parse: {e}", place(&name))),
            Ok(v) if !v.is_object() => problems.push(format!("{}ident.json is not a JSON object - write {{\"label\": ..., \"triggers\": [...], \"enforcement\": ..., \"self_assessment\": ...}} (docs/process/process-idents.md)", place(&name))),
            Ok(v) => parsed.push((name, v, dir, new)),
        }
    }
    let known: std::collections::BTreeSet<String> =
        parsed.iter().map(|(n, ..)| n.clone()).collect();
    // every new-layout ident's references read in one pass of the tree: a pass for each would grow with the number of idents
    let fresh: Vec<&str> = parsed
        .iter()
        .filter(|(n, .., new)| *new && asked(n) && inside(n))
        .map(|(n, ..)| n.as_str())
        .collect();
    let scan = super::refs::Scan::read(root, cited, &fresh, change);
    // read here, git being asked on this thread alone
    let stood = change.map(|files| super::tested::Stood::at(root, files));
    let kept = moves.and_then(|m| m.kept.as_ref());
    let judged = each(&parsed, |(name, v, dir, new)| {
        let mut problems = Vec::new();
        if !asked(name) {
            let ident = Ident {
                triggers: Vec::new(),
                retired: retired(name, v, &known, &mut problems),
                summary: super::summary::field(name, v, &mut problems),
                unwritten: false,
            };
            return (name.clone(), ident, Vec::new());
        }
        let ident = judged(
            root,
            (name, v, dir, *new),
            &known,
            (kept.filter(|_| !inside(name)), &scan, stood.as_ref()),
            &mut problems,
        );
        (name.clone(), ident, problems)
    });
    judged
        .into_iter()
        .map(|(name, ident, found)| {
            problems.extend(found);
            (name, ident)
        })
        .collect()
}

// One ident's own checks, over its `ident.json` `v` in `dir`, `new` where it is of the new layout: read beside the others', so nothing
// here may ask `karo_base::untracked`, whose answer the main thread alone holds. With `kept`, the references of one whose own files the
// change leaves alone, those files stand as they passed, and what a changed file can move is judged: its lists, the rules named of it,
// its tests, a value's comment and what it names elsewhere.
fn judged(
    root: &Path,
    (name, v, dir, new): (&str, &Value, &Path, bool),
    known: &std::collections::BTreeSet<String>,
    (kept, scan, stood): (
        Option<&super::refs::Scan<'_>>,
        &super::refs::Scan<'_>,
        Option<&super::tested::Stood<'_>>,
    ),
    problems: &mut Vec<String>,
) -> Ident {
    let (inside, scan) = (kept.is_none(), kept.unwrap_or(scan));
    if inside {
        fields(name, v, &dir.join("measurements.jsonl"), problems);
    }
    let unwritten = new && super::refs::stale(root, name, scan, problems);
    if new && inside {
        measured_by_runs(name, v, dir, problems);
        looked_at(root, name, v, problems);
        super::format::check(name, dir, v, problems);
    }
    if new {
        super::rules::check(root, name, scan, problems);
        let near = stood.filter(|_| !inside).map(super::tested::Stood::near);
        super::tested::check(root, name, &scan.code(name), v, (stood, near), problems);
        let moved = |at: &str| inside || stood.is_some_and(|s| s.changes(at));
        super::measurement::check(root, name, dir, v, &moved, problems);
    }
    checklist_file(name, v, dir, problems);
    super::criteria::check(root, name, v, problems);
    let retired = retired(name, v, known, problems);
    let summary = super::summary::field(name, v, problems);
    if let Some(s) = summary.as_deref().filter(|_| new) {
        super::summary::card(name, dir, s, problems);
    }
    let triggers = v
        .get("triggers")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    // a retired decision's triggers are not read
    if retired.is_none() {
        super::owed::unbased(root, name, &triggers, problems);
    }
    Ident {
        triggers,
        retired,
        summary,
        unwritten,
    }
}

// An ident's layout, read from the decision files its directory holds: its required files in order, and the words a missing one's
// refusal names them by. None where it holds a mix of the two layouts' decision files or neither's.
fn layout(dir: &Path) -> Option<(Vec<&'static str>, &'static str)> {
    let has = |f: &&str| dir.join(f).exists();
    let old = OLD_LAYOUT.iter().all(has);
    let new = NEW_LAYOUT.iter().all(has);
    let any_new = NEW_LAYOUT.iter().any(has);
    if old && !any_new {
        Some((
            vec![OLD_LAYOUT[0], REQUIRED[0], REQUIRED[1]],
            "each ident's directory holds decision.md, ident.json and history.md (plan D10)",
        ))
    } else if new && !OLD_LAYOUT.iter().any(has) {
        Some((
            vec![NEW_LAYOUT[0], REQUIRED[0], NEW_LAYOUT[1], REQUIRED[1]],
            "a new-layout ident's directory holds CLAUDE.md, ident.json, why.md and history.md (483 plan D2)",
        ))
    } else {
        None
    }
}

// Whether `dir`'s layout is the new one.
fn of_new(dir: &Path) -> bool {
    layout(dir).is_some_and(|(required, _)| required.contains(&NEW_LAYOUT[1]))
}

// The directory's files: its layout's required ones, each holding some text, and no file of an unknown name. True where its layout is
// the new one.
fn files(name: &str, dir: &Path, problems: &mut Vec<String>) -> bool {
    let new = of_new(dir);
    // a directory of neither layout is refused once, its decision files not refused again as unknown
    let (required, holds, admitted) = layout(dir).map_or_else(
        || {
            problems.push(format!("{} holds neither layout's files - decision.md, ident.json and history.md (the old layout) or CLAUDE.md, ident.json, why.md and history.md (the new), never decision.md beside CLAUDE.md or why.md (483 plan D2)", place(name)));
            let all: Vec<&str> = OLD_LAYOUT.iter().chain(&NEW_LAYOUT).copied().collect();
            (REQUIRED.to_vec(), "each ident's directory holds ident.json and history.md in either layout (483 plan D2)", all)
        },
        // a new-layout ident's generated references are admitted here, and refused by `refs::stale` where missing
        |(required, holds)| (required, holds, if new { vec![super::refs::FILE] } else { Vec::new() }),
    );
    for file in &required {
        match std::fs::read_to_string(dir.join(file)) {
            Err(_) => problems.push(format!("{} has no {file} - {holds}", place(name))),
            Ok(t) if t.trim().is_empty() => problems.push(format!(
                "{}{file} is empty - write what it records (docs/process/process-idents.md)",
                place(name)
            )),
            Ok(_) => {}
        }
    }
    // the self-assessment checklist's form: each item's evidence, the open question last
    if let Ok(text) = std::fs::read_to_string(dir.join("self-assessment.md")) {
        for (line, says) in crate::checks::process_self_assessment::form(&text) {
            let at = if line == 0 {
                String::new()
            } else {
                format!(":{line}")
            };
            problems.push(format!("{}self-assessment.md{at}: {says}", place(name)));
        }
    }
    let mut present: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    present.sort();
    for file in present {
        let f = file.as_str();
        if !required.contains(&f) && !admitted.contains(&f) && !OPTIONAL.contains(&f) {
            problems.push(format!(
                "{}{file} is not one of an ident's files - {}, {} (plan D10)",
                place(name),
                required.join(", "),
                OPTIONAL.join(", ")
            ));
        }
    }
    new
}

// PROCESS: DECISION_SELF_ASSESSED.declared_apart
// A new-layout ident is measured: its `self_assessment` names its measure, never `{"none": ...}`, and `measurements/results/` holds a
// run of it, a directory of its own. An old-layout ident is asked neither: it may declare none, and keeps its runs elsewhere.
fn measured_by_runs(name: &str, v: &Value, dir: &Path, problems: &mut Vec<String>) {
    if v.get("self_assessment")
        .and_then(Value::as_object)
        .is_some_and(|o| o.contains_key("none"))
    {
        problems.push(format!("{name}'s self_assessment is none - a new-layout ident names how it is measured, a list of {{\"kind\": \"tool\" | \"checklist\" | \"reviewer\", \"what\": \"...\"}}, each run of it under measurements/results/ (483 plan D2)"));
    }
    let results = dir.join("measurements").join("results");
    let runs = std::fs::read_dir(&results)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| e.path().is_dir());
    if !runs {
        problems.push(format!("{}measurements/results/ holds no run - a new-layout ident keeps each run of its measure in a directory of its own there, named for its UTC time (measurements/results/YYYY-MM-DDTHH-MM-SSZ/), holding the run's data and its commands as run (483 plan D2)", place(name)));
    }
}

// A self-assessment declared a checklist needs its `self-assessment.md`: the form check in `files` reads that file only where it
// exists, so its absence is refused here. An enforcement checklist is a step of the process, not this file.
fn checklist_file(name: &str, v: &Value, dir: &Path, problems: &mut Vec<String>) {
    let declares = v
        .get("self_assessment")
        .and_then(Value::as_array)
        .is_some_and(|list| {
            list.iter()
                .any(|e| e.get("kind").and_then(Value::as_str) == Some("checklist"))
        });
    if declares && !dir.join("self-assessment.md").exists() {
        problems.push(format!("{name} declares a self-assessment checklist but {} holds no self-assessment.md - write the checklist there (docs/process/process-idents.md, \"The self-assessment checklist\"), or declare a tool or reviewer self-assessment in its place (plan D10)", place(name)));
    }
}

// The label, the values, the triggers and the two declarations.
fn fields(name: &str, v: &Value, measurements: &Path, problems: &mut Vec<String>) {
    let label = v.get("label").and_then(Value::as_str);
    if !label.is_some_and(|l| LABELS.contains(&l)) {
        problems.push(format!(
            "{name}'s label {} is not one of {} (plan D11)",
            label.unwrap_or("(none)"),
            LABELS.join(", ")
        ));
    }
    if label == Some("MEASURED") {
        measured(name, measurements, problems);
    }
    match v.get("values") {
        None => {}
        Some(Value::Array(values)) => {
            for (n, value) in values.iter().enumerate() {
                if !VALUE.iter().all(|k| value.get(k).is_some()) {
                    problems.push(format!("{name}'s value {} wants name, value, date, measurement and at - {{\"name\": ..., \"value\": ..., \"date\": \"YYYY-MM-DD\", \"measurement\": <its line in measurements.jsonl, or null>, \"at\": \"<the code item that holds it>\"}}", n + 1));
                }
            }
        }
        Some(_) => problems.push(format!("{name}'s values is not a list")),
    }
    triggers(name, v, problems);
    for key in ["enforcement", "self_assessment"] {
        declared(name, key, v.get(key), problems);
    }
}

// A MEASURED ident's measurements: the file, each line with its date and its command.
fn measured(name: &str, path: &Path, problems: &mut Vec<String>) {
    let Ok(lines) = std::fs::read_to_string(path) else {
        problems.push(format!("{name} is MEASURED with no measurements.jsonl - record the measurement behind its value, or label it GUESS (plan D11)"));
        return;
    };
    for (n, line) in lines.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let row = serde_json::from_str::<Value>(line).unwrap_or(Value::Null);
        if text(&row, "date").is_none() || text(&row, "command").is_none() {
            problems.push(format!("{}measurements.jsonl:{} has no date or no command - each line is {{\"date\": \"YYYY-MM-DD\", \"command\": \"<what was run>\", ...}}", place(name), n + 1));
        }
    }
}

// PROCESS: DECISION_REMEASURED_AT_TRIGGER.trigger_says_when_owed
// The triggers, which say when the decision is measured again: one or more, each of the five kinds in its form.
fn triggers(name: &str, v: &Value, problems: &mut Vec<String>) {
    let list = v.get("triggers").and_then(Value::as_array);
    if list.is_none_or(Vec::is_empty) {
        problems.push(format!("{name} names no trigger - \"triggers\": a list of date, landings, figure, event or looks (plan D12)"));
        return;
    }
    for (n, t) in list.into_iter().flatten().enumerate() {
        let kind = t.get("kind").and_then(Value::as_str).unwrap_or("(none)");
        let positive = |k: &str| t.get(k).and_then(Value::as_f64).is_some_and(|x| x > 0.0);
        let (ok, wants) = match kind {
            "date" => (text(t, "due").is_some_and(date_form), "due: \"YYYY-MM-DD\""),
            "landings" => (
                positive("count") && text(t, "since").is_some_and(date_form),
                "count: a number above 0, since: \"YYYY-MM-DD\"",
            ),
            "figure" => (
                text(t, "target").is_some()
                    && text(t, "figure").is_some_and(|f| karo_text::regex::build(f).is_ok())
                    && (t.get("above").and_then(Value::as_f64).is_some() || t.get("below").and_then(Value::as_f64).is_some()),
                "target: a make target, figure: a pattern whose first group is the number, above or below: the line it crosses",
            ),
            super::looks::KIND => {
                let alone = list.is_some_and(|l| l.iter().all(|o| o["kind"] == super::looks::KIND));
                if let Some(wants) = super::looks::form(t, alone) {
                    problems.push(format!("{name}'s trigger {} ({kind}) wants {wants}", n + 1));
                }
                continue;
            }
            "event" => (text(t, "case").is_some(), "case: the case in words"),
            _ => {
                problems.push(format!("{name}'s trigger {} is of kind {kind}, not date, landings, figure, event or looks (plan D12)", n + 1));
                continue;
            }
        };
        if !ok {
            problems.push(format!("{name}'s trigger {} ({kind}) wants {wants}", n + 1));
        }
    }
}

// Each `looks` trigger of `v`, `name`'s `ident.json`, that serves a rule its card lacks: its record would name that rule, and the commit
// that holds the look be refused.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.trigger_says_when_owed
fn looked_at(root: &Path, name: &str, v: &Value, problems: &mut Vec<String>) {
    let rules = super::rules::card(root, name, &mut Vec::new());
    let mut known: Vec<&str> = rules.iter().map(|(r, _)| r.as_str()).collect();
    known.sort_unstable();
    let all = v["triggers"].as_array().into_iter().flatten().enumerate();
    for (n, t) in all.filter(|(_, t)| t["kind"] == super::looks::KIND) {
        let rule = t["rule"].as_str().unwrap_or_default();
        if !known.contains(&rule) {
            problems.push(format!("{name}'s trigger {} (looks) names `{rule}`, no rule of {name} - {}; name the one that holds it now, in the lines of its measurements/looks.jsonl too", n + 1, super::rules::listed(&known)));
        }
    }
}

// PROCESS: DECISION_SELF_ASSESSED.declared_apart
// One declaration: a list of `{kind, what}`, `kind` one of three, or `{"none": "<why>"}`.
fn declared(name: &str, key: &str, v: Option<&Value>, problems: &mut Vec<String>) {
    let form = "a list of {\"kind\": \"tool\" | \"checklist\" | \"reviewer\", \"what\": \"...\"}, or {\"none\": \"<why>\"} (plan D16)";
    match v {
        None => problems.push(format!("{name} declares no {key} - {form}")),
        Some(Value::Object(o)) if o.contains_key("none") => {
            if o.get("none")
                .and_then(Value::as_str)
                .is_none_or(|w| w.trim().is_empty())
            {
                problems.push(format!(
                    "{name}'s {key} is none with no why - write the reason none stands"
                ));
            }
        }
        Some(Value::Array(list)) if list.is_empty() => {
            problems.push(format!("{name}'s {key} lists nothing - {form}"));
        }
        Some(Value::Array(list)) => {
            for (n, entry) in list.iter().enumerate() {
                let kind = entry.get("kind").and_then(Value::as_str);
                if !kind.is_some_and(|k| KINDS.contains(&k)) {
                    problems.push(format!("{name}'s {key} names the kind {}, not tool, checklist or reviewer (spec FR-019's named exception: a kind is added when one is needed)", kind.unwrap_or("(none)")));
                } else if text(entry, "what").is_none() {
                    problems.push(format!("{name}'s {key} entry {} says not what - \"what\": the tool, the step or the criterion", n + 1));
                }
            }
        }
        Some(_) => problems.push(format!(
            "{name}'s {key} is neither a list of its kinds nor none - {form}"
        )),
    }
}

// The idents a retirement's `replaced_by` names: none for `null`, one for a name, each of a list. No value (`None`) where it is
// anything else, an absent key and an empty list among them, so that a wrong write is never read as a decision dropped.
fn successors(r: &Value) -> Option<Vec<String>> {
    let named = |v: &Value| {
        v.as_str()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
    };
    match r.get("replaced_by")? {
        Value::Null => Some(Vec::new()),
        Value::Array(list) if list.is_empty() => None,
        Value::Array(list) => list.iter().map(named).collect(),
        one => named(one).map(|n| vec![n]),
    }
}

// PROCESS: IDENT_SPLIT_WHEN_OVERGROWN.successors_named
// A retirement: its date and why, and each ident it names with a directory.
fn retired(
    name: &str,
    v: &Value,
    known: &std::collections::BTreeSet<String>,
    problems: &mut Vec<String>,
) -> Option<Retired> {
    let r = v.get("retired")?;
    let replaced_by = successors(r);
    if !text(r, "date").is_some_and(date_form) || text(r, "why").is_none() || replaced_by.is_none()
    {
        problems.push(format!("{name}'s retired wants date, why and replaced_by - {{\"date\": \"YYYY-MM-DD\", \"replaced_by\": \"<the new ident>\", a list of them where it was split, or null, \"why\": \"...\"}}"));
    }
    let replaced_by = replaced_by.unwrap_or_default();
    for new in &replaced_by {
        if !known.contains(new) {
            problems.push(format!("{name} is retired, replaced by {new}, which has no directory {} - write it, or name the ident that replaces it", place(new)));
        }
    }
    Some(Retired {
        date: text(r, "date").unwrap_or("?").to_owned(),
        replaced_by,
    })
}
