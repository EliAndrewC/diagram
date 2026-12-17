// A RED BATCH'S FIX-UP, end to end (feature 461 T120; US4, FR-004, FR-005 as amended 2026-11-28): a batch red only in what one
// pass fixes ejects nothing, files ONE entry and ONE `owed` line and stays open with its changes kept at its ref; nothing joins it
// and neither a step nor a resume runs it while it waits; its fix-up's one commit on that ref is its next attempt, taken by a
// live runner's step or by a start's resume, and the batch lands whole. A red of another kind ejects first; a red the fix-up's own
// gate shows again, and a fix-up whose carry stops, go on by the rules before it; a red on no change is halved as before.

use super::super::fixup::{self, Fix};
use super::*;

// The landing red with the common directory's `gap` file's text while the tree holds no `fixed.txt` - the file a fix-up adds: the
// text printed first, so a task's Phase line is written beside it, and the landing ended ([`GAP_ENDS`]) before its own `red` check.
const GAP: &str = "land:\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; fi\n";
const RED_CHECK: &str = "\t@if [ -f \"$$(git rev-parse --git-common-dir)/red\" ]";
const GAP_ENDS: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then exit 1; fi\n";

// A world whose `origin/main` holds that landing, its gate red with `gap`: the cover step's own lines.
fn gapped(tag: &str, gap: &str) -> World {
    paced(tag, gap, "")
}

// [`gapped`] with `pause`, a recipe line, run between the gap's text and the rest of the landing (its Phase lines among it).
fn paced(tag: &str, gap: &str, pause: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", &format!("{GAP}{pause}"));
    assert!(makefile.contains(RED_CHECK));
    let ended = format!("{GAP_ENDS}{RED_CHECK}");
    put(&w.clone, "Makefile", &makefile.replace(RED_CHECK, &ended));
    git(&w.clone, &["commit", "-qam", "the gap's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    std::fs::write(w.common.join("gap"), gap).unwrap();
    w
}

// A fix-up builder's one commit on top of batch `id` as carried, adding `file`, kept at the batch's ref.
fn fix(w: &World, id: &str, file: &str) -> String {
    let name = format!("{}{id}", fixup::REF);
    let tree = w.dir.path().join(format!("fix-{id}-{file}"));
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &name]);
    put(&tree, file, "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", &name, &sha]);
    sha
}

fn of(w: &World, event: &str) -> Vec<Value> {
    let own = |x: &Value| x["event"] == event;
    w.lane().into_iter().filter(own).collect()
}

const BOTH: &str = "a.txt - lines no test reaches: 3-4\nb.txt - lines no test reaches: 9\n";

