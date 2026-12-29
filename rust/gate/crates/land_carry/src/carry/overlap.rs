// What overlapping work costs, logged. Each carry-over - `make carry`'s pick, and the no-commit apply that a hand-in, an integrate repair
// and an ejection's carry-back make ([`super::apply`]) - writes one `Phase` line with `src` [`SRC`] and `step` [`CARRY`]. It names the
// commit carried (`commit`), its parent (`parent`, where the builder's tree started), the HEAD it was carried onto (`base`), how it went
// (`outcome`: `clean`, `resolved` where rules settled every conflict and the end verified, else `stopped`), its conflicted files by class
// ([`class`]), the form (`commit` or `no-commit`) and the task that a done or hand-in ref at the commit names. A landing held by another
// open task's edit writes one line with `step` [`HELD`], its `held` files each with the task and the time of the edit that holds it
// (`not_ready` in `rust/gate/crates/land_run/src/ready.rs`).
//
// Git's history does not say which carry-overs conflicted or in what files, so without these lines nothing tells whether a change made
// to cut the overlap did so. A clean carry-over writes its line too: the share that conflicted needs them all.
//
// The lines are `Phase` lines with a `src` of their own because a new `ev` would join the stream of events whose gaps every time table
// books (`measure::events::ASIDE` sets only `BgEnd` and `Phase` aside), and no category of `where_time` takes `src` [`SRC`], so they
// add no seconds anywhere.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::{
    append_row, append_row_for, append_row_with, phase_row,
};
use karo_text::env::Rooted;
use serde_json::{json, Map, Value};

use super::super::run_target;
use super::super::unfinished::{git, lines};
use super::Form;

// The lines' `src`.
const SRC: &str = "overlap";
// A carry-over's `step`.
const CARRY: &str = "carry";
// A landing's held files' `step`.
const HELD: &str = "held";

// The files generated from others, never merged by hand.
const GENERATED: [&str; 3] = [
    "docs/generated/make-targets.html",
    "docs/generated/claims-index.json",
    "docs/generated/claims-pages.json",
];

// The registries every task adds an entry to that are named by their whole path; [`class`] reads the others by name or by folder.
const REGISTRY: &[&str] = &[
    "Makefile",
    karo_text::logs_dir::GUARD_MESSAGES,
    "rust/gate/src/lib.rs",
    "rust/gate/src/main.rs",
    "rust/guard/src/lib.rs",
    "rust/guard/src/guards.rs",
    // each family's module list: a new guard is a line of its family's
    "rust/guard/run_state/src/guards.rs",
    "rust/guard/command_rules/src/guards.rs",
    "rust/guard/upkeep/src/guards.rs",
    "rust/guard/session/src/guards.rs",
    "rust/guard/builders/src/guards.rs",
    "rust/guard/questions/src/guards.rs",
    "rust/guard/tree_rules/src/guards.rs",
    "rust/guard/src/main.rs",
    "docs/instructions/builder-brief.md",
];

// Whether `path` lists the project's own guards, which its names place: its module list or its roster, as the tools' in [`REGISTRY`].
fn lists_own_guards(path: &str) -> bool {
    let own = karo_project::here().folder("guards");
    own.and_then(|own| path.strip_prefix(own))
        .is_some_and(|rest| matches!(rest, "/src/guards.rs" | "/src/lib.rs"))
}

// A path's class: `spec` (a feature's `specs/` files), `generated`, `record-log` (an appended log: a `.jsonl`, the review
// ledger), `registry`, `code` (a source, a script, a test) or `other` (prose, research, data), the first that applies.
#[must_use]
pub fn class(path: &str) -> &'static str {
    let name = path.rsplit('/').next().unwrap_or(path);
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    if path.starts_with("specs/") {
        "spec"
    } else if GENERATED.contains(&path) {
        "generated"
    } else if ext == "jsonl" || karo_records::ledger::folder::is_ledger(path) {
        "record-log"
    } else if karo_text::makefile::piece(path)
        || REGISTRY.contains(&path)
        || lists_own_guards(path)
        || path
            .strip_prefix("docs/process/")
            .is_some_and(|rest| rest.contains('/'))
        || path.starts_with("rust/guard/guide/")
        || name == "CLAUDE.md"
        || path == "docs/process/process-decisions.md"
        // its parts, named apart from the ident folders above so that they stay a registry if that arm is ever narrowed
        || path.starts_with("docs/process/process-decisions/")
        || path.starts_with("docs/process/audits/")
        || (path.starts_with("rust/") && matches!(name, "Cargo.toml" | "Cargo.lock"))
    {
        "registry"
    } else if matches!(ext, "rs" | "py" | "sh" | "js")
        || path.starts_with("scripts/")
        || path.starts_with("tests/")
    {
        "code"
    } else {
        "other"
    }
}

