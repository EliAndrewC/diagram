// The staged setting's integrate repairs (feature 464 T03; 461 plan D18, D21 step 5, D7's table): a `why` `main` entry - filed with
// no `eject` line and no task - offered while unanswered and, for a conflict the taking of main filed, while `staging` lacks that
// tip of main; a `why` `revert` entry briefed as a fix with its stopping paths; a `why` `with` entry passed over until the revert that
// ejected its failing change is on `develop`.

use std::path::PathBuf;

use super::super::*;
use super::{git, put, sha};
use l7r_base::tempdir::TempDir;

const WHO: [&str; 4] = ["-c", "user.name=t", "-c", "user.email=t@t"];

// A clone with `staging` and `develop` at one commit, and `main` a commit ahead of both (what the taking would merge).
fn clone(tag: &str) -> (TempDir, PathBuf, String, String) {
    let dir = TempDir::new(&format!("builder-queue-repairs-staged-{tag}"));
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "trunk"]);
    let commit = |m: &str| {
        git(
            &clone,
            &[&WHO[..], &["commit", "-q", "--allow-empty", "-m", m]].concat(),
        );
        sha(&clone, "HEAD")
    };
    let base = commit("base");
    git(&clone, &["branch", "staging", &base]);
    git(&clone, &["branch", "develop", &base]);
    let main = commit("a filing on main");
    let common = clone.join(".git");
    (dir, common, base, main)
}

fn ids(rs: &[Repair]) -> Vec<&str> {
    rs.iter().map(|r| r.id.as_str()).collect()
}

fn main_entry(id: &str, batch: &str, units: &str, attempt: &str) -> String {
    format!(
        r#"{{"utc": "2026-11-29T01:00:00Z", "repair": "{id}", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "{batch}", "why": "main", "units": [{units}], "attempt": "{attempt}"}}"#
    )
}

// RED FIRST: before T03 a `why` `main` entry had no `eject` line, so rule 1 never offered it - the conflict the taking of main filed
// waited for nobody.
#[test]
fn a_main_conflict_is_offered_until_staging_holds_that_tip_of_main() {
    let (_dir, common, _base, main) = clone("main");
    let attempt = "git merge of origin/main 1234567890 into staging abcdefabcd, aborted";
    let units = r#""rust/lib.rs (a line that is not prose)""#;
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!(
            "{}\n",
            main_entry("r1", &format!("main-{main}"), units, attempt)
        ),
    );
    let took = format!(
        r#"{{"utc": "2026-11-29T01:00:00Z", "event": "take-main", "main": "{main}", "conflict": ["rust/lib.rs"], "repair": "r1"}}"#
    );
    put(&common.join("l7r-lane/lane.jsonl"), &format!("{took}\n"));
    let all = open(&common);
    assert_eq!(ids(&all), ["r1"]);
    let r = &all[0];
    // no task of its own: the entry's id is its task, the word `main` its feature, as the pool holds its tree
    assert_eq!(
        (r.key.as_str(), r.tasks.clone()),
        ("main", vec!["r1".to_owned()])
    );
    assert_eq!(r.main, main);
    assert_eq!(r.command(), "make builder-brief REPAIR=r1");
    assert_eq!(
        r.read(),
        format!("the merge {attempt}; in conflict: rust/lib.rs (a line that is not prose)")
    );
    assert!(r.crates().is_empty());
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1"]);
    // its tree held: in flight
    let held = vec![l7r_base::builder_pool::Tree {
        tree: common.join("x"),
        feature: "main".to_owned(),
        tasks: vec!["r1".to_owned()],
        since: String::new(),
    }];
    assert!(offer(&common, &held).ready.is_empty());
    // staging takes that tip of main (the repair's merge moved onto it, or a later taking): closed
    let clone = common.parent().unwrap();
    git(clone, &["branch", "-f", "staging", &main]);
    assert!(open(&common).is_empty());
    git(clone, &["branch", "-f", "staging", &format!("{main}~1")]);
    assert_eq!(ids(&open(&common)), ["r1"]);
    // answered: closed
    put(
        &common.join("builder-pool.log"),
        r#"{"utc": "2026-11-29T02:00:00Z", "event": "done", "detail": "main r1", "commit": "fff", "repair_of": "r1"}
"#,
    );
    assert!(open(&common).is_empty());
}