#[test]
fn a_batch_red_only_in_lines_no_test_reaches_ejects_nothing_waits_frozen_and_lands_whole_on_its_fix_up(
) {
    let w = gapped("lane-fixup-whole", BOTH);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "carry", "run", "fixup", "owed"]);
    let lines = w.lane();
    let attempt = lines[2]["attempt"].as_str().unwrap().to_owned();
    let units = json!(["a.txt cover-run", "b.txt cover-run"]);
    assert_eq!(lines[2]["red"], units);
    let name = "refs/l7r/batch/lane-1";
    let base = git(&w.clone, &["rev-parse", name]);
    assert_eq!(
        lines[3],
        json!({"utc": lines[3]["utc"], "event": "fixup", "batch": "lane-1", "n": 1, "repair": "r1", "base": base, "ref": name,
            "units": units, "carried": [one, two]})
    );
    assert_eq!(
        lines[4]["line"],
        format!("lane: batch lane-1 red at attempt 1 only in what one pass fixes (a.txt cover-run, b.txt cover-run) - nothing ejected, the batch open with its 2 change(s) carried at {name}: ONE fix-up builder is owed (repair r1, kind fixup), its one commit on top of that ref the batch's next attempt: {attempt} - brief it: make builder-brief T=T01,T02 F=461 KIND=fixup REPAIR=r1")
    );
    // no CRATE= offered: `a.txt` and `b.txt` are files at the root, no crate's (477 T206's `crate_of`; 477 T243)
    // the batch as carried: both changes, on the base the lane carried them onto
    assert_eq!(git(&w.clone, &["show", &format!("{name}:a.txt")]), "a");
    assert_eq!(git(&w.clone, &["show", &format!("{name}:b.txt")]), "b");
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{name}~2")]), main);
    let mut entry = repairs::read(&w.common)[0].clone();
    entry.as_object_mut().unwrap().remove("utc");
    assert_eq!(
        entry,
        json!({"repair": "r1", "feature": "461-x", "tasks": ["T01", "T02"], "kind": "fixup", "ejected": [], "batch": "lane-1",
            "why": "fixup", "units": units, "attempt": attempt})
    );
    let b = open(&w);
    assert_eq!(b.state.to_string(), "awaiting its fix-up");
    // THE FREEZE: a hand-in that arrives while it waits forms no batch, and neither a step nor a resume runs the batch
    let late = w.hand_in("462", "T01", "late.txt", "late\n");
    assert_eq!(step(&l), Ok(false));
    resume(&l, &b, &b.changes).unwrap();
    // a ref moved to what is not one commit on the base is no fix-up's commit
    git(&w.clone, &["update-ref", name, &main]);
    assert_eq!(step(&l), Ok(false));
    git(&w.clone, &["update-ref", name, &base]);
    assert_eq!(w.lane().len(), 5);
    // THE FIX-UP'S COMMIT IS THE BATCH'S NEXT ATTEMPT: taken by the live runner's step, the batch lands whole
    let fixed = fix(&w, "lane-1", "fixed.txt");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events()[5..],
        ["taken", "carry", "fixed", "run", "push", "landed", "owed"]
    );
    let lines = w.lane();
    assert_eq!(lines[5]["why"], "fixup");
    assert_eq!(lines[7]["commit"], json!(fixed));
    assert_eq!(lines[7]["code"], 0);
    assert_eq!(lines[8]["n"], 2);
    assert_eq!(lines[8]["set"], json!([&one[..10], &two[..10]]));
    assert_eq!(lines[10]["landed"], json!([one, two]));
    assert_eq!(lines[10]["ejected"], json!([]));
    assert_eq!(
        lines[11]["line"],
        "lane: batch lane-1 landed - 461 T01 T02 (2 change(s), 2 run(s), 0 minutes)"
    );
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert_eq!(w.origin_holds("a.txt"), "a");
    assert!(w
        .origin_holds("specs/461-x/tasks.md")
        .starts_with("- [ ] T01 one\n- [ ] T02 two\n"));
    // the batch's ref is gone with it, and the late hand-in is the next batch's
    assert!(git(&w.clone, &["for-each-ref", fixup::REF]).is_empty());
    assert_eq!(step(&l), Ok(true));
    let batches = log::batches(&w.lane());
    assert_eq!(batches[1].changes, [late]);
}

// The other road to the same attempt: the runner ended while the builder worked, and a start's resume finds the commit - with no
// second `owed` line for the wait.
#[test]
fn a_start_s_resume_takes_the_fix_up_s_commit_and_a_batch_still_waiting_is_passed_by() {
    let w = gapped("lane-fixup-resume", "a.txt - lines no test reaches: 3\n");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let b = open(&w);
    resume(&l, &b, &b.changes).unwrap();
    assert_eq!(w.events(), ["batch", "carry", "run", "fixup", "owed"]);
    fix(&w, "lane-1", "fixed.txt");
    resume(&l, &b, &b.changes).unwrap();
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
    assert_eq!(of(&w, "owed").len(), 2);
    assert_eq!(of(&w, "eject").len(), 0);
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
}

// BOTH KINDS: the change holding a failing test is ejected as before, the change red only in a coverage gap STAYS, and the rest's
// own run, red in that gap alone, asks the fix-up.
#[test]
fn a_batch_red_in_both_kinds_ejects_the_other_kind_s_change_first_then_asks_the_fix_up_for_the_rest(
) {
    let w = gapped("lane-fixup-both", "a.txt - lines no test reaches: 3\n");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "lib/two/x.rs", "x\n");
    std::fs::write(w.common.join("phase-T02"), PHASE).unwrap();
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
            "carry",
            "run",
            "fixup",
            "owed"
        ]
    );
    let lines = w.lane();
    assert_eq!(lines[2]["red"], json!(["lib/two test", "a.txt cover-run"]));
    assert_eq!(lines[3]["candidates"], json!([two]));
    assert_eq!(lines[4]["change"], json!(two));
    assert_eq!(lines[8]["carried"], json!([one]));
    assert_eq!(lines[8]["repair"], "r2");
    let entries = repairs::read(&w.common);
    assert_eq!(entries[0]["kind"], "fix");
    assert_eq!(entries[1]["kind"], "fixup");
    assert_eq!(entries[1]["tasks"], json!(["T01"]));
    assert!(open(&w).open());
}

