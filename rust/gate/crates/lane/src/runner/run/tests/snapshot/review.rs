// THE TIER REVIEW WIRED INTO THE SNAPSHOT BATCH end to end (feature 464 T09; FR-012 as amended 2026-11-28: "`main` moves only on
// a green batch, the review included"): at `review-tier` `develop-to-main` an owed review holds the batch before its gate - its
// bundle written, ONE `owed` line naming the dispatch, neither a step nor a resume running it and no death read while it waits - and a
// CLEAR reply recorded lets the next step land it; a red review's findings join the gate's one-pass reds to ONE fix-up builder,
// whose commit's arrival owes its CHECK (464 T28): answered, the batch lands whole; a finding left open ejects its change; and a
// fix-up a hold-out drops is voided, so its findings are red again and their change ejected.

use super::*;
use crate::review::cli as review_cli;
use l7r_gate_reviews::reviews::tier_review::{self, State};

// T120's stand-in cover step: red with the `gap` file's text while the tree holds no `fixed.txt` - in the landing and in the gate
// (`make done`) alike.
const GAP: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; exit 1; fi\n";

// A staged world at `review-tier` `develop-to-main` whose landing and gate read [`GAP`].
fn review_world(tag: &str) -> World {
    review_world_with(tag, GAP)
}

// [`review_world`] whose landing and gate run `gap`.
fn review_world_with(tag: &str, gap: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    // the landing's own branch, not its first pass alone (464 T67, `FIRST_LINES`)
    let makefile = makefile.replacen("\nelse\n", &format!("\nelse\n{gap}"), 1);
    put(&w.clone, "Makefile", &format!("{makefile}done:\n{gap}"));
    git(&w.clone, &["commit", "-qam", "the gap's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.reviewed();
    w
}

fn of(w: &World, event: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == event)
        .collect()
}

// The reviewer's `reply` recorded for batch `id`, as `make tier-review DO=record` records it.
fn record(w: &World, id: &str, reply: &str) {
    let file = w.dir.path().join(format!("reply-{id}.md"));
    std::fs::write(&file, reply).unwrap();
    let said = review_cli(
        &["record", id, &file.to_string_lossy()],
        &w.common,
        &w.clone,
        "2026-11-29T03:00:00Z",
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
}

// The fix-up check's `reply` for batch `id`'s fix-up `commit`, as `make tier-review DO=fixed ... REPLY=` records it; its exit.
fn check(w: &World, id: &str, commit: &str, reply: &str) -> i32 {
    let file = w.dir.path().join(format!("check-{id}.md"));
    std::fs::write(&file, reply).unwrap();
    let said = review_cli(
        &["fixed", id, commit, &file.to_string_lossy()],
        &w.common,
        &w.clone,
        "2026-11-29T04:00:00Z",
    );
    assert!(said.stderr.is_empty(), "{}", said.stderr);
    said.code
}

// The fix-up builder's one commit on the batch's ref, adding `fixed.txt`.
fn fix_up(w: &World, id: &str) -> String {
    fix_up_with(w, id, &[("fixed.txt", "fixed\n")])
}

// [`fix_up`] writing each of `files`.
fn fix_up_with(w: &World, id: &str, files: &[(&str, &str)]) -> String {
    let name = format!("refs/l7r/batch/{id}");
    let tree = w.dir.path().join(format!("fix-{id}"));
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &name]);
    for (file, text) in files {
        put(&tree, file, text);
    }
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &[
            "commit",
            "-qm",
            "the fix-up\n\nDecisions:\n- the gap covered",
        ],
    );
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", &name, &sha]);
    sha
}