// 477 T29: an ended batch's fix-up whose carry onto `staging` stopped (the lane's `lane_batch/src/fixup_carry.rs`) - filed with no `eject` line and
// no task, its delta the entry's `ejected` - is offered as a `why` `main` entry is, held under `main`, its change to pick, read
// from its kept ref with why the carry stopped; open until answered.
#[test]
fn an_ended_batch_s_stopped_carry_is_offered_until_answered() {
    let (_dir, common, _base, main) = clone("ended");
    let entry = format!(
        r#"{{"utc": "2026-12-07T00:05:26Z", "repair": "r4", "feature": "", "tasks": [], "kind": "integrate", "ejected": ["{main}"], "batch": "ended-lane-9", "why": "ended", "units": ["its carry onto staging stops in conflict on rust/a.rs"], "attempt": "refs/l7r/fixup-carry/lane-9"}}"#
    );
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!("{entry}\n"),
    );
    let all = open(&common);
    assert_eq!(ids(&all), ["r4"]);
    let r = &all[0];
    assert_eq!(
        (r.key.as_str(), r.tasks.clone(), r.changes.clone()),
        ("main", vec!["r4".to_owned()], vec![main.clone()])
    );
    assert_eq!(r.command(), "make builder-brief REPAIR=r4");
    assert_eq!(
        r.read(),
        format!("the ended batch's fix-up kept at refs/l7r/fixup-carry/lane-9 ({}): its carry onto staging stops in conflict on rust/a.rs", &main[..10])
    );
    assert_eq!(ids(&offer(&common, &[]).ready), ["r4"]);
    put(
        &common.join("builder-pool.log"),
        r#"{"utc": "2026-12-07T02:00:00Z", "event": "done", "detail": "main r4", "commit": "fff", "repair_of": "r4"}
"#,
    );
    assert!(open(&common).is_empty());
}

// A merge that took main found red by the correctness tier's bisection (the lane's `snapshot/red.rs`, `main_red`): already on
// `staging`, so it is open until answered, read from the gate's output.
#[test]
fn a_red_merge_that_took_main_is_open_until_answered() {
    let (_dir, common, _base, main) = clone("red");
    let clone = common.parent().unwrap();
    git(clone, &["branch", "-f", "staging", &main]);
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!(
            "{}\n",
            main_entry(
                "r2",
                &format!("main-{main}"),
                r#""rust/gate/crates/land test""#,
                "/a/9-3.log"
            )
        ),
    );
    let all = open(&common);
    assert_eq!(ids(&all), ["r2"]);
    assert!(all[0].main.is_empty());
    assert_eq!(all[0].read(), "the gate's output /a/9-3.log");
    // a red unit names its crate, as a fix's does
    assert_eq!(all[0].crates(), ["rust/gate/crates/land"]);
}

// A red of develop's own (468 T156, the lane's `snapshot/red.rs` step 4): no `eject` line, no task - held under `main` as a red
// merge's entry is, open until answered, read from the gate's output and briefed with its red crate.
#[test]
fn a_red_of_develop_s_own_is_held_under_main_until_answered() {
    let (_dir, common, _base, _main) = clone("develop");
    let entry = main_entry(
        "r4",
        "check-9",
        r#""rust/gate/crates/land test""#,
        "/a/check-9.log",
    )
    .replace(r#""why": "main""#, r#""why": "develop""#);
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!("{entry}\n"),
    );
    let all = open(&common);
    assert_eq!(ids(&all), ["r4"]);
    assert_eq!(
        (all[0].key.as_str(), all[0].why.as_str()),
        ("main", "develop")
    );
    assert_eq!(all[0].tasks, ["r4"]);
    assert_eq!(all[0].read(), "the gate's output /a/check-9.log");
    assert_eq!(all[0].crates(), ["rust/gate/crates/land"]);
    put(
        &common.join("builder-pool.log"),
        r#"{"utc": "2026-11-29T02:00:00Z", "event": "done", "detail": "main r4", "commit": "fff", "repair_of": "r4"}
"#,
    );
    assert!(open(&common).is_empty());
}

