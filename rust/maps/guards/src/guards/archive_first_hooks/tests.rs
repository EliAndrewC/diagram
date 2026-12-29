// The decider on a fixture archive; `tests/hooks/test-archive-first-hooks.sh` drives the hook itself.

use std::path::Path;

use serde_json::json;

use super::{decide, held, judge};
use karo_base::cited_url::clean as cited;
use karo_base::sha256::hex;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const URL: &str = "https://example.org/page";

// The tree a session works in: a pool tree of the develop branch layout.
const TREE: &str = "repo/.worktrees/b1";

// The develop branch layout from the files alone: a main checkout `repo/` whose `.git` is the one registry, the
// coordinator's entry first, and two trees under `.worktrees/` - `coordinator` and `b1` ([`TREE`]), whose archive holds `URL` -
// and a store with its text.
fn world(tag: &str) -> karo_os::tempdir::TempDir {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-archive-{tag}"));
    let common = d.join("repo/.git");
    let coordinator = d.join("repo/.worktrees/coordinator");
    worktree(&common, &coordinator, "coordinator");
    worktree(&common, &d.join(TREE), "b1");
    let entry = karo_text::builder_pool::Tree {
        tree: coordinator,
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&common, &[entry]).unwrap();
    let uid: String = hex(URL.as_bytes()).chars().take(12).collect();
    let (row, cap) = (
        d.join(TREE).join("research/archive").join(&uid[..2]),
        d.join("store/ab/capture"),
    );
    std::fs::create_dir_all(&row).unwrap();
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
        &d.join(TREE),
        &d.join("state"),
        Some(&store),
    )
}

// Asserts ARCHIVE_READ_BEFORE_WEB.held_page_read_first.
#[test]
fn a_url_is_cited_as_the_manifest_ids_it() {
    assert_eq!(cited("https://x/a#frag"), "https://x/a");
    assert_eq!(cited("https://x/a.,;:"), "https://x/a");
    assert_eq!(cited("https://x/a_(b)"), "https://x/a_(b)");
    assert_eq!(cited("https://x/a)"), "https://x/a");
    assert_eq!(cited("https://x/?a=1&amp;b=2"), "https://x/?a=1&b=2");
}

// Asserts ARCHIVE_READ_BEFORE_WEB.held_page_read_first.
// Asserts ARCHIVE_READ_BEFORE_WEB.second_fetch_live.
// Asserts ARCHIVE_READ_BEFORE_WEB.each_actor_first.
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
        &d.join(TREE),
        &d.join("state"),
        None
    )
    .is_empty());
}

// Asserts ARCHIVE_READ_BEFORE_WEB.held_page_read_first.
#[test]
fn what_the_archive_does_not_hold_passes() {
    let d = world("unheld");
    assert!(fetch(&d, "https://example.org/other", "a").is_empty());
    assert!(fetch(&d, "ftp://example.org/page", "a").is_empty());
    assert!(held(URL, &d.join(TREE), Some("/no/such/store")).is_none());
    let text = d.join("store/ab/capture/text.txt");
    std::fs::write(&text, "").unwrap();
    assert!(fetch(&d, URL, "a").is_empty());
}

// Catches a held page fetched again because its words stand in the page cache's text, and a refusal that names only the served text,
// an empty results page say, where the words are in the other.
// Asserts ARCHIVE_READ_BEFORE_WEB.held_page_read_first.
#[test]
fn the_page_caches_text_is_a_held_text() {
    let d = world("cache-text");
    let cap = d.join("store/ab/capture");
    std::fs::write(cap.join("page-cache-text.txt"), "the prices").unwrap();
    let store = d.join("store").to_string_lossy().into_owned();
    let named = || held(URL, &d.join(TREE), Some(&store)).unwrap().0;
    let both = named();
    assert!(
        both.contains("capture/text.txt\n") && both.contains("page-cache-text.txt  (read it too)")
    );
    std::fs::remove_file(cap.join("text.txt")).unwrap();
    assert!(named().ends_with("capture/page-cache-text.txt"));
    assert!(matches!(&fetch(&d, URL, "a")[..], [Answer::Refuse(_)]));
}

