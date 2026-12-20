// WHAT A STOPPED BUILDER'S LAST WORDS SAY (497 T66), read for the builder briefed again in its tree: the handoff they name, and whether
// they leave work open. WHY: 494 T74's first builder, 2026-12-20, stopped at its context cap with a green check and a handoff named by
// its session id alone (`877e6b34-....md`, as the cap's exit names a headless builder's), its final message ending with that path and
// `STOP POINT NOT met`; its second was told `it left no report or handoff` and `hand in next`, with a call site, a flow case and the
// plan section still owed.

use std::path::{Path, PathBuf};

// The handoff under `common` the words `said` name last, by whatever path they reach it; none where they name none on file.
pub(super) fn named(common: &Path, said: &str) -> Option<PathBuf> {
    let dir = common.join("l7r-handoffs");
    said.split_whitespace()
        .rev()
        .filter_map(|w| w.rsplit_once("l7r-handoffs/")?.1.split_once(".md"))
        .map(|(stem, _)| dir.join(format!("{stem}.md")))
        .find(|p| p.is_file())
}

// Whether the stopped builder left work open: as the first of its `words` (its final message, then its report) to state its stop point
// says; where none does, whether it left a handoff (`handed`), which is written for work to be done.
pub(super) fn open(words: [&str; 2], handed: bool) -> bool {
    words.into_iter().find_map(unmet).unwrap_or(handed)
}

// Whether `text` says its stop point is not met: by its `STATE:` line, or with none by the words `STOP POINT NOT met` anywhere; none
// where it says neither.
fn unmet(text: &str) -> Option<bool> {
    let bare = text.replace(['*', '`'], "").to_lowercase();
    let state = bare
        .lines()
        .find(|l| l.trim_start_matches(['#', ' ']).starts_with("state:"));
    state.map_or_else(
        || bare.contains("stop point not met").then_some(true),
        |l| Some(l.contains("not met")),
    )
}
