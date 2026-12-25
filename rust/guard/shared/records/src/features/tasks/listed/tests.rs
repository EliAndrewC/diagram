// The spec files read by object id over a scratch repository, held to git's own answer by name.

use super::*;
use l7r_base::tempdir::TempDir;

fn run(root: &Path, args: &[&str]) {
    let name = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(root, &[&name[..], args].concat()).unwrap();
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    run(root, &["add", "-A"]);
    run(root, &["commit", "-qm", rel]);
}

// `LIST_FROM` names: the first two files a revision may hold, the rest it lacks.
fn many() -> Vec<String> {
    let lacked = (2..LIST_FROM).map(|i| format!("9-x/gone-{i}.md"));
    let held = ["9-x/tasks.md", "closed/features/8-y/plan.md"].map(str::to_owned);
    held.into_iter().chain(lacked).collect()
}

fn text(read: Option<HashMap<String, Option<String>>>, rel: &str) -> Option<String> {
    read.unwrap()[rel].clone()
}

// Would catch: a kept listing or text served once its branch moved, a file read under another's name, a directory read as a file, and
// a lacked file answered with a text.
#[test]
fn many_names_are_read_as_git_reads_them_and_a_moved_branch_is_seen() {
    let t = TempDir::new("specs-listed");
    let root = t.path();
    run(root, &["init", "-q", "-b", "main"]);
    put(root, "specs/9-x/tasks.md", "one\n");
    put(root, "specs/closed/features/8-y/plan.md", "plan\n");
    let rels = many();
    let few = &rels[..1];
    assert!(read(root, "main", few).is_none(), "few names, nothing kept");
    let first = read(root, "main", &rels).unwrap();
    assert_eq!(first.len(), LIST_FROM);
    assert_eq!(first["9-x/tasks.md"].as_deref(), Some("one\n"));
    assert_eq!(
        first["closed/features/8-y/plan.md"].as_deref(),
        Some("plan\n")
    );
    assert_eq!(first.values().flatten().count(), 2);
    assert_eq!(text(read(root, "main", &["9-x"]), "9-x"), None);
    put(root, "specs/9-x/tasks.md", "two\n");
    assert_eq!(
        text(read(root, "main", few), "9-x/tasks.md").as_deref(),
        Some("two\n"),
        "few names over a kept listing, the branch moved"
    );
}

// Would catch: a commit asked by its id listed for a few names, or read from another commit's listing.
#[test]
fn a_commit_is_listed_for_many_names_alone() {
    let t = TempDir::new("specs-listed-commit");
    let root = t.path();
    run(root, &["init", "-q", "-b", "main"]);
    let head = || git(root, &["rev-parse", "HEAD"]).unwrap().trim().to_owned();
    put(root, "specs/9-x/tasks.md", "one\n");
    let one = head();
    put(root, "specs/9-x/tasks.md", "two\n");
    let two = head();
    let rels = many();
    let at = |rev: &str, n: usize| read(root, rev, &rels[..n]);
    assert_eq!(
        text(at(&one, LIST_FROM), "9-x/tasks.md").as_deref(),
        Some("one\n")
    );
    assert!(at(&two, 1).is_none(), "another commit, few names");
    assert_eq!(
        text(at(&one, 1), "9-x/tasks.md").as_deref(),
        Some("one\n"),
        "the listed commit"
    );
}

// Would catch: a revision git cannot name, or one with no spec root, answered as holding nothing rather than left to git by name.
#[test]
fn a_revision_with_no_listing_is_left_to_git() {
    let t = TempDir::new("specs-listed-none");
    let root = t.path();
    run(root, &["init", "-q", "-b", "main"]);
    put(root, "a.md", "a\n");
    for rev in ["main", "no-such-rev"] {
        assert!(read(root, rev, &many()).is_none(), "{rev}");
    }
}

// Would catch: a text made of one spec root served for another, or kept where no listing says which roots are still asked.
#[test]
fn what_is_made_of_a_root_is_made_once_while_it_stands() {
    let t = TempDir::new("specs-listed-made");
    let root = t.path();
    run(root, &["init", "-q", "-b", "main"]);
    put(root, "specs/9-x/tasks.md", "- [ ] T1 one\n");
    let times = std::cell::Cell::new(0);
    let made = |what: &str| {
        of_root(root, "main", what, || {
            times.set(times.get() + 1);
            super::super::TextsAt::new(root, "main").get("9").to_owned()
        })
    };
    assert_eq!((made("a"), times.get()), ("- [ ] T1 one\n".to_owned(), 1));
    assert_eq!((made("a"), times.get()), ("- [ ] T1 one\n".to_owned(), 2));
    let _ = read(root, "main", &many());
    assert_eq!((made("a"), made("a"), times.get()).2, 3);
    let _ = made("b");
    assert_eq!(times.get(), 4);
    put(root, "specs/9-x/tasks.md", "- [ ] T1 two\n");
    assert_eq!((made("a"), times.get()), ("- [ ] T1 two\n".to_owned(), 5));
    let _ = read(root, "main", &many());
    let mut moving = 0;
    let moves = of_root(root, "main", "c", || {
        moving += 1;
        put(root, "specs/9-x/tasks.md", "- [ ] T1 three\n");
        "three".to_owned()
    });
    assert_eq!(moves, "three");
    let next = |text: &str| of_root(root, "main", "c", || text.to_owned());
    assert_eq!((next("four").as_str(), moving), ("four", 1));
    let _ = read(root, "main", &many());
    let cut = of_root(root, "main", "c", || {
        failed();
        String::new()
    });
    assert_eq!((cut.as_str(), next("five").as_str()), ("", "five"));
}

// Would catch: a text kept past its release, for as long as the process lives, or one lost to the next reading.
#[test]
fn a_release_keeps_nothing_and_the_next_reading_reads_again() {
    let t = TempDir::new("specs-listed-release");
    let root = t.path();
    run(root, &["init", "-q", "-b", "main"]);
    put(root, "specs/9-x/tasks.md", "a text of this test alone\n");
    let rels = many();
    let asked = |n: usize| read(root, "main", &rels[..n]);
    let first = text(asked(LIST_FROM), "9-x/tasks.md");
    let id = files(root, "main", 1).unwrap()["9-x/tasks.md"].clone();
    assert!(kept(|k| k.texts.contains_key(&id)));
    release(&root.join("beside"));
    assert!(asked(1).is_some(), "another repository's release");
    release(root);
    assert!(asked(1).is_none(), "the listing went");
    assert!(!kept(|k| k.texts.contains_key(&id)), "and its text");
    assert_eq!(text(asked(LIST_FROM), "9-x/tasks.md"), first);
    assert_eq!(first.as_deref(), Some("a text of this test alone\n"));
}
