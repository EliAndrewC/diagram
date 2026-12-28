// The question-writer's source beyond the ident's name. A decision's early tasks may have been decided before its ident existed,
// and a search for the name whole-word misses them. So the tasks are traced from what the decision's enforcement and its own files
// say: the commit subjects of every file holding a `PROCESS:` citation of it, those files' text, and the ident's own files but
// history.md, `refs.json` (whose `names` carry history.md's ids) and `measurements/`. Each feature's task id found
// there is resolved to the files holding its task box.
//
// The result is a reading list, wider than the decision's own tasks: a citing file's commits and text name other work too.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::git;
use crate::checks::process_idents::DIR;

// A feature's task as a text names it, `461 T255` or `F461.T255`.
// PROCESS: FEATURE_NAMED_BY_NUMBER.number_not_path
static TASK: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r"\bF?(\d{3})[ .]T(\d+)\b").unwrap_or_else(|e| unreachable!("{e}"))
});

// Each such id of `text`, its task number read without its leading zeros.
fn ids(text: &str, into: &mut BTreeSet<(String, u32)>) {
    let all = TASK.captures_iter(text).map_while(Result::ok);
    into.extend(all.map(|c| (c[1].to_owned(), c[2].parse().unwrap_or(0))));
}

// The ident's own files a writer may trace from: never history.md or its parts, `refs.json` or `measurements/`.
fn own(dir: &Path, base: &Path, into: &mut BTreeSet<(String, u32)>) {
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
    let citing: BTreeSet<String> = l7r_gate_claims::claims::process::cite::read(root)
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
    let features: Vec<(String, String)> = l7r_records::features::feature_dirs(&root.join("specs"))
        .iter()
        .map(|d| {
            (
                l7r_records::features::py_name(d),
                l7r_records::features::lookup::place_of(d).1,
            )
        })
        .collect();
    found
        .into_iter()
        .map(|(feature, n)| {
            let dirs: Vec<String> = features
                .iter()
                .filter(|(d, _)| d.starts_with(&format!("{feature}-")))
                .map(|(_, home)| home.clone())
                .collect();
            let pattern = format!("^- \\[[ xX]\\] T0*{n}([^0-9]|$)");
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
                let files = l7r_records::features::task_view::of_dir(&root.join(home));
                let own = l7r_records::features::task_view::holding(&files, &format!("T{n}"));
                boxes.extend(own.map(|f| f.path.clone()));
            }
            let at = if boxes.is_empty() {
                "no task box found".to_owned()
            } else {
                boxes.join(", ")
            };
            format!("- {feature} T{n}: {at}")
        })
        .collect()
}
