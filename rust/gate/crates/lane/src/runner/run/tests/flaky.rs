//! A GATE RED ONLY IN `hooks-test`, end to end (feature 461 T125; the round arbiter's tooling fix on `ask:lane-T82-T94`): the failed
//! suites run again, once and alone; green alone, a `flaky` line with the kept log and the same set run again and landed, nothing
//! ejected; red again, the red goes on as it was; some green alone, those filed and the red narrowed to the rest; a gate red in
//! another phase too and a hooks red naming no suite run nothing again; a set run again once on one content of the tree, and a
//! later red of the batch on other content given its own re-run; the gate's stale-stamp path read as red in the suites alone.

use super::*;

/// Batch 461-10 attempt 2's red (`l7r-lane/attempts/461-10-2.log`, 2026-11-28), cut, its colors kept: one suite, its whole log kept,
/// and the gate's line naming `hooks-test` alone.
pub(super) const RED: &str = "\n\u{1b}[1m== hooks-test ==\u{1b}[0m\n\n\u{1b}[1mHOOK TESTS FAILED: l7r-guard.sh (whole log kept: /c/.git/l7r-hooks-failed/20261128T165122.521371593Z-l7r-guard.sh-p4096908.log)\u{1b}[0m\n  FAIL: slow: one build tried: wanted [1], got [0]\n  118 passed, 1 failed\n\n\u{1b}[1mhooks-test FAILED: l7r-guard.sh\u{1b}[0m\n\nverification-state: failed-gate (done) recorded\n\n\u{1b}[1mGATE FAILED: hooks-test\u{1b}[0m (every phase ran - fix them together, then re-run once)\nland: make done is red - nothing landed; fix it and run make land again\n";

/// The suites' stand-in, as the lane runs `make hooks-test` in its tree: each run a line of the common directory's `hooks-ran` (the
/// batch and the spec it was given); a `hooks-red` file there, its text printed and the run red; a `hooks-heal` file holding a count,
/// T02's refusal removed from that run on (the flake passes at the next attempt).
const SUITES: &str = concat!(
    "hooks-test:\n\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); echo "batch=$$L7R_LANE_BATCH spec=$$SPECIFY_FEATURE dir=$$SPECIFY_FEATURE_DIRECTORY" >> "$$c/hooks-ran"; if [ -f "$$c/hooks-heal" ] && [ "$$(wc -l < "$$c/hooks-ran")" -ge "$$(cat "$$c/hooks-heal")" ]; then rm -f "$$c/refuse-T02"; fi; if [ -f "$$c/hooks-red" ]; then cat "$$c/hooks-red"; exit 1; fi; echo "hooks-test: 1 guard suites green, 63 unchanged since they last went green (hooks area stamped)""#,
    "\n"
);

/// A world whose `origin/main` holds the suites' stand-in.
pub(super) fn suites(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &(makefile + SUITES));
    git(&w.clone, &["commit", "-qam", "the suites' stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w
}

/// The landing red with `text` at the first attempt alone.
pub(super) fn red_once(w: &World, text: &str) {
    std::fs::write(w.common.join("refuse"), text).unwrap();
    std::fs::write(w.common.join("refuse-once"), "").unwrap();
}

fn of(w: &World, event: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == event)
        .collect()
}

fn ran(w: &World) -> usize {
    std::fs::read_to_string(w.common.join("hooks-ran"))
        .unwrap_or_default()
        .lines()
        .count()
}

