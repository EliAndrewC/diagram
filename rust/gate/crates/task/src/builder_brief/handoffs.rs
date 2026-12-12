//! The files a brief names beside the handoffs, in the common git directory every pool tree shares: a build half's handoff (477
//! T171) and a conversion's source notes (477 T410).

use std::path::{Path, PathBuf};

/// The build half's handoff for feature `key`'s `bundle`: `<key>-<tasks>-build.md` (477 T171: keyed by task alone, 483 T02's
/// build half wrote over another feature's `T02-build.md`). A handoff written under the old name, `<tasks>-build.md`, is still
/// read where the new one is not written and it names this feature's task (`483 T02`), so a build half briefed before the change
/// reaches its closing half and another feature's same-numbered handoff never does.
pub(super) fn handoff_of(common: &Path, key: &str, bundle: &[String]) -> PathBuf {
    let dir = common.join("l7r-handoffs");
    let tasks = bundle.join("-");
    let keyed = dir.join(format!("{key}-{tasks}-build.md"));
    let legacy = dir.join(format!("{tasks}-build.md"));
    let ours = bundle.first().is_some_and(|t| {
        std::fs::read_to_string(&legacy).is_ok_and(|text| text.contains(&format!("{key} {t}")))
    });
    if !keyed.is_file() && ours {
        legacy
    } else {
        keyed
    }
}

/// A conversion's source notes for feature `key`'s `bundle`, where written: `<key>-<tasks>-sources.md` beside the handoffs (477
/// T410; `docs/process/process-format.md`, "The conversion's source notes") - which source holds each reason and figure, with path
/// and line, so a fix round reads them in place of every source (483 T33's fix round 1 spent 6 of its 14.7 minutes rereading).
/// Keyed as a build half's handoff is, so another feature's or task's notes never reach this brief; no sweep takes them, a fix
/// round coming after the conversion's landing.
pub(super) fn sources_of(common: &Path, key: &str, bundle: &[String]) -> Option<PathBuf> {
    let notes = common
        .join("l7r-handoffs")
        .join(format!("{key}-{}-sources.md", bundle.join("-")));
    notes.is_file().then_some(notes)
}
