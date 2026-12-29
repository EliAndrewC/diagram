// What a write of a claims index may drop: a row goes with its claim, never because the tool that writes could not read the claim's file.
// A tool built before a claimed document moved reads none of it, and takes each of its rows for a claim that is gone.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use karo_gate_core::split_doc;

use crate::record::repo::{read_universal, Fail};
use crate::rows::Index;
use crate::verbs::Out;

// The file an index key's unit stands in.
fn file_of(key: &str) -> &str {
    key.split_once("::").map_or(key, |p| p.0)
}

// Whether `path`, in which this tool found no claim, holds one all the same: `mark`, which opens a claim, is still in the file or in
// one of the parts it is split into; or it is one of `documents`, those this tool reads for claims by name, and the tree has moved it.
fn unread(root: &Path, path: &str, mark: &str, documents: &[&str]) -> Result<bool, Fail> {
    let read = |p: &str| read_universal(&root.join(p));
    let Some(head) = read(path)? else {
        return Ok(documents.contains(&path));
    };
    Ok(split_doc::whole(head, path, read)?.contains(mark))
}

// Puts back into `rows`, about to be written, every row of `index` whose whole file this tool could not read ([`unread`]), and names
// each such file with its count; `found` is the files it did find a claim in.
pub fn keep_unread(
    root: &Path,
    found: &HashSet<&str>,
    index: &Index,
    rows: &mut Index,
    mark: &str,
    documents: &[&str],
    o: &mut Out,
) -> Result<(), Fail> {
    let mut files: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
    for key in index.keys().filter(|k| !found.contains(file_of(k))) {
        files.entry(file_of(key)).or_default().push(key);
    }
    for (path, keys) in files {
        if !unread(root, path, mark, documents)? {
            continue;
        }
        for k in &keys {
            rows.insert((*k).clone(), index[k.as_str()].clone());
        }
        o.warn(&format!("claims: {} row(s) of {path} kept as they stood: this tool finds no claim there, and the file moved or still holds some. A tool older than this tree misreads it: run the command again with KARO_GATE_OWN_BUILD=1", keys.len()));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
