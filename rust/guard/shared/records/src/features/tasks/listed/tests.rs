// The spec files read by object id over a scratch repository, held to git's own answer by name; and over two commits given as values, which
// starts no git.

use super::*;
use karo_os::tempdir::TempDir;

fn run(root: &Path, args: &[&str]) {
    let name = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(root, &[&name[..], args].concat()).unwrap();
}

// `root` made a repository held in memory.
fn held(root: &Path) {
    karo_os::testkit::git::run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    run(root, &["add", "-A"]);
    run(root, &["commit", "-qm", rel]);
}

// The open tasks `list` of the feature `9-x`, or of another directory under `specs/open/features/`, committed.
fn tasks(root: &Path, home: &str, list: &str) {
    karo_os::testkit::tasks::put(&root.join("specs/open/features").join(home), list);
    run(root, &["add", "-A"]);
    run(root, &["commit", "-qm", home]);
}

// `LIST_FROM` names: the first two files a revision may hold, the rest it lacks.
fn many() -> Vec<String> {
    let lacked = (2..LIST_FROM).map(|i| format!("open/features/9-x/gone-{i}.md"));
    let held = [
        "open/features/9-x/tasks/F9.T1.md",
        "closed/features/8-y/plan.md",
    ]
    .map(str::to_owned);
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
    put(root, "specs/open/features/9-x/tasks/F9.T1.md", "one\n");
    put(root, "specs/closed/features/8-y/plan.md", "plan\n");
    let rels = many();
    let few = &rels[..1];
    assert!(read(root, "main", few).is_none(), "few names, nothing kept");
    let first = read(root, "main", &rels).unwrap();
    assert_eq!(first.len(), LIST_FROM);
    assert_eq!(
        first["open/features/9-x/tasks/F9.T1.md"].as_deref(),
        Some("one\n")
    );
    assert_eq!(
        first["closed/features/8-y/plan.md"].as_deref(),
        Some("plan\n")
    );
    assert_eq!(first.values().flatten().count(), 2);
    assert_eq!(text(read(root, "main", &["9-x"]), "9-x"), None);
    put(root, "specs/open/features/9-x/tasks/F9.T1.md", "two\n");
    assert_eq!(
        text(read(root, "main", few), "open/features/9-x/tasks/F9.T1.md").as_deref(),
        Some("two\n"),
        "few names over a kept listing, the branch moved"
    );
}

// Two commits, each of one spec file, `turn one` and `turn two`: git's answers for them given on this thread.
const TURNS: [(&str, &str); 2] = [("1", "turn one\n"), ("2", "turn two\n")];

fn whole(digit: &str) -> String {
    digit.repeat(40)
}

// How many listings and file reads `read` asked of git over [`TURNS`]. A commit `1` has the spec root `a1`, and that the
// file `b1`; any other question ends the test.
fn over_turns(read: impl FnOnce(&Path)) -> (usize, usize) {
    let counted = std::rc::Rc::new(Cell::new((0, 0)));
    let count = std::rc::Rc::clone(&counted);
    let answer = move |cmd: &Command, input: &str| {
        let args: Vec<_> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
        let (last, (lists, reads)) = (args[args.len() - 1], count.get());
        let root = |n: &str| format!("a{n}").repeat(20);
        let file = |n: &str| format!("b{n}").repeat(20);
        let turn = |is: &dyn Fn(&str) -> bool| TURNS.into_iter().find(|(n, _)| is(n)).unwrap();
        let said = match args[2] {
            "rev-parse" => root(turn(&|n| last == format!("{}:specs", whole(n))).0),
            "ls-tree" => {
                count.set((lists + 1, reads));
                let id = file(turn(&|n| last == root(n)).0);
                format!("100644 blob {id}\topen/features/9-x/tasks/F9.T1.md\0")
            }
            _ => {
                count.set((lists, reads + 1));
                let text = turn(&|n| input.trim() == file(n)).1;
                format!("{} blob {}\n{text}\n", input.trim(), text.len())
            }
        };
        Some(std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: said.into_bytes(),
            stderr: Vec::new(),
        })
    };
    let before = karo_os::spawn::answering(Some(std::rc::Rc::new(answer)));
    read(Path::new("/no-such-repository/turns"));
    karo_os::spawn::answering(before);
    counted.get()
}

