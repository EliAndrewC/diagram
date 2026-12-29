// A file whose comments alone changed keeps the time of its last compile in a builder's tree, and in any other one that holds its very
// bytes again; one put back at the time it was saved is compiled.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use karo_os::os_lock::{asked, LOCK_EX, LOCK_NB, LOCK_UN};
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{write as register, Tree};

use super::runlock::taker;
use super::{fakes, world_at, World};
use crate::checks::scratch;
use crate::rustc::kept::same_code::{
    around, give, give_back, lines_said, takes, time, Takes, RECORD,
};
use crate::Reply;

const CODE: &str = "// one\nfn f() {}\n";
const REWORDED: &str = "// two\n// three\n\nfn f() {}\n";
const OTHER: &str = "fn g() {}\n";

// A tree of the pool with `rust/a/src/lib.rs` in it, and the world of a run there.
struct Pool {
    root: TempDir,
    world: World,
    _target: TempDir,
}

fn ago(secs: u64) -> SystemTime {
    SystemTime::now() - Duration::from_secs(secs)
}

fn reply(code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: String::new(),
        code,
    }
}

impl Pool {
    fn new() -> Self {
        let (root, target) = (scratch("same-code"), scratch("same-code-target"));
        std::fs::create_dir_all(root.join("rust/a/src")).unwrap();
        fakes::held(&root);
        std::fs::create_dir_all(root.join(".git")).unwrap();
        let tree = Tree {
            tree: root.canonicalize().unwrap(),
            feature: String::new(),
            tasks: Vec::new(),
            since: String::new(),
        };
        register(&root.join(".git"), &[tree]).unwrap();
        let world = world_at(&root, &target, "none".to_owned());
        let pool = Self {
            root,
            world,
            _target: target,
        };
        pool.put(CODE, 100);
        fakes::commit(&pool.root, "one");
        pool
    }

    // The same tree as the lane's or a session's: the pool names none.
    fn lanes() -> Self {
        let pool = Self::new();
        register(&pool.root.join(".git"), &[]).unwrap();
        pool
    }

    fn lib(&self) -> PathBuf {
        self.root.join("rust/a/src/lib.rs")
    }

    // The file put in place with a time `secs` ago, as `tar` or `cp -p` does: its time.
    fn put(&self, text: &str, secs: u64) -> SystemTime {
        std::fs::write(self.lib(), text).unwrap();
        assert!(give(&self.lib(), ago(secs)));
        self.at()
    }

    // How many files the launchers are told were given an old time.
    fn told(&self) -> usize {
        let list = karo_text::layout::own_git_dir(&self.root).join(karo_text::given_times::LIST);
        std::fs::read_to_string(list).unwrap().lines().count()
    }

    fn at(&self) -> SystemTime {
        time(&self.lib()).unwrap()
    }

    // A run of `cmd`: the file's time as its builds find it.
    fn run(&self, cmd: &str) -> SystemTime {
        self.go(cmd, false)
    }

    // The same, and whether its builds begin a unit, as cargo does for a file at a new time.
    fn go(&self, cmd: &str, begins: bool) -> SystemTime {
        let found = std::cell::Cell::new(None);
        around(&self.world, cmd, &|| {
            found.set(Some(self.at()));
            if begins {
                self.unit("debug", SystemTime::now());
            }
            // a build outlasts a tick of the file system's clock, by which the record closes
            std::thread::sleep(Duration::from_millis(20));
            reply(0)
        });
        found.get().unwrap()
    }

    // A run of `cmd` that compiles the file: its new time.
    fn anew(&self, cmd: &str) -> SystemTime {
        let began = SystemTime::now();
        let found = self.go(cmd, true);
        assert!(found >= began, "{cmd}: an old time");
        found
    }

    // A unit cargo began at `at`, in the profile `dir`.
    fn unit(&self, dir: &str, at: SystemTime) {
        let unit = self.world.target.join(dir).join(".fingerprint/a-1");
        std::fs::create_dir_all(&unit).unwrap();
        std::fs::write(unit.join("invoked.timestamp"), "").unwrap();
        assert!(give(&unit.join("invoked.timestamp"), at));
    }
}

