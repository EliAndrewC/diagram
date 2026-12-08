//! A TICK HELD FOR ORDERING HOLDS BACK ONLY ITS OWN CHANGES (feature 468 T164; batch lane-170 at 04:05Z on 2026-12-05): a first-pass
//! row refusing a task's tick while the round arbiter's tooling fix is open (feature 379's ordering guard) is no change's red. The
//! snapshot batch holds out the changes it names and those built on them - a later change whose pick stops without them - and lands
//! every other change in the same run: nothing ejected, no repair filed, the held changes still on `staging` for the next snapshot.

use super::*;

/// Lane-170's row (`l7r-lane/attempts/lane-170-1.log`), its tasks the world's: T02's tick waiting on an arbiter fix not yet on main.
const ORDERING: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  T02: tick: refused - the round arbiter's tooling fix is open - make it, with its test, in this feature before going on (feature 379):
        ask:tier-461-T02-stuck: In the lane's correctness tier: eject no staging change for a red develop shows alone.
      made:     make arbiter-fix-done ID=\"<trigger>\" NOTE=\"<what was built>\" TEST=<its test under tests/> F=<feature> TICK=<the task>
make: *** [Makefile:662: land] Error 2
";

fn lines_of(w: &World, event: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == event)
        .collect()
}

fn on_main(w: &World, rel: &str) -> bool {
    git(&w.clone, &["fetch", "-q", "origin"]);
    git(&w.clone, &["ls-tree", "--name-only", "-r", "origin/main"])
        .lines()
        .any(|f| f == rel)
}

#[test]
fn a_tick_held_for_an_open_arbiter_fix_holds_out_its_change_and_those_built_on_it_and_the_rest_lands_in_the_same_run(
) {
    let w = world("lane-snapshot-held-out");
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = w.on_develop("T02", "f/T02.txt", "2\n");
    // T03 is built on T02: it edits the file T02 made
    let three = w.on_develop("T03", "f/T02.txt", "2 and 3\n");
    let four = w.on_develop("T04", "f/T04.txt", "4\n");
    std::fs::write(w.common.join("refuse-T02"), ORDERING).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // nothing ejected and no repair filed: the hold is no change's red
    assert!(lines_of(&w, "eject").is_empty(), "{:?}", w.lane());
    assert!(repairs::read(&w.common).is_empty());
    // T01 and T04 landed in the batch's one run, after T02 and T03 in the chain notwithstanding
    let landed = lines_of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["landed"], json!([one, four]));
    assert!(on_main(&w, "f/T01.txt") && on_main(&w, "f/T04.txt"));
    assert!(!on_main(&w, "f/T02.txt"));
    assert!(w
        .origin_holds("specs/461-x/tasks.md")
        .contains("- [x] T01 one\n- [ ] T02 two\n- [ ] T03 three\n- [x] T04 four\n"));
    // the held-out line names T02 and T03, built on it
    let out = lines_of(&w, "held-out");
    assert_eq!(out.len(), 1, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([two]));
    assert_eq!(out[0]["built_on"], json!([three]));
    // staging keeps the held code with main taken into it, and the held changes' done refs stand for the next snapshot
    assert!(w.holds_main("refs/heads/staging"));
    assert_eq!(
        git(&w.clone, &["show", "refs/heads/staging:f/T02.txt"]),
        "2 and 3"
    );
    for t in ["T02", "T03"] {
        assert!(!git(
            &w.clone,
            &[
                "rev-parse",
                "-q",
                "--verify",
                &format!("refs/l7r/done/461-{t}")
            ]
        )
        .is_empty());
    }
    // ONE owed line names the held changes, the one built on them and the row
    let said: Vec<String> = w
        .owed()
        .into_iter()
        .filter(|x| x.contains("held out"))
        .collect();
    assert_eq!(said.len(), 1, "{:?}", w.owed());
    assert!(said[0].contains("461 T02 T03 held out"), "{said:?}");
    assert!(said[0].contains("tooling fix is open"), "{said:?}");
    // the arbiter fix made, the next snapshot lands the two held changes
    std::fs::remove_file(w.common.join("refuse-T02")).unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(git(&w.clone, &["show", "origin/main:f/T02.txt"]), "2 and 3");
    assert!(lines_of(&w, "eject").is_empty());
}

