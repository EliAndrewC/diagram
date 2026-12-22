// A RED AT THE DEVELOP-TO-MAIN TIER UNDER A SNAPSHOT end to end (feature 464 T02; 461 plan D22's reds), the two tests 491's plan D4 keeps
// on real git: a red only in what one pass fixes waits for ONE fix-up on the candidate's ref and the batch lands whole, then a
// fix-up red only in its own file is dropped and the candidate formed again (491 T11); a placed red holds its change out of the candidate, fixed on top and never reverted (477 T644: develop holds it), `staging` keeping its code - and,
// in the same world, a bisection, the batch's ends that eject nothing and the step's forming on a main in conflict (491 T11). Every other
// decision is a unit test's: `snapshot/red/step`, `snapshot/red/bisect`, `snapshot/red/tests`, `snapshot/out/step`, `snapshot/tests`.

use super::*;
use l7r_base::builder_pool::{self, Started, Tree};

// The landing and the gate (`make done`) red while the tree holds any path the common directory's `bad` file names - red in a unit,
// a failing test in a file no change holds, so placed on no change and bisected (a red that names no unit is not, 499 T34).
pub(super) const BAD: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/bad\" ]; then for p in $$(cat \"$$c/bad\"); do if [ -f \"$$p\" ]; then echo \"bad: $$p\"; echo \"thread 'bad' panicked at gate/bad/src/lib.rs:1:1:\"; exit 1; fi; done; fi\n";

// T120's stand-in cover step (`tests/fixup.rs`'s): red with the `gap` file's text while the tree holds no `fixed.txt`.
const GAP: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; exit 1; fi\n";

// While the common directory holds `own`: `g.txt` red in its coverage until `mend.txt` stands beside it, then `mend.txt` itself, the one
// file the fix-up adds (461 T156).
const OWN: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/own\" ] && [ -f g.txt ]; then f=g.txt; if [ -f mend.txt ]; then f=mend.txt; fi; echo \"$$f - lines no test reaches: 3\"; exit 1; fi\n";

// A `make done` the tree's gate lock refused, once (464 T88): the common directory's `busy` file printed and removed.
const BUSY: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/busy\" ]; then cat \"$$c/busy\"; rm \"$$c/busy\"; exit 1; fi\n";

// The re-check's stand-in (465 T20): green where the tree holds `lib/two/fixed.rs`, the fix a later hand-in carries.
const RECHECK: &str = "rust-recheck:\n\t@test -f lib/two/fixed.rs\n";

// A staged world whose landing and gate read the stand-ins above, on `origin/main` before `staging` and `develop` are made there.
fn bad_world(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", &format!("land:\n{BAD}{GAP}{OWN}"));
    let makefile = format!("{makefile}done:\n{BUSY}{BAD}{OWN}{RECHECK}");
    put(&w.clone, "Makefile", &makefile);
    git(&w.clone, &["commit", "-qam", "the bad paths' stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w
}

fn of(w: &World, event: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == event)
        .collect()
}

fn tip(w: &World, name: &str) -> String {
    git(&w.clone, &["rev-parse", name])
}

fn ancestor(w: &World, old: &str, new: &str) -> bool {
    l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&w.clone)
            .args(["merge-base", "--is-ancestor", old, new]),
    )
    .unwrap()
    .status
    .success()
}

fn tree_holds(w: &World, rev: &str, path: &str) -> bool {
    git(&w.clone, &["ls-tree", "--name-only", "-r", rev])
        .lines()
        .any(|p| p == path)
}

