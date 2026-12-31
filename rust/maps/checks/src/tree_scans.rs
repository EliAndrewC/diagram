// `check tree-scans [ROOT]`: the rules of the maps' and the record's text that only a read of the whole tree can ask. `karo-gate check
// tree-scans`, a step of `make static`, starts it beside the tools' own and answers with both. A new one is a function and a row here.

use std::path::{Path, PathBuf};

use karo_gate_tree::scans::{run, told, Scan};

use crate::Outcome;

const SCANS: &[Scan] = &[
    ("build-closure", l7r_gate_owed::answer_code::scan),
    ("citation-inventory", crate::citation_inventory::scan),
    ("item-labels", item_labels),
    ("modal-files", l7r_gate_registry::scan::files),
    ("modal-labels", l7r_gate_registry::scan::labels),
    ("modal-split-pointer", crate::modal_split_pointer::scan),
    ("question-pages", crate::question_size::scan),
    ("research-boxes", crate::research_boxes::scan),
    ("review-contracts", crate::settlement_review_contract::scan),
    ("source-tags", source_tags),
];

// The running build of the tools, whose targets, scripts and `source/` serve this project: what a scan looks for here and the tools hold is
// looked for there. An empty path, which holds nothing, where the account has no home.
pub(super) fn running() -> PathBuf {
    karo_os::kept_build::tools().map_or_else(PathBuf::new, |t| karo_os::kept_build::link(&t))
}

// Every engine claim on a tagged item holds its tag's class (`l7r_gate_claims::claims::item_labels`): a relabel on a page names here each
// claim to flip, with the backing to write.
fn item_labels(root: &Path) -> Vec<String> {
    l7r_gate_claims::claims::item_labels::check(root)
        .unwrap_or_else(|e| vec![format!("the engine's claims cannot be read: {e:?}")])
}

// The source tags' file, which `source-applicability`'s bundle carries, is in step with the vocabulary it is derived from. The tool's own
// message names the command that writes it again.
fn source_tags(root: &Path) -> Vec<String> {
    let said = l7r_gate_research::tools::contract::run(&["--check".to_owned()], root);
    told(said.map(|s| (s.code, s.stderr)))
}

pub(super) fn cli(args: &[String]) -> Outcome {
    let given = args.first().map_or(".", String::as_str);
    let root = std::fs::canonicalize(given).unwrap_or_else(|_| PathBuf::from(given));
    run(SCANS, &root)
}

#[cfg(test)]
mod tests;
