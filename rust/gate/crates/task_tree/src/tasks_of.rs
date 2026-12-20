// A feature's directory, its tasks' text and one task's line, as a brief, the queue and a handout's overlap read them (497 T92: out
// of `builder_brief.rs`, so a handout does not build on the brief).

use std::path::{Path, PathBuf};

use l7r_queue::builder_queue::repairs::staged::MAIN_KEY;
use l7r_records::features::tasks;

// `staging`'s ref.
pub const STAGING: &str = "refs/heads/staging";

// The line of `task` in a feature's tasks, open or archived.
pub fn task_line(all: &str, task: &str) -> Option<String> {
    all.lines()
        .find(|l| {
            let rest = l.trim_start().strip_prefix("- [");
            rest.and_then(|r| r.get(3..))
                .and_then(|r| r.split_whitespace().next())
                == Some(task)
        })
        .map(str::to_owned)
}

// The directory of the one feature `key` names in `clone`, in either layout (498 T04, `l7r_gate_task_base::feature_at`); none where
// it stands nowhere or twice.
#[must_use]
pub fn feature_dir(clone: &Path, key: &str) -> Option<PathBuf> {
    l7r_gate_task_base::feature_at(clone, key).ok()
}

// The feature directory's name and its tasks' text (`tasks.md` and `tasks-done.md`) - at `staged` as `staging` holds them (464
// T144), else the clone's own files; a `why` `main` repair's, `main` and none.
pub fn spec_of(
    clone: &Path,
    key: &str,
    main: bool,
    staged: bool,
) -> Result<(String, String), String> {
    if main {
        return Ok((MAIN_KEY.to_owned(), String::new()));
    }
    let dir = match l7r_gate_task_base::feature_at(clone, key) {
        Ok(dir) => dir,
        Err(why) => {
            return Err(format!(
                "builder-brief: refused - {why} ({})\n",
                clone.display()
            ))
        }
    };
    let name = dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    if staged {
        return Ok((name, tasks::all_text_at(clone, STAGING, key)));
    }
    Ok((name, tasks::all_text(&dir).unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    // Catches a feature found where it stands nowhere, missed where it stands, or a `main` repair read from a feature.
    #[test]
    fn a_feature_s_directory_is_found_in_the_clone_and_a_main_repair_reads_none() {
        let (_dir, root) = crate::world::layout_world("tasks-of-dir");
        let dir = super::feature_dir(&root, "9001").unwrap();
        assert!(dir.ends_with("specs/9001-x"), "{}", dir.display());
        assert_eq!(super::feature_dir(&root, "9999"), None);
        let (name, text) = super::spec_of(&root, "9001", true, false).unwrap();
        assert_eq!((name.as_str(), text.as_str()), (super::MAIN_KEY, ""));
    }
}