#[test]
fn a_red_only_in_what_one_pass_fixes_waits_for_one_fix_up_on_the_candidate_and_the_batch_lands_whole(
) {
    let w = bad_world("lane-snapshot-fixup");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    let b = open(&w);
    assert_eq!(b.state.to_string(), "awaiting its fix-up");
    // the fix-up's tree starts at the candidate: develop's snapshot, its ref
    let name = "refs/l7r/batch/lane-1";
    assert_eq!(tip(&w, name), two);
    let owed = of(&w, "owed")[0]["line"].as_str().unwrap().to_owned();
    assert!(
        owed.contains("KIND=fixup") && owed.contains("REPAIR=r1"),
        "{owed}"
    );
    // its one commit on the ref is the batch's next attempt
    let tree = w.dir.path().join("fix-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    put(&tree, "fixed.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    git(
        &w.clone,
        &["update-ref", name, &git(&tree, &["rev-parse", "HEAD"])],
    );
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(landed[0]["ejected"], json!([]));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert!(of(&w, "eject").is_empty());
    assert!(w.holds_main("refs/heads/staging"));
    a_fix_up_red_only_in_its_own_file_is_dropped_and_the_candidate_formed_again(&w, &l);
}

// The same world's next batch (491 T11): a fix-up red only in its own file (461 T156) is dropped and the candidate formed again at the
// snapshot without it, the batch's ref deleted, so the red that asked it ejects its change and the rest lands.
fn a_fix_up_red_only_in_its_own_file_is_dropped_and_the_candidate_formed_again(
    w: &World,
    l: &Lane,
) {
    level(w);
    let bad = w.on_develop("T03", "g.txt", "g\n");
    let good = w.on_develop("T04", "h.txt", "h\n");
    std::fs::write(w.common.join("own"), "").unwrap();
    assert_eq!(step(l), Ok(true));
    let name = "refs/l7r/batch/lane-2";
    assert_eq!(tip(w, name), good);
    let tree = w.dir.path().join("fix-lane-2");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    put(&tree, "mend.txt", "mend\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", name, &fix]);
    assert_eq!(step(l), Ok(true));
    let dropped = of(w, "fixed").pop().unwrap();
    assert_eq!(
        (&dropped["commit"], &dropped["own"]),
        (&json!(fix), &json!(["mend.txt cover-run"]))
    );
    assert_eq!(of(w, "eject").pop().unwrap()["change"], json!(bad));
    assert_eq!(of(w, "landed").pop().unwrap()["landed"], json!([good]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(w, "origin/main", "mend.txt"));
    assert!(!tree_holds(w, "origin/main", "g.txt"));
}

#[test]
fn a_placed_red_holds_its_change_out_fixed_on_top_and_staging_keeps_it() {
    let w = bad_world("lane-snapshot-placed");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "lib/two/x.rs", "x\n");
    // a hand-in that reached staging after the snapshot: it stays there through the revert
    let staging_only = {
        let develop = tip(&w, "refs/heads/develop");
        let s = w.on_develop("T03", "c.txt", "c\n");
        git(&w.clone, &["update-ref", "refs/heads/develop", &develop]);
        s
    };
    std::fs::write(w.common.join("phase-T02"), super::super::PHASE).unwrap();
    // a builder's tree started on develop's tip, which holds the change
    let other = w.dir.path().join("pool-t09");
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: other.clone(),
        feature: "461".to_owned(),
        tasks: vec!["T09".to_owned()],
        since: "2026-11-29T00:00:00Z".to_owned(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let start = Started {
        start: "develop".to_owned(),
        base: two.clone(),
    };
    builder_pool::set_started(&w.common, &other, &start).unwrap();
    let staging_before = tip(&w, "refs/heads/staging");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1);
    assert_eq!(ejects[0]["change"], json!(two));
    // 477 T644: develop holds the change, so nothing is reverted on staging or the candidate - it is held out of the candidate and
    // fixed on top by its integrate repair
    assert_eq!(ejects[0]["why"], "red");
    assert!(of(&w, "revert").is_empty());
    assert_eq!(of(&w, "held-out")[0]["held"], json!([two]));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["why"], "on-top");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one]));
    assert_eq!(landed[0]["ejected"], json!([two]));
    assert_eq!(w.origin_holds("a.txt"), "a");
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(&w, "origin/main", "lib/two/x.rs"));
    // staging moved forward only, the change's code still on it for the fix on top
    let staging = tip(&w, "refs/heads/staging");
    assert!(ancestor(&w, &staging_before, &staging));
    assert!(tree_holds(&w, &staging, "lib/two/x.rs"));
    assert!(tree_holds(&w, &staging, "c.txt"));
    assert!(ancestor(&w, &staging_only, &staging));
    // built on refused: an older batch's line at an ejection (none is written since 477 T644), answered at that tree's hand-in
    let pool = || log::lines_of(&w.common.join(l7r_base::names::POOL_LOG));
    let refused = |at: &str| -> Vec<Value> {
        pool()
            .into_iter()
            .filter(|x| x["event"] == "built-on-refused" && x["at"] == at)
            .collect()
    };
    assert!(refused("eject").is_empty());
    let old = json!({"utc": "2026-11-29T00:30:00Z", "event": "built-on-refused", "at": "eject", "tree": other,
                     "detail": "461 T09", "base": two, "change": two, "batch": "lane-0"});
    let done = json!({"utc": "2026-11-29T01:00:00Z", "event": "done", "handed_in": true, "base": "start", "tree": other,
                      "detail": "461 T09", "commit": one});
    let log = w.common.join(l7r_base::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, format!("{text}{old}\n{done}\n")).unwrap();
    step(&l).unwrap();
    step(&l).unwrap();
    let at_hand_in = refused("hand-in");
    assert_eq!(at_hand_in.len(), 1);
    assert_eq!(at_hand_in[0]["commit"], json!(one));
    develop_s_own_commits_reach_main(&w, &l);
    a_prefix_refused_is_gated_alone_and_the_red_past_it_ejected(&w, &l);
    the_batch_s_other_ends(&w, &l);
    a_main_in_conflict_is_waited_on_or_filed_once(&w, &l);
}