// Catches a comment that compiles its crate again, at the second change as at the first, and code that would not be compiled.
// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn a_change_of_comments_keeps_the_time_and_one_of_code_does_not() {
    let pool = Pool::new();
    pool.unit("debug", ago(90));
    let first = pool.run("test");
    for text in [REWORDED, CODE, "fn f() {}\n"] {
        pool.put(text, 50);
        assert_eq!(pool.run("test"), first, "{text}");
        assert_eq!(pool.told(), 1, "{text}");
    }
    pool.put(OTHER, 40);
    let other = pool.anew("check");
    // a comment of code git holds no copy of
    pool.put("// said\nfn g() {}\n", 35);
    assert_eq!(pool.run("test"), other);
    // the code of before is a change again, though the tree held it once
    pool.put(CODE, 30);
    pool.anew("test");
}

// Catches the whole tree asked of git at the end of a run that built nothing, a record that a build has outdated left standing, and an edit
// no build has read taken for the code of the last one.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn the_record_is_written_again_only_where_a_unit_was_begun() {
    let pool = Pool::new();
    let first = pool.go("test", true);
    let at = pool.root.join(".git").join(RECORD);
    let text = || std::fs::read_to_string(&at).unwrap();
    let record = text();
    pool.run("test");
    pool.put(OTHER, 40);
    let other = pool.run("test");
    assert!(other != first);
    assert_eq!(text(), record);
    // nothing has read that edit, so the code of the last build has its time again
    pool.put(REWORDED, 30);
    assert_eq!(pool.run("test"), first);
    pool.put(OTHER, 20);
    pool.anew("test");
    assert_ne!(text(), record);
    // and now the first code is the change
    pool.put(CODE, 10);
    pool.anew("test");
}

// Catches git asked of the whole tree at a run's two ends, where the files whose time moved are known (S2373): the run of an edit, a red
// one, a lint's and promotion's; and what a build left under `rust/target` listed as a crate's.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn git_is_asked_of_the_files_that_moved_alone() {
    for pool in [Pool::new(), Pool::lanes()] {
        let left = pool.root.join("rust/target/left.json");
        std::fs::create_dir_all(left.parent().unwrap()).unwrap();
        std::fs::write(&left, "{}").unwrap();
        pool.go("test", true);
        let inner = karo_os::spawn::answering(None).unwrap();
        let asked = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&asked);
        karo_os::spawn::answering(Some(Rc::new(move |cmd: &Command, input: &str| {
            let word = cmd.get_args().nth(2).unwrap().to_string_lossy();
            seen.borrow_mut()
                .push((word.into_owned(), input.to_owned()));
            inner(cmd, input)
        })));
        pool.put(OTHER, 40);
        pool.anew("test");
        around(&pool.world, "test", &|| reply(1));
        pool.go("lint", true);
        let asked = asked.borrow();
        let words: BTreeSet<&str> = asked.iter().map(|(word, _)| word.as_str()).collect();
        assert!(words.contains("hash-object"), "{words:?}");
        let whole = ["status", "ls-files", "diff"];
        assert!(!whole.iter().any(|w| words.contains(w)), "{words:?}");
        let most = asked.iter().map(|(_, input)| input.lines().count()).max();
        assert_eq!(most, Some(1), "{asked:?}");
        let record = std::fs::read_to_string(pool.root.join(".git").join(RECORD)).unwrap();
        assert!(!record.contains("left.json"), "{record}");
    }
}