#[test]
fn an_owed_review_holds_the_batch_before_its_gate_with_its_bundle_and_one_owed_line_and_a_clear_reply_lands_it(
) {
    let w = review_world("lane-snapshot-review-owed");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // held before any run: the batch open, one owed line naming the bundle and the one dispatch, the gate run beside it (464 T66)
    assert_eq!(w.events(), ["batch", "owed", "beside"]);
    let b = open(&w);
    assert_eq!(b.id, "lane-1");
    // its state says so (464 T19; it read `carrying`)
    assert_eq!(b.state.to_string(), "awaiting its tier review");
    let bundle = crate::review::bundle_path(&w.common, "lane-1");
    let bundled = std::fs::read_to_string(&bundle).unwrap();
    assert!(
        bundled.contains(&one[..10]) && bundled.contains(&two[..10]),
        "{bundled}"
    );
    let owed = w.owed();
    assert_eq!(owed.len(), 1);
    assert!(owed[0].contains("tier review is owed"), "{owed:?}");
    assert!(owed[0].contains("`spec-fidelity`"), "{owed:?}");
    // the ONE dispatch is the tier-cycle agent's, which runs the review to its recorded reply (464 T84)
    let clone = w.clone.to_string_lossy().into_owned();
    let prompt = format!(
        "`tier-cycle` agent (run_in_background), its prompt `MODE review: TREE={clone} BATCH=lane-1 BUNDLE={}`",
        bundle.display()
    );
    assert!(owed[0].contains(&prompt), "{owed:?}");
    assert!(
        owed[0].contains(&bundle.to_string_lossy().into_owned()),
        "{owed:?}"
    );
    assert!(
        owed[0].contains("make tier-review DO=record BATCH=lane-1 REPLY="),
        "{owed:?}"
    );
    assert_eq!(of(&w, "owed")[0]["review"], json!(bundle.to_string_lossy()));
    // a wait, not a death nor a silence
    assert!(crate::wake::dead(&w.lane()).is_none());
    assert!(crate::wake::stalled(&w.lane(), 1.0e12, 1.0).is_none());
    // while it is owed neither a step nor a resume runs it, and nothing is said twice
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(resume(&l, &open(&w), &[one.clone(), two.clone()]), Ok(()));
    assert_eq!(w.lane().len(), before);
    // the reply recorded CLEAR: the next step takes the batch and lands it
    record(&w, "lane-1", "read both.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(w.origin_holds("b.txt"), "b");
    assert_eq!(of(&w, "run").len(), 1);
}

// lane-25 (464 T77): a batch formed from develop's snapshot whose every change reached `origin/main` by another route while it waited
// on its review ends at once - landed with no run and no gate, so its red gate ejects nothing and reverts nothing on `staging`.
#[test]
fn a_batch_whose_every_change_reached_main_while_it_waited_ends_at_once_never_gated() {
    let w = review_world("lane-snapshot-stale");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "owed", "beside"]);
    // the gate would be red, and main takes the whole snapshot by the GM's direct route
    std::fs::write(w.common.join("gap"), "rust/x.rs cover-run\n").unwrap();
    git(&w.clone, &["push", "-q", "origin", &format!("{two}:main")]);
    let staging = git(&w.clone, &["rev-parse", "refs/heads/staging"]);
    record(&w, "lane-1", "read both.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    // its one gate run, beside the review, counted (470 T132), its red never read
    assert_eq!(landed[0]["runs"], 1);
    assert!(of(&w, "run").is_empty() && of(&w, "eject").is_empty());
    assert!(repairs::read(&w.common).is_empty());
    // staging gains no revert: it holds what it held, main taken in
    let now = git(&w.clone, &["rev-parse", "refs/heads/staging"]);
    assert!(git(
        &w.clone,
        &["log", "--format=%s", &format!("{staging}..{now}")]
    )
    .lines()
    .all(|s| !s.starts_with("eject:")));
    assert!(log::batches(&w.lane()).pop().is_some_and(|b| !b.open()));
    // 486 T06: both hand-ins, put on main by the direct route, ticked there by no lane tick (each commit holds its own, 486 T05)
    let boxes = super::super::landed::main_boxes(&w);
    assert!(
        boxes.contains("- [ ] T01 one") && boxes.contains("- [ ] T02 two"),
        "{boxes}"
    );
    assert!(boxes.contains("- [ ] T03 three"), "{boxes}");
    assert_eq!(w.refs(), "");
}

