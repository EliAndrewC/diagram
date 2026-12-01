//! The decider on a fixture archive (`tests/hooks/test-archive-first-hooks.sh`, replayed through the shim, is the verdict).

use std::path::Path;

use serde_json::json;

use super::{decide, held, judge};
use crate::protocol::{Answer, Event};
use crate::shared::cited_url::clean as cited;
use crate::shared::session::Session;
use crate::shared::sha256::hex;

const URL: &str = "https://example.org/page";

/// A repository whose archive holds `URL`, and a store with its text.
fn world(tag: &str) -> crate::shared::tempdir::TempDir {
    crate::shared::log::quiet();
    let d = crate::shared::tempdir::TempDir::new(&format!("guard-archive-{tag}"));
    let uid: String = hex(URL.as_bytes()).chars().take(12).collect();
    let (row, cap) = (
        d.join("repo/research/archive").join(&uid[..2]),
        d.join("store/ab/capture"),
    );
    std::fs::create_dir_all(&row).unwrap();
    std::fs::create_dir_all(d.join("repo/.git")).unwrap();
    std::fs::create_dir_all(&cap).unwrap();
    std::fs::write(
        row.join(format!("{uid}.json")),
        json!({"path": "ab/capture", "captured": "2026-10-02T12:00:00+00:00"}).to_string(),
    )
    .unwrap();
    std::fs::write(cap.join("text.txt"), "text\n").unwrap();
    d
}

fn fetch(d: &Path, url: &str, agent: &str) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"session_id": "s", "agent_id": agent, "tool_name": "WebFetch", "tool_input": {"url": url}}),
    };
    let store = d.join("store").to_string_lossy().into_owned();
    judge(
        &e,
        &Session::from_input(&e.input),
        &d.join("repo"),
        &d.join("state"),
        Some(&store),
    )
}

#[test]
fn a_url_is_cited_as_the_manifest_ids_it() {
    assert_eq!(cited("https://x/a#frag"), "https://x/a");
    assert_eq!(cited("https://x/a.,;:"), "https://x/a");
    assert_eq!(cited("https://x/a_(b)"), "https://x/a_(b)");
    assert_eq!(cited("https://x/a)"), "https://x/a");
    assert_eq!(cited("https://x/?a=1&amp;b=2"), "https://x/?a=1&b=2");
}

#[test]
fn the_first_fetch_is_refused_and_the_same_actors_second_passes() {
    let d = world("first");
    let got = fetch(&d, URL, "a");
    assert!(
        matches!(&got[..], [Answer::Refuse(t)] if t.contains("captured 2026-10-02") && t.contains("capture/text.txt") && t.contains("fetch the same URL again"))
    );
    assert!(fetch(&d, URL, "a").is_empty());
    assert!(matches!(&fetch(&d, URL, "")[..], [Answer::Refuse(_)]));
    assert!(fetch(&d, URL, "").is_empty());
    assert!(matches!(&fetch(&d, URL, "a/b")[..], [Answer::Refuse(_)]));
    let other = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "WebSearch", "tool_input": {"url": URL}}),
    };
    assert!(judge(
        &other,
        &Session::from_input(&other.input),
        &d.join("repo"),
        &d.join("state"),
        None
    )
    .is_empty());
}

#[test]
fn what_the_archive_does_not_hold_passes() {
    let d = world("unheld");
    assert!(fetch(&d, "https://example.org/other", "a").is_empty());
    assert!(fetch(&d, "ftp://example.org/page", "a").is_empty());
    assert!(held(URL, &d.join("repo"), Some("/no/such/store")).is_none());
    let text = d.join("store/ab/capture/text.txt");
    std::fs::write(&text, "").unwrap();
    assert!(fetch(&d, URL, "a").is_empty());
}

