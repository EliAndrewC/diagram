use std::path::Path;

use karo_gate_plan::plan::questions::{change_block, CHANGE};
use karo_gate_plan::plan::rule;
use karo_gate_plan::plan::tooling_line;

// The process change's block, for the file of the task whose line is `line`: "" for map work, where `text` carries it already, and in a tree
// without its page. It goes by the domain and not by the types, so the `questions` field, the lists of the types, does not name it.
//
// # Errors
// The page that does not read as a list's.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
pub(super) fn block(root: &Path, line: &str, text: &str) -> Result<String, String> {
    if !tooling_line(line) || CHANGE.carried(text) || !root.join(CHANGE.page()).is_file() {
        return Ok(String::new());
    }
    change_block(root, rule::of_line(line).unwrap_or_default())
}
