// THE COST OF AN OVERLAP, LOGGED (feature 468 T42, T03's last part): each carry-over - `make carry`'s pick, and the no-commit
// apply a hand-in, an integrate repair and an ejection's carry-back make ([`super::apply`]) - writes one `Phase` line, `src`
// [`SRC`], `step` [`CARRY`], naming the commit carried (`commit`), its parent (`parent`, where the builder's tree started), the HEAD
// it was carried onto (`base`), how it went (`outcome`: `clean`, `resolved` - every conflict settled by a rule - or `stopped`) and
// its conflicted files by class ([`class`]: `spec`, `generated`, `registry`, `record-log`, `code`, `other`), with the form
// (`commit` or `no-commit`) and the task a done or hand-in ref at the commit names. A landing held by another open task's edit
// writes one line, `step` [`HELD`], its `held` files each with the task and the time of the edit that holds it
// ([`super::super::Land::not_ready`]).
//
// WHY: 451 T300's measurement (`docs/records/measurements/2026-11-26/file-overlap/m15-results.md`) read the overlap of side-by-side tasks
// by hand from git history - which carry-overs conflicted, in what files, was never written down, so nothing said whether the one
// entry a line of the registries (T03) cut it. A clean carry-over writes its line too: the share that conflicted needs them all.
//
// WHY A `Phase` LINE OF ITS OWN `src`: a new `ev` would join the time-gap stream every table books (`measure::events::ASIDE` sets
// only `BgEnd` and `Phase` aside), and no category of `where_time` takes `src` [`SRC`], so the line books no seconds anywhere.
// The classes are m15's own (its `BOOK`, `REG` and `GEN` sets, the task line's five names), [`class`] the one reading of them.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::SystemTime;

use l7r_base::env::Rooted;
use l7r_event_log::guards::event_log_hooks::{
    append_row, append_row_for, append_row_with, phase_row,
};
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

// The files generated from others, never merged by hand: m15's `GEN`.
const GENERATED: [&str; 3] = [
    "docs/generated/make-targets.html",
    "docs/generated/claims-index.json",
    "docs/generated/claims-pages.json",
];

// The registries every task adds an entry to, outside `CLAUDE.md` files and `docs/process/audits/`: m15's `REG`, its generated files apart.
// The ident directories under `docs/process/`, where the guards' record went (481 T06 to T18), are read by their folder in [`class`].
const REGISTRY: [&str; 15] = [
    "Makefile",
    "docs/records/guard-messages.tsv",
    "rust/gate/src/lib.rs",
    "rust/gate/src/main.rs",
    "rust/guard/src/lib.rs",
    "rust/guard/src/guards.rs",
    // each family's module list (494 T41): a new guard is a line of its family's
    "rust/guard/run_state/src/guards.rs",
    "rust/guard/command_rules/src/guards.rs",
    "rust/guard/upkeep/src/guards.rs",
    "rust/guard/session/src/guards.rs",
    "rust/guard/builders/src/guards.rs",
    "rust/guard/questions/src/guards.rs",
    "rust/guard/tree_rules/src/guards.rs",
    "rust/guard/src/main.rs",
    "scripts/container/builder-brief.md",
];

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
    } else if ext == "jsonl" || l7r_records::ledger::folder::is_ledger(path) {
        "record-log"
    } else if REGISTRY.contains(&path)
        || path
            .strip_prefix("docs/process/")
            .is_some_and(|rest| rest.contains('/'))
        || path.starts_with("rust/guard/guide/")
        || name == "CLAUDE.md"
        || path == "docs/process/process-decisions.md"
        // its parts (484 T32), named apart from the ident folders above so they stay a registry should that arm narrow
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

// The feature and task a done or hand-in ref at `sha` names (`refs/l7r/done/<n>-<task>`; a task branch's first), where one does - read before the pick, since
// a carry's verified end deletes the done ref ([`super::spent`]).
pub(super) fn owner(root: &Path, sha: &str) -> Result<Option<(String, String)>, String> {
    let refs = git(
        root,
        &[
            "for-each-ref",
            "--format=%(refname:lstrip=3)",
            "--points-at",
            sha,
            "refs/l7r/hand-in/",
        ],
    )?;
    // a done ref's or a task branch's name first (463 T153: a branch's first task), then a hand-in's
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
// `owner` its [`owner`].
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

// A landing of `tasks` of `feature` held by other open tasks' edits: its line, `held` each file with the task and the time of the edit
// that holds it (`ready.rs`'s `others_in_delta`), code 2 as the hold refuses. Nothing where nothing holds.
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
