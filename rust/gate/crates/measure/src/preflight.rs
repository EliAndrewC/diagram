// PROCESS: `GATE_PREFLIGHT_FIRST`
//
// The gate's first phase, and its check that the tree held still.
//
// What turns a gate red is often something a far cheaper check finds: a stale derived file, or a research pointer that does not resolve.
// So `make done` begins here and stops here on a failure: leftover probe tests are refused, the derived files are regenerated, the record
// is built and its pointers resolved, and the quick tier is run.
//
// A green says something only of the tree the gate read. So the gate hashes every tracked file that differs from HEAD once this phase is
// done, and again before it reports green, and a difference fails it, naming the file. The changes `unseen` names are let through, each
// judged on its path and bytes alone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use serde_json::Value;

use l7r_os::tool::ask_git_private;

use crate::cohort::git as git_said;
use crate::Reply;

// The longest wait for one of the record's places, in seconds: 15 minutes, as `scripts/gates/entry-gate.sh`'s.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.record_takes_turns
const RECORD_WAIT_S: &str = "900";
// PROCESS: `GATE_PREFLIGHT_FIRST.derived_in_quick`
const DERIVED: [&str; 3] = ["docs", "building-programs", "glossary"];
// PROCESS: `GATE_PREFLIGHT_FIRST.unseen_changes`
// Tracked files the gate itself writes: `make seeds`, which the gate runs while the port switch is at rust-only, rewrites the seeds known
// to fail.
const GATE_WRITES: [&str; 1] = ["docs/settings/known-seeds.txt"];
// The records the claims round writes, which no phase of the gate reads. `FEATURE_RECORDS` are the active feature's own.
const RECORDS: [&str; 3] = [
    "docs/generated/claims-index.json",
    "docs/generated/claims-pages.json",
    // a procedure section's kept words, beside its snapshot
    "docs/records/claims-section-words.jsonl",
];
const FEATURE_RECORDS: [&str; 5] = [
    "found.jsonl",
    // the notes a check listed and did not file
    "noted.jsonl",
    "arbiter.jsonl",
    "claims-carried.jsonl",
    "tasks.md",
];
// The name each run is recorded under in the `usage_log`, which `make tool-yield` reads.
const USAGE_LOG_TOOL: &str = "preflight";

// The `make` the phase runs, which a test replaces with a stand-in.
pub struct Tools {
    pub make: String,
}

fn git(root: &Path, args: &[&str]) -> String {
    let (fine, out) = git_said(root, args);
    if fine {
        out
    } else {
        String::new()
    }
}

fn hash_paths(root: &Path, paths: &[String]) -> Option<Vec<String>> {
    let mut ask = Command::new("git");
    ask.arg("-C")
        .arg(root)
        .args(["hash-object", "-w", "--stdin-paths"]);
    let done = l7r_os::spawn::fed(&mut ask, paths.join("\n")).ok()?;
    done.status.success().then(|| {
        String::from_utf8_lossy(&done.stdout)
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    })
}

// PROCESS: `GATE_PREFLIGHT_FIRST.tree_still`
// HEAD and every tracked file that differs from it, but for `GATE_WRITES`, by content hash; each blob is kept, so a later check can read
// what the file held.
pub fn tree(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    out.insert(
        "HEAD".to_owned(),
        git(root, &["rev-parse", "HEAD"]).trim().to_owned(),
    );
    // Read on a private copy of the index. The gate-write guard asks this of a tree while its gate runs, and a plain work-tree diff
    // takes that tree's index lock where an entry is stale, so a commit made there at that moment would be refused.
    let at = root.to_string_lossy();
    let listed = ask_git_private(Path::new("/"), &at, &["diff", "--name-only", "HEAD"]).out;
    let paths: Vec<String> = listed
        .lines()
        .filter(|p| !p.is_empty() && !GATE_WRITES.contains(&&*l7r_text::settings_dir::named(p)))
        .map(str::to_owned)
        .collect();
    if !paths.is_empty() {
        let hashes = hash_paths(root, &paths).unwrap_or_else(|| vec!["?".to_owned(); paths.len()]);
        out.extend(paths.into_iter().zip(hashes));
    }
    out
}

#[must_use]
pub fn tree_moved(
    before: &BTreeMap<String, String>,
    after: &BTreeMap<String, String>,
) -> Vec<String> {
    let keys: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    keys.into_iter()
        .filter(|k| before.get(*k) != after.get(*k))
        .cloned()
        .collect()
}

