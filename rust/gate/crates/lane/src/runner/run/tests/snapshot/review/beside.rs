//! THE GATE BESIDE THE REVIEW (feature 464 T66; FR-012's "The order of a batch's steps" as amended 2026-11-29): the first gate runs
//! while the tier review is owed, pushing nothing, and the one fix-up is asked only once both have reported, with both sets of reds;
//! the second gate runs while the fix-up's check is owed, read as FR-004's red where the check's open findings eject a change and
//! dropped where the check stops the runner; a gate over a tree that has moved since is never read.

use super::*;

/// [`GAP`], each `make done` and `make land` (its gate, not its first pass) kept in the common directory's `gates` file by target.
const COUNTED: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); echo $@ >> "$$c/gates""#,
    "\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; exit 1; fi\n",
);

fn gates(w: &World) -> String {
    std::fs::read_to_string(w.common.join("gates")).unwrap_or_default()
}

fn finding(two: &str) -> String {
    format!(
        "FINDING {} | edge | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n",
        &two[..10]
    )
}

/// RED FIRST (464 T66): the owed review's step runs the gate beside it - one `beside` line, its red kept, no fix-up asked and
/// nothing pushed - and the red reply's step reads that gate, running no second, the one fix-up taking both sets of reds.
#[test]
fn the_first_gate_runs_beside_the_owed_review_and_the_red_reply_reads_it_with_no_second_gate() {
    let w = review_world_with("lane-beside-red", COUNTED);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "owed", "beside"]);
    let beside = &of(&w, "beside")[0];
    assert_eq!(beside["n"], 1);
    assert_ne!(beside["done"], 0);
    let head = git(&w.common, &["rev-parse", "refs/l7r/batch/lane-1"]);
    assert_eq!(beside["head"], json!(head));
    assert_eq!(gates(&w), "done\n");
    assert!(of(&w, "fixup").is_empty() && of(&w, "push").is_empty());
    // still awaiting the review, and a step or a resume runs nothing more
    assert_eq!(open(&w).state.to_string(), "awaiting its tier review");
    assert_eq!(step(&l), Ok(false));
    assert_eq!(gates(&w), "done\n");
    record(&w, "lane-1", &finding(&two));
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\n");
    let runs = of(&w, "run");
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0]["n"], 1);
    assert_eq!(runs[0]["red"], json!(["a.txt cover-run", "review f1 edge"]));
    let fixups = of(&w, "fixup");
    assert_eq!(fixups.len(), 1);
    assert_eq!(
        fixups[0]["units"],
        json!(["a.txt cover-run", "review f1 edge"])
    );
}

/// A CLEAR reply beside a red gate: the gate's red read as `make land`'s, no landing run; beside a green one, `make land` lands.
#[test]
fn a_clear_reply_beside_a_red_gate_reads_its_red_and_beside_a_green_one_lands() {
    let w = review_world_with("lane-beside-clear-red", COUNTED);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\n");
    assert_eq!(of(&w, "fixup")[0]["units"], json!(["a.txt cover-run"]));
    assert!(of(&w, "push").is_empty());
    let w = review_world_with("lane-beside-clear-green", COUNTED);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "beside")[0]["done"], 0);
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\nland\n");
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}

/// A gate beside the review over a tree that has moved since (main moved, the candidate merged again) is never read: the reply's
/// step gates the tree it would push.
#[test]
fn a_gate_beside_the_review_over_a_tree_since_moved_is_not_read() {
    let w = review_world_with("lane-beside-moved", COUNTED);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let other = w.dir.path().join("other");
    let at = other.to_string_lossy().into_owned();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    put(&other, "z.txt", "z\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "another route"]);
    git(&other, &["push", "-q", "origin", "HEAD:main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    record(&w, "lane-1", &finding(&two));
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\ndone\n");
    assert_eq!(of(&w, "fixup").len(), 1);
}

/// The SECOND gate runs beside the fix-up's check (464 T66): the check's open finding ejects its change, read off that gate with
/// no second run of it, and the rest lands.
#[test]
fn the_second_gate_runs_beside_the_fix_up_check_and_an_ejecting_reply_reads_it() {
    let w = review_world_with("lane-beside-check", COUNTED);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(&w, "lane-1", &finding(&two));
    assert_eq!(step(&l), Ok(true));
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\ndone\n");
    let beside = of(&w, "beside");
    assert_eq!(beside.len(), 2);
    assert_eq!(beside[1]["n"], 2);
    assert_eq!(beside[1]["done"], 0);
    assert_eq!(open(&w).state.to_string(), "awaiting its tier review");
    let said = "OPEN f1 | stops: yes | the empty case still fails\nVERDICT: FINDINGS\nSTOPS: yes\n";
    assert_eq!(check(&w, "lane-1", &fixed, said), 1);
    assert_eq!(step(&l), Ok(true));
    // attempt 2 read off the second gate; the rest, attempt 3, gated and pushed by `make land`
    assert_eq!(gates(&w), "done\ndone\nland\n");
    let runs = of(&w, "run");
    assert_eq!(runs[1]["n"], 2);
    assert_eq!(of(&w, "eject")[0]["change"], json!(two));
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}
