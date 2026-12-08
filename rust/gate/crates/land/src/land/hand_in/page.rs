//! THE MAKE-TARGETS PAGE REGENERATED AT HAND-IN (474 T39): a hand-in whose staged delta changes the Makefile writes
//! `docs/generated/make-targets.html` again where it is stale, before the first pass, so the commit carries the page beside the Makefile.
//! WHY: on 2026-12-02 the page went stale on main twice (the direct route at about 08:00Z, and 463 T116/T117's layout targets),
//! every session's `make quick` red until one ran `make docs`: at `hand-in-base` `staged` no first pass is asked, and the carry
//! regenerates the page only where it conflicts, so a hand-in that changed the Makefile alone landed without it. A delta that leaves
//! the Makefile alone leaves the page alone (a stale base page is the change that made it stale's to mend, never an unrelated task's).

use std::path::Path;

use l7r_gate_cohort::make_docs;

/// The line the hand-in's reply carries where the page was regenerated.
pub(super) const SAID: &str =
    "hand-in: docs/generated/make-targets.html regenerated: the Makefile changed (474 T39)\n";

/// Regenerates the page in `tree` where `staged` (the delta's paths against the base) holds the Makefile and the page is stale; the
/// line to say, or "" where nothing was written. A write that fails (a Makefile the page cannot be read from) writes nothing and is
/// left to the checks that read the page, as the landing's own regeneration leaves it.
pub(super) fn regenerated(tree: &Path, staged: &[String]) -> &'static str {
    if !staged.iter().any(|p| p == "Makefile") || make_docs::check(tree).code == 0 {
        return "";
    }
    if make_docs::write(tree).code == 0 {
        SAID
    } else {
        ""
    }
}
