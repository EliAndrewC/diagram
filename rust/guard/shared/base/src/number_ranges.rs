// A directory whose files each open with a number (`20700-lined canal.json`), filed in one folder for every ten thousand numbers: the
// folder `20000` holds 20000 to 29999. The registry of cited works and the glossary's terms are read so, since a directory of more than
// 5,000 files of its own is refused. A directory is split once it holds one such folder: until then a new file goes directly in it. A file
// lying directly in a split one is read too: a branch cut before the split may bring one in.

use std::path::{Path, PathBuf};

// How many numbers a folder holds. Numbers go up by ten, so a folder has about a thousand files.
// PROCESS: NONE (how wide a folder's range is; the ceiling it keeps under is another setting's)
const WIDTH: u64 = 10_000;

// The folder a number is filed in: its range's first number, in five digits.
#[must_use]
pub fn folder(number: u64) -> String {
    format!("{:05}", number / WIDTH * WIDTH)
}

// Whether a name is one [`folder`] gives.
#[must_use]
pub fn is_folder(name: &str) -> bool {
    name.bytes().all(|b| b.is_ascii_digit()) && name.parse().is_ok_and(|n: u64| folder(n) == name)
}

// Whether `dir` is split into number folders.
#[must_use]
pub fn is_split(dir: &Path) -> bool {
    inside(dir).iter().any(|p| is_number_folder(p))
}

// Where a new file `name` goes under `dir`: in its number folder where `dir` is split, else directly in `dir`.
#[must_use]
pub fn new_file(dir: &Path, name: &str) -> PathBuf {
    if is_split(dir) {
        place(dir, name)
    } else {
        dir.join(name)
    }
}

fn is_number_folder(path: &Path) -> bool {
    is_folder(&name_of(path)) && path.is_dir()
}

fn inside(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect()
}

// Where the file `name` belongs under a split `dir`; directly in `dir` where the name opens with no number.
#[must_use]
pub fn place(dir: &Path, name: &str) -> PathBuf {
    let digits = name.split_once('-').map_or("", |(d, _)| d);
    match digits.parse() {
        Ok(number) => dir.join(folder(number)).join(name),
        Err(_) => dir.join(name),
    }
}

// Everything in `dir` but its number folders, then everything in those, in no order; none where `dir` cannot be read.
#[must_use]
pub fn listed(dir: &Path) -> Vec<PathBuf> {
    let (folders, mut out): (Vec<PathBuf>, Vec<PathBuf>) =
        inside(dir).into_iter().partition(|p| is_number_folder(p));
    out.extend(folders.iter().flat_map(|f| inside(f)));
    out
}

// The directory split into number folders that a file of it is in: its folder's parent, or its own where it lies directly there.
#[must_use]
pub fn home(file: &Path) -> Option<&Path> {
    let folder = file.parent()?;
    if is_folder(&name_of(folder)) {
        folder.parent()
    } else {
        Some(folder)
    }
}

// Whether a file lies in a number folder that is not its own.
#[must_use]
pub fn misplaced(file: &Path) -> bool {
    home(file).is_some_and(|h| file.parent() != Some(h) && file != place(h, &name_of(file)))
}

// A path's last name, "" for one that has none.
#[must_use]
pub fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