// A spent fix-up's stopping findings (468 T157, the lane's `snapshot/spent.rs`): no `eject` line, no task - held under `main`
// as a red merge's entry is, open until answered, read from the findings log with its units, naming no crate.
#[test]
fn a_spent_fix_up_s_stopping_findings_are_held_under_main_until_answered() {
    let (_dir, common, _base, _main) = clone("spent");
    let entry = main_entry(
        "r5",
        "spent-lane-9",
        r#""review f2 edge""#,
        "/a/findings.jsonl",
    )
    .replace(r#""why": "main""#, r#""why": "spent""#);
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!("{entry}\n"),
    );
    let all = open(&common);
    assert_eq!(ids(&all), ["r5"]);
    assert_eq!(
        (all[0].key.as_str(), all[0].why.as_str()),
        ("main", "spent")
    );
    assert_eq!(
        all[0].read(),
        "the tier review's findings in /a/findings.jsonl: review f2 edge"
    );
    assert!(all[0].crates().is_empty());
    put(
        &common.join("builder-pool.log"),
        r#"{"utc": "2026-11-29T02:00:00Z", "event": "done", "detail": "main r5", "commit": "fff", "repair_of": "r5"}
"#,
    );
    assert!(open(&common).is_empty());
}

// The hand-ins' red a red merge of main left behind (477 T79, the lane's `snapshot/red/hand_ins.rs`): no `eject` line, no task -
// held under `main` as a red merge's entry is, open until answered, read from the snapshot's output, its units the gate's.
#[test]
fn a_hand_ins_red_behind_a_red_merge_is_held_under_main_until_answered() {
    let (_dir, common, _base, _main) = clone("hand-ins");
    let entry = main_entry(
        "r6",
        "check-1594",
        r#""rust/gate/crates/land test""#,
        "/a/check-1594.log",
    )
    .replace(r#""why": "main""#, r#""why": "hand-ins""#);
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!("{entry}\n"),
    );
    let all = open(&common);
    assert_eq!(ids(&all), ["r6"]);
    assert_eq!(
        (all[0].key.as_str(), all[0].why.as_str()),
        ("main", "hand-ins")
    );
    assert_eq!(all[0].read(), "the gate's output /a/check-1594.log");
    assert_eq!(all[0].crates(), ["rust/gate/crates/land"]);
    put(
        &common.join("builder-pool.log"),
        r#"{"utc": "2026-12-07T11:00:00Z", "event": "done", "detail": "main r6", "commit": "fff", "repair_of": "r6"}
"#,
    );
    assert!(open(&common).is_empty());
}

// A revert that cannot be made (D21 step 5): its `eject` line opens it as any other; briefed as a fix, read from the revert's
// output with its stopping paths.
#[test]
fn a_revert_that_cannot_be_made_is_briefed_with_its_stopping_paths() {
    let (_dir, common, _base, _main) = clone("revert");
    let entry = r#"{"utc": "2026-11-29T01:00:00Z", "repair": "r3", "feature": "462-x", "tasks": ["T5"], "kind": "integrate", "ejected": ["aaa"], "batch": "check-4", "why": "revert", "units": ["rust/a.rs"], "attempt": "git revert --no-commit of aaa on refs/heads/staging, newest first with the later hand-ins it stops on: rust/a.rs"}"#;
    let eject = r#"{"utc": "2026-11-29T01:00:01Z", "event": "eject", "batch": "check-4", "change": "aaa", "repair": "r3", "why": "revert"}"#;
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!("{entry}\n"),
    );
    put(&common.join("l7r-lane/lane.jsonl"), &format!("{eject}\n"));
    let o = offer(&common, &[]);
    assert_eq!(ids(&o.ready), ["r3"]);
    let r = &o.ready[0];
    assert_eq!(
        r.command(),
        "make builder-brief T=T5 F=462 KIND=fix REPAIR=r3"
    );
    assert!(
        r.read()
            .starts_with("the revert git revert --no-commit of aaa"),
        "{}",
        r.read()
    );
    assert!(
        r.read().ends_with("; in conflict: rust/a.rs"),
        "{}",
        r.read()
    );
}

