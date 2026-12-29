// The data files the page writer read or looked for, for the generation cache.
//
// WHY: a cached sheet is regenerated when a file it was drawn from changes (the page's stylesheet, script, the modal texts and the
// question fragments its modals link, the map's notes), so `hand-sheet` and `compound` print every file noted here in their reply's
// `reads`, and the pool's generation cache (`rust/gate/crates/pool/src/cache.rs`) holds each in its read table.
//
// A MISS IS A READ: a file the writer looked for and did not find is noted as one it read, since the absence of a modal text or of a map's
// notes shaped the page as much as their text would have. The cache holds its absence, so the file created later regenerates the sheet;
// not noted, it would leave the sheet cached and stale.
//
// PROCESS: MAP_CACHE_SERVES_NO_STALE_MAP.miss_is_read
//
// Research: the page's reads - NONE: bookkeeping for the generation cache, no map decision

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

static READS: LazyLock<Mutex<BTreeSet<PathBuf>>> = LazyLock::new(|| Mutex::new(BTreeSet::new()));

// `path` noted as read: a file, or a path looked for and not there (a miss is a read); a directory is no file the writer reads.
pub fn note(path: &Path) {
    if !path.is_dir() {
        READS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(path.to_path_buf());
    }
}

// `assets/<name>` noted as read: a content file the writer reads through the gate's crates (`content`, the glossary, the knobs).
pub fn asset(tree: &Path, name: &str) {
    note(&tree.join(crate::page::ASSETS).join(name));
}

// Held by a test whose command takes the log, and by one that asks after a note it made ([`noted`]): the tests run side by side in one
// process, and one run's [`take`] would drain another's notes.
#[cfg(test)]
pub static TAKERS: Mutex<()> = Mutex::new(());

// [`TAKERS`] held for the caller's run.
#[cfg(test)]
pub fn taker() -> std::sync::MutexGuard<'static, ()> {
    TAKERS.lock().unwrap_or_else(PoisonError::into_inner)
}

// Every file noted so far, in order, the log emptied.
#[must_use]
pub fn take() -> Vec<PathBuf> {
    let mut reads = std::mem::take(&mut *READS.lock().unwrap_or_else(PoisonError::into_inner));
    // the question pages that a Guesses reference read, which the registry crate logs for itself
    reads.extend(l7r_gate_registry::items::take_read());
    reads.into_iter().collect()
}

// Whether `path` has been noted (and not yet taken): what a test asks, never draining another test's notes.
#[must_use]
pub fn noted(path: &Path) -> bool {
    READS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains(path)
}

#[cfg(test)]
mod tests {
    use super::{note, noted};

    // A Guesses reference `{NNNN#id}` fills its bullet from question NNNN's page, which the registry crate reads past this log.
    // [`super::take`] drains the registry's own log too, so that a change of the page regenerates the sheet.
    #[test]
    fn a_page_a_guesses_reference_read_is_taken_with_the_writer_s_reads() {
        let _log = super::taker();
        let dir = karo_os::tempdir::TempDir::new("reads-ref");
        let page = dir
            .path()
            .join("research/questions/0218-the-compounds-own-shrine-yashikigami.drawing.html");
        std::fs::create_dir_all(page.parent().unwrap()).unwrap();
        std::fs::write(&page, r#"<p>A GUESS.<span class="item" data-item="tree" data-label="GUESS" data-guess="A tree"></span></p>"#).unwrap();
        let shown =
            l7r_gate_registry::items::bullets(dir.path(), "shrine", vec!["{0218#tree}".to_owned()])
                .unwrap();
        assert_eq!(shown, ["A tree"]);
        assert!(super::take().contains(&page));
    }

    // A missing file is noted as one that exists is, so that a file created later (a modal text a kind has none of yet, a map's notes)
    // regenerates the sheet. A directory is no file the writer reads, and is not noted.
    #[test]
    fn a_file_and_a_missing_one_are_noted_and_a_directory_is_not() {
        let _log = super::taker(); // no other test's run drains the log between the notes and the asking
        let dir = karo_os::tempdir::TempDir::new("reads");
        let (here, gone) = (dir.path().join("here.css"), dir.path().join("gone.css"));
        std::fs::write(&here, "x").unwrap();
        note(&here);
        note(&gone);
        note(dir.path());
        assert_eq!(
            (noted(&here), noted(&gone), noted(dir.path())),
            (true, true, false)
        );
    }
}