// Would catch: a commit asked by its id listed for a few names, or read from another commit's listing.
#[test]
fn a_commit_is_listed_for_many_names_alone() {
    let [(one, first), (two, _)] = TURNS;
    let rels = many();
    let asked = over_turns(|dir| {
        let at = |rev: &str, n: usize| read(dir, &whole(rev), &rels[..n]);
        assert_eq!(
            text(at(one, LIST_FROM), "open/features/9-x/tasks/F9.T1.md").as_deref(),
            Some(first)
        );
        assert!(at(two, 1).is_none(), "another commit, few names");
        assert_eq!(
            text(at(one, 1), "open/features/9-x/tasks/F9.T1.md").as_deref(),
            Some(first),
            "the listed commit"
        );
    });
    assert_eq!(asked, (1, 1));
}

// Would catch: the two ends of a filing, read in turn for each feature it moves, listed again at every turn or their files read again.
#[test]
fn two_commits_read_in_turn_are_listed_and_read_once_each() {
    let asked = over_turns(|dir| {
        for (rev, held) in [TURNS; 3].concat() {
            let got = text(
                read(dir, &whole(rev), &many()),
                "open/features/9-x/tasks/F9.T1.md",
            );
            assert_eq!(got.as_deref(), Some(held));
        }
    });
    assert_eq!(asked, (2, 2));
}

// Would catch: a revision git cannot name, or one with no spec root, answered as holding nothing rather than left to git by name.
#[test]
fn a_revision_with_no_listing_is_left_to_git() {
    let t = TempDir::new("specs-listed-none");
    let root = t.path();
    held(root);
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
    tasks(root, "9-x", "- [ ] T1 one\n");
    let times = std::cell::Cell::new(0);
    let made = |what: &str| {
        of_root(root, "main", what, |at| {
            times.set(times.get() + 1);
            super::super::TextsAt::new(root, at).get("9").to_owned()
        })
    };
    assert_eq!(
        (made("a"), times.get()),
        ("- [ ] T1 [touches: none] one\n".to_owned(), 1)
    );
    assert_eq!(
        (made("a"), times.get()),
        ("- [ ] T1 [touches: none] one\n".to_owned(), 2)
    );
    let _ = read(root, "main", &many());
    assert_eq!((made("a"), made("a"), times.get()).2, 3);
    let _ = made("b");
    assert_eq!(times.get(), 4);
    tasks(root, "9-x", "- [ ] T1 two\n");
    assert_eq!(
        (made("a"), times.get()),
        ("- [ ] T1 [touches: none] two\n".to_owned(), 5)
    );
    let _ = read(root, "main", &many());
    let mut moving = 0;
    let moves = of_root(root, "main", "c", |at| {
        moving += 1;
        tasks(root, "9-x", "- [ ] T1 three\n");
        super::super::TextsAt::new(root, at).get("9").to_owned()
    });
    assert_eq!(moves, "- [ ] T1 [touches: none] two\n");
    let next = |text: &str| of_root(root, "main", "c", |_| text.to_owned());
    assert_eq!((next("four").as_str(), moving), ("four", 1));
    // the moved branch is listed, so its text is kept
    assert_eq!(next("five"), "four");
    let cut = of_root(root, "main", "d", |_| {
        failed();
        String::new()
    });
    let after = of_root(root, "main", "d", |_| "six".to_owned());
    assert_eq!((cut.as_str(), after.as_str()), ("", "six"));
}