// Catches an old time given over a build of other code that no run recorded: a launcher's, a killed run's, or one still at work.
// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn a_build_since_the_last_run_leaves_every_time_new() {
    let pool = Pool::new();
    pool.run("test");
    pool.put(REWORDED, 50);
    pool.unit(
        "cover-joined/target/debug",
        SystemTime::now() + Duration::from_secs(9),
    );
    pool.anew("test");

    let pool = Pool::new();
    pool.run("test");
    pool.put(REWORDED, 50);
    std::fs::create_dir_all(pool.world.target.join("tool")).unwrap();
    let lock = File::create(pool.world.target.join("tool/.cargo-lock")).unwrap();
    assert!(asked(&lock, LOCK_EX | LOCK_NB).unwrap());
    pool.anew("test");
    // the record that run closed beside a cargo at work vouches for no time either
    // let go by name: a child another test forks just now holds a copy of the handle, and a drop alone leaves the lock to it
    assert!(asked(&lock, LOCK_UN).unwrap());
    drop(lock);
    pool.put(CODE, 40);
    let newer = pool.anew("test");
    // and the next one's does
    pool.put(REWORDED, 30);
    assert_eq!(pool.run("test"), newer);
}

// Catches a file edited while a run went on, recorded at the time and the code the run began with.
// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn an_edit_during_a_run_is_recorded_as_it_stands() {
    let pool = Pool::new();
    around(&pool.world, "test", &|| {
        std::fs::write(pool.lib(), OTHER).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        reply(0)
    });
    pool.put(CODE, 10);
    pool.anew("test");
}

// Catches an edit made between the reading of a file and its old time, left standing under that time.
// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn an_edit_made_as_the_time_is_given_has_a_new_one() {
    let pool = Pool::new();
    let old = ago(500);
    assert_eq!(give_back(&pool.lib(), old, CODE), Some(pool.lib()));
    assert_eq!(pool.at(), old);
    assert_eq!(give_back(&pool.lib(), old, OTHER), None);
    assert!(pool.at() > ago(400));
    assert_eq!(give_back(&pool.root.join("gone.rs"), old, CODE), None);
}

// Catches a coverage run or a lint that reads lines of a text the file no longer has, and a fresh run that is not.
// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn a_check_that_reads_lines_compiles_the_text_as_it_is() {
    for cmd in ["cover", "lint"] {
        let pool = Pool::new();
        let first = pool.run(cmd);
        assert_eq!(pool.run(cmd), first, "an unchanged file keeps its time");
        pool.put(REWORDED, 50);
        assert_eq!(pool.run("test"), first);
        assert!(pool.run(cmd) > first, "{cmd}");
    }
    assert_eq!(takes("test", true), Some(Takes::Text));
    assert_eq!(takes("hamlet", false), Some(Takes::Code));
    assert_eq!(takes("format", true), None);
}

// Catches a file another compiles in as text left at an old time: that other's text would be the old one. And catches a path that cannot
// be the file's, which would compile every file of its name.
// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn a_file_held_as_text_is_compiled_at_any_change() {
    let named = "const A: &str = include_str!(\"lib.rs\");\n";
    let built = "const A: &str = include_str!(concat!(env!(\"D\"), \"/../a/src/\", $x));\n";
    let handed =
        "macro_rules! m { ($x:expr) => { include_str!($x) } }\nconst A: &str = m!(\"lib.rs\");\n";
    let other =
        "const A: &str = include_str!(concat!(\"../fixtures/\", $x, \".rs\"));\n// lib.rs\"\n";
    for (by, held) in [(named, true), (built, true), (handed, true), (other, false)] {
        let pool = Pool::new();
        std::fs::write(pool.root.join("rust/a/src/b.rs"), by).unwrap();
        let first = pool.run("test");
        pool.put(REWORDED, 50);
        assert_eq!(pool.run("test") != first, held, "{by}");
    }
}

// Catches a format looked at, and a directory that is no git tree given a record.
// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn no_format_and_no_tree_without_git_is_looked_at() {
    let pool = Pool::new();
    pool.run("format");
    let record = pool.root.join(".git").join(RECORD);
    assert!(!record.exists());
    let (root, target) = (scratch("same-code-bare"), scratch("same-code-bare-target"));
    let world = world_at(&root, &target, "none".to_owned());
    assert_eq!(around(&world, "test", &|| reply(3)).code, 3);
    assert!(std::fs::read_dir(&*root).unwrap().next().is_none());
}

