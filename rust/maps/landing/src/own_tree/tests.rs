// The pages trees told from every other, and one held while its queue runs.

use std::path::PathBuf;

use karo_gate_core::ci::fixtures::{git, scratch};
use karo_maps_shared::page_queue::hold;
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{write, Tree, COORDINATOR};
use serde_json::Value;

use super::*;
use crate::tests::ask;

// A repository in the branch layout, with a linked tree named for each of `trees` under `.worktrees/`.
fn world(tag: &str, trees: &[&str]) -> (TempDir, PathBuf) {
    let d = scratch(tag);
    let root = d.join("main");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    git(&root, &["commit", "-qm", "c", "--allow-empty"]);
    let at = root.join(".worktrees");
    for name in trees {
        let tree = at.join(name).to_string_lossy().into_owned();
        git(&root, &["worktree", "add", "-q", "--detach", &tree]);
    }
    let coordinator = Tree {
        tree: root.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    write(&root.join(".git"), &[coordinator]).unwrap();
    (d, at)
}

fn read(top: &Path, proc: &Path, end: Option<&str>) -> Value {
    serde_json::from_str(&answer(top, proc, end)).unwrap()
}

// Would catch a builder's tree filed as the pages tree is, a second queue's tree left without a door, or a refusal that names no command.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.own_door.
#[test]
fn a_pages_tree_is_filed_by_make_file_pages_and_no_other_tree_is() {
    let (_d, at) = world("own-tree-doors", &["pages", "pages11", "b5"]);
    for name in ["pages", "pages11"] {
        let said = ask(&at.join(name), &["landing", "own-tree"], b"");
        assert_eq!(said.code, 0, "{}", said.stderr);
        let own: Value = serde_json::from_str(&said.stdout).unwrap();
        assert_eq!(own["name"], "the pages tree");
        assert_eq!(own["command"], "make file-pages");
        assert_eq!(own["held"], Value::Null);
        let by_hand = own["by_hand"].as_str().unwrap();
        let opening = format!("{} is the pages tree: its page-session queue's end files its commits onto staging (477 T88)", at.join(name).display());
        assert!(by_hand.starts_with(&opening), "{by_hand}");
        assert!(by_hand.contains("make file-pages"), "{by_hand}");
    }
    // a builder's tree, and a folder that has the name and is not in the role's place
    let named = at.join("b5/pages");
    std::fs::create_dir_all(&named).unwrap();
    for other in [at.join("b5"), named, at.join("nowhere")] {
        assert_eq!(answer(&other, Path::new("/proc"), None), "");
    }
}

// Would catch a filing let through while a session works in the tree, the queue's own end held by its own mark, or a mark left by a killed
// runner that holds the tree for good.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.running_queue_held.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.queue_files_at_end.
#[test]
fn a_running_queue_holds_its_tree_but_for_its_own_filing() {
    let (d, at) = world("own-tree-running", &["pages"]);
    let (pages, proc) = (at.join("pages"), d.join("proc"));
    std::fs::create_dir_all(proc.join("42")).unwrap();
    let argv = b"karo-gate\0page-session\0--work\0/r/run-1.log\0";
    std::fs::write(proc.join("42/cmdline"), argv).unwrap();
    let _mark = hold(&pages, 42, "/r/run-1.log").unwrap();
    let why = "the pages tree's page-session queue is running (pid 42, its run log /r/run-1.log) and a filing would move its checkout under it; its end files the tree itself - make file-pages once the queue has ended (ALL DONE in its run log)";
    assert_eq!(read(&pages, &proc, None)["held"], why);
    // another queue's pid is no pass; the queue's own is
    assert_eq!(read(&pages, &proc, Some("1"))["held"], why);
    assert_eq!(read(&pages, &proc, Some("42"))["held"], Value::Null);
    // the runner killed outright, its mark left
    std::fs::remove_dir_all(proc.join("42")).unwrap();
    assert_eq!(read(&pages, &proc, None)["held"], Value::Null);
}