#[test]
fn a_clone_finds_its_mirrors_store_and_the_entry_runs() {
    let d = world("mirror");
    let clone = d.join("repo/.clones/x");
    let uid: String = hex(URL.as_bytes()).chars().take(12).collect();
    let row = clone.join("research/archive").join(&uid[..2]);
    std::fs::create_dir_all(&row).unwrap();
    std::fs::write(
        row.join(format!("{uid}.json")),
        json!({"path": "p"}).to_string(),
    )
    .unwrap();
    let text = d.join("repo/.specify/source-archive/p");
    std::fs::create_dir_all(&text).unwrap();
    std::fs::write(text.join("text.txt"), "t").unwrap();
    let found = held(URL, &clone, None).unwrap();
    assert!(found.0.contains(".specify/source-archive/p/text.txt") && found.1.is_empty());
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"url": "ftp://x"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

/// A worktree at `tree` of the repository whose common directory is `common`, as git writes one: its `.git` a FILE naming
/// `common/worktrees/<id>`, whose `commondir` is `../..` (463 T014: in the new layout a tree's `.git` is never a directory).
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

#[test]
fn a_tree_of_the_new_layout_finds_the_main_checkouts_store() {
    // 463 T014 (FR-008): `/diagram/.worktrees/<role>` holds the archive's rows; the store is the main checkout's, found by the
    // layout resolver from the tree's `.git` file, never by the tree's parent's name
    let d = world("layout");
    let repo = d.join("repo");
    let common = repo.join(".git");
    let coordinator = repo.join(".worktrees/coordinator");
    worktree(&common, &coordinator, "coordinator");
    let entry = crate::shared::builder_pool::Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![crate::shared::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    crate::shared::builder_pool::write(&common, &[entry]).unwrap();
    let uid: String = hex(URL.as_bytes()).chars().take(12).collect();
    let row = coordinator.join("research/archive").join(&uid[..2]);
    std::fs::create_dir_all(&row).unwrap();
    std::fs::write(
        row.join(format!("{uid}.json")),
        json!({"path": "p", "captured": "2026-12-01T00:00:00+00:00"}).to_string(),
    )
    .unwrap();
    let text = repo.join(".specify/source-archive/p");
    std::fs::create_dir_all(&text).unwrap();
    std::fs::write(text.join("text.txt"), "t").unwrap();
    let found = held(URL, &coordinator, None).unwrap();
    assert!(found.0.ends_with("repo/.specify/source-archive/p/text.txt"));
    // the guard's own walk, from deep in the tree: the tree is the one whose `.git` is a file
    std::fs::create_dir_all(coordinator.join("rust/guard")).unwrap();
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"session_id": "s", "tool_name": "WebFetch", "tool_input": {"url": URL}}),
    };
    let got = judge(
        &e,
        &Session::from_input(&e.input),
        &coordinator.join("rust/guard"),
        &d.join("state"),
        None,
    );
    assert!(matches!(&got[..], [Answer::Refuse(t)] if t.contains("captured 2026-12-01")));
}

#[test]
fn outside_any_repository_the_clones_directory_still_names_the_mirror() {
    // no `.git` above it: the store is still found by the `.clones/` cut, as before the resolver
    let d = crate::shared::tempdir::TempDir::new("guard-archive-bare");
    let clone = d.join("m/.clones/x");
    let uid: String = hex(URL.as_bytes()).chars().take(12).collect();
    let row = clone.join("research/archive").join(&uid[..2]);
    std::fs::create_dir_all(&row).unwrap();
    std::fs::write(
        row.join(format!("{uid}.json")),
        json!({"path": "p"}).to_string(),
    )
    .unwrap();
    let text = d.join("m/.specify/source-archive/p");
    std::fs::create_dir_all(&text).unwrap();
    std::fs::write(text.join("text.txt"), "t").unwrap();
    assert!(held(URL, &clone, None).is_some());
    // nor in a `.clones/`: the root is its own mirror, and holds no row
    assert!(held(URL, &d.join("m"), None).is_none());
}
