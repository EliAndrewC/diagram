// The sheet as reviewed, found again in git history. Where no copy of the sheet a review read was kept, `make review-fixed` cannot show
// the edit, and a nitpick fixed in the notes would owe the full round. The verdict's content key is a hash of the drawing and the notes
// ([`super::super::files_key`]), so the sheet as reviewed is any pair of versions of the two that hashes to it: each committed version of
// either file, and each file as it reads now (a generated compound's drawing is never committed, and a notes fix leaves it as it was).
//
// Research: the sheet as reviewed found in history - NONE: review bookkeeping, no map decision

use std::path::Path;

use l7r_gate_pool::walk;

use super::super::super::readings::Readings;
use super::super::files_key;
use super::files;
use crate::record::repo::cat_blobs;

// How many commits that changed either of the sheet's files are read, newest first. A sheet's notes change a few times a day at the
// busiest: the sheet this was set by had 15 commits in seven weeks.
const DEPTH: &str = "200";

// The two `paths`' texts at each commit that changed either, newest first, [`DEPTH`] commits back at most.
#[must_use]
pub fn history(clone: &Path, paths: &[String; 2]) -> Vec<[String; 2]> {
    let log = super::super::super::git(
        clone,
        &[
            "log",
            "--format=%H",
            "-n",
            DEPTH,
            "--",
            &paths[0],
            &paths[1],
        ],
    )
    .unwrap_or_default();
    let objects: Vec<String> = log
        .lines()
        .filter(|c| !c.is_empty())
        .flat_map(|c| paths.iter().map(move |p| format!("{c}:{p}")))
        .collect();
    cat_blobs(clone, &objects)
        .chunks(2)
        .map(|pair| [pair[0].clone(), pair[1].clone()])
        .collect()
}

// Find the sheet `on` as the review that wrote content key `at` read it - its files now in `folder`, or a version git holds - and
// keep it in `kept`, as [`super::keep`] would have: whether it was found.
pub fn recover(
    clone: &Path,
    (folder, on): (&Path, &str),
    at: &str,
    kept: &Path,
    by: &Readings,
) -> bool {
    // the sheet's own pool folder holds its history, wherever the review tree's copy of it is
    let pool = walk(clone);
    let pool = pool.folder(on).map_or(folder, |m| m.dir.as_path());
    let rel = pool.strip_prefix(clone).unwrap_or(pool);
    let names = files(on);
    let paths = names
        .clone()
        .map(|f| rel.join(f).to_string_lossy().into_owned());
    let now = |f: &str| std::fs::read(folder.join(f)).unwrap_or_default();
    let (mut svgs, mut notes) = (vec![now(&names[0])], vec![now(&names[1])]);
    for [svg, note] in (by.history)(&paths) {
        svgs.push(svg.into_bytes());
        notes.push(note.into_bytes());
    }
    for v in [&mut svgs, &mut notes] {
        v.sort();
        v.dedup();
    }
    let found = svgs.iter().find_map(|s| {
        notes
            .iter()
            .find(|n| files_key(on, s, n) == at)
            .map(|n| (s, n))
    });
    found.is_some_and(|(svg, note)| {
        let _ = std::fs::remove_dir_all(kept);
        std::fs::create_dir_all(kept)
            .and_then(|()| std::fs::write(kept.join(&names[0]), svg))
            .and_then(|()| std::fs::write(kept.join(&names[1]), note))
            .is_ok()
    })
}
