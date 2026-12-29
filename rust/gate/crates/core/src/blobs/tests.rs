use super::{at, here, kept};
use crate::ci::fixtures::{commit, held_repo, put, repo};
use karo_os::testkit::git::asked;

// `git hash-object` of "a" and a line end
const A: &str = "78981922613b2afb6025042ff6bd878ac1994e85";

fn ids(of: &[Option<String>]) -> Vec<Option<&str>> {
    of.iter().map(Option::as_deref).collect()
}

// Would catch an id given to another path than its own where one between them is missing, and a git started for each path.
#[test]
fn each_path_has_its_own_id_and_an_absent_one_none_by_one_git() {
    let dir = held_repo("blobs");
    commit(&dir, "a.md", "a\n");
    commit(&dir, "d/c.md", "c\n");
    put(&dir, "c.md", "c\n");
    let before = asked();
    let work = here(&dir, &["a.md", "gone.md", "c.md", "d"]).unwrap();
    let held = at(&dir, "HEAD", &["a.md", "c.md", "d/c.md"]).unwrap();
    assert_eq!(asked() - before, 2);
    let (a, c) = (Some(A), Some("f2ad6c76f0115a6ba5b00456a849810e7ec0af20"));
    assert_eq!(ids(&work), [a, None, c, None]);
    assert_eq!(ids(&held), [a, None, c]);
}

// Would catch a link told as the file it leads to, or as absent where it leads to a folder or nowhere: a hand-in would hold a commit's
// own link as lost. By real git: the one held in memory commits a link as the file it leads to.
#[test]
fn a_link_has_the_id_a_commit_gives_it_whatever_it_leads_to() {
    let dir = repo("blobs-links");
    put(&dir, "d/a.md", "a\n");
    let links = [("file", "d/a.md"), ("folder", "d"), ("nowhere", "gone")];
    for (name, to) in links {
        std::os::unix::fs::symlink(to, dir.join(name)).unwrap();
    }
    let paths = ["file", "d/a.md", "folder", "nowhere"];
    let work = here(&dir, &paths).unwrap();
    assert_eq!(work[1].as_deref(), Some(A));
    commit(&dir, "b.md", "b\n");
    assert_eq!(at(&dir, "HEAD", &paths).unwrap(), work);
}

// Would catch a kept blob that cannot be read back, a file's or a link's.
#[test]
fn a_kept_blob_can_be_read_back() {
    let dir = repo("blobs-kept");
    put(&dir, "d/a.md", "a\n");
    std::os::unix::fs::symlink("d", dir.join("folder")).unwrap();
    let ids = kept(&dir, &["d/a.md", "folder"]).unwrap();
    let read = |id: &Option<String>| {
        let mut git = std::process::Command::new("git");
        git.arg("-C").arg(&*dir);
        git.args(["cat-file", "-p", id.as_deref().unwrap()]);
        String::from_utf8(karo_os::spawn::output(&mut git).unwrap().stdout).unwrap()
    };
    assert_eq!(ids.iter().map(read).collect::<Vec<_>>(), ["a\n", "d"]);
}

#[test]
fn no_git_is_run_for_no_path_nor_for_files_that_are_not_there() {
    let dir = held_repo("blobs-none");
    let before = asked();
    assert_eq!(here(&dir, &["gone.md"]), Ok(vec![None]));
    assert_eq!(at(&dir, "HEAD", &[]), Ok(vec![]));
    assert_eq!(asked() - before, 0);
}

// Would catch a path past the bar, where the commit is listed whole, told otherwise than one under it.
#[test]
fn more_paths_than_a_command_line_takes_are_read_from_one_whole_listing() {
    let dir = held_repo("blobs-whole");
    commit(&dir, "a.md", "a\n");
    let names: Vec<String> = (0..super::NAMED).map(|n| format!("gone{n}.md")).collect();
    let mut paths: Vec<&str> = names.iter().map(String::as_str).collect();
    paths.push("a.md");
    let before = asked();
    let held = at(&dir, "HEAD", &paths).unwrap();
    assert_eq!(asked() - before, 1);
    assert_eq!(held.iter().flatten().collect::<Vec<_>>(), [A]);
    assert_eq!(held.last().unwrap().as_deref(), Some(A));
}

// An unread path told as absent would compare as the same as another unread one: a lost file would read as arrived.
#[test]
fn an_answer_that_is_not_whole_is_an_error_never_an_absent_file() {
    let dir = held_repo("blobs-short");
    put(&dir, "a\nb.md", "a\n");
    put(&dir, "a.md", "a\n");
    let why = here(&dir, &["a.md", "a\nb.md"]).unwrap_err();
    assert_eq!(why, "git hash-object: \"a\\nb.md\" holds a line end");
    let why = at(&dir, "no-such", &["a.md"]).unwrap_err();
    assert!(why.starts_with("git ls-tree no-such: fatal"), "{why}");
    let silent = karo_os::spawn::answering(Some(std::rc::Rc::new(|_, _| {
        std::process::Command::new("true").output().ok()
    })));
    let said = here(&dir, &["a.md"]);
    karo_os::spawn::answering(silent);
    let why = "git hash-object answered 0 of 1 paths".to_owned();
    assert_eq!(said, Err(why));
}