// ONE FIX-UP A BATCH: its commit did not close the gap, so its own gate shows the red again - read by the rules before it, each
// placed change ejected - and the batch ends, its ref deleted.
#[test]
fn a_red_the_fix_up_s_own_gate_shows_again_ejects_by_the_rules_before_it_and_asks_no_second_fix_up()
{
    let w = gapped("lane-fixup-again", BOTH);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("462", "T01", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // a batch of several features: the one entry under the filing feature, each task with its feature
    let entry = &repairs::read(&w.common)[0];
    assert_eq!(entry["feature"], "461-x");
    assert_eq!(entry["tasks"], json!(["461:T01", "462:T01"]));
    fix(&w, "lane-1", "other.txt");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events()[5..],
        [
            "taken",
            "carry",
            "fixed",
            "run",
            "attribute",
            "eject",
            "owed",
            "eject",
            "owed",
            "owed",
            "landed",
            "owed"
        ]
    );
    // the batch landed nothing having ejected a change: its fix-up, outside the ejected files, owed a carry onto staging (468
    // T123), but this world is not staged, so kept and said
    let said: Vec<String> = of(&w, "owed")
        .iter()
        .map(|x| x["line"].as_str().unwrap_or_default().to_owned())
        .collect();
    let said = said.join("\n");
    assert!(
        said.contains(
            "is kept at refs/l7r/fixup-ended/lane-1, not carried: hand-in-base is not staged"
        ),
        "{said}"
    );
    assert_eq!(of(&w, "fixup").len(), 1);
    let landed = &of(&w, "landed")[0];
    assert_eq!(landed["landed"], json!([]));
    assert_eq!(landed["ejected"], json!([one, two]));
    let kinds: Vec<Value> = repairs::read(&w.common)
        .iter()
        .map(|e| e["kind"].clone())
        .collect();
    assert_eq!(kinds, ["fixup", "fix", "fix"]);
    assert!(git(&w.clone, &["for-each-ref", fixup::REF]).is_empty());
}

// A fix-up's commit whose carry stops is dropped for the rest of the batch, the tree put back: the set runs without it, and a
// resumed batch reads the drop from the log.
#[test]
fn a_fix_up_whose_carry_stops_is_dropped_and_the_set_runs_on_without_it() {
    let w = gapped("lane-fixup-dropped", "a.txt - lines no test reaches: 3\n");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let fixed = fix(&w, "lane-1", "fixed.txt");
    assert_eq!(Fix::read(&l, "lane-1").commit, Some(fixed.clone()));
    std::fs::write(w.common.join(format!("carry-fails-{fixed}")), "").unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events()[5..],
        [
            "taken",
            "carry",
            "fixed",
            "run",
            "attribute",
            "eject",
            "owed",
            "owed",
            "landed",
            "owed"
        ]
    );
    // the batch landed nothing, its dropped fix-up kept and said (465 T19)
    let said: Vec<String> = of(&w, "owed")
        .iter()
        .map(|x| x["line"].as_str().unwrap_or_default().to_owned())
        .collect();
    let said = said.join("\n");
    assert!(
        said.contains(
            "is kept at refs/l7r/fixup-ended/lane-1, not carried: a run of the batch dropped it"
        ),
        "{said}"
    );
    let dropped = &of(&w, "fixed")[0];
    assert_eq!(dropped["code"], 2);
    assert_eq!(of(&w, "eject")[0]["change"], json!(one));
    // read again, as a resumed batch reads it: asked, and its commit dropped
    git(&w.clone, &["update-ref", "refs/l7r/batch/lane-1", &fixed]);
    let read = Fix::read(&l, "lane-1");
    assert!(read.spent && !read.waiting);
    assert_eq!(read.commit, None);
    // a drop with no commit to drop writes nothing
    let mut none = read;
    let n = w.lane().len();
    assert_eq!(none.drop_off(&l, "lane-1"), Ok(()));
    assert_eq!(w.lane().len(), n);
    // a batch that asked none
    assert!(!Fix::read(&l, "lane-9").spent);
}

// A lint and a format are one pass's too, and a red one line places on SEVERAL changes is still placed: nothing halved.
#[test]
fn a_lint_and_a_format_red_naming_several_changes_ask_the_fix_up_and_halve_nothing() {
    let w = world("lane-fixup-lint");
    let one = w.hand_in("461", "T01", "lib/two/x.rs", "x\n");
    let two = w.hand_in("461", "T02", "lib/two/y.rs", "y\n");
    let lint = PHASE.replace("\"test\"", "\"lint\"");
    let format = PHASE.replace("\"test\"", "\"format\"");
    std::fs::write(w.common.join("phase-T01"), lint).unwrap();
    std::fs::write(w.common.join("phase-T02"), format).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let red = json!(["lib/two lint", "lib/two format"]);
    assert_eq!(w.lane()[2]["red"], red);
    assert_eq!(w.events(), ["batch", "carry", "run", "fixup", "owed"]);
    let asked = &of(&w, "fixup")[0];
    assert_eq!(asked["units"], json!(["lib/two lint", "lib/two format"]));
    assert_eq!(asked["carried"], json!([one, two]));
}

