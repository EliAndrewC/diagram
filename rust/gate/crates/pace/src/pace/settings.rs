// WHOSE LIMITS AND STEPS' LIST A LOOK HOLDS ITS FIGURES TO. A look that is kept reads them as `develop` holds them: a tree that stands behind it
// has others, and what the look asked of its reader would be answered already. One that is only printed reads its caller's tree, so that a limit
// may be tried before it lands.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::path::Path;

#[derive(Clone, Copy)]
pub enum Settings<'a> {
    // The files of this tree.
    Tree(&'a Path),
    // The files on `develop`, in the clone of this git directory.
    Develop(&'a Path),
}

impl Settings<'_> {
    // The text of the file `path`.
    //
    // # Errors
    // It could not be read; the words name it.
    pub fn text(self, path: &str) -> Result<String, String> {
        match self {
            Self::Tree(tree) => {
                let at = karo_text::settings_dir::at(tree, path);
                std::fs::read_to_string(&at).map_err(|e| format!("{}: {e}", at.display()))
            }
            Self::Develop(common) => super::git(common, &["show", &format!("develop:{path}")]),
        }
    }
}