#[test]
fn a_suite_green_alone_is_filed_flaky_with_its_kept_log_and_the_same_set_runs_again_and_lands() {
    let w = suites("lane-flaky-green");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    red_once(&w, RED);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "carry", "run", "flaky", "carry", "run", "push", "landed", "owed"]
    );
    let lines = w.lane();
    assert_eq!(lines[2]["red"], json!(["hooks l7r-guard.sh"]));
    let flaky = &lines[3];
    assert_eq!(flaky["batch"], "lane-1");
    assert_eq!(flaky["n"], 1);
    assert_eq!(flaky["suites"], json!(["l7r-guard.sh"]));
    assert_eq!(
        flaky["logs"],
        json!(["/c/.git/l7r-hooks-failed/20261128T165122.521371593Z-l7r-guard.sh-p4096908.log"])
    );
    assert_eq!(flaky["again"], true);
    let rerun = flaky["rerun"].as_str().unwrap();
    assert!(rerun.ends_with("l7r-lane/attempts/lane-1-1-hooks.log"));
    assert!(std::fs::read_to_string(rerun)
        .unwrap()
        .contains("hooks-test: 1 guard suites green"));
    assert_eq!(
        std::fs::read_to_string(w.common.join("hooks-ran")).unwrap(),
        "batch=lane-1 spec=461-x dir=specs/461-x\n"
    );
    assert_eq!(lines[5]["n"], 2);
    assert_eq!(lines[5]["set"], json!([&one[..10]]));
    assert_eq!(lines[7]["landed"], json!([one]));
    assert_eq!(lines[7]["ejected"], json!([]));
    // 461 T127: the batch's owed line counts the suites filed flaky, so the coordinator's wake names them
    let said = lines[8]["line"].as_str().unwrap();
    assert!(
        said.ends_with(
            "; 1 suite(s) flaky, green alone: l7r-guard.sh (make lane names the kept logs)"
        ),
        "{said}"
    );
    assert!(repairs::read(&w.common).is_empty());
    assert_eq!(w.origin_holds("a.txt"), "a");
}

#[test]
fn a_suite_red_again_alone_files_no_flaky_line_and_its_change_is_ejected_as_before() {
    let w = suites("lane-flaky-red");
    let one = w.hand_in("461", "T01", "tests/hooks/test-l7r-guard.sh", "a\n");
    red_once(&w, RED);
    std::fs::write(w.common.join("hooks-red"), RED).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        [
            "batch",
            "carry",
            "run",
            "attribute",
            "eject",
            "owed",
            "landed",
            "owed"
        ]
    );
    assert_eq!(ran(&w), 1);
    let eject = &of(&w, "eject")[0];
    assert_eq!(eject["change"], json!(one));
    assert_eq!(eject["why"], "red");
    assert_eq!(
        repairs::read(&w.common)[0]["units"],
        json!(["hooks l7r-guard.sh"])
    );
}

#[test]
fn a_shard_green_alone_beside_a_suite_red_again_is_filed_and_the_red_narrowed_to_the_other_s_change(
) {
    let w = suites("lane-flaky-some");
    let one = w.hand_in("461", "T01", "tests/hooks/test-l7r-guard.sh", "a\n");
    let two = w.hand_in("461", "T02", "scripts/hooks/set-down-hooks.sh", "b\n");
    let shard = "\u{1b}[1mHOOK TESTS FAILED: set-down-hooks.sh.2 (whole log kept: /c/.git/l7r-hooks-failed/x-set-down-hooks.sh.2-p1.log)\u{1b}[0m\n";
    red_once(&w, &format!("{shard}{RED}"));
    std::fs::write(w.common.join("hooks-red"), RED).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    assert_eq!(
        lines[2]["red"],
        json!(["hooks set-down-hooks.sh", "hooks l7r-guard.sh"])
    );
    assert_eq!(lines[3]["event"], "flaky");
    assert_eq!(lines[3]["suites"], json!(["set-down-hooks.sh"]));
    assert_eq!(lines[3]["again"], false);
    assert_eq!(
        lines[3]["logs"],
        json!(["/c/.git/l7r-hooks-failed/x-set-down-hooks.sh.2-p1.log"])
    );
    assert_eq!(lines[4]["candidates"], json!([one]));
    assert_eq!(lines[5]["change"], json!(one));
    let units = repairs::read(&w.common)[0]["units"].clone();
    assert_eq!(units, json!(["hooks l7r-guard.sh"]));
    assert_eq!(of(&w, "eject").len(), 1);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([two]));
    assert_eq!(ran(&w), 1);
}

