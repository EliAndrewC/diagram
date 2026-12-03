//! A BISECTION'S PREFIX REFUSED ON A GM QUESTION A LATER CHANGE OF THE BATCH SETTLED (468 T118): lane-125's attempts 4 and 6 ran the
//! prefix ending 95fc7de4c1, whose `specs/449-*/gm-review.jsonl` held the homestead question owed; its KEEP (da69bb117f) lay later in
//! the same snapshot, so the batch's candidate held it kept. The prefix's own `gm-review owed-check` - its tree's build, older than
//! 468 T105's look at `develop` - refused it, the row named no change, and the runner stopped. Such a row is no red of the prefix:
//! the prefix is gated alone and never pushed, as a spec row a later change fixed is (465 T16), and the bisection goes on.

use super::*;

const ROWS: &str = "specs/461-x/gm-review.jsonl";

const OWED: &str =
    "{\"kind\": \"question\", \"question\": \"Talk first?\", \"status\": \"owed\"}\n";

const KEPT: &str = "{\"kind\": \"question\", \"question\": \"Talk first?\", \"status\": \"kept\", \"kept\": \"2026-12-03T04:40:35Z\"}\n";

/// The first pass's gm-questions row (`cohort`'s `push.rs`) while the tree's rows hold a question owed, as `make land` prints it.
const GM: &str = "\t@for f in specs/*/gm-review.jsonl; do if grep -q '\"status\": \"owed\"' \"$$f\"; then echo 'land: refused before anything ran - nothing landed, nothing ticked. Every refusal:'; echo '  push-checks: sync-with-main: a question for the GM in this push is still owed escalation-check (above) - the one door to him (feature 432, FR-002) - it said: gm-review: owed escalation-check - 461#0: Talk first?'; exit 1; fi; done\n";

/// [`bad_world`] whose landing also refuses on [`GM`].
fn gm_world(tag: &str) -> World {
    let w = bad_world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(
        &w.clone,
        "Makefile",
        &makefile.replace("land:\n", &format!("land:\n{GM}")),
    );
    git(&w.clone, &["commit", "-qam", "the gm row's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w
}

#[test]
fn a_prefix_refused_on_a_gm_question_a_later_change_settled_is_gated_alone_and_the_bisection_goes_on(
) {
    let w = gm_world("lane-snapshot-gm-cut");
    let one = w.on_develop("T01", "a.txt", "a\n");
    w.filing(ROWS, OWED);
    let two = w.on_develop_all("T02", &[("b.txt", "b\n"), (ROWS, KEPT)]);
    let three = w.on_develop("T03", "c.txt", "c\n");
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.owed());
    // the prefix [T01, the filing] refused on the owed question, gated alone (make done) and green, never pushed
    let gated: Vec<(Value, Value)> = of(&w, "run")
        .into_iter()
        .filter(|x| x["gate"] == "done")
        .map(|x| (x["k"].clone(), x["code"].clone()))
        .collect();
    assert_eq!(gated, [(json!(2), json!(0))]);
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(landed[0]["ejected"], json!([three]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(tree_holds(&w, "origin/main", ROWS));
    assert!(tree_holds(&w, "origin/main", "b.txt"));
}

#[test]
fn a_prefix_whose_question_the_candidate_still_holds_owed_stops_the_runner_as_before() {
    let w = gm_world("lane-snapshot-gm-cut-owed");
    w.on_develop("T01", "a.txt", "a\n");
    w.filing(ROWS, OWED);
    w.on_develop("T02", "b.txt", "b\n");
    w.on_develop("T03", "c.txt", "c\n");
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    let err = step(&lane_of(&w)).unwrap_err();
    assert!(err.contains("a row naming no change"), "{err}");
}
