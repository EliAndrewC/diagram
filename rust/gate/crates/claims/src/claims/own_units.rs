// The units of some files alone, each as the whole walk reads it (`scope::all_units`), for a caller that asks about one change.
//
// A Rust unit's core holds the value of each constant of its crate that it reads (`reads.rs`), so its own file is not enough. Beside
// it, the files of its crate that define a constant or a function under an all-capitals name the file holds are parsed too. A file
// that defines none of them can answer no name the unit reads, and is left as text.

use std::collections::BTreeSet;
use std::path::Path;

use super::context::{caps, crate_key};
use super::scope::procedure_units;
use super::units::{sources, units_of, Pair, Source};
use crate::record::repo::Fail;

// The units of `files` (Rust sources and the heads of procedure documents, by repository path); none for a file the walk leaves out.
pub(super) fn units_in(root: &Path, files: &BTreeSet<String>) -> Result<Vec<Pair>, Fail> {
    let crates: BTreeSet<&str> = files.iter().map(|f| crate_key(f)).collect();
    let read = sources(root, &|krate| crates.contains(krate))?;
    let wanted = |f: &str| files.contains(f);
    let names: BTreeSet<String> = read
        .iter()
        .filter(|s| wanted(&s.path))
        .flat_map(|s| words(&s.text).filter(|w| caps(w)).map(str::to_owned))
        .collect();
    // a file with a `\r` is kept so that its crate's table is built from the files as they stand, as the walk builds it
    let kept = read
        .into_iter()
        .filter(|s| wanted(&s.path) || !s.as_read || defines(s, &names))
        .map(Source::parsed)
        .collect();
    let mut out = units_of(root, "", kept, true, &wanted);
    out.extend(procedure_units(root, &wanted)?);
    Ok(out)
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty())
}

// Whether a line of the source gives one of `names` right after `const`, `static` or `fn`, where the walk reads an item's name.
fn defines(source: &Source, names: &BTreeSet<String>) -> bool {
    source.text.lines().any(|line| {
        let mut after = false;
        words(line).any(|w| {
            let hit = after && names.contains(w);
            after = ["const", "static", "fn"].contains(&w);
            hit
        })
    })
}

#[cfg(test)]
mod tests;
