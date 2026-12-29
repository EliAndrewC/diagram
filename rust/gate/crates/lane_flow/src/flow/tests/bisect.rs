// THE LANDING TIER'S BISECTION: the lane's runner itself (`karo_gate_lane_snapshot::run::step`) over `develop`'s snapshot, in the flow's
// world with a stand-in `make` in the lane's tree. Its `land` and `done` are red in a test while the tree holds the bad change's file, and
// the first pass is refused on a row naming a file while the tree holds that file without the change after it. The chain: A (a change
// repair r ejected), its revert, r's hand-in (900 T03, `repair_of`), the commit that mends it (900 T04, rewriting r's line), the bad change
// (900 T05) and one after it (900 T06). The repair chain runs from A to the mender, so the search cuts only at its end (a prefix of 4) or
// past it: a prefix of 1 to 3 would cut inside the chain, and one of 3 would land the repair without its mender. The prefix of 5 is refused
// on its file: that is read as its red, never as a stop of the runner, and the bad change is ejected; the prefix of 4 lands green.
//
// THE RED LAID BY THE REPAIR ITSELF: over the same chain, its repair laying the bad file and the mender leaving it, the repair's hand-in is
// ejected, never the mender that closes the chain.
//
// A PREFIX CARRIES NO FIX-UP FILE ON WHAT IT LACKS: the batch's fix-up arrived, a file of it in the directory a change late in the chain
// made; `land` is red too while that file stands without the change's own (a crate with no `Cargo.toml`). A prefix before that change is
// gated without the file, so it lands and the bad change alone is ejected.

use std::cell::RefCell;
use std::fmt::Write as _;

use karo_gate_core::ci::fixtures::{git, put};
use karo_lane::{tiers::set, tiers::By};
use karo_lane_facts::knobs::REVIEW_TIER;
use serde_json::{json, Value};

use super::{World, DEVELOP, FEATURE, STAGING};
use crate::run::Lane;
use karo_gate_lane_snapshot::run::step;

// The bad change's file, and the one after it.
const BAD: &str = "notes/q.txt";
const AFTER: &str = "notes/d.txt";
// The directory-making change's own file, and the fix-up's file beside it.
const MAKER: &str = "made/Cargo.toml";
const FIXED: &str = "made/fixed.txt";

// The stand-in `make` of the lane's tree: `land` refused on a row naming a file while the tree holds [`BAD`] without [`AFTER`], else
// red in a test while it holds [`BAD`], else pushed; `done` (a prefix gated alone) red as `land` is; `rust-recheck` (`staging`'s tip
// asked again) red while the tip holds [`BAD`]. `land` and `done` are red too while the tree holds [`FIXED`] without [`MAKER`].
const MAKEFILE: &str = concat!(
    "BAD = @if [ -f notes/q.txt ]; then echo \"bad: notes/q.txt\"; echo \"thread 'bad' panicked at gate/bad/src/lib.rs:1:1:\"; exit 1; fi\n",
    "ORPHAN = @if [ -f made/fixed.txt ] && [ ! -f made/Cargo.toml ]; then echo \"thread 'orphan' panicked at gate/made/src/lib.rs:1:1:\"; exit 1; fi\n",
    "land:\n",
    "\t@if [ -f notes/q.txt ] && [ ! -f notes/d.txt ]; then echo 'land: refused before anything ran - nothing landed, nothing ticked. Every refusal:'; echo '  push-checks: /specs/open/features/900-flow/archive/rows.md:3: task id T05 is taken (030-T05-T05.md:3)'; exit 1; fi\n",
    "\t$(BAD)\n",
    "\t$(ORPHAN)\n",
    "\tgit push -q origin HEAD:main\n",
    "done:\n",
    "\t$(BAD)\n",
    "\t$(ORPHAN)\n",
    "rust-recheck:\n",
    "\t@test ! -f notes/q.txt\n",
);

// The flow's world under the stand-in: [`MAKEFILE`] on `main`, `staging` and `develop`, the review tier the builder's (no tier review
// asked of the snapshot), and the lane's tree made.
fn world() -> World {
    world_of("flow-bisect", MAKEFILE, &|_| {})
}

// [`world`] under another stand-in `makefile`, `more` adding what else `main` holds.
pub(super) fn world_of(tag: &str, makefile: &str, more: &dyn Fn(&std::path::Path)) -> World {
    let w = World::new(tag);
    put(&w.root, "Makefile", makefile);
    git(&w.root, &["add", "Makefile"]);
    more(&w.root);
    git(&w.root, &["commit", "-qm", "the stand-in make"]);
    git(&w.root, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.root, &["fetch", "-q", "origin"]);
    for r in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", r, "origin/main"]);
    }
    let by = By {
        why: "the flow test's snapshot asks no tier review",
        who: "t",
        utc: "2026-12-20T00:00:00Z",
    };
    set(&w.coordinator, REVIEW_TIER, "builder", by).unwrap();
    w.lane();
    w
}

