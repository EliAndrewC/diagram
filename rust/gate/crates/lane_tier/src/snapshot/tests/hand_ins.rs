// A red the hand-ins left behind a red merge of main: the bisection stops at the first red prefix, the merge that took main, and
// the snapshot's reds that prefix is not red in - the hand-ins' - are filed as their own repair, at `staging`'s tip; and where the
// merge's own repair was already handed in, nothing claims it was filed again.

use std::fmt::Write as _;

use super::*;

// The queue's `why` of the hand-ins' repair.
const HAND_INS: &str = karo_queue::builder_queue::repairs::staged::WHY_HAND_INS;
// The suite file whose hand-in the record places `make-only-hooks.sh`'s red on.
const SUITE: &str = "tests/hooks/test-make-only-hooks.sh";

// A make stand-in: a target red where the tree holds a file of its, its `HOOK TESTS FAILED: <suite>` line written (none where
// `quiet`, an output naming no unit).
struct Suites {
    by: Vec<(&'static str, &'static str, &'static str)>,
    quiet: bool,
}

impl Suites {
    fn run(&self, tree: &Path, target: &str, attempt: &Path) -> i32 {
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        let _ = writeln!(text, "ran {target}");
        let red: Vec<&str> = self
            .by
            .iter()
            .filter(|(f, t, _)| *t == named(target) && tree.join(f).exists())
            .map(|(_, _, s)| *s)
            .collect();
        for s in red.iter().filter(|_| !self.quiet) {
            let _ = writeln!(text, "HOOK TESTS FAILED: {s} (whole log kept: /x/{s}.log)");
        }
        std::fs::write(attempt, text).unwrap();
        if red.is_empty() {
            0
        } else {
            2
        }
    }
}

fn step_with(w: &World, m: &Suites) -> bool {
    step_while(w, m, &|| {})
}

// [`step_with`], `meanwhile` run once as the snapshot's first check starts: after it is cut, before its red is owed.
fn step_while(w: &World, m: &Suites, meanwhile: &dyn Fn()) -> bool {
    let checks = checks();
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    let ran = std::cell::Cell::new(false);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        if !ran.replace(true) {
            meanwhile();
        }
        m.run(tree, target, attempt)
    };
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap()
}

// Main (red in `karo-guard.sh`) merged into `staging` first, then a hand-in of each of `files`; the merge's sha and the hand-ins'.
fn merged_first(w: &World, files: &[&str]) -> (String, Vec<String>) {
    let side = w.root.with_file_name("merge");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    git(&side, &["checkout", "-q", "--detach", MAIN]);
    commit(&side, "m.txt", "main\n");
    let main = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", MAIN, &main]);
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    git(&side, &["merge", "-q", "--no-ff", "-m", "take main", &main]);
    let merge = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &merge]);
    let shas = files.iter().map(|f| w.hand_in(f)).collect();
    (merge, shas)
}

// The suites by file: main's `m.txt` red in `karo-guard.sh`, a hand-in's `bad` in `make-only-hooks.sh`.
fn suites(bad: &'static str) -> Suites {
    Suites {
        by: vec![
            ("m.txt", "hooks-test", "karo-guard.sh"),
            (bad, "hooks-test", "make-only-hooks.sh"),
        ],
        quiet: false,
    }
}

