// A pool tree's sources keep the times their last build read them at (`built_times.rs`), on the pool's own handout and release and
// on the two steps alone.

use std::fs::{create_dir_all, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use l7r_os::os_lock::{asked, LOCK_EX, LOCK_UN};
use l7r_text::given_times::LIST;
use l7r_text::layout::own_git_dir;

use super::{env, words};
use crate::builder_tree::built_times::{note, put_back};
use crate::builder_tree::run;
use crate::told::layout_world;

const UNIT: &str = "debug/.fingerprint/l7r_base-1/invoked.timestamp";

fn aged(path: &Path, secs: u64) -> SystemTime {
    let at = SystemTime::now() - Duration::from_secs(secs);
    let file = File::options().append(true).open(path).unwrap();
    file.set_modified(at).unwrap();
    time(path)
}

fn time(path: &Path) -> SystemTime {
    path.metadata().unwrap().modified().unwrap()
}

// A tree of one commit, `rust/a.rs` and `rust/b.rs` an hour old, and its build cache, a unit of it built half an hour ago; the
// commit after it changes `rust/a.rs`.
struct Built {
    _dir: crate::told::Told,
    root: PathBuf,
    cache: PathBuf,
    at: String,
    old: SystemTime,
}

impl Built {
    fn new(tag: &str) -> Self {
        let (dir, root) = layout_world(tag);
        let cache = dir.join("cache/coordinator");
        commit(&root, "rust/b.rs", "b\n");
        commit(&root, "rust/a.rs", "one\n");
        let at = git(&root, &["rev-parse", "HEAD"]);
        let old = aged(&root.join("rust/a.rs"), 3600);
        put(&cache, UNIT, "");
        aged(&cache.join(UNIT), 1800);
        Self {
            _dir: dir,
            root,
            cache,
            at,
            old,
        }
    }

    fn a(&self) -> PathBuf {
        self.root.join("rust/a.rs")
    }

    // `rust/a.rs` written as `text`, as a checkout writes it.
    fn written(&self, text: &str) {
        put(&self.root, "rust/a.rs", text);
    }

    // The note taken, the file written over and written back, `between` run while it is over: how many files got their time.
    fn round(&self, between: impl FnOnce()) -> usize {
        note(&self.root, &self.cache, "HEAD");
        self.written("two\n");
        between();
        self.written("one\n");
        put_back(&self.root, &self.cache)
    }
}

// Would catch a handout after a release that leaves a source newer than the build made of it, though it holds what that build read,
// and one that gives a source a time older than a change the build has not seen.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
#[test]
fn a_tree_parked_and_handed_out_again_keeps_the_times_its_build_read() {
    let (dir, root) = layout_world("built-times-pool");
    commit(&root, "rust/moved.rs", "one\n");
    commit(&root, "rust/same.rs", "one\n");
    let was = git(&root, &["rev-parse", "HEAD"]);
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    let asks = |w: &[&str]| assert_eq!(run(&words(w), &root, &e).code, 0);
    asks(&["take", "T01", "9001"]);
    let old = aged(&b1.join("rust/same.rs"), 3600);
    aged(&b1.join("rust/moved.rs"), 3600);
    put(&dir, "cache/b1/debug/libx.rlib", "");
    aged(&dir.join("cache/b1/debug/libx.rlib"), 1800);
    // parked where both sources say something else, and handed out where one is as it was built
    commit(&root, "rust/same.rs", "two\n");
    commit(&root, "rust/moved.rs", "two\n");
    asks(&["release", "T01", "9001"]);
    assert!(time(&b1.join("rust/same.rs")) > old);
    commit(&root, "rust/same.rs", "one\n");
    asks(&["take", "T02", "9001"]);
    assert_ne!(git(&b1, &["rev-parse", "HEAD"]), was);
    assert_eq!(time(&b1.join("rust/same.rs")), old);
    assert!(time(&b1.join("rust/moved.rs")) > old);
}

// Would catch a build made of the other content that an old time would hide: by cargo's unit in a build directory at each depth, by a
// program laid in the cache, and by a cargo at work.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
#[test]
fn a_build_since_the_note_keeps_every_new_time() {
    let b = Built::new("built-times-build");
    assert_eq!(b.round(|| ()), 1);
    assert_eq!(time(&b.a()), b.old);
    for made in [
        UNIT,
        "cover-joined/target/debug/.fingerprint/x-1/invoked.timestamp",
        "tool/l7r-gate",
        "guard.failed",
    ] {
        aged(&b.a(), 3600);
        assert_eq!(b.round(|| put(&b.cache, made, "")), 0, "{made}");
        assert!(time(&b.a()) > b.old, "{made}");
        aged(&b.cache.join(made), 1800);
    }
    // a cargo at work: no time put back, and no note taken while it goes on
    put(&b.cache, "debug/.cargo-lock", "");
    let lock = File::open(b.cache.join("debug/.cargo-lock")).unwrap();
    aged(&b.a(), 3600);
    assert_eq!(b.round(|| assert!(asked(&lock, LOCK_EX).unwrap())), 0);
    assert_eq!(b.round(|| ()), 0);
    assert!(asked(&lock, LOCK_UN).unwrap());
    aged(&b.a(), 3600);
    assert_eq!(b.round(|| ()), 1);
}

// Would catch a launcher's stamp believed over a file put back - it says the sources match a kept build until one is newer - and a log
// or a lock read as a build.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
#[test]
fn a_launcher_s_stamp_written_since_the_note_goes_and_an_older_one_stays() {
    let b = Built::new("built-times-stamps");
    for old in ["tool/.tools-same.old", ".suite.old"] {
        put(&b.cache, old, "");
        aged(&b.cache.join(old), 1800);
    }
    let new = [
        "tool/.tools-same.l7r-gate",
        ".suite.l7r-guard",
        "build.log",
        "tool/l7r-gate.looked",
        "guard.lock",
        "tool/.store-look.l7r-gate",
        "debug/.l7r-turn",
        "debug/deps/libx.rlib",
    ];
    let put_back = b.round(|| new.iter().for_each(|f| put(&b.cache, f, "")));
    assert_eq!(put_back, 1);
    let there: Vec<bool> = new.iter().map(|f| b.cache.join(f).exists()).collect();
    assert_eq!(there, [false, false, true, true, true, true, true, true]);
    // the launchers are told whose time was given back
    let given = std::fs::read_to_string(own_git_dir(&b.root).join(LIST)).unwrap();
    assert!(given.ends_with(" rust/a.rs\n") && given.lines().count() == 1);
    assert!(b.cache.join("tool/.tools-same.old").exists());
    assert!(b.cache.join(".suite.old").exists());
}

// Would catch a file's time taken for a commit it did not hold, a note taken again over one that stands, whose times are the build's,
// and a tree with no cache or no git directory made to fail.
// Asserts BUILDER_TREES_FROM_POOL.built_times_kept.
#[test]
fn a_note_holds_what_the_tree_held_and_stands_until_a_build() {
    let b = Built::new("built-times-note");
    // uncommitted work is not the commit's: its file is not in the note
    b.written("work\n");
    aged(&b.a(), 3600);
    note(&b.root, &b.cache, &b.at);
    b.written("one\n");
    assert_eq!(put_back(&b.root, &b.cache), 0);
    // that note stands, so the file's time is not noted until a build ends it
    aged(&b.a(), 3600);
    assert_eq!(b.round(|| ()), 0);
    let lib = b.cache.join("tool/l7r-rust");
    put(&b.cache, "tool/l7r-rust", "");
    assert_eq!(put_back(&b.root, &b.cache), 0);
    aged(&lib, 1800);
    let old = aged(&b.a(), 3600);
    assert_eq!(b.round(|| ()), 1);
    assert_eq!(time(&b.a()), old);
    // nothing moved since: nothing to put back
    assert_eq!(put_back(&b.root, &b.cache), 0);

    let bare = b.cache.join("none");
    create_dir_all(&bare).unwrap();
    note(&bare, &b.cache, "HEAD");
    assert_eq!(put_back(&bare, &b.cache), 0);
    let other = Built::new("built-times-no-cache");
    std::fs::remove_dir_all(&other.cache).unwrap();
    assert_eq!(other.round(|| ()), 0);
}
