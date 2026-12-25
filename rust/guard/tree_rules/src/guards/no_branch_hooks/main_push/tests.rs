// The rule in a scratch develop branch layout, standing in the coordinator's tree: at `staged` each route to main refused, naming
// `make file-staged`; at `origin`, outside a repository, with no place to read and on the escape, passed; the lane's own branches and a
// backup branch never this rule's.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::super::decide;
use super::{hit, TOKEN};
use l7r_base::session::Session;
use l7r_base::tempdir::Held;
use l7r_hooks::protocol::{Answer, Event};

// The develop branch layout (`testkit::new_layout`, the registry naming the coordinator's tree) with `hand-in-base` at `base` in
// the coordinator's switch record. Answers the checkout and the coordinator's tree.
fn coordinator(tag: &str, base: &str) -> (Held<PathBuf>, String) {
    let checkout = l7r_base::testkit::new_layout(tag, true);
    let root = checkout.join(".worktrees/coordinator");
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    std::fs::write(
        root.join("docs/settings/switches.json"),
        format!("{{\"hand-in-base\": {{\"state\": \"{base}\"}}}}"),
    )
    .unwrap();
    (checkout, root.to_string_lossy().into_owned())
}

fn run(cmd: &str, standing: &str) -> Vec<Answer> {
    l7r_base::log::quiet();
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
    let (_d, root) = coordinator("main-push-staged", "staged");
    for (cmd, cwd) in [
        ("git push origin HEAD:main", root.as_str()),
        ("git push origin main", root.as_str()),
        ("git push -q origin +abc:refs/heads/main", root.as_str()),
        (&*format!("git -C {root} push origin HEAD:main"), "/"),
        ("scripts/sync-with-main.sh done", root.as_str()),
        (&*format!("{root}/scripts/sync-with-main.sh push"), ""),
        ("bash -x scripts/sync-with-main.sh push", root.as_str()),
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
    let (_d, root) = coordinator("main-push-origin", "origin");
    for cmd in [
        "git push origin HEAD:main",
        "scripts/sync-with-main.sh done",
        "make land-tooling FILES=x",
    ] {
        assert!(run(cmd, &root).is_empty(), "{cmd}");
    }
    let (_d, root) = coordinator("main-push-pass", "staged");
    for (cmd, cwd) in [
        // not main, or no push
        ("git push origin staging:refs/heads/backup/x", root.as_str()),
        ("git push --dry-run origin HEAD:mainline", root.as_str()),
        ("git log origin/main", root.as_str()),
        ("git stash push main", root.as_str()),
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

// `/diagram/.git` the common directory, every tree a git worktree under `.worktrees/` (its `.git` a file), the switch record the
// coordinator's - a push to main from any tree, or from the main checkout, reads the coordinator's `hand-in-base`.
#[test]
fn every_tree_reads_the_coordinators_record() {
    let (d, c) = coordinator("main-push-layout", "staged");
    let (b, m) = (
        d.join(".worktrees/b1").to_string_lossy().into_owned(),
        d.to_string_lossy().into_owned(),
    );
    let routes = [
        ("git push origin HEAD:main".to_owned(), b.clone()),
        (format!("git -C {b} push origin HEAD:main"), "/".to_owned()),
        ("git push origin HEAD:main".to_owned(), m.clone()),
        (format!("{c}/scripts/sync-with-main.sh done"), String::new()),
        ("make land-tooling FILES=x".to_owned(), c.clone()),
    ];
    for (cmd, cwd) in &routes {
        let answers = run(cmd, cwd);
        let said = refused(&answers, "make file-staged MSG=");
        assert!(said, "{cmd}: {answers:?}");
    }
    // a place that is no directory reads nothing
    let gone = format!("git -C {b}/none push origin HEAD:main");
    assert!(run(&gone, "/").is_empty());
}