#[test]
fn a_rerun_red_with_no_suite_named_leaves_the_red_as_it_was() {
    let w = suites("lane-flaky-unnamed");
    let one = w.hand_in("461", "T01", "tests/hooks/test-l7r-guard.sh", "a\n");
    red_once(&w, RED);
    std::fs::write(
        w.common.join("hooks-red"),
        "hooks-test: the guard does not build\n",
    )
    .unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(ran(&w), 1);
    assert!(of(&w, "flaky").is_empty());
    assert_eq!(of(&w, "eject")[0]["change"], json!(one));
    assert_eq!(
        repairs::read(&w.common)[0]["units"],
        json!(["hooks l7r-guard.sh"])
    );
}

#[test]
fn a_gate_red_in_another_phase_too_or_naming_no_suite_runs_nothing_again() {
    for (tag, text) in [
        (
            "lane-flaky-two-phases",
            RED.replace("GATE FAILED: hooks-test", "GATE FAILED: static hooks-test"),
        ),
        (
            "lane-flaky-no-suite",
            RED.replace("HOOK TESTS FAILED: l7r-guard.sh", "hooks: guard-messages"),
        ),
        (
            "lane-flaky-no-gate-line",
            RED.replace("GATE FAILED:", "gate:"),
        ),
    ] {
        let w = suites(tag);
        w.hand_in("461", "T01", "tests/hooks/test-l7r-guard.sh", "a\n");
        red_once(&w, &text);
        let l = lane_of(&w);
        assert_eq!(step(&l), Ok(true));
        assert_eq!(ran(&w), 0, "{tag}");
        assert!(of(&w, "flaky").is_empty(), "{tag}");
        assert_eq!(of(&w, "eject").len(), 1, "{tag}");
    }
}

#[test]
fn a_set_runs_again_for_a_flaky_suite_once_on_one_content_and_its_next_hooks_red_there_goes_on_as_a_red(
) {
    let w = suites("lane-flaky-once");
    let one = w.hand_in("461", "T01", "tests/hooks/test-l7r-guard.sh", "a\n");
    // red at every attempt, green alone every time
    std::fs::write(w.common.join("refuse"), RED).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        [
            "batch",
            "carry",
            "run",
            "flaky",
            "carry",
            "run",
            "attribute",
            "eject",
            "owed",
            "landed",
            "owed"
        ]
    );
    assert_eq!(ran(&w), 1);
    assert_eq!(of(&w, "eject")[0]["change"], json!(one));
}

#[test]
fn a_halving_s_half_red_on_a_flaky_suite_runs_again_and_lands_while_the_red_change_is_ejected() {
    let w = suites("lane-flaky-half");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    // T01 red wherever it runs, with nothing the record places: halved; T02's half red on the suite, which passes alone
    std::fs::write(w.common.join("refuse-T01"), "red\n").unwrap();
    std::fs::write(w.common.join("refuse-T02"), RED).unwrap();
    std::fs::write(w.common.join("hooks-heal"), "1").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let flaky = of(&w, "flaky");
    assert_eq!(flaky.len(), 1, "{:#?}", w.lane());
    assert_eq!(flaky[0]["suites"], json!(["l7r-guard.sh"]));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1, "{:#?}", w.lane());
    assert_eq!(ejects[0]["change"], json!(one));
    assert_eq!(of(&w, "landed")[0]["landed"], json!([two]));
    assert_eq!(w.origin_holds("b.txt"), "b");
}

#[test]
fn a_rerun_whose_file_cannot_be_written_goes_on_as_the_red_it_was() {
    let w = suites("lane-flaky-file");
    let one = w.hand_in("461", "T01", "tests/hooks/test-l7r-guard.sh", "a\n");
    red_once(&w, RED);
    std::fs::create_dir_all(w.common.join("l7r-lane/attempts/lane-1-1-hooks.log")).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(ran(&w), 0);
    assert!(of(&w, "flaky").is_empty());
    assert_eq!(of(&w, "eject")[0]["change"], json!(one));
}