// `paths` by class, each list in order.
#[must_use]
pub(in super::super) fn by_class(paths: &[String]) -> Map<String, Value> {
    let mut classes: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for p in paths {
        classes.entry(class(p)).or_default().push(p);
    }
    classes
        .into_iter()
        .map(|(k, v)| (k.to_owned(), json!(v)))
        .collect()
}

// The feature and task a done or hand-in ref at `sha` names (`refs/karo/done/<n>-<task>`, or a task branch's first task), where one does.
// Read before the pick, since a carry's verified end deletes the done ref ([`super::spent`]).
pub(super) fn owner(root: &Path, sha: &str) -> Result<Option<(String, String)>, String> {
    let refs = git(
        root,
        &[
            "for-each-ref",
            "--format=%(refname:lstrip=3)",
            "--points-at",
            sha,
            "refs/karo/hand-in/",
        ],
    )?;
    // a done ref's or a task branch's name first, then a hand-in's
    let kept = super::kept_at(root, sha)?.into_iter().map(|r| r.name);
    Ok(kept.chain(lines(&refs.1)).find_map(|name| {
        let (n, task) = name.split_once('-')?;
        Some((n.to_owned(), task.to_owned()))
    }))
}

// A sha `root` resolves `rev` to, "" where it resolves none (a root commit's parent).
fn sha_of(root: &Path, rev: &str) -> Result<String, String> {
    let (rc, out) = git(root, &["rev-parse", "-q", "--verify", rev])?;
    let sha = if rc == 0 { out.trim() } else { "" };
    Ok(sha.to_owned())
}

// One carry-over's line: `sha` carried onto `base` in `root` from `began` to now, `conflicted` its conflicted paths, `code` its exit,
// `owner` the task it is of, as [`owner`] reads it.
pub fn carried(
    root: &Path,
    (form, owner): (Form, Option<&(String, String)>),
    (sha, base): (&str, &str),
    conflicted: &[String],
    code: i32,
    began: SystemTime,
) -> Result<(), String> {
    let make = run_target(Path::new("/proc"), std::process::id());
    let mut row = phase_row(SRC, CARRY, (began, SystemTime::now()), code, &make, root);
    let outcome = match (conflicted.is_empty(), code) {
        (true, _) => "clean",
        (false, 0) => "resolved",
        (false, _) => "stopped",
    };
    let form = match form {
        Form::Commit => "commit",
        Form::NoCommit => "no-commit",
    };
    for (k, v) in [
        ("form", json!(form)),
        ("commit", json!(sha)),
        ("parent", json!(sha_of(root, &format!("{sha}^"))?)),
        ("base", json!(base)),
        ("outcome", json!(outcome)),
        ("conflicted", json!(conflicted.len())),
        ("conflicts", Value::Object(by_class(conflicted))),
    ] {
        row.insert(k.into(), v);
    }
    let _ = match owner {
        Some((feature, task)) => {
            row.insert("task".into(), json!(task));
            append_row_for(root, feature, row)
        }
        None => append_row(root, row),
    };
    Ok(())
}

// The line of a landing of `tasks` of `feature` held by other open tasks' edits: `held` is each file with the task and the time of the
// edit that holds it (`others_in_delta` in `rust/gate/crates/land_run/src/ready.rs`), and its code is 2, as the hold refuses. Nothing is
// written where nothing holds.
pub fn held(
    root: &Rooted,
    (feature, tasks): (&str, &[String]),
    held: &BTreeMap<String, (String, String)>,
) {
    if held.is_empty() {
        return;
    }
    let now = SystemTime::now();
    let make = run_target(Path::new("/proc"), std::process::id());
    let mut row = phase_row(SRC, HELD, (now, now), 2, &make, root);
    let files: Map<String, Value> = held
        .iter()
        .map(|(f, (task, at))| (f.clone(), json!({"task": task, "at": at})))
        .collect();
    row.insert("task".into(), json!(tasks.first()));
    row.insert("tasks".into(), json!(tasks));
    row.insert("held".into(), Value::Object(files));
    let _ = append_row_with(root, Some(feature), row, root.reader());
}