// RED FIRST: a `why` `with` entry was offered at once - before the revert that took its failing change out had reached `develop`,
// so its fresh builder, branching from `develop`, met a conflict that was not yet its own.
#[test]
fn a_with_entry_waits_until_its_failing_change_s_revert_is_on_develop() {
    let (_dir, common, base, revert) = clone("with");
    let clone = common.parent().unwrap();
    let entries = concat!(
        r#"{"utc": "2026-11-29T01:00:00Z", "repair": "r4", "feature": "462-x", "tasks": ["T5"], "kind": "fix", "ejected": ["fff"], "batch": "check-4", "why": "red", "units": [], "attempt": "/a4.log"}"#,
        "\n",
        r#"{"utc": "2026-11-29T01:00:02Z", "repair": "r5", "feature": "462-x", "tasks": ["T6"], "kind": "integrate", "ejected": ["www"], "batch": "check-4", "why": "with", "units": ["rust/b.rs"], "attempt": "reverted with fff (repair r4) and carried back onto refs/heads/staging 1234, it stops - it rests on that change's lines"}"#,
        "\n",
    );
    let lane = format!(
        "{}\n{}\n{}\n",
        format_args!(
            r#"{{"utc": "2026-11-29T01:00:00Z", "event": "revert", "branch": "refs/heads/staging", "reverted": "fff", "to": "{revert}", "snapshot": "s", "with": ["www"]}}"#
        ),
        r#"{"utc": "2026-11-29T01:00:01Z", "event": "eject", "batch": "check-4", "change": "fff", "repair": "r4", "why": "red"}"#,
        r#"{"utc": "2026-11-29T01:00:03Z", "event": "eject", "batch": "check-4", "change": "www", "repair": "r5", "why": "with", "with": "r4"}"#,
    );
    put(&common.join("l7r-lane/repairs.jsonl"), entries);
    put(&common.join("l7r-lane/lane.jsonl"), &lane);
    let r5 = open(&common).into_iter().find(|r| r.id == "r5").unwrap();
    assert_eq!(r5.revert, revert);
    let o = offer(&common, &[]);
    assert_eq!(ids(&o.ready), ["r4"]);
    let (passed, why) = &o.passed[0];
    assert_eq!(passed.id, "r5");
    assert_eq!(
        why,
        &format!(
            "waits on develop: the revert {} that ejected its failing change is not on develop yet",
            &revert[..10]
        )
    );
    // develop moves to a snapshot holding the revert: ready
    git(clone, &["branch", "-f", "develop", &revert]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r4", "r5"]);
    // a with entry whose revert line names no commit develop could hold waits (never offered on a guess)
    git(clone, &["branch", "-f", "develop", &base]);
    put(
        &common.join("l7r-lane/lane.jsonl"),
        &lane.replace(&revert, "0000000000"),
    );
    assert_eq!(ids(&offer(&common, &[]).ready), ["r4"]);
    // no revert line at all: it waits, saying no line names the revert
    let no_revert = lane.split_once('\n').unwrap().1;
    put(&common.join("l7r-lane/lane.jsonl"), no_revert);
    let o = offer(&common, &[]);
    let said =
        "waits on develop: the revert no revert line names it that ejected its failing change";
    assert!(o.passed[0].1.starts_with(said), "{:?}", o.passed);
}

// RED FIRST (464 T07): the develop-to-main tier's hold entry (the lane's `lane_snapshot/src/run/snapshot.rs`, `why` `hold`, batch
// `hold-<first batch>`) is filed with no `eject` line by design - the held change failed nothing and stays in the chain - so rule 1
// never offered it and the fresh agent D22 names was never briefed. Open while no done line answers it and its held change is not
// on `origin/main`; its tasks the entry's, read from the first pass's output with the rows and the commands they name.
#[test]
fn a_hold_entry_is_offered_until_answered_or_its_held_change_is_on_origin_main() {
    let (_dir, common, base, held) = clone("hold");
    let clone = common.parent().unwrap();
    let entry = format!(
        r#"{{"utc": "2026-11-29T01:00:00Z", "repair": "r6", "feature": "461-landing-lane", "tasks": ["T01"], "kind": "integrate", "ejected": ["{held}"], "batch": "hold-lane-1", "why": "hold", "units": ["T01 waits for T09", "make land F=461 T=\"T01 T09\""], "attempt": "/a/lane-3-1.log"}}"#
    );
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!("{entry}\n"),
    );
    put(&common.join("l7r-lane/lane.jsonl"), "");
    git(clone, &["update-ref", "refs/remotes/origin/main", &base]);
    let o = offer(&common, &[]);
    assert_eq!(ids(&o.ready), ["r6"]);
    let r = &o.ready[0];
    assert_eq!(
        (r.key.as_str(), r.tasks.clone(), r.changes.clone()),
        ("461", vec!["T01".to_owned()], vec![held.clone()])
    );
    assert_eq!(
        r.command(),
        "make builder-brief T=T01 F=461 KIND=fix REPAIR=r6"
    );
    assert_eq!(
        r.read(),
        "the first pass's output /a/lane-3-1.log; held by: T01 waits for T09; make land F=461 T=\"T01 T09\""
    );
    assert!(r.crates().is_empty());
    // no rows on the entry: the output alone
    let no_rows = Repair {
        units: Vec::new(),
        attempt: "/a/x.log".to_owned(),
        ..r.clone()
    };
    assert_eq!(no_rows.read(), "the first pass's output /a/x.log");
    // its task's tree held: in flight
    let tree = l7r_base::builder_pool::Tree {
        tree: common.join("x"),
        feature: "461".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    assert!(offer(&common, &[tree]).ready.is_empty());
    // the held change lands (origin/main holds it): closed
    git(clone, &["update-ref", "refs/remotes/origin/main", &held]);
    assert!(open(&common).is_empty());
    git(clone, &["update-ref", "refs/remotes/origin/main", &base]);
    assert_eq!(ids(&open(&common)), ["r6"]);
    // with no origin/main the clone has not fetched, still open
    git(clone, &["update-ref", "-d", "refs/remotes/origin/main"]);
    assert_eq!(ids(&open(&common)), ["r6"]);
    // answered: closed
    put(
        &common.join("builder-pool.log"),
        r#"{"utc": "2026-11-29T02:00:00Z", "event": "done", "detail": "461 T01", "commit": "fff", "repair_of": "r6"}
"#,
    );
    assert!(open(&common).is_empty());
}

// `git commit-tree` of `tree` over `parents` in `clone`: the new commit's sha.
fn commit_tree(clone: &std::path::Path, tree: &str, parents: &[&str], m: &str) -> String {
    let mut args: Vec<&str> = WHO.to_vec();
    args.extend(["commit-tree", tree, "-m", m]);
    for p in parents {
        args.extend(["-p", p]);
    }
    let o = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(clone)
            .args(&args),
    )
    .unwrap();
    String::from_utf8(o.stdout).unwrap().trim().to_owned()
}