// A gap in a file no change of the batch holds is placed on no change: halved as before, and no fix-up asked inside the halving.
#[test]
fn a_one_pass_red_on_no_change_is_halved_as_before() {
    let w = gapped("lane-fixup-unplaced", "z.txt - lines no test reaches: 3\n");
    w.hand_in("461", "T01", "a.txt", "a\n");
    w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "attribute")[0]["how"], "none");
    assert!(of(&w, "fixup").is_empty());
    assert_eq!(of(&w, "eject").len(), 2);
}

// (a) A red of another kind the record places on several changes, beside a one-pass red, is bisected over ITS candidates alone (461
// T165): the change red only in the gap rides and is never ejected, and once the halving ends the ONE fix-up is asked over what is
// still unlanded. Before T165 the halving ran over every change any unit named, so T01 was ejected for its gap.
#[test]
fn a_mixed_red_placed_on_several_changes_bisects_the_other_kind_s_candidates_then_asks_the_fix_up()
{
    let w = gapped(
        "lane-fixup-candidates",
        "a.txt - lines no test reaches: 3\n",
    );
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "lib/two/x.rs", "x\n");
    let three = w.hand_in("461", "T03", "lib/two/y.rs", "y\n");
    // each run's line its own: the halving reads the red again
    std::fs::write(w.common.join("phase-T02"), PHASE).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let first = &of(&w, "attribute")[0];
    assert_eq!(first["how"], "candidates");
    assert_eq!(first["candidates"], json!([two, three]));
    let ejected: Vec<Value> = of(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(ejected, [json!(two)]);
    let asked = of(&w, "fixup");
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0]["carried"], json!([one, three]));
    assert!(open(&w).open());
}

// A GATE SLOWER THAN THE STREAM'S FIRST READING (485 T143, repair r569): (a)'s batch, its landing paused past
// `stream::EVERY_S` between the gap's text and T02's Phase line, is read at its end all the same - the tests' lane reads no
// running gate (`quiet_env`). Before it check-2896's gate, under load, read the gap alone at 5 s, owed the fix-up early and wrote
// no `attribute` line: (a), (d) and (e) red.
#[test]
fn a_gate_slower_than_the_stream_s_first_reading_is_still_read_at_its_end() {
    let w = paced(
        "lane-fixup-paced",
        "a.txt - lines no test reaches: 3\n",
        "\t@sleep 6\n",
    );
    w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "lib/two/x.rs", "x\n");
    let three = w.hand_in("461", "T03", "lib/two/y.rs", "y\n");
    std::fs::write(w.common.join("phase-T02"), PHASE).unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let first = &of(&w, "attribute")[0];
    assert_eq!(first["candidates"], json!([two, three]));
    assert!(of(&w, "fixup").iter().all(|x| x["early"] != true));
}

// A batch whose ref cannot be kept asks no fix-up: its red goes on by the rules before it.
#[test]
fn a_batch_whose_ref_cannot_be_kept_goes_on_by_the_rules_before_it() {
    let w = gapped("lane-fixup-noref", "a.txt - lines no test reaches: 3\n");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    // a ref where the batches' directory would stand
    git(&w.clone, &["update-ref", "refs/l7r/batch", &one]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(of(&w, "fixup").is_empty());
    assert_eq!(of(&w, "eject")[0]["why"], "red");
}

#[test]
fn the_owed_line_names_five_reds_and_counts_the_rest() {
    let units: Vec<String> = (1..=7).map(|i| format!("f{i} cover-run")).collect();
    assert_eq!(fixup::shown(&units[..2]), "f1 cover-run, f2 cover-run");
    assert_eq!(
        fixup::shown(&units),
        "f1 cover-run, f2 cover-run, f3 cover-run, f4 cover-run, f5 cover-run (+2 more)"
    );
}

mod halved;
mod limits;
mod rows;
mod stuck;

// A wording the gate names owed its review (464 T142), as batch lane-42's were, in a guard no change of the batch holds.
const OWED_MESSAGE: &str = "GUARD MESSAGE NEW OR CHANGED, NOT REVIEWED: no-branch-hooks refuse, key 36ecfd27bbce1891, 642 characters, budget 1800 (a GUESS, suite_tools/messages.rs):\n  | BLOCKED (no-branch): ...\n";

// AN OWED GUARD MESSAGE THE BASE HOLDS IS THE FIX-UP'S (464 T142): lane-42's nine wordings were no change's, so read as no unit they
// were a red placed on none, and a halving over it ejected both changes for the base's wording; now the ONE fix-up is asked,
// nothing ejected, and its brief's units name the wording.
#[test]
fn an_owed_guard_message_on_no_change_asks_the_fix_up_and_ejects_nothing() {
    let w = gapped("lane-fixup-message", OWED_MESSAGE);
    w.hand_in("461", "T01", "a.txt", "a\n");
    w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "carry", "run", "fixup", "owed"]);
    let unit =
        "guard-message 36ecfd27bbce1891 no-branch-hooks refuse: NEW OR CHANGED, NOT REVIEWED";
    assert_eq!(of(&w, "fixup")[0]["units"], json!([unit]));
    assert!(of(&w, "eject").is_empty());
    assert!(of(&w, "owed")[0]["line"].as_str().unwrap().contains(unit));
}

