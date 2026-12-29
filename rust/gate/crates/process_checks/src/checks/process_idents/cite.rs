// The citations, read by the claims crate's `process::cite`, so that the process claims and this check read the very same ones:
// re-exported under the names this check's modules use.

use std::path::Path;

use karo_gate_process_claims::process::each::each;

pub(super) use karo_gate_process_claims::process::cite::{of, read, under, Citation};

// The citations of `files` alone, in their order; none of a file that is read for none ([`under`]), or cannot be read.
// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
pub(super) fn in_files(root: &Path, files: &[String]) -> Vec<Citation> {
    let read = |path: &String| {
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        of(path, &text)
    };
    let files: Vec<String> = files.iter().filter(|f| under(f)).cloned().collect();
    each(&files, read).into_iter().flatten().collect()
}