// Catches promotion's crates compiled again at one content: a file git wrote over and back between two runs left at its new time, for any
// check; and a change of comments, or of code, given an old time there.
// Asserts BUILDER_TREES_FROM_POOL.same_bytes_keep_time.
#[test]
fn in_any_other_tree_the_same_bytes_alone_keep_their_time() {
    let pool = Pool::lanes();
    let first = pool.run("test");
    for cmd in ["test", "cover", "lint"] {
        pool.put(OTHER, 60);
        pool.put(CODE, 50);
        assert_eq!(pool.run(cmd), first, "{cmd}");
        assert_eq!(pool.told(), 1, "{cmd}");
    }
    pool.put(REWORDED, 40);
    pool.anew("test");
    // what a run compiled since is what counts, though the tree held this text before
    pool.put(CODE, 30);
    pool.anew("test");
    // a red run there has no line of an older text to speak of
    assert_eq!(around(&pool.world, "test", &|| reply(1)).stderr, "");
}

// Catches a file that a crate compiles in as text left at its new time: one under `rust/`, and one outside it that a macro names.
// Asserts BUILDER_TREES_FROM_POOL.same_bytes_keep_time.
#[test]
fn in_any_other_tree_a_file_compiled_in_as_text_keeps_its_time_as_well() {
    let pool = Pool::lanes();
    let by = "const A: &str = include_str!(\"../../../Makefile\");\n";
    std::fs::write(pool.root.join("rust/a/src/b.rs"), by).unwrap();
    let files = ["rust/a/src/a.json", "Makefile", "README"].map(|f| pool.root.join(f));
    let written = |secs: u64| {
        for f in &files {
            std::fs::write(f, "one\n").unwrap();
            assert!(give(f, ago(secs)));
        }
        files.each_ref().map(|f| time(f).unwrap())
    };
    let old = written(90);
    fakes::commit(&pool.root, "two");
    pool.run("test");
    let new = written(50);
    pool.run("test");
    let now = files.each_ref().map(|f| time(f).unwrap());
    assert_eq!(now, [old[0], old[1], new[2]]);
}

// Catches an old time given over a build no run recorded, and one given by a run asked to compile afresh.
// Asserts BUILDER_TREES_FROM_POOL.same_bytes_keep_time.
#[test]
fn in_any_other_tree_a_build_since_and_a_fresh_run_leave_the_new_time() {
    let pool = Pool::lanes();
    pool.run("test");
    pool.put(CODE, 50);
    pool.unit("tool/release", SystemTime::now() + Duration::from_secs(9));
    pool.anew("test");

    let mut pool = Pool::lanes();
    pool.run("test");
    pool.put(CODE, 50);
    pool.world.no_reuse = true;
    pool.anew("test");
}

// Catches a file put back at the time it was saved and taken for the text last compiled: its text the record's or not, a Rust file, a new
// one, or one a crate compiles in as text; and, once compiled, compiled again at each run.
// Asserts BUILDER_TREES_FROM_POOL.put_back_file_compiled.
#[test]
fn a_file_put_back_at_an_old_time_is_compiled_once() {
    for pool in [Pool::new(), Pool::lanes()] {
        let files = ["rust/a/src/a.json", "rust/a/src/b.rs"].map(|f| pool.root.join(f));
        std::fs::write(&files[0], "one\n").unwrap();
        fakes::commit(&pool.root, "two");
        // nothing is known of a tree no run has looked at
        let first = pool.at();
        assert_eq!(pool.run("test"), first);
        // before the time last compiled at, and after it
        for secs in [500, 5] {
            pool.put(&format!("fn f{secs}() {{}}\n"), secs);
            for f in &files {
                std::fs::write(f, format!("{secs}\n")).unwrap();
                assert!(give(f, ago(secs)));
            }
            let began = SystemTime::now();
            let found = pool.anew("test");
            assert!(files.iter().all(|f| time(f).unwrap() >= began));
            assert_eq!(pool.run("test"), found);
        }
    }
}

