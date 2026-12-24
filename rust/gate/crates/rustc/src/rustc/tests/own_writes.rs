// The checks' own rewrites said to the kept output: `last-run.sh --state` told as the files' own text.

use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;
use std::time::Duration;

use super::super::own_writes::{own, own_in, stands, state, state_but, BESIDE, STATE};
use super::super::run::Ran;
use super::super::slot::{take, Slots};
use super::slot::{quiet, telling};
use super::{dispatch, fmtfile::fake_rustfmt, kept_crates, scratch, two_crates, world_with};
use l7r_base::spawn::{answering, Answers};
use l7r_gate_core::ci::fixtures::git;

// This thread's `last-run.sh --state` answered in place of the script, till it is dropped (`l7r_base::spawn::answering`).
struct Told(Option<Rc<Answers>>);

impl Drop for Told {
    fn drop(&mut self) {
        answering(self.0.take());
    }
}

// The state of `root` told as the text of its two crates' sources, one left out where the call names it (`BESIDE`); no answer while a
// file `broken` lies in `root`, as where a git call fails. Every other program is started.
fn told(root: &Path) -> Told {
    let root = root.to_path_buf();
    Told(answering(Some(Rc::new(move |cmd: &Command, _: &str| {
        if cmd.get_args().last()? != "--state" {
            return None;
        }
        let beside = cmd.get_envs().find(|(k, _)| *k == BESIDE)?.1?;
        let beside = beside.to_string_lossy();
        let text: String = ["rust/a/src", "rust/b/src"]
            .iter()
            .filter(|src| !beside.contains(**src))
            .map(|src| std::fs::read_to_string(root.join(src).join("lib.rs")).unwrap())
            .collect();
        let broken = root.join("broken").exists();
        Some(Output {
            status: ExitStatus::from_raw(i32::from(broken) << 8),
            stdout: if broken {
                Vec::new()
            } else {
                text.into_bytes()
            },
            stderr: Vec::new(),
        })
    }))))
}

#[test]
fn a_rewrite_of_the_checks_own_is_followed_and_an_edit_between_two_is_not() {
    let (root, ..) = two_crates();
    let (lib, file) = (root.join("rust/a/src/lib.rs"), root.join("state"));
    let write = |text: &str| std::fs::write(&lib, text).unwrap();
    let mut world = world_with(&root, "exit 0");
    // outside a stand-in's run nothing is asked or written
    assert_eq!(own(&world, || 7), 7);
    assert!(!file.exists());
    world.root = l7r_base::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
    let said = || std::fs::read_to_string(&file).unwrap_or_default();
    // no script to ask: the code cannot be read
    std::fs::write(&file, "x").unwrap();
    own(&world, || ());
    assert_eq!(said(), "unread");
    let _told = told(&root);
    let now = || state(&world);
    std::fs::write(&file, now()).unwrap();
    own(&world, || write("fn one() {}\n"));
    own(&world, || write("fn two() {}\n"));
    assert_eq!(said(), now());
    // a builder's edit, then the checks' next rewrite: the file answers to nothing, and stays so
    write("fn edited() {}\n");
    own(&world, || write("fn three() {}\n"));
    own(&world, || ());
    assert_eq!(said(), "");
}

// Code that no git call could read is not code that moved, and the file says which of the two it was.
#[test]
fn a_rewrite_whose_code_cannot_be_read_is_said_to_be_unread() {
    let (root, ..) = two_crates();
    let _told = told(&root);
    let (file, broken) = (root.join("state"), root.join("broken"));
    let mut world = world_with(&root, "exit 0");
    world.root = l7r_base::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
    let breaks = || std::fs::write(&broken, "").unwrap();
    let pass = |code| {
        breaks();
        Ran {
            code,
            stdout: String::new(),
            stderr: String::new(),
        }
    };
    let began = state(&world);
    // the read that fails: before the rewrite, after it, and after a pass over one crate
    let cases: [&dyn Fn(); 3] = [
        &|| {
            breaks();
            own(&world, || std::fs::remove_file(&broken).unwrap());
        },
        &|| own(&world, breaks),
        &|| assert_eq!(own_in(&world, &["rust/a".to_owned()], || pass(0)).code, 0),
    ];
    for (n, case) in cases.iter().enumerate() {
        std::fs::write(&file, &began).unwrap();
        case();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "unread", "{n}");
        let _ = std::fs::remove_file(&broken);
        // a later rewrite whose code is read vouches for none of it
        own(&world, || ());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "unread", "{n}");
    }
}

