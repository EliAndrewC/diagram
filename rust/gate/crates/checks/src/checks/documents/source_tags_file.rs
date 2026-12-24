// The source tags' file, which `source-applicability`'s bundle carries, is in step with the vocabulary it is derived from. The tool's own
// message names the command that writes it again.

use std::path::Path;

pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let said = l7r_gate_research::tools::contract::run(&["--check".to_owned()], root);
    super::super::tree_scans::told(said.map(|s| (s.code, s.stderr)))
}
