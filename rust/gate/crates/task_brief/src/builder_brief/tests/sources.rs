// A conversion of a process decision writes which source held which reason or figure to `<git common
// dir>/karo-handoffs/<feature>-<task>-sources.md` (`docs/process/process-format.md`, "The conversion's source notes"). A later brief of
// the same task names those notes in its SHAPE line's place, so that a fix round does not read every source again.

use karo_gate_core::ci::fixtures::put;

use super::{checked, common_of, env, world, SHAPE};

// Asserts BUILDER_BRIEF_FROM_TOOLING.source_notes_named.
#[test]
fn a_fix_round_of_a_conversion_is_pointed_at_its_source_notes() {
    let (dir, root) = world("brief-sources");
    let e = env(&dir);
    let notes = common_of(&root).join("karo-handoffs/9001-T01-sources.md");
    // the conversion's own brief: no notes written yet, so the SHAPE line stands
    let first = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(first.stdout.contains(SHAPE), "{}", first.stdout);
    assert!(!first.stdout.contains("sources.md"), "{}", first.stdout);
    // another feature's or another task's notes are not this task's
    put(
        &common_of(&root),
        "karo-handoffs/9002-T01-sources.md",
        "x\n",
    );
    put(
        &common_of(&root),
        "karo-handoffs/9001-T02-sources.md",
        "x\n",
    );
    let other = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(other.stdout.contains(SHAPE), "{}", other.stdout);
    // the fix round: the conversion's notes written, the brief names them in the SHAPE line's place, under the cap
    put(
        &common_of(&root),
        "karo-handoffs/9001-T01-sources.md",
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