// `line` appended to the pool's log: a hand-in's `done` line.
fn done(w: &World, line: &Value) {
    let log = w.common.join(karo_text::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
}

fn entries(w: &World, why: &str) -> Vec<Value> {
    crate::repairs::read(&w.common)
        .into_iter()
        .filter(|e| e["why"] == why)
        .collect()
}

// The owed lines naming repair `id`.
fn said_of(w: &World, id: &str) -> Vec<String> {
    of(w, "owed")
        .iter()
        .filter(|l| l["repair"] == id)
        .map(|l| l["line"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_red_the_merge_s_prefix_lacks_is_the_hand_ins_own_repair_at_staging() {
    let w = World::new("check-hand-ins");
    let (merge, shas) = merged_first(&w, &["a.txt", SUITE]);
    done(
        &w,
        &serde_json::json!({"event": "done", "handed_in": true, "detail": "479 T15", "commit": shas[1],
            "utc": karo_gate_core::record::repo::utc_now()}),
    );
    assert!(step_with(&w, &suites(SUITE)));
    // the merge's own red
    let main = entries(&w, "main");
    assert_eq!(main.len(), 1, "{main:?}");
    assert_eq!(main[0]["batch"], format!("main-{merge}").as_str());
    // the hand-ins' red, the one the merge's prefix is not red in, its own repair
    let ours = entries(&w, HAND_INS);
    assert_eq!(ours.len(), 1, "{ours:?}");
    assert_eq!(
        ours[0]["units"],
        serde_json::json!(["hooks make-only-hooks.sh"])
    );
    assert_eq!(ours[0]["kind"], "integrate");
    assert_eq!(ours[0]["batch"], "check-1");
    let id = ours[0]["repair"].as_str().unwrap();
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    let entry = open.iter().find(|r| r.id == id).unwrap();
    assert_eq!(entry.key, "main");
    assert!(entry.read().contains("check-1.log"), "{}", entry.read());
    let said = said_of(&w, id);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("hooks make-only-hooks.sh"), "{}", said[0]);
    assert!(said[0].contains("staging's tip"), "{}", said[0]);
    let placed = format!("placed on 479 T15 ({})", &shas[1][..10]);
    assert!(said[0].contains(&placed), "{}", said[0]);
    // no snapshot is run while it stands on the tip, where it was asked
    w.hand_in("c.txt");
    assert!(!step_with(&w, &suites(SUITE)));
    assert_eq!(of(&w, "snapshot").len(), 1);
    // where it was not, the next snapshot's same red joins it: no second entry
    unasked(&w);
    w.hand_in("d.txt");
    assert!(step_with(&w, &suites(SUITE)));
    assert_eq!(entries(&w, HAND_INS).len(), 1);
    let last = of(&w, "owed").pop().unwrap();
    assert_eq!(last["info"], true, "{last}");
    assert!(last["line"].as_str().unwrap().contains(id), "{last}");
}

// The hand-ins' repair is handed in on `staging` after a later snapshot was cut and before its same red is owed: the red joins that
// repair, as develop's red joins develop's.
#[test]
fn a_red_whose_hand_ins_repair_was_handed_in_since_the_snapshot_joins_it() {
    let w = World::new("check-hand-ins-since");
    merged_first(&w, &["a.txt", SUITE]);
    assert!(step_with(&w, &suites(SUITE)));
    let id = entries(&w, HAND_INS)[0]["repair"].clone();
    w.hand_in("c.txt");
    let meanwhile = || {
        done(
            &w,
            &serde_json::json!({"event": "done", "tree": "/x/b4", "detail": "main", "commit": w.hand_in("d.txt"),
                "repair_of": id, "utc": karo_gate_core::record::repo::utc_now()}),
        );
    };
    assert!(step_while(&w, &suites(SUITE), &meanwhile));
    let ours = entries(&w, HAND_INS);
    assert_eq!(ours.len(), 1, "{ours:?}");
    let owed = of(&w, "owed");
    let joined = owed
        .iter()
        .filter(|l| l["id"] == "check-2" && l["repair"] == id);
    assert_eq!(joined.map(|l| &l["info"]).collect::<Vec<_>>(), [true]);
    // main's own red, which that repair does not mend, stands on its one entry
    assert_eq!(entries(&w, "main").len(), 1);
    assert_eq!(
        owed.last().unwrap()["repair"],
        entries(&w, "main")[0]["repair"]
    );
}

#[test]
fn a_red_two_hand_ins_could_hold_names_both() {
    let w = World::new("check-hand-ins-two");
    // both hand-ins touch the suite's file: the record names each as a candidate
    let (_, shas) = merged_first(&w, &[SUITE, "x.txt"]);
    let side = w.root.with_file_name("hand");
    commit(&side, SUITE, "again\n");
    let again = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &again]);
    assert!(step_with(&w, &suites(SUITE)));
    let ours = entries(&w, HAND_INS);
    assert_eq!(ours.len(), 1, "{ours:?}");
    let said = said_of(&w, ours[0]["repair"].as_str().unwrap());
    let both = format!("placed on {}, {}", &shas[0][..10], &again[..10]);
    assert!(said[0].contains(&both), "{}", said[0]);
}

// The merge `merge`'s repair `r1`, filed, and handed in as `commit`.
fn handed_in(w: &World, merge: &str, commit: &str) {
    let first = format!(
        r#"{{"utc": "2026-12-07T08:51:45Z", "repair": "r1", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-{merge}", "why": "main", "units": ["hooks-test"], "attempt": "/a/check-0.log"}}"#
    );
    let file = crate::repairs::path(&w.common);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, format!("{first}\n")).unwrap();
    done(
        w,
        &serde_json::json!({"event": "done", "tree": "/x/b4", "detail": "main r1", "commit": commit,
            "repair_of": "r1", "utc": "2026-12-07T09:19:09Z"}),
    );
}

