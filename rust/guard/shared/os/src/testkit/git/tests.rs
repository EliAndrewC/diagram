// The guards' askers over a repository in memory. What that repository answers is its own crate's tests' (`karo_held_git`).

use std::path::Path;

use super::{answer, asked, run, tell};
use crate::tempdir::TempDir;
use crate::tool::{ask, ask_git_private, ask_within, within};

fn top(tag: &str) -> crate::tempdir::Held<String> {
    let d = TempDir::new(&format!("git-in-memory-{tag}"));
    let at = d.path().canonicalize().unwrap();
    d.hold(at.to_string_lossy().into_owned())
}

// Every asker of the guards is answered from memory, a directory of no repository refused, and a thread whose repository is gone asks
// the real git again.
// Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
#[test]
fn the_askers_read_it_while_it_stands() {
    let held = top("askers");
    run(&held, &["init", "-q"]);
    let args = ["-C", held.as_str(), "status", "--porcelain"];
    std::fs::write(format!("{}/n.md", *held), "n\n").unwrap();
    let limit = std::time::Duration::from_secs(5);
    let root = Path::new("/");
    // a fixture's own are not counted, each question of the code's is, by either way it asks
    assert_eq!(asked(), 0);
    let by_hand = crate::spawn::output(std::process::Command::new("git").args(args));
    assert_eq!(by_hand.unwrap().stdout, b"?? n.md\n");
    assert_eq!(asked(), 1);
    assert_eq!(ask(root, "git", &args, "").out, "?? n.md");
    assert_eq!(asked(), 2);
    assert_eq!(ask_within(root, "git", &args, limit).out, "?? n.md");
    assert_eq!(ask_git_private(root, &held, &args[2..]).out, "?? n.md");
    let git = std::process::Command::new("git");
    assert_eq!(answer(&git, root, &["status"]).unwrap().code, 128);
    assert_eq!(
        answer(&git, Path::new("/no/such"), &["status"])
            .unwrap()
            .code,
        128
    );
    // another program is started as ever
    assert_eq!(ask(root, "echo", &["hi"], "").out, "hi");
    drop(held);
    assert!(answer(&git, root, &["status"]).is_none());
}

// A launcher a thread stands in for answers its words; another script is run.
// Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
#[test]
fn a_launcher_stood_in_for_starts_no_process() {
    let d = TempDir::new("launcher");
    let script = d.join("gate.sh");
    crate::testkit::launcher(&script, |words| crate::testkit::says(3, &words.join(" ")));
    let at = script.to_string_lossy();
    let said = ask(&d, "bash", &[&at, "plan", "x"], "");
    assert_eq!((said.code, said.out.as_str()), (3, "plan x"));
    let run = ask(&d, "bash", &["-c", "echo ran"], "");
    assert_eq!(run.out, "ran");
    std::fs::write(&script, "echo itself\n").unwrap();
    crate::testkit::unlaunched(&script);
    assert_eq!(ask(&d, "bash", &[&at], "").out, "itself");
}

// A program a thread stands in for by its name answers where it was asked and what; it ends well for `within` at an exit of 0 alone.
// Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
#[test]
fn a_program_stood_in_for_starts_no_process() {
    let d = TempDir::new("program");
    crate::testkit::program("made-up", |dir, words| {
        let at = dir.file_name().unwrap().to_string_lossy();
        crate::testkit::says(
            i32::from(words == ["no"]),
            &format!("{at}: {}", words.join(" ")),
        )
    });
    let limit = std::time::Duration::from_secs(5);
    let name = d.file_name().unwrap().to_string_lossy().into_owned();
    let said = ask(&d, "made-up", &["a", "b"], "");
    assert_eq!((said.code, said.out), (0, format!("{name}: a b")));
    assert_eq!(ask_within(&d, "made-up", &["no"], limit).code, 1);
    assert!(within(&d, "made-up", &["a"], limit) && !within(&d, "made-up", &["no"], limit));
}

// A clone in memory stands on its origin's `main`, its files written, and knows no commit made there since.
// Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
#[test]
fn a_held_clone_stands_on_its_origin_s_main() {
    let d = TempDir::new("held-clone");
    let (from, to) = (d.join("from"), d.join("to"));
    std::fs::create_dir_all(&from).unwrap();
    let at = from.to_string_lossy().into_owned();
    run(&at, &["init", "-q", "-b", "main"]);
    std::fs::write(from.join("a.md"), "a\n").unwrap();
    run(&at, &["add", "a.md"]);
    run(&at, &["commit", "-qm", "one"]);
    crate::testkit::held_clone(&from, &to);
    let tip = |dir: &Path| run(&dir.to_string_lossy(), &["rev-parse", "HEAD"]).out;
    assert_eq!(tip(&to), tip(&from));
    assert_eq!(std::fs::read_to_string(to.join("a.md")).unwrap(), "a\n");
    run(&at, &["commit", "-q", "--allow-empty", "-m", "two"]);
    let known = ["merge-base", "--is-ancestor", &tip(&from), "origin/main"];
    assert!(!run(&to.to_string_lossy(), &known).ok());
}

// Catches a start told by no test's name, or written over the one before it.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_start_is_told_by_the_test_that_made_it() {
    let dir = TempDir::new("git-starts-told");
    let at = dir.path().join("git");
    let named = |name: Option<&str>| {
        let mut thread = std::thread::Builder::new();
        thread = name.into_iter().fold(thread, |t, n| t.name(n.to_owned()));
        let at = at.clone();
        thread.spawn(move || tell(&at)).unwrap().join().unwrap()
    };
    assert!(named(Some("m::tests::a")).is_ok() && named(None).is_ok());
    assert_eq!(std::fs::read_to_string(&at).unwrap(), "m::tests::a\n-\n");
}