/// Two ordering holds met one after the other in one run: the second holds its change out beside the first's, and the rest lands.
#[test]
fn a_second_ordering_hold_in_the_same_run_holds_its_change_out_beside_the_first_s() {
    let w = world("lane-snapshot-held-out-twice");
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = w.on_develop("T02", "f/T02.txt", "2\n");
    let four = w.on_develop("T04", "f/T04.txt", "4\n");
    std::fs::write(w.common.join("refuse-T02"), ORDERING).unwrap();
    std::fs::write(
        w.common.join("refuse-T04"),
        ORDERING.replace("  T02: tick", "  T04: tick"),
    )
    .unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(lines_of(&w, "eject").is_empty(), "{:?}", w.lane());
    let landed = lines_of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["landed"], json!([one]));
    let out = lines_of(&w, "held-out");
    assert_eq!(out.len(), 2, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([two]));
    assert_eq!(out[1]["held"], json!([four]));
    let said: Vec<String> = w
        .owed()
        .into_iter()
        .filter(|x| x.contains("held out"))
        .collect();
    assert_eq!(said.len(), 1, "{:?}", w.owed());
    assert!(said[0].contains("461 T02 T04 held out"), "{said:?}");
}

/// A RED AFTER A HOLD-OUT IS BISECTED OVER THE PICKED COMMITS (468 T170): the candidate a hold-out formed again holds cherry-picked
/// copies of the batch's changes, whose shas no hand-in names, so the bisection read every prefix as holding no change and ended on
/// the bad change's copy as a commit it cannot eject. Each copy is read as the change it was picked from: the bad change is ejected,
/// the green prefix lands and the rest runs on.
#[test]
fn a_red_after_a_hold_out_is_bisected_over_the_picked_commits_and_ejects_its_change() {
    let w = world("lane-snapshot-held-out-red");
    // red while the tree holds a `bad` path - in the landing after its refusals (so the hold is met first) and in a prefix's gate
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let red = "\t@if [ -f \"$$(git rev-parse --git-common-dir)/red\" ]";
    let bad = super::red::BAD;
    let makefile = makefile.replacen(red, &format!("{bad}{red}"), 1);
    put(&w.clone, "Makefile", &format!("{makefile}done:\n{bad}"));
    git(&w.clone, &["commit", "-qam", "the bad paths' stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = w.on_develop("T02", "f/T02.txt", "2\n");
    let four = w.on_develop("T04", "f/T04.txt", "4\n");
    let five = w.on_develop("T05", "f/T05.txt", "5\n");
    std::fs::write(w.common.join("refuse-T02"), ORDERING).unwrap();
    std::fs::write(w.common.join("bad"), "f/T04.txt\n").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        lines_of(&w, "held-out")[0]["held"],
        json!([two]),
        "{:?}",
        w.lane()
    );
    // the bad change is ejected by its own hand-in's sha, never read as a commit the tier cannot eject
    let said = w.owed().join("\n");
    assert!(!said.contains("which it cannot eject"), "{said}");
    let landed = lines_of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["ejected"], json!([four]), "{said}");
    assert_eq!(landed[0]["landed"], json!([one, five]), "{said}");
    assert!(on_main(&w, "f/T01.txt") && on_main(&w, "f/T05.txt"));
    assert!(!on_main(&w, "f/T02.txt") && !on_main(&w, "f/T04.txt"));
    // the held-out line pairs each picked copy with the change it was picked from
    let picked = &lines_of(&w, "held-out")[0]["picked"];
    assert!(picked
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p[0] == json!(four)));
}

/// 461's round-arbiter fix `ask:x` open on main, made and pending (`arbiter-fix-landing.json`) on `task` of `feature` at `commit`.
fn pending_fix(w: &World, feature: &str, task: &str, commit: &str) {
    put(
        &w.clone,
        "specs/461-x/arbiter.jsonl",
        &format!(
            "{}\n",
            json!({"trigger": "ask:x", "fix": "open", "tooling_fix": "the fix"})
        ),
    );
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "461's ruling"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let entry = json!([{"trigger": "ask:x", "feature": feature, "task": task, "home": "461-x", "note": "n", "test": "t", "commit": commit}]);
    std::fs::write(w.common.join("arbiter-fix-landing.json"), entry.to_string()).unwrap();
}

