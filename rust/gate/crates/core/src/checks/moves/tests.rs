// A file only moved when its bytes stood at the base.

use super::moved_only;
use crate::ci::fixtures::{commit, held_repo as repo, put};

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

// Would catch an id given to another path than its own: each of many paths, asked in one go, has its own answer. That a list longer than
// a pipe holds is written while its answers are read is `l7r_base::spawn::fed`'s, tested there on a real pipe.
#[test]
fn many_paths_are_hashed_in_one_question_each_with_its_own_answer() {
    let dir = repo("moves-many");
    commit(&dir, "old.md", "kept\n");
    let names: Vec<String> = (0..12).map(|i| format!("f{i}.md")).collect();
    for name in &names {
        put(&dir, name, if name == "f7.md" { "kept\n" } else { name });
    }
    let moved = moved_only(&dir, "HEAD", &names);
    assert_eq!(moved.into_iter().collect::<Vec<_>>(), ["f7.md"]);
}