fn blob(root: &Path, spec: &str) -> Option<Vec<u8>> {
    let done = l7r_os::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["cat-file", "-p", spec]),
    )
    .ok()?;
    done.status.success().then_some(done.stdout)
}

// `FEATURE_RECORDS` as paths in the active feature's folder (`.tooling/feature.json`).
fn active_records(root: &Path) -> BTreeSet<String> {
    let parsed: Option<Value> = std::fs::read_to_string(l7r_os::tooling_home::pointer(root))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok());
    let dir = parsed
        .as_ref()
        .and_then(|v| v["feature_directory"].as_str())
        .unwrap_or("")
        .trim_end_matches('/')
        .to_owned();
    if dir.is_empty() {
        return BTreeSet::new();
    }
    FEATURE_RECORDS
        .iter()
        .map(|n| format!("{dir}/{n}"))
        .collect()
}

// One changed file: its path and the bytes before and after (none: absent).
type Change = (String, Option<Vec<u8>>, Option<Vec<u8>>);

// Whether `path` is a file of rulings and nothing else. A task's own file, which the spec lint reads, is none.
fn is_rulings(path: &str) -> bool {
    path.ends_with(".jsonl") && l7r_records::features::rulings::is_place(path)
}

// Is a change one the gate does not see, on its path and bytes alone?
fn plainly_unseen(change: &Change, active: &BTreeSet<String>) -> bool {
    let (path, old, new) = change;
    old == new
        || RECORDS.contains(&path.as_str())
        // the review ledger's month files
        || l7r_records::ledger::folder::is_ledger(path)
        || active.contains(path)
        // a part the active feature's tasks.md was rolled over into, a record as tasks.md is, or a file of its rulings
        || ((l7r_records::features::archive::tasks_parts::is_part(path) || is_rulings(path))
            && path
                .rsplitn(3, '/')
                .nth(2)
                .is_some_and(|d| active.contains(&format!("{d}/tasks.md"))))
}

// PROCESS: `GATE_PREFLIGHT_FIRST.unseen_changes`
// The paths of `changes` the gate does not see: those whose bytes are the same, and the records no phase of the gate reads.
#[must_use]
pub fn unseen(root: &Path, changes: &[Change]) -> BTreeSet<String> {
    let active = active_records(root);
    changes
        .iter()
        .filter(|c| plainly_unseen(c, &active))
        .map(|c| c.0.clone())
        .collect()
}

// `tree_moved`, less every change the gate does not see, across a HEAD move too. "HEAD" stays when its move cannot be read.
pub fn seen_moves(
    root: &Path,
    before: &BTreeMap<String, String>,
    after: &BTreeMap<String, String>,
) -> Vec<String> {
    let moved = tree_moved(before, after);
    if moved.is_empty() {
        return moved;
    }
    let side = |m: &BTreeMap<String, String>| m.get("HEAD").cloned().unwrap_or_default();
    let (bh, ah) = (side(before), side(after));
    let mut paths: BTreeSet<String> = moved.into_iter().filter(|m| m != "HEAD").collect();
    if bh != ah {
        let (fine, diff) = git_said(root, &["diff", "--name-only", &bh, &ah]);
        if !fine {
            paths.insert("HEAD".to_owned());
            return paths.into_iter().collect();
        }
        paths.extend(diff.lines().filter(|l| !l.is_empty()).map(str::to_owned));
    }
    let version = |m: &BTreeMap<String, String>, head: &str, p: &str| {
        blob(root, m.get(p).map_or(&format!("{head}:{p}"), |s| s))
    };
    let changes: Vec<Change> = paths
        .iter()
        .map(|p| (p.clone(), version(before, &bh, p), version(after, &ah, p)))
        .collect();
    let invisible = unseen(root, &changes);
    paths
        .into_iter()
        .filter(|p| !invisible.contains(p))
        .collect()
}

// PROCESS: `GATE_PREFLIGHT_FIRST.cheap_first`
// Probe test files a diagnosis left in the tree (`tests/**/test_zz_probe*.py`): each runs in the full suite and can turn it red on its own.
#[must_use]
pub fn stray_probes(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![root.join("tests")];
    while let Some(dir) = todo.pop() {
        for path in std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
        {
            if path.is_dir() {
                todo.push(path);
            } else if path
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("test_zz_probe"))
                && path.extension().is_some_and(|x| x == "py")
            {
                out.push(
                    path.strip_prefix(root)
                        .unwrap_or(&path)
                        .display()
                        .to_string(),
                );
            }
        }
    }
    out.sort();
    out
}

