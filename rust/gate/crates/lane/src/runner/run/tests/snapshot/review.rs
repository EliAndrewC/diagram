//! THE TIER REVIEW WIRED INTO THE SNAPSHOT BATCH end to end (feature 464 T09; FR-012 as amended 2026-11-28: "`main` moves only on
//! a green batch, the review included"): at `review-tier` `develop-to-main` an owed review holds the batch before its gate - its
//! bundle written, ONE `owed` line naming the dispatch, neither a step nor a resume running it and no death read while it waits - and a
//! CLEAR reply recorded lets the next step land it; a red review's findings join the gate's one-pass reds to ONE fix-up builder,
//! whose commit's arrival records them fixed, and the batch lands whole.

use super::*;
use crate::review::cli as review_cli;
use l7r_gate_reviews::reviews::tier_review::{self, State};

/// T120's stand-in cover step: red with the `gap` file's text while the tree holds no `fixed.txt` - in the landing and in the gate
/// (`make done`) alike.
const GAP: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; exit 1; fi\n";

/// A staged world at `review-tier` `develop-to-main` whose landing and gate read [`GAP`].
fn review_world(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", &format!("land:\n{GAP}"));
    put(&w.clone, "Makefile", &format!("{makefile}done:\n{GAP}"));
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

/// The reviewer's `reply` recorded for batch `id`, as `make tier-review DO=record` records it.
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

/// The fix-up builder's one commit on the batch's ref, adding `fixed.txt`.
fn fix_up(w: &World, id: &str) -> String {
    let name = format!("refs/l7r/batch/{id}");
    let tree = w.dir.path().join(format!("fix-{id}"));
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &name]);
    put(&tree, "fixed.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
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
    // held before the gate: no run, the batch open, one owed line naming the bundle and the one dispatch
    assert_eq!(w.events(), ["batch", "owed"]);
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
        &format!("FINDING {} | edge | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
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
        json!(["a.txt cover-run", "review f1 edge"])
    );
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    assert!(of(&w, "push").is_empty());
    assert!(of(&w, "eject").is_empty());
    let entry = &repairs::read(&w.common)[0];
    assert_eq!(entry["kind"], "fixup");
    assert_eq!(entry["units"], json!(["a.txt cover-run", "review f1 edge"]));
    // its commit arrives: the findings recorded fixed by it, the review green, the batch landed whole
    let fixed = fix_up(&w, "lane-1");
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
