// The check bundles and the search passes, written on the repository's own disk from the start: `/tmp/karo-check` and `/tmp/karo-pass` are
// made links into the kept folder, so every tool, contract and saved reply names them as before. What is written there stands its
// `KARO_SWEEP_KEPT_DAYS` under one path, where a move would leave a resumed session's path empty.

use std::os::unix::fs::{symlink, MetadataExt as _};
use std::path::Path;
use std::process::{Command, Stdio};

use super::super::super::disk::free;
use super::{held, kept_root, leftovers, live_paths, size, under, Item, Part, Round};

// The folders of `/tmp` that stand in the kept folder, by their name in both.
pub(super) const GROUPS: [&str; 2] = ["karo-check", "karo-pass"];

impl Round<'_> {
    // Each group's place in `/tmp` made a link to its folder in the kept one. A folder that stands there, as a tool makes one in a new
    // container, is copied, changed for the link in one step, and what was written meanwhile copied after it; it is removed only then, and
    // only where no process holds it. A sweep cut short, or a copy that fails, leaves it aside for the next.
    // PROCESS: DISK_SWEPT_BY_AGE.bundles_on_image
    pub(super) fn homed(&mut self) {
        let c = self.c;
        let root = kept_root(c);
        for group in GROUPS {
            if !self.act || self.late(1.0) {
                return;
            }
            let (at, home) = (c.tmp.join(group), root.join(group));
            let aside = c.tmp.join(format!("{group}-moving"));
            let room = std::fs::create_dir_all(&home).is_ok()
                && free(&home).is_some_and(|f| f > c.floor + size(&at) + size(&aside));
            if !room || under(&root, &home).is_none() || leftovers::credentials_kept(&at) {
                continue;
            }
            match std::fs::symlink_metadata(&at) {
                Err(_) => drop(symlink(&home, &at)),
                Ok(m) if m.is_dir() && m.uid() == c.uid && !aside.is_dir() => {
                    swap(&at, &home, &aside, &root);
                }
                Ok(_) => {}
            }
            let bytes = size(&aside);
            let let_go = || live_paths(&c.proc).is_some_and(|live| !held(&live, &aside));
            if aside.is_dir() && copy(&aside, &home) && let_go() {
                let item = Item {
                    path: aside,
                    bytes,
                    why: "",
                };
                if super::super::remove(&item) {
                    self.sum(Part::Moved, bytes);
                }
            }
        }
    }
}

// The folder `at` changed for a link to `home`, itself left at `aside`; where that fails, `at` stays the folder it was.
fn swap(at: &Path, home: &Path, aside: &Path, root: &Path) {
    // a link left where a move by hand took a bundle would be copied onto the bundle itself
    for entry in std::fs::read_dir(at).into_iter().flatten().flatten() {
        if std::fs::read_link(entry.path()).is_ok_and(|to| to.starts_with(root)) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    // the long copy, made while the tools still use the folder; the one after the change takes what this one missed
    let _ = copy(at, home);
    let _ = std::fs::remove_file(aside);
    let linked = symlink(home, aside).is_ok();
    if !linked || !ran("mv", &["--exchange", "--no-copy", "-T", "--"], aside, at) {
        let _ = std::fs::remove_file(aside);
    }
}

// What `from` holds copied into `to`, but for a file that is there as new.
fn copy(from: &Path, to: &Path) -> bool {
    ran("cp", &["-a", "--update", "-T", "--"], from, to)
}

fn ran(tool: &str, args: &[&str], from: &Path, to: &Path) -> bool {
    let mut run = Command::new(tool);
    run.args(args).args([from, to]).stderr(Stdio::null());
    run.status().is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests;