// 464 T77: a batch ONE of whose changes reached `origin/main` by another route while it waited on its review lands that one with
// no gate and gates the rest, landing both.
#[test]
fn a_batch_one_of_whose_changes_reached_main_while_it_waited_gates_the_rest() {
    let w = review_world("lane-snapshot-part-on-main");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    record(&w, "lane-1", "read both.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(of(&w, "run").len(), 1);
    assert_eq!(w.origin_holds("b.txt"), "b");
}

// A RESUMED SNAPSHOT BATCH RUNS THE SNAPSHOT ITS REVIEW READ (464 T78, the decision: FR-004's freeze kept, no re-forming at a
// resume): develop moves while lane-1 waits on its review, as lane-25's develop moved about 20 times in its 78 minutes; the
// reply recorded, a restarted runner's resume lands lane-1's two changes alone, and the next step forms lane-2 from develop's tip as
// it now stands, with the later hand-in. WHY not re-formed: a new snapshot at each resume would void the review (and any fix-up)
// the batch waited for, and develop moving faster than a review ends would land nothing; the stale snapshot's two harms are T77's.
#[test]
fn a_resumed_snapshot_batch_runs_the_snapshot_its_review_read_and_develop_s_new_tip_forms_the_next()
{
    let w = review_world("lane-snapshot-review-resume-frozen");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let frozen = open(&w);
    let three = w.on_develop("T03", "f/T03.txt", "3\n");
    record(&w, "lane-1", "read both.\nVERDICT: CLEAR\n");
    // the runner restarted on the batch, as `make lane-start` resumes it
    assert_eq!(resume(&l, &frozen, &frozen.changes), Ok(()));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert!(log::batches(&w.lane()).iter().all(|b| !b.open()));
    let main = git(&w.clone, &["ls-tree", "--name-only", "-r", "origin/main"]);
    assert!(!main.lines().any(|p| p == "f/T03.txt"), "{main}");
    assert_eq!(step(&l), Ok(true));
    let next = log::batches(&w.lane()).pop().unwrap();
    assert_eq!((next.id.as_str(), next.changes), ("lane-2", vec![three]));
}

#[test]
fn a_red_review_joins_the_gate_s_one_pass_reds_to_one_fix_up_whose_arrival_records_it_fixed_and_the_batch_lands_whole(
) {
    let w = review_world("lane-snapshot-review-red");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    // the gate alone (`make done`, nothing pushed), then ONE fix-up for its red and the review's
    let runs = of(&w, "run");
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0]["gate"], "done");
    let fixups = of(&w, "fixup");
    assert_eq!(fixups.len(), 1);
    assert_eq!(
        fixups[0]["units"],
        json!(["a.txt cover-run", "review f1 scope"])
    );
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    assert!(of(&w, "push").is_empty());
    assert!(of(&w, "eject").is_empty());
    let entry = &repairs::read(&w.common)[0];
    assert_eq!(entry["kind"], "fixup");
    assert_eq!(
        entry["units"],
        json!(["a.txt cover-run", "review f1 scope"])
    );
    // its commit arrives: its check owed (464 T28), nothing recorded fixed and nothing run until its reply answers the finding
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    assert!(tier_review::read(&w.common)
        .iter()
        .all(|x| x["event"] != "fixed"));
    let owed = w.owed();
    assert!(
        owed.last().unwrap().contains("is owed its check"),
        "{owed:?}"
    );
    assert_eq!(of(&w, "owed").last().unwrap()["fixup"], json!(fixed));
    // its ONE dispatch is the tier-cycle agent's, the FULL commit in its prompt (464 T84)
    let check_at = crate::review::check_path(&w.common, "lane-1");
    let prompt = format!(
        "its prompt `MODE check: TREE={} BATCH=lane-1 COMMIT={fixed} BUNDLE={}`",
        w.clone.display(),
        check_at.display()
    );
    assert!(owed.last().unwrap().contains(&prompt), "{owed:?}");
    assert_eq!(fixed.len(), 40, "{fixed}");
    let bundle = std::fs::read_to_string(crate::review::check_path(&w.common, "lane-1")).unwrap();
    assert!(
        bundle.contains("- f1 (on ") && bundle.contains("- the gap covered"),
        "{bundle}"
    );
    assert_eq!(open(&w).state.to_string(), "awaiting its tier review");
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    assert_eq!(
        check(
            &w,
            "lane-1",
            &fixed,
            "ANSWERED f1 | covered\nVERDICT: CLEAR\nSTOPS: no\n"
        ),
        0
    );
    assert_eq!(step(&l), Ok(true));
    let log = tier_review::read(&w.common);
    let line = log.iter().find(|x| x["event"] == "fixed").unwrap();
    assert_eq!(line["commit"], json!(fixed));
    assert_eq!(line["ids"], json!(["f1"]));
    assert_eq!(tier_review::state(&log, "lane-1"), State::Green);
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
}

// A RED REVIEW BESIDE A GATE RED THE RECORD PLACES ON NO CHANGE (464 T20, batch lane-15 at 11:02Z on 2026-11-29: its cover step
// listed `lane.rs`, which no change of the batch touched) is still ONE fix-up's - every red one pass fixes - never a bisection,
// whose prefixes `make land` pushes with the review's findings open.
#[test]
fn a_red_review_beside_a_gate_red_placed_on_no_change_goes_to_one_fix_up_not_a_bisection() {
    let w = review_world("lane-snapshot-review-unplaced");
    std::fs::write(w.common.join("gap"), "z.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "run").len(), 1);
    let fixups = of(&w, "fixup");
    assert_eq!(fixups.len(), 1);
    assert_eq!(
        fixups[0]["units"],
        json!(["z.txt cover-run", "review f1 scope"])
    );
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    assert!(of(&w, "push").is_empty() && of(&w, "eject").is_empty());
}

// A SPENT RED REVIEW BESIDE A GATE RED PLACED ON NO CHANGE (464 T32): the finding's change is ejected FIRST, before any bisection -
// which gates prefixes and reads no review unit, so it pushed a prefix with the finding open - and the rest runs again.
#[test]
fn a_spent_red_review_beside_a_gate_red_placed_on_no_change_ejects_the_finding_s_change_before_any_bisection(
) {
    // the gate red on `z.txt`, no change's, while the tree holds `b.txt`: the finding's change's ejection is what greens it
    let gap = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ -f b.txt ]; then cat \"$$c/gap\"; exit 1; fi\n";
    let w = review_world_with("lane-snapshot-review-spent-unplaced", gap);
    std::fs::write(w.common.join("gap"), "z.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {0} | scope | dependent: no | occurred: no | the empty case\nFINDING {0} | redo | dependent: no | occurred: no | the word\nVERDICT: FINDINGS\n", &two[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    let fixed = fix_up_with(&w, "lane-1", &[("other.txt", "x\n")]);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        check(
            &w,
            "lane-1",
            &fixed,
            "OPEN f1 | stops: yes | still\nOPEN f2 | stops: yes | still\nVERDICT: FINDINGS\nSTOPS: yes\n"
        ),
        1
    );
    assert_eq!(step(&l), Ok(true));
    let lane = w.lane();
    let first = |e: &str| lane.iter().position(|x| x["event"] == e);
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1);
    assert_eq!(ejects[0]["change"], json!(two));
    // both findings the change's own units, in one ejection
    let entry = repairs::read(&w.common)
        .into_iter()
        .find(|x| x["kind"] != "fixup")
        .unwrap();
    assert_eq!(entry["units"], json!(["review f1 scope", "review f2 redo"]));
    assert!(first("eject") < first("push"), "{lane:?}");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one]));
    assert_eq!(of(&w, "fixup").len(), 1);
}

