// The working tree's ledger after a commit of one cycle's rows, and the commit's refusals.

use super::{attempt, commit, commit_each, io, tree_after, tries, with_rows, written, At};
use crate::reviews::tests::{dir, sh};

fn rows(rs: &[&str]) -> Vec<String> {
    rs.iter().map(|r| (*r).to_owned()).collect()
}

// States `WHO_MAY_WRITE_WHERE.ledger_by_tool`.
#[test]
fn the_tree_keeps_the_other_rows_after_the_committed_text() {
    let head = "h\n";
    let committed = with_rows(head, &rows(&["mine"]));
    assert_eq!(committed, "h\nmine\n");
    // the other's row written first, mine after it: mine moves up into the committed text, the other's follows
    assert_eq!(
        tree_after("h\nother\nmine\n", head, &committed, &rows(&["mine"])).as_deref(),
        Some("h\nmine\nother\n")
    );
    // a row twice in the tree: one is mine, the other stays
    assert_eq!(
        tree_after("h\nmine\nmine", head, &committed, &rows(&["mine"])).as_deref(),
        Some("h\nmine\nmine")
    );
    // a tree that does not open with HEAD's text is left as it is
    assert_eq!(
        tree_after("x\nmine\n", head, &committed, &rows(&["mine"])),
        None
    );
    // a text with no last newline is given one before the rows
    assert_eq!(with_rows("h", &rows(&["a", "b"])), "h\na\nb\n");
    assert_eq!(with_rows("", &rows(&["a"])), "a\n");
}

#[test]
fn a_ledger_in_no_repository_or_with_no_head_is_refused() {
    let d = dir("own-commit-refused");
    let ledger = d.join("docs/records/review-ledger.md");
    std::fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    std::fs::write(&ledger, "h\n").unwrap();
    let outside = commit(&ledger, &rows(&["r"]), "m").unwrap_err();
    assert!(outside.contains("git rev-parse --show-prefix"), "{outside}");
    sh(&d, "git init -q");
    let unborn = commit(&ledger, &rows(&["r"]), "m").unwrap_err();
    assert!(unborn.contains("git rev-parse --verify HEAD"), "{unborn}");
}

#[test]
fn each_failing_step_says_its_own_words() {
    // an I/O step of git that failed names its command; a write that failed names its path
    let failed = io::<()>(&["show", "x"], Err(std::io::Error::other("gone")));
    assert_eq!(failed, Err("git show x: gone".to_owned()));
    // each step's type of value, as `git` asks it
    let child = io::<std::process::Child>(&["a"], Err(std::io::Error::other("no git")));
    assert_eq!(child.err().as_deref(), Some("git a: no git"));
    let output = io::<std::process::Output>(&["b"], Err(std::io::Error::other("cut")));
    assert_eq!(output.err().as_deref(), Some("git b: cut"));
    let d = dir("own-commit-steps");
    let nowhere = d.join("no/such/dir/ledger.md");
    assert!(written(&nowhere, "x")
        .unwrap_err()
        .starts_with(&nowhere.display().to_string()));
    // HEAD moving under every try gives the rows up; a try that commits is the answer
    let mut asked = 0;
    let moved = tries(|| {
        asked += 1;
        Ok(None)
    });
    assert_eq!(asked, super::TRIES);
    assert!(moved.unwrap_err().starts_with("HEAD moved under each of"));
    assert_eq!(tries(|| Ok(Some("c".to_owned()))), Ok("c".to_owned()));
}

#[test]
fn a_try_at_a_head_that_moved_commits_nothing() {
    let d = dir("own-commit-moved");
    sh(
        &d,
        "git init -q && git config user.name t && git config user.email t@t && git commit -q --allow-empty -m one",
    );
    sh(
        &d,
        "git rev-parse HEAD > old && git commit -q --allow-empty -m two",
    );
    let old = std::fs::read_to_string(d.join("old")).unwrap();
    let at = At {
        ledger: &d.join("ledger.md"),
        opening: String::new(),
        top: d.to_path_buf(),
        rel: "ledger.md".to_owned(),
        index: d.join(".git/l7r-test.index"),
    };
    let tried = attempt(&at, old.trim(), &rows(&["r"]), "m");
    assert_eq!(tried, Ok(None));
}

// 484 T04: each month file's rows committed alone, a month file HEAD lacks committed with its opening, and the tree's other rows
// left after it.
// States `WHO_MAY_WRITE_WHERE.ledger_by_tool`.
#[test]
fn each_month_files_rows_are_committed_and_a_new_one_opens_with_its_head() {
    let d = dir("own-commit-folder");
    let folder = d.join("docs/records/review-ledger");
    std::fs::create_dir_all(&folder).unwrap();
    let (old, new) = (folder.join("2026-11.md"), folder.join("2026-12-2.md"));
    std::fs::write(&old, "h\n").unwrap();
    sh(
        &d,
        "git init -q && git config user.name t && git config user.email t@t && git add . && git commit -q -m one",
    );
    let opening = l7r_records::ledger::folder::head("2026-12", 2);
    std::fs::write(&old, "h\nother\nmine\n").unwrap();
    std::fs::write(&new, format!("{opening}late\n")).unwrap();
    let written = vec![
        (old.clone(), "mine".to_owned()),
        (new.clone(), "late".to_owned()),
    ];
    let made = commit_each(&written, "rows").unwrap();
    assert_eq!(made.split(", ").count(), 2, "{made}");
    let shown = |rel: &str| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&d)
            .args(["show", &format!("HEAD:{rel}")])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    assert_eq!(shown("docs/records/review-ledger/2026-11.md"), "h\nmine\n");
    assert_eq!(
        shown("docs/records/review-ledger/2026-12-2.md"),
        format!("{opening}late\n")
    );
    assert_eq!(std::fs::read_to_string(&old).unwrap(), "h\nmine\nother\n");
    assert_eq!(
        std::fs::read_to_string(&new).unwrap(),
        format!("{opening}late\n")
    );
    assert!(commit_each(&[(d.join("../nowhere/x.md"), "r".to_owned())], "m").is_err());
}

// 477 T211, RED FIRST: ledger-owed committed 27c441fab1 on the merge a `make file-staged` had made in the clone itself, and the
// next filing left it on no ref. The commit waits on the tree's commit lock a filing holds.
#[test]
fn a_commit_waits_on_the_tree_s_commit_lock() {
    let d = dir("own-commit-locked");
    sh(
        &d,
        "git init -q && git config user.name t && git config user.email t@t && printf 'h\\n' > ledger.md && git add . && git commit -qm one",
    );
    let filing = crate::reviews::clone_lock::held(&d, "make file-staged", 0.0).unwrap();
    let start = std::time::Instant::now();
    let held = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        drop(filing);
    });
    let made = commit(&d.join("ledger.md"), &rows(&["r"]), "m");
    assert!(made.is_ok(), "{made:?}");
    let waited = start.elapsed();
    assert!(waited.as_millis() >= 400, "{waited:?}");
    held.join().unwrap();
}
