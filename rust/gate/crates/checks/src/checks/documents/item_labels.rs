// Every engine claim on a tagged item holds its tag's class (`l7r_gate_claims::claims::item_labels`), over the real tree: a relabel on a
// page names here each claim to flip, with the backing to write.

use std::path::Path;

pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    l7r_gate_claims::claims::item_labels::check(root)
        .unwrap_or_else(|e| vec![format!("the engine's claims cannot be read: {e:?}")])
}