// The command `words` over `rust/a`, its cargo `cargo`, begun with the file saying the code: the file then says what the rewrite left.
fn followed(words: &[&str], cargo: &str) {
    // no commit: every file is one not yet tracked, which the format of what changed takes too
    let (root, ..) = kept_crates();
    let lib = root.join("rust/a/src/lib.rs");
    std::fs::write(&lib, "fn  f( ) {}\n").unwrap();
    let _told = told(&root);
    let mut world = world_with(&root, &cargo.replace("$LIB", lib.to_str().unwrap()));
    fake_rustfmt(&world);
    let file = root.join("state");
    world.root = l7r_base::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
    let began = state(&world);
    std::fs::write(&file, &began).unwrap();
    let args: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
    let done = dispatch(&world, &args);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let said = std::fs::read_to_string(&file).unwrap();
    assert_ne!(said, began);
    assert_eq!(said, state(&world));
}

#[test]
fn the_builder_s_format_is_followed() {
    followed(&["format", "--changed", "--crate", "rust/a"], "exit 0");
}

// Its format's rewrite and its clippy pass's, each another text.
#[test]
fn the_lint_s_fix_is_followed() {
    followed(
        &["lint", "--fix", "--crate", "rust/a"],
        "case \"$*\" in fmt*) echo 'fn f() {}' > '$LIB';; *--fix*) echo 'fn fixed() {}' > '$LIB';; esac\nexit 0",
    );
}

// What a pass that rewrites one crate stands for, from the code beside its crate and the whole of it before and after: its own crate's
// rewrite is its own, an edit beside it is not; a red pass is the old code's answer, so any edit at all is not, and one that wrote
// nothing stands. Code that could not be read settles neither.
#[test]
fn a_pass_stands_for_its_own_crate_s_rewrite_and_a_red_one_for_no_edit() {
    let code = |beside: &str, whole: &str| (beside.to_owned(), whole.to_owned());
    let began = code("b", "ab");
    for (now, exit, stood) in [
        (code("b", "Ab"), 0, Some(true)),
        (code("B", "aB"), 0, Some(false)),
        (code("b", "Ab"), 101, Some(false)),
        (code("b", "ab"), 101, Some(true)),
        (code("", "ab"), 0, None),
        (code("b", ""), 101, None),
    ] {
        assert_eq!(stands(&began, &now, exit), stood, "{now:?} {exit}");
    }
}

// A builder may edit one crate while another's fix pass waits in the queue. A pass that said the edited code was what it had left would
// have the old red kept for the new code: the slot is taken first, and the code read after the wait.
#[test]
fn a_fix_pass_vouches_for_no_edit_made_in_its_wait() {
    let (root, ..) = two_crates();
    let _told = told(&root);
    let mut world = world_with(&root, "exit 0");
    let file = world.path_dir.join("state");
    world.root = l7r_base::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
    std::fs::write(&file, state(&world)).unwrap();
    let args = ["lint", "--fix", "--crate", "rust/a"].map(str::to_owned);
    let dir = scratch("own-writes-lane");
    let (lane, waiting) = telling(&dir, 1);
    world.small = lane;
    let held = take(&Slots::at(dir.to_path_buf(), 1), "held\n", &mut quiet).hold;
    assert!(held.is_some());
    std::thread::scope(|s| {
        let run = s.spawn(|| {
            let _told = told(&root);
            dispatch(&world, &args)
        });
        waiting.recv_timeout(Duration::from_secs(30)).unwrap();
        std::fs::write(root.join("rust/b/src/lib.rs"), "// edited\n").unwrap();
        drop(held);
        assert_eq!(run.join().unwrap().code, 0);
    });
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "");
}

// The real `last-run.sh --state`, over a real repository, leaves out the paths it is told to and no other.
#[test]
fn the_real_script_leaves_out_a_crate_s_sources_and_no_other_file() {
    let (root, ..) = two_crates();
    let script = include_str!("../../../../../../../scripts/gates/last-run.sh");
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    std::fs::write(root.join("scripts/gates/last-run.sh"), script).unwrap();
    for words in [
        &["init", "-q"][..],
        &["add", "-A"],
        &["commit", "-q", "-m", "base"],
    ] {
        git(&root, words);
    }
    let world = world_with(&root, "exit 0");
    let beside = || state_but(&world, "rust/a/src\nrust/a/build.rs");
    let began = beside();
    assert!(!began.is_empty());
    std::fs::write(root.join("rust/a/src/new.rs"), "// new\n").unwrap();
    assert_eq!(beside(), began);
    std::fs::write(root.join("rust/b/src/lib.rs"), "// edited\n").unwrap();
    assert_ne!(beside(), began);
}