// A FINDING ON A CHANGE THE BATCH EJECTED HOLDS NOTHING before the fix-up too (464 T32): its change ejected ahead of a bisection,
// the next attempt asks no fix-up to answer it - with no other finding open, the attempt runs as a green review's.
#[test]
fn a_finding_on_a_change_the_batch_ejected_asks_no_fix_up() {
    let w = review_world_with("lane-snapshot-review-ejected", "\t@true\n");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    l.append(
        "eject",
        &json!({"batch": "lane-1", "change": two, "why": "red"}),
    )
    .unwrap();
    // the batch's next attempt over what the ejection left, as a resume runs it
    assert_eq!(resume(&l, &open(&w), &[one.clone()]), Ok(()));
    assert!(of(&w, "fixup").is_empty());
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}

#[test]
fn a_red_review_beside_a_green_gate_is_the_fix_up_s_alone() {
    let w = review_world("lane-snapshot-review-alone");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!(
            "FINDING {} | redo | dependent: yes | occurred: no | redo it\nVERDICT: FINDINGS\n",
            &one[..10]
        ),
    );
    assert_eq!(step(&l), Ok(true));
    let runs = of(&w, "run");
    assert_eq!(runs[0]["code"], 0);
    assert_eq!(of(&w, "fixup")[0]["units"], json!(["review f1 redo"]));
    assert!(of(&w, "push").is_empty());
    let owed = w.owed();
    assert!(owed.last().unwrap().contains("KIND=fixup"), "{owed:?}");
}

// THE FIRST PASS BESIDE THE GATED ATTEMPT (464 T67, batch lane-24 on 2026-11-29: an open arbiter fix, two `Built here` hosts and
// an audit entry met only at attempts 2 and 3, the one fix-up spent): under a red review the candidate's `make land` first pass runs
// with its `make done`, at the attempt the fix-up is owed from - a row naming no change stops the runner there, no fix-up asked; a
// row naming a change ejects that change `refusal` at that attempt, and the rest's one-pass reds go to the one fix-up.
#[test]
fn a_red_review_s_gated_attempt_asks_the_first_pass_before_its_fix_up_is_owed() {
    let refusal = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  @ROW@\n";
    let w = review_world("lane-snapshot-review-first-pass");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    let row = "push-checks: an audit entry is owed";
    std::fs::write(w.common.join("refuse"), refusal.replace("@ROW@", row)).unwrap();
    let said = step(&l).unwrap_err();
    assert!(
        said.contains("make land's first pass refused at attempt 1"),
        "{said}"
    );
    assert!(said.contains(row), "{said}");
    let passes = std::fs::read_to_string(w.common.join("first-passes")).unwrap();
    assert!(passes.contains("T01 T02"), "{passes}");
    let runs = of(&w, "run");
    assert_eq!(runs[0]["gate"], "done");
    assert_eq!(runs[0]["first_pass"], 2);
    assert!(of(&w, "fixup").is_empty());
    assert!(open(&w).open());
    // a row naming T01 at the first gated attempt ejects its change there, `refusal`, the fix-up not yet asked
    let w = review_world("lane-snapshot-review-first-pass-named");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    let named = "T01: tick: refused - its host's section carries no current CLEAR verdict";
    std::fs::write(w.common.join("refuse-T01"), refusal.replace("@ROW@", named)).unwrap();
    let _ = step(&l);
    let ejects = of(&w, "eject");
    assert_eq!(ejects[0]["change"], json!(one), "{:?}", w.lane());
    assert_eq!(ejects[0]["why"], "refusal");
    assert_eq!(of(&w, "run")[0]["n"], 1);
}

