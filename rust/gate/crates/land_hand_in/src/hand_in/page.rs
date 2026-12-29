// The make-targets page is written again at the hand-in: one whose staged delta changes the Makefile writes
// `docs/generated/make-targets.html` where it is stale, before the first pass, so the commit holds the page beside the Makefile.
// Nothing later would: a hand-in is not asked the landing's first pass, and the carry writes the page only where it conflicts, so main would
// hold a stale page and every session's `make quick` be red until one ran `make docs`. A delta that leaves the Makefile alone
// leaves the page alone: a stale page on the base is mended by the change that made it stale, never by an unrelated task's.

use std::path::Path;

use karo_gate_cohort::make_docs;

// The line the hand-in's reply carries where the page was regenerated.
pub const SAID: &str =
    "hand-in: docs/generated/make-targets.html regenerated: the Makefile changed (474 T39)\n";

// Regenerates the page in `tree` where `staged` (the delta's paths against the base) holds the Makefile and the page is stale; the
// line to say, or "" where nothing was written. A write that fails, for a Makefile the page cannot be read from, writes nothing and
// is left to the checks that read the page.
// PROCESS: LANDING_WRITES_NO_TRACKED_FILE.compared_file_by_hand_in
pub(super) fn regenerated(tree: &Path, staged: &[String]) -> &'static str {
    if !staged.iter().any(|p| karo_text::makefile::holds(p)) || make_docs::check(tree).code == 0 {
        return "";
    }
    if make_docs::write(tree).code == 0 {
        SAID
    } else {
        ""
    }
}