// RED FIRST (464 T51): the lane's `unmerged` (`lane_snapshot/src/run/snapshot/red.rs`: develop's snapshot does not merge clean with
// `origin/main`) filed r39 as `why` `main`, batch `main-<snapshot>-<main>`, no units and no attempt - and no `take-main` line, so
// `main_open` never closed it though staging took that main 76 s before (b76f3ebcec, parents the snapshot and that tip), and it was
// briefed as a red merge with no gate output ("the gate's output "). Closed once staging holds both ends; read as the conflict.
#[test]
fn an_unmerged_snapshot_closes_once_staging_holds_both_ends_and_is_read_as_a_conflict() {
    let (_dir, common, base, main) = clone("unmerged");
    let clone = common.parent().unwrap();
    let snap = commit_tree(
        clone,
        &format!("{base}^{{tree}}"),
        &[&base],
        "develop's snapshot",
    );
    // r39's shape, as the old lane filed it: the two ends in the batch alone
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!(
            "{}\n",
            main_entry("r39", &format!("main-{snap}-{main}"), "", "")
        ),
    );
    put(&common.join("l7r-lane/lane.jsonl"), "");
    let all = open(&common);
    assert_eq!(ids(&all), ["r39"]);
    let r = &all[0];
    assert_eq!(
        (r.main.as_str(), r.snapshot.as_str()),
        (main.as_str(), snap.as_str())
    );
    assert_eq!(
        r.read(),
        format!(
            "the merge of origin/main {} into develop's snapshot {}, which did not end clean (no conflict is kept: merge them again in your tree)",
            &main[..10],
            &snap[..10]
        )
    );
    assert!(r.crates().is_empty());
    // staging holds one end only: open
    git(clone, &["branch", "-f", "staging", &main]);
    assert_eq!(ids(&open(&common)), ["r39"]);
    git(clone, &["branch", "-f", "staging", &snap]);
    assert_eq!(ids(&open(&common)), ["r39"]);
    // staging takes main over the snapshot (b76f3ebcec's shape): closed
    let took = commit_tree(
        clone,
        &format!("{main}^{{tree}}"),
        &[&snap, &main],
        "take main",
    );
    git(clone, &["branch", "-f", "staging", &took]);
    assert!(open(&common).is_empty());
    // the entry as the lane files it now: both ends named, the conflicting files its units
    git(clone, &["branch", "-f", "staging", &base]);
    let now = format!(
        r#"{{"utc": "2026-11-29T12:00:00Z", "repair": "r40", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-x-y", "why": "main", "units": ["a.txt"], "attempt": "git merge of origin/main 1234567890 into develop's snapshot abcdefabcd, aborted", "main": "{main}", "snapshot": "{snap}"}}"#
    );
    put(&common.join("l7r-lane/repairs.jsonl"), &format!("{now}\n"));
    let r = &open(&common)[0];
    assert!(
        r.read()
            .ends_with("merge them again in your tree); in conflict: a.txt"),
        "{}",
        r.read()
    );
    git(clone, &["branch", "-f", "staging", &took]);
    assert!(open(&common).is_empty());
    // a red merge's batch (`main-<the merge>`) and a taking's (`main-<main>`) name no two ends
    let one = main_entry("r41", &format!("main-{main}"), "", "/a.log");
    put(&common.join("l7r-lane/repairs.jsonl"), &format!("{one}\n"));
    assert!(open(&common)[0].snapshot.is_empty());
    // GUARD_EDIT_OK: feature 477 T476 - the stalled taking's entry pinned: open while staging holds both ends, closed by develop
    // 477 T476: a stalled taking's entry (`closes` `develop`) stays open while staging holds both ends, and closes once develop holds main
    let stalled = now
        .replace("r40", "r42")
        .replace(r#""snapshot": "#, r#""closes": "develop", "snapshot": "#);
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!("{stalled}\n"),
    );
    git(clone, &["branch", "-f", "develop", &snap]);
    assert_eq!(ids(&open(&common)), ["r42"]);
    git(clone, &["branch", "-f", "develop", &took]);
    assert!(open(&common).is_empty());
}

