// A file only moved when its bytes stood at the base.

use super::moved_only;
use crate::ci::fixtures::{commit, put, repo};

#[test]
fn the_same_bytes_at_a_new_path_are_moved_and_an_edit_is_not() {
    let dir = repo("moves");
    commit(&dir, "old.md", "same\n");
    put(&dir, "new.md", "same\n");
    put(&dir, "edited.md", "different\n");
    let names = [
        "new.md".to_owned(),
        "edited.md".to_owned(),
        "gone.md".to_owned(),
        String::new(),
    ];
    let moved = moved_only(&dir, "HEAD", &names);
    assert_eq!(moved.into_iter().collect::<Vec<_>>(), ["new.md"]);
    assert!(moved_only(&dir, "", &names).is_empty());
    assert!(moved_only(&dir, "HEAD", &["gone.md".to_owned()]).is_empty());
}

// 2,500 paths: their ids (41 bytes each, ~100 KiB) overflow git's output pipe, which hung the whole check when the paths were
// written before the output was read (2026-12-21, a coordinator task-add's house-style-delta on 1,945 files).
#[test]
fn more_paths_than_a_pipe_holds_are_hashed_without_waiting_forever() {
    let dir = repo("moves-many");
    commit(&dir, "old.md", "kept\n");
    let names: Vec<String> = (0..2500).map(|i| format!("f{i}.md")).collect();
    for name in &names {
        put(&dir, name, if name == "f7.md" { "kept\n" } else { name });
    }
    let moved = moved_only(&dir, "HEAD", &names);
    assert_eq!(moved.into_iter().collect::<Vec<_>>(), ["f7.md"]);
}