// THE BATCH'S OWN TIER-REVIEW ROW ROUTES TO ITS FIX-UP (464 T113; batches lane-28, lane-31 and lane-32 on 2026-11-30, the last's
// attempt log `lane-32-1.log`): the gated attempt's first pass refuses with the plan gate's row `lane batch <id> (tier-review-red)`
// alone - its findings the review's units the attempt already carries - so the one fix-up is owed with them, never a runner stopped
// on a row naming no change; a plan-gate row that owes another entry beside it still stops it, as before.
#[test]
fn a_red_review_s_own_plan_gate_row_owes_its_fix_up_never_a_stop() {
    let refusal = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  plan-gate.sh: with ticked tasks has no current CLEAR plan review.\u{1b}[0m | lane batch lane-1 (tier-review-red) | batch lane-1 has tier review findings open (review f1 scope; review f2 scope) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH=lane-1 COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28)@MORE@ | The reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on | each one that narrows what was asked. If a case is genuinely exempt, set | PLAN_REVIEW_OK=\"<reason>\" so the reason ships with the push.\n";
    let findings = |one: &str, two: &str| {
        format!(
            "FINDING {} | scope | dependent: no | occurred: no | the empty case\nFINDING {} | scope | dependent: no | occurred: no | the full case\nVERDICT: FINDINGS\n",
            &one[..10],
            &two[..10]
        )
    };
    let w = review_world("lane-snapshot-review-own-row");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(&w, "lane-1", &findings(&one, &two));
    std::fs::write(w.common.join("refuse"), refusal.replace("@MORE@", "")).unwrap();
    assert_eq!(step(&l), Ok(true), "{:?}", w.owed());
    let runs = of(&w, "run");
    assert_eq!(
        runs[0]["first_pass"], 2,
        "the first pass refused, its row the review's"
    );
    assert_eq!(runs[0]["code"], 0);
    assert_eq!(
        of(&w, "fixup")[0]["units"],
        json!(["review f1 scope", "review f2 scope"])
    );
    assert!(of(&w, "push").is_empty());
    assert!(of(&w, "eject").is_empty());
    let owed = w.owed();
    assert!(owed.last().unwrap().contains("KIND=fixup"), "{owed:?}");
    assert!(
        !owed.iter().any(|x| x.contains("the runner stopped")),
        "{owed:?}"
    );
    assert!(open(&w).open());
    // the plan gate owing a feature's plan review beside the batch's own row: a row naming no change, the runner stopped as before
    let w = review_world("lane-snapshot-review-own-row-more");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(&w, "lane-1", &findings(&one, &two));
    let more = " | 999-elsewhere (no-plan-review) | its plan has no review";
    std::fs::write(w.common.join("refuse"), refusal.replace("@MORE@", more)).unwrap();
    let said = step(&l).unwrap_err();
    assert!(
        said.contains("a row naming no change of the batch"),
        "{said}"
    );
    assert!(of(&w, "fixup").is_empty());
}

// THE BATCH'S OWN REVIEW ROW, WHATEVER ITS WORDING (464 T127; batch lane-36 on 2026-11-30, attempt log `lane-36-1.log`): the first
// pass shows a refusal's last 600 characters, so seven findings cut the row's head `lane batch <id> (tier-review-red)` to
// `ew-red)` and T113's reading by that head stopped the runner on it. A plan-gate row naming the batch's own id, its review red, is
// the review's whatever survives of its text: the one fix-up is owed with the findings, never a stop.
#[test]
fn a_red_review_s_own_row_cut_to_its_tail_owes_its_fix_up_never_a_stop() {
    // lane-36's row verbatim, but its batch id the world's
    let refusal = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  plan-gate.sh: ew-red) | batch lane-36 has tier review findings open (review f57 scope; review f58 scope; review f59 scope; review f60 scope; review f61 redo; review f62 scope; review f63 scope) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH=lane-36 COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28) | The reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on | each one that narrows what was asked. If a case is genuinely exempt, set | PLAN_REVIEW_OK=\"<reason>\" so the reason ships with the push.\n"
        .replace("lane-36", "lane-1");
    let w = review_world("lane-snapshot-review-own-row-cut");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!(
            "FINDING {} | scope | dependent: no | occurred: no | the empty case\nFINDING {} | scope | dependent: no | occurred: no | the full case\nVERDICT: FINDINGS\n",
            &one[..10],
            &two[..10]
        ),
    );
    std::fs::write(w.common.join("refuse"), refusal).unwrap();
    assert_eq!(step(&l), Ok(true), "{:?}", w.owed());
    let runs = of(&w, "run");
    assert_eq!(runs[0]["first_pass"], 2);
    assert_eq!(runs[0]["code"], 0);
    assert_eq!(
        of(&w, "fixup")[0]["units"],
        json!(["review f1 scope", "review f2 scope"])
    );
    assert!(of(&w, "push").is_empty());
    assert!(of(&w, "eject").is_empty());
    let owed = w.owed();
    assert!(owed.last().unwrap().contains("KIND=fixup"), "{owed:?}");
    assert!(open(&w).open());
}

