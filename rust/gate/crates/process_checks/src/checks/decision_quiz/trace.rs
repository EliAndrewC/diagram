// The question-writer's source beyond the ident's name. A decision's early tasks may have been decided before its ident existed,
// and a search for the name whole-word misses them. So the tasks are traced from what the decision's enforcement and its own files
// say: the commit subjects of every file holding a `PROCESS:` citation of it, those files' text, and the ident's own files but
// history.md, `refs.json` (whose `names` carry history.md's ids) and `measurements/`. Each task id found there, a feature's or a
// standalone one, is resolved to the files holding the task.
//
// The result is a reading list, wider than the decision's own tasks: a citing file's commits and text name other work too.

use std::collections::BTreeSet;
use std::path::Path;

use karo_gate_plan::plan::histories::{self, Number};
use karo_records::features::lookup::{self, At};
use karo_text::names::STANDALONE;

use super::git;
use crate::checks::process_idents::DIR;

// A task by its feature's number, or the word `standalone`, and its own number.
type Task = (String, Number);

// Each task `text` names, read by the reader the decisions' histories are read with, so that no form of an id is known there alone.
// PROCESS: FEATURE_NAMED_BY_NUMBER.number_not_path
fn ids(text: &str, into: &mut BTreeSet<Task>) {
    into.extend(histories::ids(text).into_iter().map(|(f, n, _)| (f, n)));
}

// The ident's own files a writer may trace from: never history.md or its parts, `refs.json` or `measurements/`.
fn own(dir: &Path, base: &Path, into: &mut BTreeSet<Task>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let rel = path.strip_prefix(base).unwrap_or(&path);
        if crate::checks::process_idents::history::holds(rel)
            || ["refs.json", "measurements"]
                .iter()
                .any(|h| rel == Path::new(h))
        {
            continue;
        }
        if path.is_dir() {
            own(&path, base, into);
        } else {
            ids(&std::fs::read_to_string(&path).unwrap_or_default(), into);
        }
    }
}

// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources
// The task ids traced for `ident`, each with the files holding its box, or `no task box found`.
pub(super) fn traced(root: &Path, ident: &str) -> Vec<String> {
    let mut found = BTreeSet::new();
    // read as the process claims and `check process-idents` read them: bare or in backticks, alone, in a list or with a rule
    let citing: BTreeSet<String> = karo_gate_process_claims::process::cite::read(root)
        .into_iter()
        .filter(|c| c.names.iter().any(|n| n == ident))
        .map(|c| c.path)
        .filter(|f| !f.starts_with(&format!("{DIR}/{ident}/")))
        .collect();
    for file in &citing {
        ids(
            &std::fs::read_to_string(root.join(file)).unwrap_or_default(),
            &mut found,
        );
    }
    if !citing.is_empty() {
        let mut args = vec!["log", "--format=%s", "--"];
        args.extend(citing.iter().map(String::as_str));
        ids(&git(root, &args).unwrap_or_default(), &mut found);
    }
    let dir = root.join(DIR).join(ident);
    own(&dir, &dir, &mut found);
    // each feature's name and its path from the root, open or closed
    let features: Vec<(String, String)> = karo_records::features::feature_dirs(&root.join("specs"))
        .iter()
        .map(|d| {
            (
                karo_records::features::py_name(d),
                karo_records::features::lookup::place_of(d).1,
            )
        })
        .collect();
    found
        .into_iter()
        .map(|(feature, (n, letter))| {
            let own = format!("{n}{}", letter.map(String::from).unwrap_or_default());
            if feature == STANDALONE {
                let at = lookup::path(At::Tree(root), &format!("S{own}"));
                let at = at.unwrap_or_else(|_| "no task file found".to_owned());
                return format!("- S{own}: {at}");
            }
            let dirs: Vec<String> = features
                .iter()
                .filter(|(d, _)| d.starts_with(&format!("{feature}-")))
                .map(|(_, home)| home.clone())
                .collect();
            let pattern = format!("^- \\[[ xX]\\] T0*{own}([^0-9a-z]|$)");
            let mut args = vec!["grep", "-l", "-E", "--untracked", "-e", &pattern, "--"];
            args.extend(dirs.iter().map(String::as_str));
            let boxes = if dirs.is_empty() {
                String::new()
            } else {
                git(root, &args).unwrap_or_default()
            };
            let mut boxes: Vec<String> = boxes.lines().map(str::to_owned).collect();
            // a task that is a file of its own has no box
            for home in &dirs {
                let files = karo_records::features::task_view::of_dir(&root.join(home));
                let held = karo_records::features::task_view::holding(&files, &format!("T{own}"));
                boxes.extend(held.map(|f| f.path.clone()));
            }
            let at = if boxes.is_empty() {
                // a task moved out of its feature stands where the task map has it now
                lookup::path(At::Tree(root), &format!("{feature} T{own}"))
                    .unwrap_or_else(|_| "no task box found".to_owned())
            } else {
                boxes.join(", ")
            };
            format!("- {feature} T{own}: {at}")
        })
        .collect()
}
