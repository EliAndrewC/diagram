// The commits that touched files of the record, read in one walk: a walk of its own for each file cost half a second on the real record,
// for 63 pop-ups 32.1 of a run's 73.9 processor seconds (511 T56).

use std::collections::HashSet;
use std::path::Path;

use karo_text::data_dir;

use crate::record::repo::git;

// A commit that touched some of the files asked about.
pub struct Touch {
    pub rev: String,
    // when it was committed, in epoch seconds
    pub at: f64,
    // the files it touched, of those asked about
    pub names: HashSet<String>,
}

// Each commit of HEAD's history touching `names`, newest first, with the names it touched; no name, no walk. `-c` lists a merge's files
// that differ from every parent: a file as its merge resolved it stands in no other commit.
#[must_use]
pub fn touching(root: &Path, names: &[String]) -> Vec<Touch> {
    if names.is_empty() {
        return Vec::new();
    }
    let mut args = vec![
        "log",
        "-c",
        "--format=%x00%H %ct",
        "--name-only",
        "--no-renames",
        "HEAD",
        "--",
    ];
    // a file of the map data's folder is asked for by both its names, and told by the one the code uses
    let asked = data_dir::both(names);
    args.extend(asked.iter().map(String::as_str));
    git(root, &args)
        .split('\0')
        .filter_map(|entry| {
            let mut lines = entry.lines().filter(|l| !l.is_empty());
            let (rev, at) = lines.next()?.split_once(' ')?;
            Some(Touch {
                rev: rev.to_owned(),
                at: at.parse().ok()?,
                names: lines.map(|l| data_dir::named(l).into_owned()).collect(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