// THE EJECTION ANSWERS ITS FINDING (464 T138; batch lane-41 on 2026-11-30, attempt logs `lane-41-1.log` and `lane-41-2.log`):
// attempt 1 ejected the change the review's one finding was on (f71 on 464 T129, repair r77) and the rest ran again, but the batch's
// review still read red - so attempt 2's landing, whose plan gate asks that state, refused `lane batch lane-41 (tier-review-red)`,
// a row naming no change, and the runner stopped. Once the batch ejects it, the finding is answered: `make tier-review DO=state`
// (the state the plan gate reads) is green, a finding on the change still in the batch red as before.
#[test]
fn a_finding_whose_change_the_batch_ejected_leaves_its_review_green() {
    let w = review_world("lane-snapshot-review-ejected-green");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the spanning repair\nVERDICT: FINDINGS\n", &two[..10]),
    );
    let state = || review_cli(&["state", "lane-1"], &w.common, &w.clone, "t");
    assert_eq!(
        (state().code, state().stdout),
        (1, "tier review: lane-1 red - review f1 scope\n".to_owned())
    );
    assert_eq!(step(&l), Ok(true));
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    let open =
        "OPEN f1 | stops: yes | the spanning repair still fails\nVERDICT: FINDINGS\nSTOPS: yes\n";
    assert_eq!(check(&w, "lane-1", &fixed, open), 1);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "eject")[0]["change"], json!(two));
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
    // the findings log alone still reads f1 open; the batch's review, its change ejected, is green
    assert!(matches!(
        tier_review::state(&tier_review::read(&w.common), "lane-1"),
        State::Red(_)
    ));
    assert_eq!(
        (state().code, state().stdout),
        (0, "tier review: lane-1 green\n".to_owned())
    );
    assert_eq!(tier_review::standing(&w.common, "lane-1"), State::Green);
}

// A FINDING THE FIX-UP CHECK LEAVES OPEN (464 T28, the tier review's 5bd10f8d1c) is the red the fix-up's gate repeats: its change
// is ejected, and the rest lands - where the commit's arrival alone recorded it fixed, the change reached main unanswered.
#[test]
fn a_finding_the_fix_up_check_leaves_open_ejects_its_change_and_the_rest_lands() {
    let w = review_world("lane-snapshot-review-check-open");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        check(
            &w,
            "lane-1",
            &fixed,
            "OPEN f1 | stops: yes | the empty case still fails\nVERDICT: FINDINGS\nSTOPS: yes\n"
        ),
        1
    );
    assert_eq!(step(&l), Ok(true));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1);
    assert_eq!(ejects[0]["change"], json!(two));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one]));
    assert_eq!(landed[0]["ejected"], json!([two]));
    assert_eq!(of(&w, "fixup").len(), 1);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let main = git(&w.clone, &["ls-tree", "--name-only", "-r", "origin/main"]);
    assert!(!main.lines().any(|p| p == "b.txt"), "{main}");
}

// A FIX-UP CHECK RECORDED UNDER THE COMMIT'S SHORT NAME (464 T57, batch lane-23 on 2026-11-29: `make tier-review DO=fixed
// COMMIT=5efd9245cc`, its `fixed` line naming the ten characters while the `owed` line named the forty) is the check of that
// fix-up: a restarted runner takes T28's next step - the change the open finding is on ejected by revert, the rest gated and landed
// - where the batch read as still awaiting its check and every resume passed it by, writing nothing.
#[test]
fn a_restarted_runner_ejects_the_open_finding_s_change_when_the_check_names_the_fix_up_short() {
    let w = review_world("lane-snapshot-review-check-short");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!(
            "FINDING {} | scope | dependent: no | occurred: no | the tick\nVERDICT: FINDINGS\n",
            &two[..10]
        ),
    );
    assert_eq!(step(&l), Ok(true));
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    let said = "OPEN f1 | stops: yes | still ticked\nVERDICT: FINDINGS\nSTOPS: yes\n";
    // a check under another commit than the fix-up the owed line waits on is refused, saying which
    let file = w.dir.path().join("check-other.md");
    std::fs::write(&file, said).unwrap();
    let path = file.to_string_lossy().into_owned();
    let other = review_cli(&["fixed", "lane-1", &one, &path], &w.common, &w.clone, "t");
    assert_eq!(other.code, 1);
    let named = format!("waits on the check of its fix-up {fixed}, not {one}");
    assert!(other.stderr.contains(&named), "{}", other.stderr);
    assert_eq!(check(&w, "lane-1", &fixed[..10], said), 1);
    // the runner restarted on the batch, as `make lane-start` resumes it
    let b = open(&w);
    assert_eq!(resume(&l, &b, &b.changes), Ok(()));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1, "{:?}", w.events());
    assert_eq!(ejects[0]["change"], json!(two));
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
    assert_eq!(of(&w, "fixup").len(), 1);
}