// 472 T13: `Ancestry` answers each commit as `git merge-base --is-ancestor` does - asked in one read a branch, or alone where it was
// not gathered: the base held by `staging`, `main` (ahead of it) not, held by its own branch, an empty name and a name git cannot read
// held by nothing, a branch git cannot read holding none.
#[test]
fn ancestry_answers_each_commit_as_is_ancestor_does_gathered_or_not() {
    let (_dir, common, base, main) = clone("ancestry");
    let is = |c: &str, b: &str| {
        !c.is_empty()
            && l7r_base::spawn::output(
                std::process::Command::new("git")
                    .arg("-C")
                    .arg(&common)
                    .args(["merge-base", "--is-ancestor", c, b]),
            )
            .unwrap()
            .status
            .success()
    };
    let unknown = "0123456789abcdef0123456789abcdef01234567";
    let branches = [
        "refs/heads/staging",
        "refs/heads/trunk",
        "refs/heads/nothing",
    ];
    let commits = [base.as_str(), main.as_str(), unknown, ""];
    let asks: Vec<(&'static str, String)> = branches
        .iter()
        .flat_map(|b| commits.iter().map(|c| (*b, (*c).to_owned())))
        .collect();
    let gathered = staged::Ancestry::of(&common, &asks);
    let alone = staged::Ancestry::of(&common, &[]);
    for b in branches {
        for c in commits {
            assert_eq!(gathered.holds(c, b), is(c, b), "{b} {c}");
            assert_eq!(alone.holds(c, b), is(c, b), "{b} {c}");
        }
    }
    assert!(
        gathered.holds(&base, "refs/heads/staging") && !gathered.holds(&main, "refs/heads/staging")
    );
}

// RED FIRST (477 T136): the lane's `unmerged` entry (r339: develop's snapshot efa8ec9c88 not merge-clean with origin/main
// 7518ab69c0) was offered while the correctness tier's own taking of main stood open (r337, then r340) - a builder spent 13 minutes
// on it and was refused at hand-in, r340's merge 287c3263b3 having answered it. Passed over while any taking is open; offered once
// none is.
#[test]
fn an_unmerged_snapshot_waits_while_a_taking_of_main_is_open() {
    let (_dir, common, base, main) = clone("unmerged-behind-taking");
    let clone = common.parent().unwrap();
    let snap = commit_tree(clone, &format!("{base}^{{tree}}"), &[&base], "snapshot");
    let taking = main_entry("r337", &format!("main-{main}"), r#""a.txt""#, "x");
    let unmerged = format!(
        r#"{{"utc": "2026-11-29T12:00:00Z", "repair": "r339", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-{snap}-{main}", "why": "main", "units": ["a.txt"], "attempt": "x", "main": "{main}", "snapshot": "{snap}"}}"#
    );
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!("{taking}\n{unmerged}\n"),
    );
    let took = format!(
        r#"{{"utc": "2026-11-29T01:00:00Z", "event": "take-main", "main": "{main}", "conflict": ["a.txt"], "repair": "r337"}}"#
    );
    put(&common.join("l7r-lane/lane.jsonl"), &format!("{took}\n"));
    let o = offer(&common, &[]);
    assert_eq!(ids(&o.ready), ["r337"]);
    assert_eq!(
        o.passed
            .iter()
            .map(|(r, w)| (r.id.as_str(), w.as_str()))
            .collect::<Vec<_>>(),
        [(
            "r339",
            &*format!(
                "behind the correctness tier's taking of main {} (r337): its hand-in brings main onto staging, where this snapshot's merge closes or is met again",
                &main[..10]
            )
        )]
    );
    // the taking answered: the snapshot's own entry is offered
    put(
        &common.join("builder-pool.log"),
        r#"{"utc": "2026-11-29T02:00:00Z", "event": "done", "detail": "main r337", "commit": "fff", "repair_of": "r337"}
"#,
    );
    assert_eq!(ids(&offer(&common, &[]).ready), ["r339"]);
}

// RED FIRST (477 T426): r476 (2026-12-12 21:40, taking origin/main 3a105acb21: rust/gate/crates/lane/src/segment/active.rs) stood
// open beside r477 (21:44, taking main 2c16efbc98: the same file and one more), whose builder the correctness tier's runner owned -
// so r476 was offered and said `owed with no builder` at 22:10 while r477's hand-in was the merge that closed it. A taking whose
// conflicting files a later open taking's cover is closed; one the later does not cover, or whose later taking is answered, is read
// by its own rule.
#[test]
fn a_taking_a_later_open_taking_covers_is_closed() {
    let (_dir, common, _base, main) = clone("covered-taking");
    let clone = common.parent().unwrap();
    git(
        clone,
        &[
            &WHO[..],
            &["commit", "-q", "--allow-empty", "-m", "main moves on"],
        ]
        .concat(),
    );
    let later = sha(clone, "HEAD");
    let entries = |second_units: &str| {
        format!(
            "{}\n{}\n",
            main_entry(
                "r476",
                &format!("main-{main}"),
                r#""a.rs (added or deleted by one side)""#,
                "x"
            ),
            main_entry("r477", &format!("main-{later}"), second_units, "y")
        )
    };
    let took = |m: &str, r: &str| {
        format!(
            r#"{{"utc": "2026-11-29T01:00:00Z", "event": "take-main", "main": "{m}", "conflict": ["a.rs"], "repair": "{r}"}}"#
        )
    };
    put(
        &common.join("l7r-lane/lane.jsonl"),
        &format!("{}\n{}\n", took(&main, "r476"), took(&later, "r477")),
    );
    // the later taking names the same file (its conflict worded otherwise) and one more: the earlier is closed
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &entries(
            r#""a.rs (both sides changed the same words: `x`)", "b.md (added or deleted by one side)""#,
        ),
    );
    assert_eq!(ids(&open(&common)), ["r477"]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r477"]);
    // a later taking that does not name every file of the earlier's leaves both open
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &entries(r#""b.md (added or deleted by one side)""#),
    );
    assert_eq!(ids(&open(&common)), ["r476", "r477"]);
    // the later answered while staging still lacks the earlier's tip of main: the earlier is read by its own rule, open
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &entries(r#""a.rs (added or deleted by one side)""#),
    );
    assert_eq!(ids(&open(&common)), ["r477"]);
    put(
        &common.join("builder-pool.log"),
        r#"{"utc": "2026-11-29T02:00:00Z", "event": "done", "detail": "main r477", "commit": "fff", "repair_of": "r477"}
"#,
    );
    assert_eq!(ids(&open(&common)), ["r476"]);
}
