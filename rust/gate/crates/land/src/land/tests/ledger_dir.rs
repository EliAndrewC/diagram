//! The fake ledger write's rows (486 T09, `rows_filed.rs`): a write appends to the `--ledger` directory it was given, as a real
//! write would, so the landing's filing finds them in its scratch tree.

use std::path::Path;

/// The next of `queued` (one entry a write, in order) appended to the month file of the `--ledger` directory `args` name; nothing
/// where none is queued or no directory is named.
pub(super) fn append(args: &[String], queued: &mut Vec<String>) {
    let at = args
        .iter()
        .position(|a| a == "--ledger")
        .map(|i| &args[i + 1]);
    if let Some(dir) = at.filter(|_| !queued.is_empty()) {
        let rows = queued.remove(0);
        let file = Path::new(dir).join("2026-12.md");
        std::fs::create_dir_all(dir).unwrap();
        let was = std::fs::read_to_string(&file).unwrap_or_default();
        std::fs::write(&file, format!("{was}{rows}")).unwrap();
    }
}