// A WORDING ITS REVIEW FAILED IS ITS CHANGE'S RED (464 T142): placed on the change that carries its guard's source, which is
// ejected alone, the message its unit - where read as no unit it was halved over every change.
#[test]
fn a_guard_message_its_review_failed_ejects_the_change_carrying_its_guard() {
    let failed = OWED_MESSAGE.replace("NEW OR CHANGED, NOT REVIEWED", "FAILED ITS REVIEW");
    let w = gapped("lane-fixup-message-failed", &failed);
    let one = w.hand_in(
        "461",
        "T01",
        "rust/guard/src/guards/no_branch_hooks.rs",
        "a\n",
    );
    w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    let _ = step(&l);
    let lines = w.lane();
    assert_eq!(lines[3]["candidates"], json!([one]));
    assert_eq!(lines[3]["how"], "record");
    assert_eq!(lines[4]["event"], "eject");
    assert_eq!(lines[4]["change"], json!(one));
    let entries = repairs::read(&w.common);
    let unit = "guard-message 36ecfd27bbce1891 no-branch-hooks refuse: FAILED ITS REVIEW";
    assert_eq!(entries[0]["units"], json!([unit]));
    assert!(of(&w, "fixup").is_empty());
}

// THE FIX-UP SPENT, AN OWED GUARD MESSAGE THE BASE HOLDS STOPS THE RUNNER (464 T142): no ejection answers it and a halving would
// eject a change for it, so the batch stays open, nothing ejected, the line naming the review in the lane's tree.
#[test]
fn an_owed_guard_message_on_no_change_with_the_fix_up_spent_stops_the_runner_naming_the_review() {
    let w = gapped("lane-fixup-message-spent", OWED_MESSAGE);
    w.hand_in("461", "T01", "a.txt", "a\n");
    w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    fix(&w, "lane-1", "other.txt");
    let stopped = step(&l).unwrap_err();
    assert!(
        stopped.contains("its one fix-up spent - the runner stopped"),
        "{stopped}"
    );
    assert!(
        stopped.contains("make guard-messages BUNDLE=1"),
        "{stopped}"
    );
    assert!(of(&w, "eject").is_empty());
    assert_eq!(of(&w, "owed").last().unwrap()["stopped"], true);
}

// An owed wording a change of the batch carries is one pass's like the base's (464 T142): the fix-up asked, nothing ejected.
#[test]
fn an_owed_guard_message_a_change_carries_asks_the_fix_up_too() {
    let w = gapped("lane-fixup-message-placed", OWED_MESSAGE);
    w.hand_in(
        "461",
        "T01",
        "rust/guard/src/guards/no_branch_hooks.rs",
        "a\n",
    );
    w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "carry", "run", "fixup", "owed"]);
}

// RED FIRST (review f261 of batch lane-214): at `fixup-partial` a lint or format fix-up keeps what `full` keeps - the crate checks'
// tests and coverage in every crate and the guard suites, unscoped (the GM 2026-12-01) - and the rest of the partial set where its
// commit does not reach; before it every check was scoped `reach`, so a lint fix-up re-ran the tests, coverage and suites its commit
// reached, more than at `full`. A coverage gap's keeps stay its class's (`untouched`), and a red of no class keeps all in `reach`.
#[test]
fn at_fixup_partial_a_fix_up_keeps_what_its_class_or_the_partial_re_run_keeps_each_at_its_own_scope(
) {
    let units = |u: &[&str]| u.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let partial = |u: &[&str]| fixup::across::partial(&units(u));
    assert_eq!(
        partial(&["lib/two lint", "lib/one format"]),
        [
            "test",
            "test-counters",
            "cover",
            "lint:reach",
            "dead:reach",
            "format:reach",
            "hooks"
        ]
    );
    assert_eq!(
        partial(&["a.rs cover-run"]),
        [
            "test:untouched",
            "test-counters:untouched",
            "cover:untouched",
            "lint:reach",
            "dead:reach",
            "format:reach",
            "hooks:reach"
        ]
    );
    assert_eq!(
        partial(&["lib/two build"]),
        [
            "test:reach",
            "test-counters:reach",
            "cover:reach",
            "lint:reach",
            "dead:reach",
            "format:reach",
            "hooks:reach"
        ]
    );
}