// The flags of a run.
#[derive(Default)]
pub struct Asked {
    pub root: String,
    pub skip_quick: bool,
    pub tree_snap: String,
    pub tree_check: String,
    pub would_write: String,
    pub content: String,
    pub quiet: bool,
}

#[must_use]
pub fn parse(args: &[String]) -> Asked {
    let mut a = Asked {
        root: ".".to_owned(),
        ..Asked::default()
    };
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let mut value = || words.next().cloned().unwrap_or_default();
        match word.as_str() {
            "--root" => a.root = value(),
            "--tree-snap" => a.tree_snap = value(),
            "--tree-check" => a.tree_check = value(),
            "--would-write" => a.would_write = value(),
            "--content" => a.content = value(),
            "--skip-quick" => a.skip_quick = true,
            "--quiet" => a.quiet = true,
            _ => {}
        }
    }
    a
}

fn snapshot(path: &str) -> Option<BTreeMap<String, String>> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

// The gate-write guard's question for an Edit or a Write: would the gate see this path written to these
// bytes? 0 is no, so the write may go ahead; 1 is yes, or that the snapshot does not read.
fn would_write(root: &Path, a: &Asked) -> i32 {
    let Some(snap) = snapshot(&a.tree_check) else {
        return 1;
    };
    let rel = a.would_write.clone();
    let head = snap.get("HEAD").cloned().unwrap_or_default();
    let old = blob(root, snap.get(&rel).map_or(&format!("{head}:{rel}"), |s| s));
    let new = (!a.content.is_empty())
        .then(|| std::fs::read(&a.content).ok())
        .flatten();
    i32::from(!unseen(root, &[(rel.clone(), old, new)]).contains(&rel))
}

// PROCESS: `GATE_PREFLIGHT_FIRST.tree_still`
// `--tree-check`: did the tree move while the gate ran?
fn tree_check(root: &Path, a: &Asked, say: &mut dyn std::io::Write) -> i32 {
    let Some(before) = snapshot(&a.tree_check) else {
        return 0;
    };
    let moved = seen_moves(root, &before, &tree(root));
    // A move of a map's file is never excused as the gate's own work: the engine's driver writes only gitignored renders (a hamlet's
    // `.driver.svg` and `.driver.json`, a sheet's picture and page), which the snapshot never holds.
    if moved.is_empty() {
        return 0;
    }
    if !a.quiet {
        let named: Vec<&str> = moved
            .iter()
            .map(|m| {
                if m == "HEAD" {
                    "HEAD (a commit or a checkout)"
                } else {
                    m.as_str()
                }
            })
            .collect();
        let _ = writeln!(say, "GATE NOT GREEN: the tree moved while the gate ran - it vouches for none of it (feature 375 FR-004):\n  {}", named.join("\n  "));
    }
    1
}

// Run a step, its output shown only on a failure (the last 3,000 characters of each stream).
fn step(cmd: &mut Command, say: &mut dyn std::io::Write) -> bool {
    let Ok(done) = cmd.output() else { return false };
    if !done.status.success() {
        for stream in [&done.stdout, &done.stderr] {
            let text = String::from_utf8_lossy(stream);
            let tail = text.char_indices().rev().nth(2999).map_or(0, |(i, _)| i);
            let _ = say.write_all(text[tail..].as_bytes());
        }
    }
    done.status.success()
}

fn make(tools: &Tools, root: &Path, words: &[&str]) -> Command {
    let mut c = Command::new(&tools.make);
    c.arg("--no-print-directory").args(words).current_dir(root);
    c
}

fn status_lines(root: &Path) -> BTreeSet<String> {
    git(root, &["status", "--porcelain"])
        .lines()
        .map(str::to_owned)
        .collect()
}