// A FIX-UP A HOLD-OUT DROPS IS VOIDED (464 T28, the tier review's 8fce3dbb2f; a cut's until 468 T176): its `fixed` line answers
// nothing, so the finding on a change of the rest is red again, the fix-up spent - that change ejected and the rest of the prefix landed, never the finding on main
// with its fix gone.
#[test]
fn a_fix_up_a_hold_out_drops_is_voided_and_its_finding_s_change_is_ejected() {
    let w = review_world("lane-snapshot-review-voided");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let three = w.on_develop("T03", "f/T03.txt", "3\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &one[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    // the fix-up edits T03's file, which the candidate formed without T03 does not hold: its pick there stops, and its hunks that
    // apply (468 T119) cannot be committed - a hook refuses the fix-up's message - so the hold-out drops it
    let fixed = fix_up_with(
        &w,
        "lane-1",
        &[("fixed.txt", "fixed\n"), ("f/T03.txt", "3 fixed\n")],
    );
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        check(
            &w,
            "lane-1",
            &fixed,
            "ANSWERED f1 | fixed\nVERDICT: CLEAR\nSTOPS: no\n"
        ),
        0
    );
    w.held("T03");
    let hook = w.common.join("hooks/commit-msg");
    l7r_gate_core::write_executable(
        &hook,
        "#!/bin/sh\nhead -1 \"$1\" | grep -qx 'the fix-up' && exit 1\nexit 0\n",
    );
    assert_eq!(step(&l), Ok(true));
    std::fs::remove_file(&hook).unwrap();
    assert_eq!(of(&w, "held-out")[0]["held"], json!([three]));
    let log = tier_review::read(&w.common);
    let voided: Vec<&Value> = log.iter().filter(|x| x["event"] == "voided").collect();
    assert_eq!(voided.len(), 1);
    assert_eq!(voided[0]["commit"], json!(fixed));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1);
    assert_eq!(ejects[0]["change"], json!(one));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([two]));
    assert_eq!(landed[0]["ejected"], json!([one]));
}

// AN INTEGRATE REPAIR'S COMMIT IS REVIEW-ONLY (464 T28, the tier review's 0118756191): its hand-in asked no first pass on the ground
// that this review reads it, and with no `handed_in` it is no change of the batch - so the snapshot's batch line lists it under
// `review_only`, the bundle shows it with its repair, a finding may name it, and it is never ticked.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn an_integrate_repair_s_commit_in_the_snapshot_is_bundled_review_only_and_never_ticked() {
    let w = review_world("lane-snapshot-review-integrate");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let merge = w.on_develop("T02", "m.txt", "resolved\n");
    git(&w.clone, &["update-ref", "-d", "refs/l7r/done/461-T02"]);
    // its done line as `Found::integrated` writes it: the repair it answers, `base` `staged`, no `handed_in`
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let text = std::fs::read_to_string(&log)
        .unwrap()
        .lines()
        .fold(String::new(), |mut out, x| {
            let mut v: Value = serde_json::from_str(x).unwrap();
            if v["commit"] == json!(merge) {
                v = json!({"utc": "u", "event": "done", "base": "staged", "detail": "main r9", "repair_of": "r9", "commit": merge});
            }
            out.push_str(&v.to_string());
            out.push('\n');
            out
        });
    std::fs::write(&log, text).unwrap();
    let two = w.on_develop("T03", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let batch = &of(&w, "batch")[0];
    assert_eq!(batch["changes"], json!([one, two]));
    assert_eq!(batch["review_only"], json!([merge]));
    let bundle = std::fs::read_to_string(crate::review::bundle_path(&w.common, "lane-1")).unwrap();
    assert!(bundle.contains(&merge[..10]), "{bundle}");
    assert!(
        bundle.contains("Review only: an integrate repair's commit, answering repair r9"),
        "{bundle}"
    );
    assert!(bundle.contains("3 change(s)"), "{bundle}");
    // a finding may name it
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the merge kept a marker\nVERDICT: FINDINGS\n", &merge[..10]),
    );
    assert_eq!(tier_review::read(&w.common)[0]["commit"], json!(merge));
    // its fix-up's check leaves it open: no ejection takes a review-only commit out, so the batch ends, nothing ejected, and the
    // finding is filed as its one repair (468 T157; it stopped the runner, the batch open)
    assert_eq!(step(&l), Ok(true));
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        check(
            &w,
            "lane-1",
            &fixed,
            "OPEN f1 | stops: yes | still there\nVERDICT: FINDINGS\nSTOPS: yes\n"
        ),
        1
    );
    assert_eq!(step(&l), Ok(true));
    // the gate beside the check dropped, read neither green nor red (464 T66)
    assert_eq!(of(&w, "beside").last().unwrap()["dropped"], json!(true));
    assert!(of(&w, "eject").is_empty());
    assert_eq!(of(&w, "landed")[0]["landed"], json!([]));
    let owed = w.owed();
    assert!(
        owed.last().unwrap().contains("the merge kept a marker")
            && owed
                .last()
                .unwrap()
                .contains("filed as integrate repair r2"),
        "{owed:?}"
    );
}