// The merge's repair `r1` not in the snapshot's chain after the merge: main's red is filed onto `r1` (filed once), and the
// hand-ins' entry holds only the red the merge's prefix lacks.
fn main_red_filed_again(w: &World, hand_ins: &[&str]) {
    assert!(step_with(w, &suites("bad.txt")));
    let said: Vec<String> = of(w, "owed")
        .iter()
        .map(|l| l["line"].as_str().unwrap().to_owned())
        .collect();
    assert!(
        said.iter()
            .any(|s| s.contains("filed as integrate repair r1")),
        "{said:?}"
    );
    assert!(
        said.iter().all(|s| !s.contains("was handed in")),
        "{said:?}"
    );
    let ours = entries(w, HAND_INS);
    let units: Vec<&Value> = ours.iter().map(|e| &e["units"]).collect();
    let want = serde_json::json!(hand_ins);
    assert!(units.iter().all(|u| **u == want), "{ours:?}");
}

#[test]
fn a_red_merge_whose_repair_was_handed_in_files_the_whole_red_onto_the_hand_ins() {
    let w = World::new("check-hand-ins-answered");
    let (merge, shas) = merged_first(&w, &["a.txt", "bad.txt"]);
    // handed in before this snapshot was cut: its commit is on the chain after the merge
    handed_in(&w, &merge, &shas[0]);
    assert!(step_with(&w, &suites("bad.txt")));
    // no line says the answered r1 was filed again
    for l in of(&w, "owed") {
        let said = l["line"].as_str().unwrap();
        assert!(!said.contains("filed as integrate repair r1"), "{said}");
    }
    // the whole red is the hand-ins' repair, open and offered
    let ours = entries(&w, HAND_INS);
    assert_eq!(ours.len(), 1, "{ours:?}");
    assert_eq!(
        ours[0]["units"],
        serde_json::json!(["hooks karo-guard.sh", "hooks make-only-hooks.sh"])
    );
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert!(open.iter().any(|r| r.why == HAND_INS), "{open:?}");
    let said = of(&w, "owed").pop().unwrap();
    let said = said["line"].as_str().unwrap();
    assert!(said.contains("repair r1 was handed in"), "{said}");
}

#[test]
fn a_repair_handed_in_after_the_snapshot_was_cut_does_not_answer_its_merge() {
    // the done line's commit is in no chain: the repair came after this snapshot was cut
    let w = World::new("check-hand-ins-later");
    let (merge, _) = merged_first(&w, &["a.txt", "bad.txt"]);
    handed_in(&w, &merge, &"f".repeat(40));
    main_red_filed_again(&w, &["hooks make-only-hooks.sh"]);
}

#[test]
fn a_merge_last_in_the_chain_is_never_answered() {
    // the merge is the snapshot's last change (`whole`), so no hand-in after it holds its repair
    let w = World::new("check-hand-ins-whole");
    let (merge, _) = merged_first(&w, &[]);
    handed_in(&w, &merge, &merge);
    main_red_filed_again(&w, &[]);
}

#[test]
fn an_output_naming_no_unit_is_read_by_its_red_targets() {
    let w = World::new("check-hand-ins-targets");
    merged_first(&w, &["a.txt", "bad.txt"]);
    let m = Suites {
        by: vec![
            ("m.txt", "hooks-test", "karo-guard.sh"),
            ("bad.txt", "rust-test", "-"),
        ],
        quiet: true,
    };
    assert!(step_with(&w, &m));
    let ours = entries(&w, HAND_INS);
    assert_eq!(ours.len(), 1, "{ours:?}");
    assert_eq!(ours[0]["units"], serde_json::json!(["rust-test"]));
}

#[test]
fn a_red_merge_s_prefix_red_in_all_the_snapshot_is_main_s_alone() {
    let w = World::new("check-hand-ins-none");
    merged_first(&w, &["a.txt"]);
    assert!(step_with(&w, &suites("bad.txt")));
    assert_eq!(entries(&w, "main").len(), 1);
    assert!(entries(&w, HAND_INS).is_empty());
}