#[test]
fn a_later_hooks_red_of_the_batch_on_other_content_has_its_own_rerun() {
    let w = suites("lane-flaky-twice");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    // the whole set red on the suite once; then T01 red wherever it runs, halved; then T02's half red on the suite again
    red_once(&w, RED);
    std::fs::write(w.common.join("refuse-T01"), "red\n").unwrap();
    std::fs::write(w.common.join("refuse-T02"), RED).unwrap();
    std::fs::write(w.common.join("hooks-heal"), "2").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let flaky = of(&w, "flaky");
    assert_eq!(flaky.len(), 2);
    assert_eq!(flaky[0]["n"], 1);
    assert_eq!(flaky[0]["again"], true);
    assert_eq!(flaky[1]["again"], true);
    assert_ne!(flaky[0]["tree"], flaky[1]["tree"]);
    assert_eq!(flaky[0]["tree"].as_str().unwrap().len(), 40);
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1);
    assert_eq!(ejects[0]["change"], json!(one));
    assert_eq!(of(&w, "landed")[0]["landed"], json!([two]));
}

#[test]
fn the_gate_s_stale_stamp_path_red_in_a_suite_is_read_as_red_in_the_suites_alone() {
    let w = suites("lane-flaky-stale");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let stale = RED.replace("\u{1b}[1mGATE FAILED: hooks-test\u{1b}[0m (every phase ran - fix them together, then re-run once)", "").replace("\n\u{1b}[1m== hooks-test ==\u{1b}[0m", "make done: ...but the hooks stamp is stale (a scripts/ or tests/hooks/ change) - running make hooks-test first");
    assert!(!stale.contains("GATE FAILED"));
    red_once(&w, &stale);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "flaky").len(), 1);
    assert!(of(&w, "eject").is_empty());
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}

/// A SET OF SEVERAL FEATURES (461 T101): the re-run is given the batch and the set's filing feature as the landing was, and the red
/// it narrows is placed among changes named `<feature>:<task>` - so of two features' T01, the one whose suite stayed red is ejected
/// as a repair of ITS feature and the other lands.
#[test]
fn a_mixed_batch_s_rerun_runs_under_the_filing_feature_and_its_narrowed_red_ejects_the_change_s_own_feature(
) {
    let w = suites("lane-flaky-mixed");
    let one = w.hand_in("461", "T01", "scripts/hooks/set-down-hooks.sh", "b\n");
    let two = w.hand_in("462", "T01", "tests/hooks/test-l7r-guard.sh", "a\n");
    let shard = "\u{1b}[1mHOOK TESTS FAILED: set-down-hooks.sh.2 (whole log kept: /c/.git/l7r-hooks-failed/x-set-down-hooks.sh.2-p1.log)\u{1b}[0m\n";
    red_once(&w, &format!("{shard}{RED}"));
    std::fs::write(w.common.join("hooks-red"), RED).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let flaky = of(&w, "flaky");
    assert_eq!(flaky.len(), 1);
    assert_eq!(flaky[0]["batch"], "lane-1");
    assert_eq!(flaky[0]["suites"], json!(["set-down-hooks.sh"]));
    assert_eq!(flaky[0]["again"], false);
    let rerun = flaky[0]["rerun"].as_str().unwrap();
    assert!(rerun.ends_with("l7r-lane/attempts/lane-1-1-hooks.log"));
    assert_eq!(
        std::fs::read_to_string(w.common.join("hooks-ran")).unwrap(),
        "batch=lane-1 spec=461-x dir=specs/461-x\n"
    );
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1);
    assert_eq!(ejects[0]["change"], json!(two));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["feature"], "462-y");
    assert_eq!(entries[0]["tasks"], json!(["T01"]));
    assert_eq!(entries[0]["units"], json!(["hooks l7r-guard.sh"]));
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}