/// A TICK A FIX PENDING ELSEWHERE HOLDS IS HELD BEFORE THE GATE (477 T196; lane-327 at 14:30Z on 2026-12-08 ran 3.5 minutes to have
/// 484 T25-T27 and T29 refused for `ask:r376-t24-unrevertable`, made and pending on 477 T187, which its snapshot lacked): 461's
/// changes are held out with no first pass asked, the hold naming the task the fix is pending on, and stay on `staging`.
#[test]
fn a_change_whose_tick_waits_on_a_fix_pending_on_a_task_outside_the_batch_is_held_before_the_gate()
{
    let w = world("lane-snapshot-held-pending");
    pending_fix(
        &w,
        "462-y",
        "T01",
        "0123456789abcdef0123456789abcdef01234567",
    );
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = w.on_develop("T02", "f/T02.txt", "2\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(!w.common.join("first-passes").exists(), "{:?}", w.lane());
    assert!(lines_of(&w, "run").is_empty(), "{:?}", w.lane());
    assert!(lines_of(&w, "eject").is_empty(), "{:?}", w.lane());
    let landed = lines_of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["landed"], json!([]));
    assert_eq!(landed[0]["hold"]["held"], json!([one, two]));
    let rows = landed[0]["hold"]["rows"].to_string();
    assert!(
        rows.contains("ask:x") && rows.contains("462-y T01 (0123456789)"),
        "{rows}"
    );
    assert!(!on_main(&w, "f/T01.txt"));
}

