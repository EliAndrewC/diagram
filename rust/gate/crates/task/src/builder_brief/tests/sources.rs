//! RED FIRST (477 T410; the GM's four cuts, 2026-12-12, 483 request.md): 483 T33's fix round 1 spent 6 of its 14.7 minutes
//! rereading every source the conversion had read, since the conversion left no note of which source held which reason or
//! figure. The conversion now writes them to `<git common dir>/l7r-handoffs/<feature>-<task>-sources.md`
//! (`docs/process/process-format.md`, "The conversion's source notes"), and a later brief of the same task names them in its
//! SHAPE line's place.

use l7r_gate_core::ci::fixtures::put;

use super::{checked, common_of, env, world, SHAPE};

#[test]
fn a_fix_round_of_a_conversion_is_pointed_at_its_source_notes() {
    let (dir, root) = world("brief-sources");
    let e = env(&dir);
    let notes = common_of(&root).join("l7r-handoffs/9001-T01-sources.md");
    // the conversion's own brief: no notes written yet, so the SHAPE line stands
    let first = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(first.stdout.contains(SHAPE), "{}", first.stdout);
    assert!(!first.stdout.contains("sources.md"), "{}", first.stdout);
    // another feature's or another task's notes are not this task's
    put(&common_of(&root), "l7r-handoffs/9002-T01-sources.md", "x\n");
    put(&common_of(&root), "l7r-handoffs/9001-T02-sources.md", "x\n");
    let other = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(other.stdout.contains(SHAPE), "{}", other.stdout);
    // the fix round: the conversion's notes written, the brief names them in the SHAPE line's place, under the cap
    put(
        &common_of(&root),
        "l7r-handoffs/9001-T01-sources.md",
        "- why.md: 164 research R1\n",
    );
    let round = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    let line = format!(
        "SHAPE: a fix round of a conversion: read its source notes, {}, before any source; reread one only for what they lack.\n",
        notes.display()
    );
    assert!(round.stdout.contains(&line), "{}", round.stdout);
    assert!(!round.stdout.contains(SHAPE), "{}", round.stdout);
}
