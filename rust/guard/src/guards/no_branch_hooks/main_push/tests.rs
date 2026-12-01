//! 464 T61 on a scratch clone: at `staged` each route to main refused, naming `make file-staged`; at `origin`, outside a repository,
//! with no place to read and on the escape, passed; the lane's own branches and a backup branch never this rule's.

use std::path::Path;

use serde_json::json;

use super::super::decide;
use super::{hit, TOKEN};
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;
use crate::shared::tempdir::TempDir;

fn clone(tag: &str, base: &str) -> (TempDir, String) {
    let dir = TempDir::new(tag);
    let root = dir.join("clone");
    std::fs::create_dir_all(root.join("dev")).unwrap();
    let ran = std::process::Command::new("git")
        .args(["init", "-q"])
        .arg(&root)
        .output()
        .unwrap();
    assert!(ran.status.success());
    std::fs::write(
        root.join("dev/switches.json"),
        format!("{{\"hand-in-base\": {{\"state\": \"{base}\"}}}}"),
    )
    .unwrap();
    (dir, root.to_string_lossy().into_owned())
}

fn run(cmd: &str, standing: &str) -> Vec<Answer> {
    crate::shared::log::quiet();
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": cmd}, "cwd": standing}),
    };
    decide(&e, &Session::from_input(&e.input))
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

#[test]
fn at_staged_every_route_to_main_is_refused_naming_make_file_staged() {
    let (_d, root) = clone("main-push-staged", "staged");
    for (cmd, cwd) in [
        ("git push origin HEAD:main", root.as_str()),
        ("git push origin main", root.as_str()),
        ("git push -q origin +abc:refs/heads/main", root.as_str()),
        (&*format!("git -C {root} push origin HEAD:main"), "/"),
        ("scripts/sync-with-main.sh done", root.as_str()),
        (&*format!("{root}/scripts/sync-with-main.sh push"), ""),
        (
            &*format!("cd {root} && scripts/sync-with-main.sh done"),
            "/",
        ),
        ("make land-tooling FILES=scripts/x.sh", root.as_str()),
        (&*format!("make -C {root} land-tooling FILES=x"), "/"),
        (
            "NO_BRANCH_OK=\"a hand repair\" git push origin HEAD:main",
            root.as_str(),
        ),
    ] {
        let got = run(cmd, cwd);
        let named = refused(&got, "make file-staged MSG=\"<the commit's subject>\"");
        let here = refused(&got, &format!("staging instead, in {root}"));
        assert!(named && here, "{cmd}");
    }
    let found = hit("git push origin HEAD:main", &root).unwrap();
    assert_eq!(found.command, "git push origin HEAD:main");
}

#[test]
fn at_origin_on_the_escape_and_off_main_everything_passes() {
    let (_d, root) = clone("main-push-origin", "origin");
    for cmd in [
        "git push origin HEAD:main",
        "scripts/sync-with-main.sh done",
        "make land-tooling FILES=x",
    ] {
        assert!(run(cmd, &root).is_empty(), "{cmd}");
    }
    let (_d, root) = clone("main-push-pass", "staged");
    for (cmd, cwd) in [
        // not main, or no push
        ("git push origin staging:refs/heads/backup/x", root.as_str()),
        ("git push --dry-run origin HEAD:mainline", root.as_str()),
        ("git log origin/main", root.as_str()),
        ("scripts/sync-with-main.sh sync-in", root.as_str()),
        ("make land F=464 T=T61", root.as_str()),
        ("echo push to main", root.as_str()),
        // no place to read: a relative path from nowhere, or no repository there
        ("git push origin HEAD:main", ""),
        ("scripts/sync-with-main.sh done", ""),
        ("git push origin HEAD:main", "/"),
        ("cd && git push origin HEAD:main", ""),
    ] {
        assert!(run(cmd, cwd).is_empty(), "{cmd}");
    }
    // the escape, with its reason; without one, refused for the reason
    let escaped = format!("{TOKEN}=\"the GM asked for a hand repair\" git push origin HEAD:main");
    assert!(run(&escaped, &root).is_empty());
    let bare = format!("{TOKEN}= git push origin HEAD:main");
    let got = run(&bare, &root);
    assert!(matches!(&got[..], [Answer::Refuse(_)]), "{got:?}");
    assert!(!refused(&got, "make file-staged"), "{got:?}");
    assert!(Path::new(&root).is_dir());
}

/// 463 T011 (FR-008): in the develop branch layout - `/diagram/.git` the common directory, every tree a git worktree under
/// `.worktrees/` (its `.git` a file), the switch record the coordinator's - a push to main from any tree reads the coordinator's
/// `hand-in-base`; before the registry names the coordinator the record is the main checkout's, and it says `origin`.
#[test]
fn in_the_develop_branch_layout_every_tree_reads_the_coordinators_record() {
    let dir = TempDir::new("main-push-layout");
    let d = std::fs::canonicalize(dir.path()).unwrap().join("diagram");
    let git = |args: &[&str]| {
        let ran = std::process::Command::new("git")
            .arg("-C")
            .arg(&d)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(ran.status.success(), "{args:?}: {ran:?}");
    };
    std::fs::create_dir_all(&d).unwrap();
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "x"]);
    let coordinator = d.join(".worktrees/coordinator");
    let b1 = d.join(".worktrees/b1");
    for t in [&coordinator, &b1] {
        git(&["worktree", "add", "-q", "--detach", &t.to_string_lossy()]);
        assert!(t.join(".git").is_file());
    }
    std::fs::create_dir_all(coordinator.join("dev")).unwrap();
    std::fs::write(
        coordinator.join("dev/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}",
    )
    .unwrap();
    let (c, b, m) = (
        coordinator.to_string_lossy().into_owned(),
        b1.to_string_lossy().into_owned(),
        d.to_string_lossy().into_owned(),
    );
    let routes = [
        ("git push origin HEAD:main".to_owned(), b.clone()),
        (format!("git -C {b} push origin HEAD:main"), "/".to_owned()),
        ("git push origin HEAD:main".to_owned(), m.clone()),
        (format!("{c}/scripts/sync-with-main.sh done"), String::new()),
        ("make land-tooling FILES=x".to_owned(), c.clone()),
    ];
    // no coordinator named yet: the main checkout's record, none - origin - so everything passes
    for (cmd, cwd) in &routes {
        assert!(run(cmd, cwd).is_empty(), "unnamed: {cmd}");
    }
    let entry = crate::shared::builder_pool::Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![crate::shared::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    crate::shared::builder_pool::write(&d.join(".git"), &[entry]).unwrap();
    for (cmd, cwd) in &routes {
        let answers = run(cmd, cwd);
        let said = refused(&answers, "make file-staged MSG=");
        assert!(said, "{cmd}: {answers:?}");
    }
    // a place that is no directory reads nothing, as `git -C` refused it
    let gone = format!("git -C {b}/none push origin HEAD:main");
    assert!(run(&gone, "/").is_empty());
}