// Catches a file put back while a run went on recorded as the text its builds read, which no later run would compile.
// Asserts BUILDER_TREES_FROM_POOL.put_back_file_compiled.
#[test]
fn a_file_put_back_during_a_run_is_compiled_by_the_next() {
    for pool in [Pool::new(), Pool::lanes()] {
        let held = pool.root.join("rust/a/src/a.json");
        std::fs::write(&held, "one\n").unwrap();
        fakes::commit(&pool.root, "two");
        pool.run("test");
        around(&pool.world, "test", &|| {
            pool.put(OTHER, 20);
            std::fs::write(&held, "two\n").unwrap();
            assert!(give(&held, ago(20)));
            reply(0)
        });
        let began = SystemTime::now();
        pool.anew("test");
        assert!(time(&held).unwrap() >= began);
    }
}

// Catches a file as it was written made new at each run, and so compiled again over a launcher's build of it; and one put back where the
// record cannot say when it closed.
// Asserts BUILDER_TREES_FROM_POOL.put_back_file_compiled.
#[test]
fn a_file_at_the_time_of_its_writing_keeps_it() {
    for pool in [Pool::new(), Pool::lanes()] {
        // a unit begun after the record closes leaves it with no time
        pool.unit("debug", SystemTime::now() + Duration::from_secs(9));
        pool.run("test");
        std::fs::write(pool.lib(), OTHER).unwrap();
        let written = pool.at();
        assert_eq!(pool.run("test"), written);
        pool.put(CODE, 50);
        pool.anew("test");
    }
}

// Catches a launcher that runs a program of other code: its stamp, written since the record, is newer than a file given its old time,
// and would say that nothing changed. One from before the record stands, and so does a file that is no stamp.
// Asserts BUILDER_TREES_FROM_POOL.same_bytes_keep_time, BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn a_launchers_stamp_since_the_record_goes_before_an_old_time_is_given() {
    for pool in [Pool::new(), Pool::lanes()] {
        let tool = pool.world.target.join("tool");
        std::fs::create_dir_all(tool.join("debug/deps")).unwrap();
        let first = pool.run("test");
        let later = SystemTime::now() + Duration::from_secs(9);
        let names = [
            (".tools-same.x", later),
            (".suite.x", later),
            (".tools-any.x", ago(900)),
            ("karo-gate", later),
            ("debug/deps/.tools-same.y", later),
        ];
        for (name, at) in names {
            std::fs::write(tool.join(name), "").unwrap();
            assert!(give(&tool.join(name), at));
        }
        // no file has moved: no stamp is in doubt
        pool.run("test");
        assert!(names.iter().all(|(n, _)| tool.join(n).exists()));
        pool.put(CODE, 50);
        assert_eq!(pool.run("test"), first);
        let left = names.map(|(n, _)| tool.join(n).exists());
        assert_eq!(left, [false, false, true, true, true]);
    }
}

// Catches a red run that gives a line of the last compile with no word of it.
// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn a_red_run_names_the_files_whose_lines_are_the_last_compiles() {
    let pool = Pool::new();
    let red = || around(&pool.world, "test", &|| reply(1)).stderr;
    assert_eq!(red(), "");
    pool.put(REWORDED, 50);
    let said = red();
    assert!(said.contains("changed in rust/a/src/lib.rs, so"), "{said}");
    let many: Vec<String> = (0..7).map(|n| format!("{n}.rs")).collect();
    let said = lines_said(&many);
    assert!(
        said.contains("0.rs, 1.rs, 2.rs, 3.rs, 4.rs and 2 more,"),
        "{said}"
    );
}

// Catches the look left out of the checks' run.
// Asserts BUILDER_TREES_FROM_POOL.comments_compile_nothing.
#[test]
fn the_checks_run_looks() {
    let pool = Pool::new();
    let run = taker(900_077, 0);
    let args = ["dead".to_owned()];
    super::super::locked_dispatch(&pool.world, &args, &run);
    assert!(Path::new(&pool.root.join(".git").join(RECORD)).exists());
}