// A worktree at `tree` of the repository whose common directory is `common`, as git writes one: its `.git` a FILE naming
// `common/worktrees/<id>`, whose `commondir` is `../..`. In this layout a tree's `.git` is never a directory.
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

// Asserts ARCHIVE_READ_BEFORE_WEB.held_page_read_first.
#[test]
fn a_tree_of_the_new_layout_finds_the_main_checkouts_store() {
    // `/diagram/.worktrees/<role>` holds the archive's rows; the store is the main checkout's, found by the layout resolver from the
    // tree's `.git` file, never by the tree's parent's name
    let d = world("layout");
    let repo = d.join("repo");
    let coordinator = repo.join(".worktrees/coordinator");
    let uid: String = hex(URL.as_bytes()).chars().take(12).collect();
    let row = coordinator.join("research/archive").join(&uid[..2]);
    std::fs::create_dir_all(&row).unwrap();
    std::fs::write(
        row.join(format!("{uid}.json")),
        json!({"path": "p", "captured": "2026-12-01T00:00:00+00:00"}).to_string(),
    )
    .unwrap();
    let text = repo.join(".tooling/source-archive/p");
    std::fs::create_dir_all(&text).unwrap();
    std::fs::write(text.join("text.txt"), "t").unwrap();
    let found = held(URL, &coordinator, None).unwrap();
    assert!(found.0.ends_with("repo/.tooling/source-archive/p/text.txt"));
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
    // a row with no capture date says none
    std::fs::write(
        row.join(format!("{uid}.json")),
        json!({"path": "p"}).to_string(),
    )
    .unwrap();
    assert!(held(URL, &coordinator, None).is_some_and(|f| f.1.is_empty()));
    // the hook's entry runs
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"url": "ftp://x"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// THE CLONES LAYOUT'S ONE CASE: a tree in `.clones/` with no `.git` above it still finds the store, by the `.clones/` cut. It is the only
// test of that arm of `held`, and goes when the arm does.
// Asserts ARCHIVE_READ_BEFORE_WEB.held_page_read_first.
#[test]
fn outside_any_repository_the_clones_directory_still_names_the_mirror() {
    let d = karo_os::tempdir::TempDir::new("guard-archive-bare");
    let clone = d.join("m/.clones/x");
    let uid: String = hex(URL.as_bytes()).chars().take(12).collect();
    let row = clone.join("research/archive").join(&uid[..2]);
    std::fs::create_dir_all(&row).unwrap();
    std::fs::write(
        row.join(format!("{uid}.json")),
        json!({"path": "p"}).to_string(),
    )
    .unwrap();
    let text = d.join("m/.tooling/source-archive/p");
    std::fs::create_dir_all(&text).unwrap();
    std::fs::write(text.join("text.txt"), "t").unwrap();
    assert!(held(URL, &clone, None).is_some());
    // nor in a `.clones/`: the root is its own mirror, and holds no row
    assert!(held(URL, &d.join("m"), None).is_none());
}

// Catches a scratch clone inside a tree, its rows its own, that looks for the store in itself and so says the archive holds nothing.
// Asserts ARCHIVE_READ_BEFORE_WEB.held_page_read_first.
#[test]
fn a_scratch_clone_inside_a_tree_finds_the_main_checkouts_store() {
    let checkout = karo_os::testkit::new_layout("archive-scratch", true);
    let scratch = checkout.join(".worktrees/b1/scratch");
    std::fs::create_dir_all(scratch.join(".git")).unwrap();
    let uid: String = hex(URL.as_bytes()).chars().take(12).collect();
    let row = scratch.join("research/archive").join(&uid[..2]);
    std::fs::create_dir_all(&row).unwrap();
    let said = json!({"path": "p", "captured": "2026-12-01T00:00:00+00:00"}).to_string();
    std::fs::write(row.join(format!("{uid}.json")), said).unwrap();
    let text = checkout.join(".tooling/source-archive/p");
    std::fs::create_dir_all(&text).unwrap();
    std::fs::write(text.join("text.txt"), "t").unwrap();
    let found = held(URL, &scratch, None).unwrap();
    assert_eq!(found.0, text.join("text.txt").to_string_lossy());
}
