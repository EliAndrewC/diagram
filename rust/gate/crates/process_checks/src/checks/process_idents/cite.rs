// The citations, read by the claims crate's `process::cite`, so that the process claims and this check read the very same ones:
// re-exported under the names this check's modules use.

use std::path::Path;

use l7r_gate_process_claims::process::each::each;

pub(super) use l7r_gate_process_claims::process::cite::{of, read, Citation, CITED};

// The citations of `files` alone, in their order; none of a file that is not under [`CITED`], or cannot be read.
// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
pub(super) fn in_files(root: &Path, files: &[String]) -> Vec<Citation> {
    let read = |path: &String| {
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        of(path, &text)
    };
    let under = |f: &&String| {
        let within = |dir: &&str| {
            f.strip_prefix(*dir)
                .is_some_and(|r| r.is_empty() || r.starts_with('/'))
        };
        CITED.iter().any(within)
    };
    let files: Vec<String> = files.iter().filter(under).cloned().collect();
    each(&files, read).into_iter().flatten().collect()
}
