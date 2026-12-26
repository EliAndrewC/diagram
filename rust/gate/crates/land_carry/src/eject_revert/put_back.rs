// The files of the record put back as the tip has them, all in one pass.

use std::collections::HashSet;
use std::path::Path;

use super::super::carry::foresee::{fed, rows_of};
use super::super::io;

// Puts each of `paths` in the index and the working tree as `tip` has it: written out, or removed where `tip` lacks it. An unmerged path
// is merged by it.
//
// Three git calls serve them all, however many they are: one lists `tip`'s rows, one sets the index and one writes the files. With two
// calls a path, each writing the whole index, the revert of a move of 2,150 files ran past 12 minutes (2026-12-26, S1964).
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.record_stays
pub(super) fn put_back(tree: &Path, tip: &str, paths: &[String]) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let rows = rows_of(tree, tip, paths)?;
    // every path leaves the index first, its unmerged stages with it, so a file may take the place of a directory and the reverse
    let none = "0".repeat(40);
    let gone = paths.iter().map(|p| format!("0 {none}\t{p}\0"));
    let info = gone.collect::<String>() + &rows;
    fed(tree, &["update-index", "-z", "--index-info"], &info)?;
    let held: Vec<&str> = rows
        .split_terminator('\0')
        .filter_map(|r| Some(r.split_once('\t')?.1))
        .collect();
    let stays: HashSet<&str> = held.iter().copied().collect();
    for path in paths {
        let file = tree.join(path);
        if file.is_file() || file.is_symlink() {
            std::fs::remove_file(&file).map_err(io)?;
        }
        if !stays.contains(path.as_str()) {
            // as `git rm` does, a directory left empty goes too; one that holds a file is not removed and ends it
            let mut dirs = file.ancestors().skip(1);
            while dirs.next().is_some_and(|d| std::fs::remove_dir(d).is_ok()) {}
        }
    }
    let named: String = held.iter().map(|p| format!("{p}\0")).collect();
    let write = ["checkout-index", "-q", "-u", "-z", "--stdin"];
    fed(tree, &write, &named)
}
