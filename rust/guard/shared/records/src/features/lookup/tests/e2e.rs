// What the real git takes by a feature's pathspecs: no description of it stands in for how git reads a pattern.

use l7r_base::tool::ask;

use super::{old_path, pathspecs, put, TempDir};

#[test]
fn the_pathspecs_take_a_file_of_every_feature_and_none_deeper() {
    let d = TempDir::new("lookup-pathspecs");
    for rel in [
        "specs/1-a/tasks.md",
        "specs/1-a/fixture/tasks.md",
        "specs/open/features/2-b/tasks.md",
        "specs/closed/features/3-c/tasks.md",
    ] {
        put(&d, rel, "x");
    }
    for words in [&["init", "-q"][..], &["add", "-A"]] {
        assert!(ask(&d, "git", words, "").ok());
    }
    let specs = pathspecs("tasks.md");
    let words: Vec<&str> = std::iter::once("ls-files")
        .chain(specs.iter().map(String::as_str))
        .collect();
    let found = ask(&d, "git", &words, "").out;
    let want =
        "specs/1-a/tasks.md\nspecs/closed/features/3-c/tasks.md\nspecs/open/features/2-b/tasks.md";
    assert_eq!(found, want);
    assert_eq!(old_path("1-a", "tasks.md"), "specs/1-a/tasks.md");
}