/// A CHANGE ALREADY TICKED IS NOT HELD FOR A FIX PENDING ELSEWHERE (477 T210, the tier review of lane-331's f404): a change promoted
/// and ticked on develop (477 T198) ticks nothing at its landing - the first pass drops its ticked tasks (461 T254) - so a fix
/// pending on a task outside the batch holds back only the change still to tick, and the ticked one lands past it.
#[test]
fn a_promoted_and_ticked_change_lands_past_a_fix_pending_on_a_task_outside_the_batch() {
    let w = world("lane-snapshot-held-pending-ticked");
    pending_fix(
        &w,
        "462-y",
        "T01",
        "0123456789abcdef0123456789abcdef01234567",
    );
    w.staged();
    let ticked = "- [x] T01 one\n- [ ] T02 two\n- [ ] T03 three\n- [ ] T04 four\n- [ ] T05 five\n- [ ] T06 six\n- [ ] T07 seven\n";
    let one = w.on_develop_all(
        "T01",
        &[("f/T01.txt", "1\n"), ("specs/461-x/tasks.md", ticked)],
    );
    let two = w.on_develop("T02", "f/T02.txt", "2\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let landed = lines_of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["landed"], json!([one]), "{:?}", w.lane());
    let out = lines_of(&w, "held-out");
    assert_eq!(out.len(), 1, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([two]));
    assert!(on_main(&w, "f/T01.txt") && !on_main(&w, "f/T02.txt"));
}

/// A CHANGE TICKED ONLY IN AN ARCHIVE PART IS NOT HELD EITHER (477 T227, the tier review of lane-332's f405): a tick folds the ticked
/// task into `archive/tasks-done/*.md` wherever `archive/` stands, the feature then holding no flat tasks-done.md - the box is read
/// there as the first pass reads it, so the promoted change lands past the fix and the change still to tick stays held.
#[test]
fn a_change_ticked_only_in_an_archive_part_lands_past_a_fix_pending_on_a_task_outside_the_batch() {
    let w = world("lane-snapshot-held-pending-archived");
    pending_fix(
        &w,
        "462-y",
        "T01",
        "0123456789abcdef0123456789abcdef01234567",
    );
    w.staged();
    let open = "- [ ] T02 two\n- [ ] T03 three\n- [ ] T04 four\n- [ ] T05 five\n- [ ] T06 six\n- [ ] T07 seven\n";
    let index = "{\"parts\": {\"tasks-done.md\": [\"tasks-done/001-T01-T01.md\"]}}\n";
    let part = "# 461-x tasks-done.md, part 1\n\n- [x] T01 one\n";
    let one = w.on_develop_all(
        "T01",
        &[
            ("f/T01.txt", "1\n"),
            ("specs/461-x/tasks.md", open),
            ("specs/461-x/archive/index.json", index),
            ("specs/461-x/archive/tasks-done/001-T01-T01.md", part),
        ],
    );
    let two = w.on_develop("T02", "f/T02.txt", "2\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let landed = lines_of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["landed"], json!([one]), "{:?}", w.lane());
    let out = lines_of(&w, "held-out");
    assert_eq!(out.len(), 1, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([two]));
    assert!(on_main(&w, "f/T01.txt") && !on_main(&w, "f/T02.txt"));
}

/// A CHANGE OF TWO FEATURES IS HELD ONLY BY THE FEATURES IT STILL TICKS (477 T218, seen by 477 T209): its task in 461, where a fix
/// is pending on a task outside the batch, ticked on develop and its task in 462 open - the first pass drops the ticked 461 task
/// (461 T254) and ticks only 462's, which no fix holds, so it lands; a 461 change still to tick stays held.
#[test]
fn a_change_of_two_features_ticked_in_the_one_a_fix_holds_lands_past_it() {
    let w = world("lane-snapshot-held-pending-two-features");
    pending_fix(
        &w,
        "462-y",
        "T01",
        "0123456789abcdef0123456789abcdef01234567",
    );
    w.staged();
    let ticked = "- [x] T01 one\n- [ ] T02 two\n- [ ] T03 three\n- [ ] T04 four\n- [ ] T05 five\n- [ ] T06 six\n- [ ] T07 seven\n";
    let one = w.on_develop_all(
        "T01,462:T02",
        &[("f/T01.txt", "1\n"), ("specs/461-x/tasks.md", ticked)],
    );
    let three = w.on_develop("T03", "f/T03.txt", "3\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let landed = lines_of(&w, "landed");
    assert_eq!(landed.len(), 1, "{:?}", w.lane());
    assert_eq!(landed[0]["landed"], json!([one]), "{:?}", w.lane());
    let out = lines_of(&w, "held-out");
    assert_eq!(out.len(), 1, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([three]));
    assert!(on_main(&w, "f/T01.txt") && !on_main(&w, "f/T03.txt"));
}

/// A hold whose attempt file cannot be written (here a file stands where the attempts' folder goes) stops the step, naming the file.
#[test]
fn a_pending_hold_whose_attempt_cannot_be_written_stops_the_step_naming_it() {
    let w = world("lane-snapshot-held-pending-unwritable");
    pending_fix(
        &w,
        "462-y",
        "T01",
        "0123456789abcdef0123456789abcdef01234567",
    );
    w.staged();
    w.on_develop("T01", "f/T01.txt", "1\n");
    let attempts = w.common.join(log::DIR).join(super::super::super::ATTEMPTS);
    let _ = std::fs::remove_dir_all(&attempts);
    std::fs::create_dir_all(attempts.parent().unwrap()).unwrap();
    std::fs::write(&attempts, "").unwrap();
    let l = lane_of(&w);
    let got = step(&l);
    let said = got.clone().err().unwrap_or_default();
    assert!(said.contains(".pending-1.log"), "{got:?}");
}

/// The batch that carries the task the fix is pending on holds nothing back: the fix lands with it (451 T182).
#[test]
fn a_fix_pending_on_a_task_of_the_batch_holds_nothing_before_the_gate() {
    let w = world("lane-snapshot-held-pending-carried");
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let three = w.on_develop("T03", "f/T03.txt", "3\n");
    pending_fix(&w, "461-x", "T03", &three);
    // the ruling reached develop after the hand-ins
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    let tip = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    let merging = w.dir.path().join("merge-ruling");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &merging.to_string_lossy(),
            &tip,
        ],
    );
    git(&merging, &["merge", "-q", "--no-edit", &main]);
    let merged = git(&merging, &["rev-parse", "HEAD"]);
    for b in ["refs/heads/staging", "refs/heads/develop"] {
        git(&w.clone, &["update-ref", b, &merged]);
    }
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(lines_of(&w, "held-out").is_empty(), "{:?}", w.lane());
    let landed = lines_of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, three]), "{:?}", w.lane());
}