// The regenerated derived files, the record and its pointers. False when one failed.
fn cheap_steps(root: &Path, tools: &Tools, say: &mut dyn std::io::Write) -> (bool, Option<f64>) {
    let start = Instant::now();
    let before = status_lines(root);
    for target in DERIVED {
        if !step(&mut make(tools, root, &[target]), say) {
            let _ = writeln!(
                say,
                "preflight: `make {target}` failed - the gate stops here (feature 375 FR-004)"
            );
            return (false, None);
        }
    }
    let derived = start.elapsed().as_secs_f64();
    let moved: Vec<String> = status_lines(root)
        .difference(&before)
        .filter_map(|m| m.get(3..).map(|p| p.trim_end().to_owned()))
        .filter(|p| !p.trim().is_empty())
        .collect();
    if !moved.is_empty() {
        let _ = writeln!(
            say,
            "preflight: regenerated, commit them with the change:\n  {}",
            moved.join("\n  ")
        );
    }
    // PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main
    let check = |on: &Path| {
        let mut c = Command::new(root.join("scripts/gates/l7r-gate.sh"));
        c.args(["check", "research-pointers"])
            .arg(on)
            .current_dir(root);
        c
    };
    // the self-test first: a check that no longer refuses anything would pass every tree
    let mut proof = check(Path::new("--selftest"));
    let mut pointers = check(root);
    let mut record = make(tools, root, &["record", "CHECK=1"]);
    // the wait for one of the record's places ends (511 T93): a landing's preflight waits with the lane held
    record.env("L7R_RECORD_PLACES_MOST", RECORD_WAIT_S);
    for (cmd, what) in [
        (&mut record, "the record does not build"),
        (
            &mut proof,
            "the research pointer check's self-test failed (rust/gate/crates/checks/src/checks/research_pointers.rs)",
        ),
        (&mut pointers, "a research pointer does not resolve"),
    ] {
        if !step(cmd, say) {
            let _ = writeln!(
                say,
                "preflight: {what} - the gate stops here (feature 375 FR-004)"
            );
            return (false, None);
        }
    }
    (true, Some(derived))
}

// PROCESS: `GATE_PREFLIGHT_FIRST.cheap_first`
fn phase(root: &Path, tools: &Tools, a: &Asked, say: &mut dyn std::io::Write) -> i32 {
    let probes = stray_probes(root);
    if !probes.is_empty() {
        let _ = writeln!(say, "preflight: probe test files are left in the tree - delete them; the gate stops here (feature 385):\n  {}", probes.join("\n  "));
        return 1;
    }
    let start = Instant::now();
    let (fine, derived) = cheap_steps(root, tools, say);
    let Some(derived) = derived.filter(|_| fine) else {
        return 1;
    };
    let pointers_done = start.elapsed().as_secs_f64();
    if !a.skip_quick {
        let quick = make(tools, root, &["quick", "FROM_PREFLIGHT=1"]).status();
        if !quick.is_ok_and(|s| s.success()) {
            let _ = writeln!(
                say,
                "preflight: `make quick` failed - the gate stops here (feature 375 FR-004)"
            );
            return 1;
        }
    }
    let quick_done = start.elapsed().as_secs_f64();
    let steps = format!(
        "derived {derived:.0} s, record and pointers {:.0} s, quick {:.0} s",
        pointers_done - derived,
        quick_done - pointers_done
    );
    let _ = writeln!(say, "preflight: {steps}");
    let _ = writeln!(
        say,
        "preflight: clean in {:.0} s",
        start.elapsed().as_secs_f64()
    );
    0
}

pub fn run(a: &Asked, tools: &Tools, say: &mut dyn std::io::Write) -> i32 {
    let root = std::fs::canonicalize(&a.root).unwrap_or_else(|_| PathBuf::from(&a.root));
    let code = if !a.would_write.is_empty() && !a.tree_check.is_empty() {
        would_write(&root, a)
    } else if !a.tree_snap.is_empty() {
        let text = serde_json::to_string(&tree(&root)).unwrap_or_default();
        i32::from(std::fs::write(&a.tree_snap, text).is_err())
    } else if !a.tree_check.is_empty() {
        tree_check(&root, a, say)
    } else {
        phase(&root, tools, a, say)
    };
    crate::stamp::record_for(
        &root,
        USAGE_LOG_TOOL,
        if code == 0 { "passed" } else { "refused" },
    );
    code
}

// `l7r-gate preflight ...`. It writes straight to stdout and not into the `Reply`, so that its lines and `make quick`'s are seen while the
// phase runs.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let tools = Tools {
        make: "make".to_owned(),
    };
    let code = run(&parse(args), &tools, &mut std::io::stdout());
    Reply {
        stdout: String::new(),
        stderr: String::new(),
        code,
    }
}

#[cfg(test)]
mod tests;
