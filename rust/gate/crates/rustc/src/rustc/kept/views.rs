// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
// THE VIEWS OF RUST FILES KEPT FOR EVERY TREE. A file's views (`code.rs`) are a function of its path and its content, and each tree keeps those
// of its own files. A builder's tree moves to another commit with each task, though, and each tree then read and hashed anew every file
// that had moved, which another tree had read before it: three quarters of what a pick of tests computed (S2366, 2026-12-28). So
// what a tree lacks is looked for in one list of them all, beside the shared repository, before the file itself is read, where it
// lacks many ([`MOVED`]).
//
// Both lists have one form: the first line the stamp of the code that computes a view, and a line a view. One under another stamp is not
// read, and is written over. Each is replaced whole by a rename, so of two runs that write at once one is lost, and what it alone had is
// computed again by the next that asks.

use std::collections::BTreeMap;
use std::path::Path;

use super::code::View;

// How many times one tree's files the shared list may hold before it starts again from one tree's.
// PROCESS: GUESS - room for the versions a day's branches hold, at some 2 MB a tree's worth
const TREES: usize = 4;

// How many files a tree's own list must lack for the shared one to be read. An edit moves a few, which cost less to compute than the
// whole shared list to read and write again; a new commit moves many.
// PROCESS: GUESS - some 20 files' views take what reading and writing the list does
pub(in crate::rustc) const MOVED: usize = 20;

// The views kept in `file` under `stamp`; none where there is no such list.
pub(super) fn read(file: &Path, stamp: &str) -> Option<BTreeMap<String, View>> {
    let text = std::fs::read_to_string(file).ok()?;
    let mut lines = text.lines();
    (lines.next() == Some(stamp)).then(|| lines.filter_map(View::parse).collect())
}

// `views` kept in `file` under `stamp`; a file that cannot be written keeps nothing, and the next run computes them again.
pub(super) fn write(file: &Path, stamp: &str, views: &BTreeMap<String, View>) {
    let body: String = views.iter().map(|(at, v)| v.line(at)).collect();
    let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
    let _ = std::fs::create_dir_all(file.parent().unwrap_or(Path::new(".")));
    if std::fs::write(&tmp, format!("{stamp}\n{body}")).is_ok() {
        let _ = std::fs::rename(&tmp, file);
    }
}

// The list every tree shares, read once and only where a tree's own lacks a view.
pub(super) struct Shared<'a> {
    file: Option<&'a Path>,
    stamp: &'a str,
    held: Option<BTreeMap<String, View>>,
    grew: bool,
}

impl<'a> Shared<'a> {
    pub(super) const fn at(file: Option<&'a Path>, stamp: &'a str) -> Self {
        Shared {
            file,
            stamp,
            held: None,
            grew: false,
        }
    }

    // The view kept under `at`, else the one `made` computes, which is then kept for the other trees.
    pub(super) fn or_made(
        &mut self,
        at: &str,
        made: impl FnOnce() -> Option<View>,
    ) -> Option<View> {
        let (file, stamp) = (self.file, self.stamp);
        let read = || file.and_then(|f| read(f, stamp)).unwrap_or_default();
        let held = self.held.get_or_insert_with(read);
        if let Some(view) = held.get(at) {
            return Some(view.clone());
        }
        let view = made()?;
        held.insert(at.to_owned(), view.clone());
        self.grew = true;
        Some(view)
    }

    // The list written where a view was added to it: `now`, one tree's views, alone where it has grown past [`TREES`] times them.
    pub(super) fn keep(self, now: &BTreeMap<String, View>) {
        if let (Some(file), Some(held), true) = (self.file, &self.held, self.grew) {
            let whole = held.len() <= now.len() * TREES;
            write(file, self.stamp, if whole { held } else { now });
        }
    }
}