// Would catch: the standalone tasks' files listed or read again at each reading of one branch, a file read from the wrong one of their two
// folders, and a moved branch read as it stood.
#[test]
fn the_standalone_tasks_of_a_branch_are_listed_and_read_once() {
    use crate::features::{lookup::At, task_file};
    let t = TempDir::new("specs-listed-standalone");
    let root = t.path();
    run(root, &["init", "-q", "-b", "main"]);
    for i in 1..=LIST_FROM {
        let path = root.join(format!("specs/open/standalone-tasks/S{i}.md"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, format!("standalone {i}\n")).unwrap();
    }
    put(
        root,
        "specs/closed/standalone-tasks/S900.md",
        "closed 900\n",
    );
    let counted = std::rc::Rc::new(Cell::new((0, 0)));
    let count = std::rc::Rc::clone(&counted);
    let before =
        karo_os::spawn::answering(Some(std::rc::Rc::new(move |cmd: &Command, _: &str| {
            let has = |word: &str| usize::from(cmd.get_args().any(|a| a == word));
            let (lists, reads) = count.get();
            count.set((lists + has("ls-tree"), reads + has("cat-file")));
            None
        })));
    let stands = || task_file::listed(At::Tree(root), None).unwrap();
    let read = || task_file::listed(At::Rev(root, "main"), None).unwrap();
    for _ in 0..3 {
        assert_eq!(read(), stands());
    }
    // the folder's own listing, asked before any is kept, then the spec root's; the open files in one read, the closed one in another
    assert_eq!(counted.get(), (2, 2));
    karo_os::spawn::answering(before);
    let text = |rel: &str| {
        let dir = "specs/closed/standalone-tasks/";
        super::super::blobs(root, "main", dir, &[rel])[rel].clone()
    };
    assert_eq!(text("S900.md").as_deref(), Some("closed 900\n"));
    assert_eq!(text("S1.md"), None);
    put(root, "specs/closed/standalone-tasks/S901.md", "---\n");
    assert_eq!(read(), stands());
    assert_eq!(read().len(), LIST_FROM + 2);
}

// Would catch: a directory beside the spec root, or one whose name only opens with its name, answered from the spec root's listing.
#[test]
fn a_directory_outside_the_spec_root_is_left_to_git() {
    let own = |path: &str| super::own(path);
    assert_eq!(own("specs").as_deref(), Some(""));
    assert_eq!(own("specs/open/").as_deref(), Some("open/"));
    assert_eq!((own("specs-old/open"), own("docs/specs")), (None, None));
    let made = over_turns(|dir| {
        let at = whole("1");
        let asked = |d: &str| under(dir, &at, &[d.to_owned()]);
        assert_eq!(asked("specs/open/"), None, "nothing kept");
        let _ = read(dir, &at, &many());
        let file = "specs/open/features/9-x/tasks/F9.T1.md".to_owned();
        assert_eq!(asked("specs/open/"), Some(vec![file]));
        assert_eq!(asked("docs/specs/"), None);
    });
    assert_eq!(made, (1, 1), "the listing and the file read for it");
}

// Would catch: a ranking's reads each asking git where the branch stands, a text made in it asking again, and a branch that moves in it
// read at two commits or leaving a text of the one kept as the other's.
#[test]
fn a_ranking_asks_where_a_branch_stands_once_and_reads_it_at_one_commit() {
    let t = TempDir::new("specs-listed-ranking");
    let root = t.path();
    run(root, &["init", "-q", "-b", "main"]);
    tasks(root, "9-x", "- [ ] T1 ranking one\n");
    let rev = "refs/heads/main";
    let one =
        |rels: &[String]| text(read(root, rev, rels), "open/features/9-x/tasks/F9.T1.md").unwrap();
    let made = |what: &str| {
        of_root(root, rev, what, |at| {
            super::super::TextsAt::new(root, at).get("9").to_owned()
        })
    };
    let asked = std::rc::Rc::new(Cell::new(0));
    let count = std::rc::Rc::clone(&asked);
    let answers = std::rc::Rc::new(move |cmd: &Command, _: &str| {
        let asks = cmd.get_args().any(|a| a == "rev-parse");
        count.set(count.get() + usize::from(asks));
        None
    });
    let reading = ref_tips::Reading::begin();
    let before = karo_os::spawn::answering(Some(answers));
    for rels in [&many()[..], &many()[..1], &many()[..1]] {
        assert!(one(rels).contains("title: ranking one\n"));
    }
    for what in ["a", "b", "a"] {
        assert_eq!(made(what), "- [ ] T1 [touches: none] ranking one\n");
    }
    karo_os::spawn::answering(before);
    assert_eq!(asked.get(), 2, "the commit, and its spec root");
    tasks(root, "9-x", "- [ ] T1 ranking two\n");
    let still = (one(&many()[..1]), made("c"));
    assert!(still.0.contains("title: ranking one\n"), "{}", still.0);
    assert_eq!(still.1, "- [ ] T1 [touches: none] ranking one\n");
    drop(reading);
    let moved = (one(&many()), made("c"));
    assert!(moved.0.contains("title: ranking two\n"), "{}", moved.0);
    assert_eq!(moved.1, "- [ ] T1 [touches: none] ranking two\n");
}

// Would catch: a branch that moved since it was listed read by git itself for each text made of it, the listing never brought up to it
// (S1728), and one listed again for each text.
#[test]
fn a_moved_branch_is_listed_once_for_all_that_is_made_of_it() {
    let t = TempDir::new("specs-listed-moved");
    let root = t.path();
    run(root, &["init", "-q", "-b", "main"]);
    for n in 1..=6 {
        tasks(root, &format!("{n}-x"), &format!("- [ ] T1 moved {n}\n"));
    }
    let rev = "refs/heads/main";
    let _ = read(root, rev, &many());
    tasks(root, "1-x", "- [ ] T1 moved again\n");
    let counted = std::rc::Rc::new(Cell::new((0, 0)));
    let count = std::rc::Rc::clone(&counted);
    let before =
        karo_os::spawn::answering(Some(std::rc::Rc::new(move |cmd: &Command, _: &str| {
            let has = |word: &str| usize::from(cmd.get_args().any(|a| a == word));
            let (lists, reads) = count.get();
            // the spec root's listing and a feature's own files, not the two asks that name the features
            count.set((lists + has("-r"), reads + has("cat-file")));
            None
        })));
    let reading = ref_tips::Reading::begin();
    let made = |n: usize| {
        let read = |at: &str| {
            super::super::TextsAt::new(root, at)
                .get(&n.to_string())
                .to_owned()
        };
        of_root(root, rev, &format!("moved {n}"), read)
    };
    let texts: Vec<String> = (1..=6).chain(1..=6).map(made).collect();
    drop(reading);
    karo_os::spawn::answering(before);
    assert_eq!(texts[0], "- [ ] T1 [touches: none] moved again\n");
    assert_eq!(texts[5], "- [ ] T1 [touches: none] moved 6\n");
    assert_eq!(texts[..6], texts[6..]);
    // one listing, and each feature's file read by its id once
    assert_eq!(counted.get(), (1, 6));
}

// Would catch: the listing one test reads twice dropped between the two by the commits other tests ask on their own threads, as in
// check-4035 and check-4050 (S1755).
#[test]
fn commits_asked_on_another_thread_leave_this_ones_listing_kept() {
    let dir = Path::new("/no-such-repository/kept-by-thread");
    let commit = |n: usize| format!("{n:040x}");
    let keep = |n: usize| kept(|k| k.keep(dir, &commit(n), (commit(n), Arc::default())));
    let holds = |n: usize| listing(dir, &commit(n), &commit(n), false).is_some();
    keep(1);
    std::thread::scope(|s| {
        s.spawn(|| (2..=1 + crate::features::recent::KEPT).for_each(keep));
    });
    assert!(holds(1));
    // on one thread the last few alone stay kept, as in a run
    (2..=1 + crate::features::recent::KEPT).for_each(keep);
    assert!(!holds(1));
}