// A finding on the change the gate's own red is placed on rides with that red on the change (`gated`'s `Placed` arm), one fix-up
// for both.
#[test]
fn a_finding_on_the_change_the_gate_s_red_is_placed_on_rides_with_it() {
    let w = review_world("lane-snapshot-review-same");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &one[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    let fixups = of(&w, "fixup");
    assert_eq!(fixups.len(), 1, "{:?}", w.lane());
    assert_eq!(
        fixups[0]["units"],
        json!(["a.txt cover-run", "review f1 scope"])
    );
}

// A gate red two changes both touch is read as candidates; a finding's change joins them (`gated`'s `Candidates` arm).
#[test]
fn a_finding_beside_a_gate_red_two_changes_touch_joins_its_candidates() {
    let w = review_world("lane-snapshot-review-candidates");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "a.txt", "a2\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    let runs = of(&w, "run");
    assert_eq!(runs[0]["gate"], "done", "{:?}", w.lane());
    assert_eq!(
        runs[0]["red"],
        json!(["a.txt cover-run", "review f1 scope"])
    );
}

// `make done` killed beside the review (464 T66): no exit code, read at the red reply's step - the runner stopped with the batch
// open, its line the step's error.
#[test]
fn a_gate_killed_under_a_red_review_stops_the_runner_with_the_batch_open() {
    let kill =
        "\t@if [ -z \"$$L7R_LAND_FIRST_PASS\" ] && [ -f \"$$(git rev-parse --git-common-dir)/kill\" ]; then kill -9 $$PPID; fi\n";
    let w = review_world_with("lane-snapshot-review-killed", kill);
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    std::fs::write(w.common.join("kill"), "").unwrap();
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    let said = step(&l).unwrap_err();
    assert!(
        said.contains("make done ended with no exit code at attempt 1"),
        "{said}"
    );
    let owed = of(&w, "owed");
    assert_eq!(owed.last().unwrap()["stopped"], json!(true), "{owed:?}");
    assert!(open(&w).open());
}

// The helpers' own edges: an owed line already naming the bundle, or the fix-up's check, writes no second; a state that is not
// red places nothing; two of the review's units on one change go out together.
#[test]
fn an_owed_line_already_written_is_not_written_again_and_the_review_s_units_go_out_by_change() {
    use crate::attribute::Verdict;
    use crate::runner::run::snapshot::red::Snap;
    use crate::runner::run::snapshot::review::{
        beside_if, check_owed, first_out, owed, placements,
    };
    use crate::runner::run::Redden;
    let w = review_world("lane-snapshot-review-helpers");
    w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let b = open(&w);
    let snap = Snap {
        id: &b.id,
        d: "0000000000",
        tree: &w.clone,
    };
    let before = w.lane().len();
    assert_eq!(owed(&l, &snap), Ok(()));
    // an owed line said before: no gate is started beside it again
    assert_eq!(beside_if(false, &l, &snap, &[], (1, None)), Ok(()));
    assert_eq!(w.lane().len(), before);
    // the fix-up's check owed once: a second ask writes nothing
    let commit = "abcdef0123456789abcdef0123456789abcdef01";
    crate::log::append(
        &w.common,
        "2026-11-29T05:00:00Z",
        "owed",
        &json!({"batch": b.id, "line": "owed its check", "review": "x.md", "fixup": commit}),
    )
    .unwrap();
    let before = w.lane().len();
    assert_eq!(check_owed(&l, &snap, commit), Ok(()));
    assert_eq!(w.lane().len(), before);
    assert!(placements(&w.common, &b.id, &State::Owed, &[]).is_empty());
    let r = Redden {
        n: 1,
        attempt: String::new(),
        units: Vec::new(),
        one_pass: Vec::new(),
        verdict: Verdict::Placed(Vec::new()),
        review: vec![
            (Some(1), "review f2 scope".to_owned()),
            (None, "review f3 scope".to_owned()),
            (Some(0), "review f1 scope".to_owned()),
            (Some(1), "review f4 redo".to_owned()),
        ],
        own: Vec::new(),
        stray: Verdict::Placed(Vec::new()),
        lint: crate::runner::run::fixup::head::Lint::default(),
    };
    assert_eq!(
        first_out(&r),
        [
            (0, vec!["review f1 scope".to_owned()]),
            (
                1,
                vec!["review f2 scope".to_owned(), "review f4 redo".to_owned()]
            )
        ]
    );
}

mod beside;
mod busy_gate;
mod disk_floor;
mod first_pass;
mod spent;