// THE CLASS TABLE (468 T19, T23, T24, `fixup/across.rs`): a fix-up answering only lint and format reds keeps the crate checks' tests
// and coverage in every crate, and the guard suites; one answering a test or coverage red keeps them only in the crates its commit does not touch; any red of
// no class - a build, a first-pass row - keeps nothing, and so does no red at all.
#[test]
fn a_fix_up_keeps_the_checks_its_reds_classes_share() {
    let units = |u: &[&str]| u.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let all = ["test", "test-counters", "cover"];
    let with_hooks = ["test", "test-counters", "cover", "hooks"];
    assert_eq!(fixup::across::keeps(&units(&["lib/two lint"])), with_hooks);
    assert_eq!(
        fixup::across::keeps(&units(&["lib/two lint", "lib/one format"])),
        with_hooks
    );
    let lint = units(&["lib/two lint", "lib/one format"]);
    assert!(!fixup::across::untouched(&lint));
    // RED FIRST (468 T23): a coverage gap or a test red kept nothing before it
    let gap = units(&["lib/two lint", "a.rs cover-run"]);
    assert_eq!(fixup::across::keeps(&gap), all);
    assert!(fixup::across::untouched(&gap));
    let test = units(&["lib/two test", "lib/one cover-run"]);
    assert_eq!(fixup::across::keeps(&test), all);
    assert!(fixup::across::untouched(&test));
    assert!(fixup::across::keeps(&units(&["lib/two lint", "lib/two cover-build"])).is_empty());
    assert!(fixup::across::keeps(&units(&["first-pass lint"])).is_empty());
    assert!(fixup::across::keeps(&units(&["first-pass test"])).is_empty());
    assert!(fixup::across::keeps(&units(&["lib/twolint"])).is_empty());
    assert!(fixup::across::keeps(&[]).is_empty());
}

// RED FIRST (468 T253): a tier review's red - `review <finding> <class>` - keeps the crate checks in the crates the fix-up's
// commit does not touch, as a test or coverage red does, so the lint and cover-run rows beside it decide; before it a review red
// was of no class and emptied `keeps()` (lane-218 to lane-221: cover re-ran over 5, 34, 34 and 34 crates). An interface finding
// keeps nothing (a crate built on the changed one is untouched yet reads the new interface), and neither does a review unit whose
// class is no word of the table.
#[test]
fn a_review_red_keeps_the_crate_checks_in_the_crates_its_fix_up_does_not_touch() {
    let units = |u: &[&str]| u.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let all = ["test", "test-counters", "cover"];
    for class in ["prose", "scope", "redo", "edge"] {
        let review = units(&[&format!("review f1 {class}")]);
        assert_eq!(fixup::across::keeps(&review), all, "{class}");
        assert!(fixup::across::untouched(&review), "{class}");
    }
    let mixed = units(&[
        "lib/two lint",
        "lib/one/a.rs cover-run",
        "review f283 scope",
        "review f284 redo",
    ]);
    assert_eq!(fixup::across::keeps(&mixed), all);
    assert!(fixup::across::untouched(&mixed));
    assert_eq!(
        fixup::across::partial(&units(&["lib/two lint", "review f1 prose"]))[..3],
        [
            "test:untouched",
            "test-counters:untouched",
            "cover:untouched"
        ]
    );
    assert!(fixup::across::keeps(&units(&["review f1 interface"])).is_empty());
    assert!(fixup::across::keeps(&units(&["lib/two lint", "review f1 interface"])).is_empty());
    assert!(fixup::across::keeps(&units(&["review f1 lint"])).is_empty());
    assert!(fixup::across::keeps(&units(&["review scope"])).is_empty());
}

