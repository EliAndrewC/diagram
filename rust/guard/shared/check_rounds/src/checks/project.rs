// The words a page check's subjects hold now, asked of the project whose tree is judged: `subject-blocks` of `.settings/project/bundles.toml`
// is given `{"subjects": [...]}` on its input, and prints an object of each subject's blocks, in order. This crate is built on no reader of
// a project's pages.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
// PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::json;

// Each subject's blocks, by its name.
pub type Blocks = BTreeMap<String, Vec<String>>;

const LISTED: (&str, &str) = ("bundles", "subject-blocks");

// The blocks of `subjects` in the tree at `root`; none where there is no subject, or the project has no such list. It is asked in a
// hook, so nothing is built for it, and it is asked once a dispatch, before the state's lock is taken. A tree whose list is from before the
// line is asked by its checkout's.
//
// # Errors
// The list cannot be read, neither the tree nor its checkout has the line, or the program could not be started, failed, or printed no such object.
pub fn subject_blocks(root: &Path, subjects: &[String]) -> Result<Blocks, String> {
    if subjects.is_empty() {
        return Ok(Blocks::new());
    }
    let on = json!({ "subjects": subjects }).to_string();
    let Some(said) = karo_os::listed::told_in_hook(root, LISTED, &on)? else {
        return Ok(Blocks::new());
    };
    serde_json::from_str(&said)
        .map_err(|e| format!("the project's `{}` printed no blocks: {e}", LISTED.1))
}

#[cfg(test)]
pub(super) mod tests;
