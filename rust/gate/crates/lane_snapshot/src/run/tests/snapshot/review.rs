// THE TIER REVIEW WIRED INTO THE SNAPSHOT BATCH end to end (feature 464 T09; FR-012 as amended 2026-11-28: "`main` moves only on
// a green batch, the review included"): at `review-tier` `develop-to-main` an owed review holds the batch before its gate - its
// bundle written, ONE `owed` line naming the dispatch, neither a step nor a resume running it and no death read while it waits - and a
// CLEAR reply recorded lets the next step land it; a red review's findings join the gate's one-pass reds to ONE fix-up builder,
// whose commit's arrival owes its CHECK (464 T28): answered, the batch lands whole; a finding left open ejects its change; and a
// fix-up a hold-out drops is voided, so its findings are red again and their change ejected.

use super::*;
use l7r_gate_lane_dispatch::review::cli as review_cli;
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
    let boxes = main_boxes(&w);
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

// The kept test's stand-in gate: [`GAP`], each gate and what it was told kept in the common directory's `gates` file as
// `<target>|<its attempt>|<what it keeps across a fix-up>`.
const TOLD: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); echo "$@|$$L7R_LANE_ATTEMPT|$$L7R_KEPT_ACROSS" >> "$$c/gates""#,
    "\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; exit 1; fi\n",
);

fn gates(w: &World) -> String {
    std::fs::read_to_string(w.common.join("gates")).unwrap_or_default()
}

// Every `beside` line's `minutes` set to `m` in the lane's log, so a run line that added them would show it.
fn beside_minutes(w: &World, m: f64) {
    let path = log::path(&w.common);
    let mut out = String::new();
    for mut x in w.lane() {
        if x["event"] == "beside" {
            x["minutes"] = json!(m);
        }
        let _ = writeln!(out, "{x}");
    }
    std::fs::write(&path, out).unwrap();
}

// The gate after a fix-up told what it keeps across it (`land-tier-checks` `fixup-partial`).
fn fixup_partial(w: &World) {
    let by = l7r_lane::tiers::By {
        why: "468 T203's test",
        who: "test",
        utc: "2026-12-05T18:30:00Z",
    };
    let knob = l7r_lane::tiers::LAND_TIER_CHECKS;
    l7r_lane::tiers::set(&w.clone, knob, "fixup-partial", by).unwrap();
}

// The check's `reply` under `other`, not the commit `fixed` the batch waits on, is refused, saying which.
fn refused_under(w: &World, other: &str, fixed: &str, reply: &str) {
    let file = w.dir.path().join("check-other.md");
    std::fs::write(&file, reply).unwrap();
    let path = file.to_string_lossy().into_owned();
    let said = review_cli(&["fixed", "lane-1", other, &path], &w.common, &w.clone, "t");
    assert_eq!(said.code, 1);
    let named = format!("waits on the check of its fix-up {fixed}, not {other}");
    assert!(said.stderr.contains(&named), "{}", said.stderr);
}

// THE GROUP'S ONE TEST KEPT END TO END (491 T04, plan D4): the gate beside the owed review and the one beside the fix-up's check, each
// told its attempt (468 T203) and read with no second gate (464 T66), its minutes its own (468 T215); the one fix-up for both sets
// of reds; its check asked of its own commit alone and recorded under that commit's first ten characters (464 T57); the batch
// landed whole. What each step decides is `snapshot/review/step.rs`'s and `gate.rs`'s unit tests.
#[test]
fn a_red_review_joins_the_gate_s_one_pass_reds_to_one_fix_up_whose_arrival_records_it_fixed_and_the_batch_lands_whole(
) {
    let w = review_world_with("lane-snapshot-review-red", TOLD);
    fixup_partial(&w);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // held, the gate run beside the owed review, its red kept and nothing asked of it yet
    assert_eq!(w.events(), ["batch", "owed", "beside"]);
    assert_eq!(gates(&w), "done|lane-1-1|\n");
    beside_minutes(&w, 1.9);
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
    // read off the gate beside the review, no second run, that gate's minutes not its own
    assert_eq!(gates(&w), "done|lane-1-1|\n");
    assert_eq!(runs[0]["took"], 1);
    assert!(runs[0]["minutes"].as_f64().unwrap() < 1.9, "{runs:?}");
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
    let check_at = l7r_gate_lane_dispatch::review::check_path(&w.common, "lane-1");
    let prompt = format!(
        "its prompt `MODE check: TREE={} BATCH=lane-1 COMMIT={fixed} BUNDLE={}`",
        w.clone.display(),
        check_at.display()
    );
    assert!(owed.last().unwrap().contains(&prompt), "{owed:?}");
    assert_eq!(fixed.len(), 40, "{fixed}");
    let bundle = std::fs::read_to_string(l7r_gate_lane_dispatch::review::check_path(
        &w.common, "lane-1",
    ))
    .unwrap();
    assert!(
        bundle.contains("- f1 (on ") && bundle.contains("- the gap covered"),
        "{bundle}"
    );
    assert_eq!(open(&w).state.to_string(), "awaiting its tier review");
    // the second gate beside that check, told what it keeps across the fix-up
    let kept = format!(
        "done|lane-1-1|\ndone|lane-1-2|{} lane-1-1 test:untouched,test-counters:untouched,cover:untouched,lint:reach,dead:reach,format:reach,hooks:reach\n",
        &fixed[..10]
    );
    assert_eq!(gates(&w), kept);
    beside_minutes(&w, 1.9);
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    let said = "ANSWERED f1 | covered\nVERDICT: CLEAR\nSTOPS: no\n";
    refused_under(&w, &one, &fixed, said);
    assert_eq!(check(&w, "lane-1", &fixed[..10], said), 0);
    assert_eq!(step(&l), Ok(true));
    let log = tier_review::read(&w.common);
    let line = log.iter().find(|x| x["event"] == "fixed").unwrap();
    assert!(fixed.starts_with(line["commit"].as_str().unwrap()));
    assert_eq!(line["ids"], json!(["f1"]));
    assert_eq!(tier_review::state(&log, "lane-1"), State::Green);
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    // the landing on the second gate's stamp, named in its `took`, that gate's minutes not its own
    let run = of(&w, "run").pop().unwrap();
    assert_eq!(run["took"], 2, "{run}");
    assert!(run["minutes"].as_f64().unwrap() < 1.9, "{run}");
    let told = gates(&w);
    let last = told.strip_prefix(&kept).unwrap();
    assert!(
        last.starts_with("land|lane-1-2|") && last.lines().count() == 1,
        "{told}"
    );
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
    let log = w.common.join(l7r_base::names::POOL_LOG);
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
    let bundle = std::fs::read_to_string(l7r_gate_lane_dispatch::review::bundle_path(
        &w.common, "lane-1",
    ))
    .unwrap();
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
    // left open by its fix-up's check it ends the batch as its one repair (468 T157): `snapshot/review/step.rs`'s and
    // `spent/step.rs`'s unit tests, and the spent end of `review/spent.rs`
}

mod beside;
mod disk_floor;
mod first_pass;
mod spent;
