// The research index written: its live rows, with those of a file this tool could not read (`keep_unread`).

use std::collections::HashSet;
use std::path::Path;

use karo_gate_process_claims::saved::keep_unread;
use karo_gate_process_claims::verbs::Out;

use super::index::{live_rows, moved, save_index, Cur, Index, INDEX};
use super::units::PROCEDURES;
use crate::record::repo::Fail;

// Writes the research index's live rows, and returns what it wrote: with them the rows of a file this tool could not read
// ([`keep_unread`]), and each moved claim's row until `rekey` carries it to its new key.
pub(super) fn save_live(root: &Path, cur: &Cur, index: &Index, o: &mut Out) -> Result<Index, Fail> {
    let mut rows = live_rows(cur, index);
    for old in moved(cur, index).into_values() {
        let row = index[&old].clone();
        rows.insert(old, row);
    }
    let found: HashSet<&str> = cur.iter().map(|r| r.unit.path.as_str()).collect();
    let documents = PROCEDURES.iter().map(|(doc, _)| *doc).collect::<Vec<_>>();
    keep_unread(root, &found, index, &mut rows, "Research:", &documents, o)?;
    save_index(&root.join(INDEX), &rows)?;
    Ok(rows)
}

#[cfg(test)]
mod tests;
