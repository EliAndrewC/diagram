// Each question handed to the git this program was given, and what is said where it was given none. How it answers is `karo_held_git`'s own
// tests' to hold.

use std::cell::RefCell;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};

use super::{
    answer, dated, given, hold, mirrored, output, run, sharing, stage, worktree, Git, Said,
};

thread_local! {
    // What the stand-in below was asked on this thread.
    static ASKED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn note(what: String) {
    ASKED.with_borrow_mut(|a| a.push(what));
}

fn printed(out: &str) -> Output {
    Output {
        status: ExitStatus::from_raw(0),
        stdout: out.into(),
        stderr: Vec::new(),
    }
}

static STAND_IN: Git = Git {
    answer: |cmd, dir, args| {
        note(format!("answer {cmd:?} {} {args:?}", dir.display()));
        Some(Said::default())
    },
    output: |cmd, input| Some(printed(&format!("{cmd:?} {input}"))),
    given: |dir, words, input| Some(printed(&format!("{} {words:?} {input}", dir.display()))),
    run: |repo, args| Said {
        code: 1,
        out: format!("{repo} {args:?}"),
        ..Said::default()
    },
    dated: |when, make| {
        note(format!("from {when:?}"));
        make();
        note("to".to_owned());
    },
    sharing: || Box::new(|| note("shared".to_owned())),
    mirrored: |repo| note(format!("mirrored {}", repo.display())),
    stage: |repo, path, stages| note(format!("stage {} {path} {stages:?}", repo.display())),
};

// Catches a question handed to the wrong function or with its words lost, a program given no git that does not ask the real one, and a
// fixture there that is not told which line its crate lacks.
#[test]
fn a_question_reaches_the_git_the_program_was_given() {
    let (git, at) = (Command::new("git"), Path::new("/r"));
    assert!(answer(&git, at, &["status"]).is_none() && output(&git, "").is_none());
    assert!(given(at, &["status"], "").is_none());
    let told = std::panic::catch_unwind(|| run("/r", &["init"])).unwrap_err();
    let told = told.downcast_ref::<String>().unwrap();
    assert!(told.contains("name karo_held_git in the crate's [dev-dependencies]"));

    hold(&STAND_IN);
    assert!(answer(&git, at, &["status"]).unwrap().ok());
    assert_eq!(output(&git, "in").unwrap().stdout, b"\"git\" in");
    let said = given(at, &["log"], "in").unwrap();
    assert_eq!(said.stdout, b"/r [\"log\"] in");
    let said = run("/r", &["init"]);
    assert_eq!((said.ok(), &*said.out), (false, "/r [\"init\"]"));
    let made = dated(Some(7), || {
        note("made".to_owned());
        3
    });
    assert_eq!(made, 3);
    sharing()();
    mirrored(at);
    stage(at, "f", [None, Some("a"), None]);
    let want = [
        "answer \"git\" /r [\"status\"]",
        "from Some(7)",
        "made",
        "to",
        "shared",
        "mirrored /r",
        "stage /r f [None, Some(\"a\"), None]",
    ];
    assert_eq!(ASKED.take(), want);
}

// Catches a linked tree whose files do not point at each other, as git's do.
#[test]
fn a_linked_tree_made_from_files_names_its_repository_and_is_named_back() {
    let dir = karo_os::tempdir::TempDir::new("git-seam-worktree");
    let (common, tree) = (dir.path().join(".git"), dir.path().join("w"));
    worktree(&common, &tree, "w");
    let own = common.join("worktrees/w");
    let read = |at: &Path| std::fs::read_to_string(at).unwrap();
    assert_eq!(
        read(&tree.join(".git")),
        format!("gitdir: {}\n", own.display())
    );
    assert_eq!(
        read(&own.join("gitdir")),
        format!("{}\n", tree.join(".git").display())
    );
    assert_eq!(read(&own.join("commondir")), "../..\n");
}
