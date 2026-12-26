// The page's content in `map-data/interactive/assets/*.json`: the prose a reader sees stands there and not in code, outside the paths
// the engine key is made of (`rust/gate/crates/tree/src/delta.rs`), so that a change of its wording does not count as a change of the
// engine. The loader has no schema on purpose: it refuses a file that is not JSON, and what the file must hold is for its reader to check.

use std::path::Path;

use serde_json::Value;

use crate::{Error, Result};

// Where the assets are, from the tree's root.
pub const ASSETS: &str = l7r_text::map_data_path!("interactive/assets");

// The parsed JSON of `<tree>/<ASSETS>/<name>`.
//
// # Errors
// A file that cannot be read (`OSError`) or is not JSON (`JSONDecodeError`), each in the library's words.
pub fn content(tree: &Path, name: &str) -> Result<Value> {
    let path = tree.join(ASSETS).join(name);
    let text = l7r_gate_core::record::read_text(&path)
        .map_err(|e| Error::new("OSError", format!("{e}: '{}'", path.display())))?;
    crate::json(&text).map_err(|e| Error::new("JSONDecodeError", e))
}

#[cfg(test)]
mod tests;
