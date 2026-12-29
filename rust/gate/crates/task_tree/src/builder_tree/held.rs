// A tree's held paths: what bringing a tree to a target would lose. A git that did not start holds the tree rather than reading as
// nothing held.

use std::path::Path;

use karo_gate_core::blobs;

// A `git status` that names every new file, `ask` running it with the flag for untracked files it is given and `text` its output, with `-z`
// or in lines. Git's cache of the untracked files serves the plain question alone, and `-uall` opens every directory of the tree, a second
// or more where they are not in memory. So the plain one is asked first, and `-uall` only where it names a new directory in place of the
// files in it.
pub fn every_path<T>(ask: impl Fn(&str) -> T, text: impl Fn(&T) -> &[u8]) -> T {
    let plain = ask("-unormal");
    let mut rows = text(&plain).split(|b| [0, b'\n'].contains(b));
    let whole = rows.any(|r| r.starts_with(b"?? ") && (r.ends_with(b"/") || r.ends_with(b"/\"")));
    if whole {
        ask("-uall")
    } else {
        plain
    }
}

// `git status`'s rows of `tree`, `-z`, from a reading of it that was handed on (`karo_base::untracked`), which no file of the disk is looked
// at for; none where none was. A file new since HEAD is `??`, whether or not it is staged.
#[must_use]
pub fn read_rows(tree: &Path) -> Option<String> {
    let read = karo_base::untracked::read_tree(tree)?;
    let diff = ["diff", "-z", "--name-status", "--no-renames", "HEAD", &read];
    let said = crate::git_out(tree, &diff).ok()?;
    let said = String::from_utf8_lossy(&said.stdout).into_owned();
    let words: Vec<&str> = said.split_terminator('\0').collect();
    let rows = words.chunks_exact(2).map(|row| match row[0] {
        "A" => format!("?? {}\0", row[1]),
        letter => format!(" {letter} {}\0", row[1]),
    });
    Some(rows.collect())
}

// The uncommitted paths of `tree` whose content is not `target`'s: what bringing it to `target` would lose ([`held_of`]).
pub fn held(tree: &Path, target: &str) -> Vec<String> {
    let ask = |new: &str| {
        let status = ["status", "--porcelain", "--no-renames", new, "-z"];
        crate::git_out(tree, &status)
    };
    let status = every_path(ask, |said| said.as_ref().map_or(&[][..], |o| &o.stdout));
    held_of(status, &|paths| {
        differing(
            paths,
            blobs::here(tree, paths),
            blobs::at(tree, target, paths),
        )
    })
}

// Those of `paths` whose blob `here` is not its blob `there`. A read that failed tells no sameness, so every path is held: two failed
// reads would else compare as the same empty answer, and the paths as nothing to lose.
pub(super) fn differing(
    paths: &[&str],
    here: Result<Vec<Option<String>>, String>,
    there: Result<Vec<Option<String>>, String>,
) -> Vec<String> {
    let same: Vec<bool> = match (here, there) {
        (Ok(here), Ok(there)) => here.iter().zip(&there).map(|(h, t)| h == t).collect(),
        _ => vec![false; paths.len()],
    };
    let each = paths.iter().zip(same).filter(|(_, same)| !same);
    each.map(|(p, _)| (*p).to_owned()).collect()
}

// [`held`]'s answer from its `git status` and its test of the paths it names, `differing`. A status that did not start (its tries spent,
// `karo_os::spawn`) is one line saying so in place of the paths. Read as an empty status, it would let a handout check the tree out
// over a parked task's work, and a release move it.
pub(super) fn held_of(
    status: std::io::Result<std::process::Output>,
    differing: &dyn Fn(&[&str]) -> Vec<String>,
) -> Vec<String> {
    match status {
        Err(e) => vec![format!(
            "(git status did not start: {e} - its paths unread, so the tree is held)"
        )],
        Ok(o) => {
            let said = String::from_utf8_lossy(&o.stdout);
            let paths: Vec<&str> = said.split('\0').filter_map(|e| e.get(3..)).collect();
            differing(&paths)
        }
    }
}

#[cfg(test)]
mod tests;