// `develop` and `staging` put back at `origin/main` as fetched.
fn level(w: &World) {
    git(&w.clone, &["fetch", "-q", "origin"]);
    for b in ["refs/heads/staging", "refs/heads/develop"] {
        git(&w.clone, &["update-ref", b, "origin/main"]);
    }
}

// A BISECTION END TO END (491 T11): a red no change is placed on searched by prefix. A prefix whose first pass refuses a spec row a later
// commit of the chain fixed (465 T16) and a GM question a later one settled (468 T118) is brought again and gated alone, never pushed. That
// gate refused by the tree's lock, no live gate holding it, stops the runner with the batch open and nothing ejected, and its next start
// goes on (464 T88). The green prefix past it is pushed at once; the bad change is ejected as a placed one is.
fn a_prefix_refused_is_gated_alone_and_the_red_past_it_ejected(w: &World, l: &Lane) {
    const PART: &str = "specs/461-x/archive/refuse.md";
    const ROWS: &str = "specs/461-x/gm-review.jsonl";
    let rows = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  push-checks: /specs/461-x/archive/refuse.md:3: task id T01 is taken (030-T01-T01.md:3)\n  push-checks: sync-with-main: a question for the GM in this push is still owed escalation-check (above)\n";
    let question = |status: &str| {
        let q = json!({"kind": "question", "question": "Talk first?", "status": status});
        format!("{q}\n")
    };
    level(w);
    let four = w.on_develop_all("T04", &[("p.txt", "p\n"), (ROWS, &question("owed"))]);
    w.filing(PART, rows);
    w.removed_on_develop(PART);
    w.filing(ROWS, &question("kept"));
    let five = w.on_develop("T05", "q.txt", "q\n");
    std::fs::write(w.common.join("bad"), "q.txt\n").unwrap();
    let refused = format!("{}\n", l7r_gate_lane_batch::run::gate_lock::GATE_REFUSED);
    std::fs::write(w.common.join("busy"), refused).unwrap();
    let ejects = of(w, "eject").len();
    let stopped = step(l).unwrap_err();
    assert!(stopped.contains("gate lock at attempt"), "{stopped}");
    assert_eq!(of(w, "eject").len(), ejects);
    let b = open(w);
    resume(l, &b, &b.changes).unwrap();
    let b = log::batches(&w.lane()).pop().unwrap();
    let of =
        |event: &str| -> Vec<&Value> { b.lines.iter().filter(|x| x["event"] == event).collect() };
    let gated: Vec<(&Value, &Value)> = of("run")
        .into_iter()
        .filter(|x| x["gate"] == "done")
        .map(|x| (&x["k"], &x["code"]))
        .collect();
    // the prefix of four past the green one pushed holds a filing alone: no hand-in to land, so gated alone too
    let (two, last, refused, green) = (json!(2), json!(4), json!(2), json!(0));
    assert_eq!(gated, [(&two, &refused), (&two, &green), (&last, &green)]);
    assert_eq!(of("landed")[0]["landed"], json!([four]));
    assert_eq!(of("landed")[0]["ejected"], json!([five]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(tree_holds(w, "origin/main", "p.txt"));
    assert!(!tree_holds(w, "origin/main", "q.txt"));
    std::fs::remove_file(w.common.join("bad")).unwrap();
}

// Two ends that eject nothing: a green gate whose push fails twice is ONE `integrate` entry (464 T02), and a placed red `staging`'s tip no
// longer has is dropped by its re-check there, the step quiet after it until `develop` moves (465 T20).
fn the_batch_s_other_ends(w: &World, l: &Lane) {
    level(w);
    let ejects = of(w, "eject").len();
    w.on_develop("T06", "r.txt", "r\n");
    std::fs::write(w.common.join("push-fail"), "").unwrap();
    assert_eq!(step(l), Ok(true));
    std::fs::remove_file(w.common.join("push-fail")).unwrap();
    assert_eq!(repairs::read(&w.common).last().unwrap()["why"], "push");
    level(w);
    let red = concat!(
        r#"{"ev":"Phase","src":"rust","step":"test","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two"]}"#,
        "\n"
    );
    let seven = w.on_develop("T07", "lib/two/y.rs", "y\n");
    std::fs::write(w.common.join("phase-T07"), red).unwrap();
    let fixed = w.on_develop("T01", "lib/two/fixed.rs", "fixed\n");
    git(&w.clone, &["update-ref", "refs/heads/develop", &seven]);
    assert_eq!(step(l), Ok(true));
    let again = of(w, "recheck").pop().unwrap();
    assert_eq!(
        (&again["staging"], &again["code"]),
        (&json!(fixed), &json!(0))
    );
    assert!(
        w.owed().pop().unwrap().contains("repair dropped"),
        "{:?}",
        w.owed()
    );
    assert_eq!(of(w, "eject").len(), ejects);
    assert_eq!(step(l), Ok(false));
    std::fs::remove_file(w.common.join("phase-T07")).unwrap();
}

// THE STEP'S FORMING on a main `develop` does not merge clean with: while `staging` holds the taken main no batch forms (468 T136); where no
// taking is made or open, one `integrate` entry names both tips and the files in conflict, and the next step waits (464 T11).
fn a_main_in_conflict_is_waited_on_or_filed_once(w: &World, l: &Lane) {
    level(w);
    let d = w.on_develop("T03", "s.txt", "s\n");
    let side = w.dir.path().join("direct");
    let at = side.to_string_lossy().into_owned();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    put(&side, "s.txt", "main's own\n");
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", "main writes s.txt too"]);
    git(&side, &["push", "-q", "origin", "HEAD:main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let tree = format!("{d}^{{tree}}");
    let taken = git(
        &w.clone,
        &[
            "commit-tree",
            &tree,
            "-p",
            &d,
            "-p",
            "origin/main",
            "-m",
            "take main",
        ],
    );
    git(&w.clone, &["update-ref", "refs/heads/staging", &taken]);
    let filed = repairs::read(&w.common).len();
    // both declines are read as standing for that main by the critical slot and the status line (497 T31)
    let main = tip(w, "origin/main");
    let stands = || {
        let lane = w.lane();
        l7r_lane::lane_log::promotion::declined_for(&w.common, lane.iter().rev(), &main)
    };
    assert_eq!(step(l), Ok(false));
    assert!(stands());
    let why = w.lane().pop().unwrap()["why"].clone();
    assert!(
        why.as_str()
            .unwrap()
            .starts_with("a taking of origin/main "),
        "{why}"
    );
    assert_eq!(repairs::read(&w.common).len(), filed);
    git(&w.clone, &["update-ref", "refs/heads/staging", &d]);
    assert_eq!(step(l), Ok(true));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), filed + 1);
    let e = entries.last().unwrap();
    assert_eq!(
        (&e["why"], &e["units"]),
        (&json!("main"), &json!(["s.txt"]))
    );
    assert_eq!(e["main"], json!(tip(w, "origin/main")));
    assert_eq!(e["snapshot"], json!(d));
    assert_eq!(step(l), Ok(false));
    assert!(stands());
    assert_eq!(repairs::read(&w.common).len(), filed + 1);
}

// The kept test's second half (491 T05): `develop` ahead of main with no hand-in - a filing the tier ran is fast-forwarded onto main,
// then engine code is gated and lands alone, each with the mirror refreshed from the coordinator's tree (464 T159, T163, 463 T052).
fn develop_s_own_commits_reach_main(w: &World, l: &Lane) {
    let script = "#!/bin/sh\npwd -P > \"$(git rev-parse --git-common-dir)/mirrored-in\"\n";
    put(&w.clone, "scripts/sync-with-main.sh", script);
    let at = w.clone.join("scripts/sync-with-main.sh");
    std::fs::set_permissions(&at, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let main = tip(w, "origin/main");
    for b in ["refs/heads/staging", "refs/heads/develop"] {
        git(&w.clone, &["update-ref", b, &main]);
    }
    let filed = w.filing("specs/464-z/plan.md", "# plan\n");
    w.tier_moved(&filed, &filed, false);
    assert_eq!(step(l), Ok(true), "{:?}", w.owed());
    assert_eq!(tip(w, "origin/main"), filed);
    assert_eq!(of(w, "landed").pop().unwrap()["mirror"], true);
    assert_eq!(super::mirrored_in(w), w.clone.canonicalize().unwrap());
    let code = w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    assert_eq!(step(l), Ok(true), "{:?}", w.owed());
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert_eq!(tip(w, "origin/main"), code);
    let b = log::batches(&w.lane()).pop().unwrap();
    assert!(!b.open(), "{:?}", b.lines);
    assert_eq!(
        b.lines[0][l7r_gate_lane_base::lines::REVIEW_ONLY],
        json!([code])
    );
    let run = b.lines.iter().find(|x| x["event"] == "run").unwrap();
    assert_eq!((&run["gate"], &run["code"]), (&json!("done"), &json!(0)));
    assert!(w.holds_main("refs/heads/staging"));
    // main holds `develop` now: nothing more to do
    assert_eq!(step(l), Ok(false));
}