// The landing's stand-in writes what each attempt was told to the common directory's `told`: its attempt, and what it keeps.
fn telling(w: &World) {
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let told = "land:\n\t@echo \"$$L7R_LANE_ATTEMPT|$$L7R_KEPT_ACROSS\" >> \"$$(git rev-parse --path-format=absolute --git-common-dir)/told\"\n";
    put(&w.clone, "Makefile", &makefile.replacen("land:\n", told, 1));
    git(&w.clone, &["commit", "-qam", "the told stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
}

fn told(w: &World) -> Vec<String> {
    let text = std::fs::read_to_string(w.common.join("told")).unwrap_or_default();
    text.lines().map(str::to_owned).collect()
}

// RED FIRST (468 T19): a batch red only in a lint and a format has its fix-up's attempt told to keep the tests and coverage that
// passed at the red attempt, `<the fix-up's sha> <batch>-<red attempt> <checks>`; the red attempt itself is told only its own.
#[test]
fn a_lint_only_fix_up_s_attempt_is_told_to_keep_the_red_attempt_s_tests() {
    let w = world("lane-fixup-across");
    telling(&w);
    w.hand_in("461", "T01", "lib/two/x.rs", "x\n");
    w.hand_in("461", "T02", "lib/two/y.rs", "y\n");
    let lint = PHASE.replace("\"test\"", "\"lint\"");
    std::fs::write(w.common.join("phase-T01"), lint).unwrap();
    let format = PHASE.replace("\"test\"", "\"format\"");
    std::fs::write(w.common.join("phase-T02"), format).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(told(&w), ["lane-1-1|"]);
    let fixed = fix(&w, "lane-1", "fixed.txt");
    std::fs::remove_file(w.common.join("phase-T01")).unwrap();
    std::fs::remove_file(w.common.join("phase-T02")).unwrap();
    assert_eq!(step(&l), Ok(true));
    let kept = format!(
        "lane-1-2|{} lane-1-1 test,test-counters,cover,hooks",
        &fixed[..10]
    );
    assert_eq!(told(&w), ["lane-1-1|".to_owned(), kept]);
    assert_eq!(of(&w, "landed").len(), 1);
}

// RED FIRST (468 T222): a red appended to the fix-up after it was asked (a coverage gap, here) is answered by the same fix, so the
// attempt keeps only what the classes of the first reds AND the appended share - the crate checks, in the untouched crates alone.
// Before it the keep read the `fixup` line's first reds only (lane-215: a lint fix-up with a cover-run appended kept cover on 15
// crates, one of them touched by the fix).
#[test]
fn a_red_appended_to_the_fix_up_narrows_what_its_attempt_keeps() {
    let w = world("lane-fixup-across-appended");
    telling(&w);
    w.hand_in("461", "T01", "lib/two/x.rs", "x\n");
    let lint = PHASE.replace("\"test\"", "\"lint\"");
    std::fs::write(w.common.join("phase-T01"), lint).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let r = of(&w, fixup::KIND)[0]["repair"]
        .as_str()
        .unwrap()
        .to_owned();
    let gap = vec!["lib/two/x.rs cover-run".to_owned()];
    assert_eq!(crate::repairs::amend(&w.common, &r, &gap), Ok(gap));
    let fixed = fix(&w, "lane-1", "fixed.txt");
    std::fs::remove_file(w.common.join("phase-T01")).unwrap();
    assert_eq!(step(&l), Ok(true));
    let kept = format!(
        "lane-1-2|{} lane-1-1 test,test-counters,cover untouched",
        &fixed[..10]
    );
    assert_eq!(told(&w), ["lane-1-1|".to_owned(), kept]);
}

// RED FIRST (468 T23): a coverage gap's fix-up adds tests, so its attempt keeps the tests and coverage of the crates its commit does
// not touch (the class table's `untouched`); before it, told its attempt alone.
#[test]
fn a_coverage_fix_up_s_attempt_keeps_the_crates_its_commit_does_not_touch() {
    let w = gapped(
        "lane-fixup-across-gap",
        "a.txt - lines no test reaches: 3\n",
    );
    telling(&w);
    w.hand_in("461", "T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let fixed = fix(&w, "lane-1", "fixed.txt");
    assert_eq!(step(&l), Ok(true));
    let kept = format!(
        "lane-1-2|{} lane-1-1 test,test-counters,cover untouched",
        &fixed[..10]
    );
    assert_eq!(told(&w), ["lane-1-1|".to_owned(), kept]);
}

// RED FIRST (468 T203; the GM 2026-12-05, docs/process/process-decisions.md "Validation re-runs only what the fix-up touched"): at
// `land-tier-checks` `fixup-partial` the fix-up's attempt keeps every check its commit does not reach, whatever its reds' classes
//   - the crate checks, lint, dead, format and the guard suites, scope `reach`; before it the value was refused and the class
//     table alone kept (a coverage gap's: the tests and coverage of the untouched crates). And what the class table keeps it
//     keeps at the class's scope (review f261): a coverage gap's tests and coverage in every crate its commit does not touch.
#[test]
fn at_fixup_partial_a_fix_up_s_attempt_keeps_every_check_its_commit_does_not_reach() {
    let w = gapped(
        "lane-fixup-across-partial",
        "a.txt - lines no test reaches: 3\n",
    );
    telling(&w);
    let by = l7r_shared::tiers::By {
        why: "468 T203's test",
        who: "test",
        utc: "2026-12-05T18:30:00Z",
    };
    let knob = l7r_shared::tiers::LAND_TIER_CHECKS;
    l7r_shared::tiers::set(&w.clone, knob, "fixup-partial", by).unwrap();
    w.hand_in("461", "T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let fixed = fix(&w, "lane-1", "fixed.txt");
    assert_eq!(step(&l), Ok(true));
    let kept = format!(
        "lane-1-2|{} lane-1-1 test:untouched,test-counters:untouched,cover:untouched,lint:reach,dead:reach,format:reach,hooks:reach",
        &fixed[..10]
    );
    assert_eq!(told(&w), ["lane-1-1|".to_owned(), kept]);
}

// 468 T87: at the knob's `runner` the fix-up's builder is started by the runner itself - the brief's command (`make builder-brief
// ... REPAIR=r1`, here a stand-in shell that prints a block) run, the builder (a stand-in `claude`) started in the tree its marker
// names on the block and the task, the `owed` line moved, so no session is woken for it.
#[test]
fn at_lane_dispatch_runner_the_fix_up_s_builder_is_started_by_the_runner_and_its_line_moved() {
    let w = gapped("lane-fixup-runner", BOTH);
    w.hand_in("461", "T01", "a.txt", "a\n");
    w.hand_in("461", "T02", "b.txt", "b\n");
    l7r_shared::tiers::set(
        &w.clone,
        l7r_shared::tiers::LANE_DISPATCH,
        "runner",
        l7r_shared::tiers::By {
            why: "468 T87's test",
            who: "test",
            utc: "2026-12-03T12:00:00Z",
        },
    )
    .unwrap();
    let pool = w.dir.path().join("pool-t1");
    std::fs::create_dir_all(&pool).unwrap();
    let shell = w.dir.path().join("shell");
    // the stand-in shell prints the block `make builder-brief` would, and the command it was handed
    l7r_gate_core::write_executable(
        &shell,
        &format!(
            "#!/bin/sh\necho 'BUILDER-BRIEF 461 T01 KIND=fixup JOBS=1 TREE={}'\necho \"ran: $2\" > \"{}\"\n",
            pool.display(),
            w.dir.path().join("brief-ran").display()
        ),
    );
    let claude = w.dir.path().join("claude");
    l7r_gate_core::write_executable(
        &claude,
        "#!/bin/sh\necho \"builder $L7R_LANE_AGENT in $PWD\"\n",
    );
    let (shell, claude) = (
        shell.to_string_lossy().into_owned(),
        claude.to_string_lossy().into_owned(),
    );
    let env = move |k: &str| match k {
        crate::dispatch::builder::SHELL => Some(shell.clone()),
        crate::dispatch::PROGRAM => Some(claude.clone()),
        _ => None,
    };
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "carry", "run", "fixup", "owed", "move"]
    );
    let lines = w.lane();
    assert_eq!(lines[4]["moved"], true);
    assert_eq!(lines[4]["repair"], "r1");
    assert_eq!(lines[4]["builder"], pool.to_string_lossy().as_ref());
    assert_eq!(lines[5]["move"], "dispatch");
    let ran = std::fs::read_to_string(w.dir.path().join("brief-ran")).unwrap();
    assert_eq!(
        ran.trim(),
        "ran: make builder-brief T=T01,T02 F=461 KIND=fixup REPAIR=r1"
    );
    assert!(l7r_shared::lane_wake::take_unread(&w.common).is_empty());
    let out = lines[4]["agent_log"].as_str().unwrap().to_owned();
    let want = format!("builder lane-1 in {}", pool.display());
    // `poll::until`: every line covered whatever the timing (477 T679)
    let ms = std::time::Duration::from_millis;
    let _ = l7r_shared::poll::until(ms(5_000), ms(20), || {
        std::fs::read_to_string(&out).is_ok_and(|t| t.contains(&want))
    });
    assert!(std::fs::read_to_string(&out).unwrap().contains(&want));
}