// One commit on `develop`'s tip writing `files` (or reverting `revert`), `staging` and `develop` moved to it: its sha.
pub(super) fn commit(w: &World, files: &[(&str, &str)], revert: Option<&str>, msg: &str) -> String {
    let tree = w.root.parent().unwrap().join("scratch");
    let at = tree.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, DEVELOP],
    );
    for (file, text) in files {
        put(&tree, file, text);
    }
    if let Some(sha) = revert {
        git(&tree, &["revert", "--no-edit", sha])
    } else {
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", msg])
    };
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    for r in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", r, &sha]);
    }
    git(&w.root, &["worktree", "remove", "--force", &at]);
    sha
}

// [`commit`] as feature 900's `task`'s staged hand-in that passed the correctness tier: its done ref and its pool `done` line, the
// repair it answers named.
pub(super) fn handed(
    w: &World,
    task: &str,
    files: &[(&str, &str)],
    repair_of: Option<&str>,
) -> String {
    // the files named, so that two hand-ins of one task made in one second are not read as one (S2443)
    let named: Vec<&str> = files.iter().map(|(file, _)| *file).collect();
    let subject = format!("{FEATURE} {task}: work on {}", named.join(" "));
    let sha = commit(w, files, None, &subject);
    let done = format!("refs/karo/done/{FEATURE}-{task}");
    git(&w.root, &["update-ref", &done, &sha]);
    let mut line = json!({"utc": "2026-12-20T00:00:01Z", "event": "done", "handed_in": true, "base": "staged",
        "detail": format!("{FEATURE} {task}"), "commit": sha});
    if let Some(r) = repair_of {
        line["repair_of"] = json!(r);
    }
    let log = w.common.join(karo_text::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
    sha
}

pub(super) fn lines(w: &World, event: &str) -> Vec<Value> {
    let all = crate::log::read(&w.common).to_vec();
    all.into_iter().filter(|x| x["event"] == event).collect()
}

pub(super) fn env(name: &str) -> Option<String> {
    // the stream read at the gate's end alone, however slowly the test runs (as `quiet_env` in lane_snapshot's `run/tests.rs`)
    (name == "KARO_LANE_STREAM_S").then(|| "86400".to_owned())
}

// A (900 T02) on the chain, ejected by a repair entry and reverted: the entry's id, which a later hand-in answers.
fn ejected_and_reverted(w: &World) -> String {
    let ejected = commit(w, &[("notes/r.txt", "a\n")], None, "900 T02: work");
    let entry = crate::repairs::Entry {
        feature: "900-flow".to_owned(),
        tasks: vec!["T02".to_owned()],
        kind: "fix".to_owned(),
        ejected: vec![ejected.clone()],
        batch: "check-1".to_owned(),
        why: "red".to_owned(),
        units: vec!["notes/r.txt".to_owned()],
        attempt: String::new(),
    };
    let r = crate::repairs::file_with(&w.common, "2026-12-20T00:00:00Z", &entry, &[]).unwrap();
    let revert = commit(w, &[], Some(&ejected), "");
    let fields = json!({"reverted": ejected, "to": revert, "batch": "check-1"});
    crate::log::append(&w.common, "2026-12-20T00:00:00Z", "revert", &fields).unwrap();
    r
}

// Asserts RED_BATCH_SEARCH.cut_at_chain_ends.
#[test]
fn a_bisection_cuts_only_at_a_repair_chain_s_ends_and_a_part_refused_on_a_file_is_its_red() {
    let w = world();
    let r = ejected_and_reverted(&w);
    // r's hand-in lays A's line again and a later hand-in mends it
    let repair = handed(&w, "T03", &[("notes/r.txt", "r\n")], Some(&r));
    let mender = handed(&w, "T04", &[("notes/r.txt", "m\n")], None);
    let bad = handed(&w, "T05", &[(BAD, "q\n")], None);
    let after = handed(&w, "T06", &[(AFTER, "d\n")], None);
    let moved = RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &|| 1000.0,
        env: &env,
        moved: &moved,
    };
    let stepped = step(&l);
    let log = crate::log::read(&w.common).to_vec();
    assert_eq!(stepped, Ok(true), "{log:#?}");
    // the runs' sets, each change by its short sha: the whole, then the search's parts, then the rest after the ejection
    let short = |c: &str| c[..10].to_owned();
    let runs: Vec<(Vec<String>, Value)> = lines(&w, "run")
        .iter()
        .map(|x| {
            let set = x["set"].as_array().unwrap().iter();
            (
                set.map(|c| c.as_str().unwrap().to_owned()).collect(),
                x["red"].clone(),
            )
        })
        .collect();
    let whole = [&repair, &mender, &bad, &after].map(|c| short(c));
    assert_eq!(runs[0].0, whole, "{log:#?}");
    // the first part is the prefix of 4, A to the mender, landed whole: a cut inside the chain (1 to 3) would land r's hand-in alone
    assert_eq!(runs[1].0, [short(&repair), short(&mender)], "{log:#?}");
    assert_eq!(runs[1].1, json!([]));
    // the second the prefix of 5, refused on its file: that is its red, read as the part's
    assert_eq!(runs[2].0, [short(&bad)], "{log:#?}");
    let red = runs[2].1[0].as_str().unwrap_or_default();
    assert!(
        red.starts_with("first-pass push-checks: /specs/open/features/900-flow/archive/rows.md"),
        "{red}"
    );
    assert_eq!(runs.len(), 4, "{log:#?}");
    // so the runner never stopped, and the bad change is ejected
    let stopped = lines(&w, "owed");
    assert!(stopped.iter().all(|x| x["stopped"] != true), "{stopped:?}");
    let gone: Vec<Value> = lines(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(gone, [json!(bad)], "{log:#?}");
    let landed: Vec<Value> = lines(&w, "landed")
        .iter()
        .flat_map(|x| x["landed"].as_array().cloned().unwrap_or_default())
        .collect();
    for c in [&repair, &mender, &after] {
        assert!(landed.contains(&json!(c)), "{c}: {landed:?}");
    }
    git(&w.root, &["fetch", "-q", "origin"]);
    let main = git(&w.root, &["ls-tree", "-r", "--name-only", "origin/main"]);
    assert!(main.lines().any(|p| p == AFTER), "{main}");
    assert!(!main.lines().any(|p| p == BAD), "{main}");
}

// Asserts RED_BATCH_SEARCH.chain_red_read_on_repair.
#[test]
fn a_red_over_a_repair_chain_ejects_the_repair_and_not_the_mender_that_closes_it() {
    let w = world();
    // the directory stands before the repair, which else makes it: a change under it would be read as built on the repair
    commit(&w, &[("notes/kept.txt", "k\n")], None, "a filing");
    let r = ejected_and_reverted(&w);
    let files = [("notes/r.txt", "r\n"), (BAD, "q\n")];
    let repair = handed(&w, "T03", &files, Some(&r));
    handed(&w, "T04", &[("notes/r.txt", "m\n")], None);
    let after = handed(&w, "T06", &[(AFTER, "d\n")], None);
    let moved = RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &|| 1000.0,
        env: &env,
        moved: &moved,
    };
    let stepped = step(&l);
    let log = crate::log::read(&w.common).to_vec();
    assert_eq!(stepped, Ok(true), "{log:#?}");
    let gone: Vec<Value> = lines(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(gone, [json!(repair)], "{log:#?}");
    let landed = lines(&w, "landed");
    let last = landed.last().map(|x| x["landed"].clone());
    assert_eq!(last, Some(json!([after])), "{log:#?}");
}

#[test]
fn a_prefix_before_the_change_that_made_a_directory_is_not_red_for_the_fix_up_s_file_there() {
    let w = world();
    let first = handed(&w, "T03", &[("notes/one.txt", "1\n")], None);
    let second = handed(&w, "T04", &[("notes/two.txt", "2\n")], None);
    let maker = handed(&w, "T05", &[(MAKER, "m\n")], None);
    let bad = handed(&w, "T06", &[(BAD, "q\n")], None);
    let after = handed(&w, "T07", &[(AFTER, "d\n")], None);
    // the open batch of the five, its fix-up arrived on its ref and `develop` as it was
    let files = [(FIXED, "fixed\n"), ("notes/fixed.txt", "fixed\n")];
    let fix = commit(&w, &files, None, "the fix-up");
    for r in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", r, &after]);
    }
    let at = "refs/karo/batch/lane-1";
    git(&w.root, &["update-ref", at, &fix]);
    let all = [&first, &second, &maker, &bad, &after];
    let open = json!({"batch": "lane-1", "mode": "snapshot", "snapshot": after, "changes": all});
    let asked = json!({"batch": "lane-1", "n": 1, "repair": "r1", "base": after, "ref": at, "carried": all});
    for (event, fields) in [("batch", &open), ("fixup", &asked)] {
        crate::log::append(&w.common, "2026-12-20T00:00:02Z", event, fields).unwrap();
    }
    let moved = RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &|| 1000.0,
        env: &env,
        moved: &moved,
    };
    let stepped = step(&l);
    let log = crate::log::read(&w.common).to_vec();
    assert_eq!(stepped, Ok(true), "{log:#?}");
    let gone: Vec<Value> = lines(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(gone, [json!(bad)], "{log:#?}");
    git(&w.root, &["fetch", "-q", "origin"]);
    let main = git(&w.root, &["ls-tree", "-r", "--name-only", "origin/main"]);
    for p in [
        "notes/one.txt",
        "notes/two.txt",
        MAKER,
        AFTER,
        FIXED,
        "notes/fixed.txt",
    ] {
        assert!(main.lines().any(|x| x == p), "{p}: {main}");
    }
    assert!(!main.lines().any(|p| p == BAD), "{main}");
}
