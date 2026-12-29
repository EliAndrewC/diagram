// The agent files that repeat a page, written again on `staging`'s tip before the tier takes it (`copies.rs`).

use super::*;
use crate::snapshot::copies::{own, synced, synced_by};
use l7r_gate_review_ledger::reviews::agent_sync::{stale, write, RULE, SYNC};

const PAGE: &str = "map-data/interactive/modals.md";
const HOOK: &str = "#!/bin/sh\nexit 1\n";

// `edit`'s work on `staging`'s tip as one commit, `staging` moved to it.
fn hand(w: &World, subject: &str, edit: &dyn Fn(&Path)) -> String {
    w.hand_in(&format!("{}.txt", subject.replace(' ', "-")));
    let side = w.root.with_file_name("hand");
    edit(&side);
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-q", "--amend", "-m", subject]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    sha
}

fn put(tree: &Path, path: &str, text: &str) {
    let at = tree.join(path);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// A world whose `develop` holds the real table's pages and agent files, in step where `in_step`.
fn world(tag: &str, in_step: bool) -> World {
    paged(World::new(tag), in_step)
}

fn paged(w: World, in_step: bool) -> World {
    let at = hand(&w, "the pages and their copies", &|side| {
        for (agent, sources) in SYNC {
            put(side, agent, "The contract.\n");
            for s in *sources {
                put(side, s, "rule one\n");
            }
        }
        if in_step {
            write(side, SYNC).unwrap();
        }
    });
    git(&w.root, &["update-ref", DEVELOP, &at]);
    w
}

// The agent files out of step in the tier's tree at `rev`.
fn stale_at(w: &World, rev: &str) -> usize {
    let tree = brought(&w.common, rev).unwrap();
    stale(&tree, SYNC).unwrap().len()
}

// Would catch: a page edited with no agent file written, its snapshot red and every other change held (check-1978, 3227, 3926, 4034);
// the runner's commit unnamed on the row; and one made at every poll.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn a_page_s_change_is_taken_with_its_copies_written_again() {
    let w = world("tier-copies-page", true);
    let change = hand(&w, "a page", &|side| put(side, PAGE, "rule two\n"));
    assert_eq!(stale_at(&w, STAGING), 3);
    assert!(step_by(&w, &ByFile::new(&[]), &mut None));
    let tip = staging_at(&w);
    assert_eq!(git(&w.root, &["rev-parse", "staging^"]), change);
    assert_eq!((develop_at(&w), stale_at(&w, DEVELOP)), (tip.clone(), 0));
    assert!(git(&w.root, &["log", "-1", "--format=%b", "staging"]).contains(PAGE));
    let row = &of(&w, "snapshot")[0];
    let carries = SYNC.iter().filter(|(_, sources)| sources.contains(&PAGE));
    let mut files: Vec<&str> = carries.map(|(a, _)| *a).collect();
    files.sort_unstable();
    assert_eq!(row["synced"], serde_json::json!(files));
    assert_eq!(row["changes"], serde_json::json!([change, tip]));
    // work that touches no page adds nothing, and its row names none
    let other = w.hand_in("b.txt");
    assert!(step_by(&w, &ByFile::new(&[]), &mut None));
    assert_eq!(staging_at(&w), other);
    assert!(of(&w, "snapshot")[1]["synced"].is_null());
}

// Would catch: the page's change ejected and the runner's copy of it left behind, and the runner's own commit ejected in its place.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn an_ejected_page_s_copies_are_written_back() {
    let w = world("tier-copies-eject", true);
    hand(&w, "a red page", &|side| {
        put(side, PAGE, "rule two\n");
        put(side, "bad.txt", "x\n");
    });
    assert!(step_by(&w, &ByFile::new(&["bad.txt"]), &mut None));
    assert_eq!(of(&w, "eject").len(), 1);
    assert!(own(&w.check_tree(), STAGING));
    assert_eq!(develop_at(&w), staging_at(&w));
    assert_eq!(stale_at(&w, DEVELOP), 0);
    let agent = git(&w.root, &["show", &format!("staging:{}", SYNC[0].0)]);
    assert!(agent.contains("rule one") && !agent.contains("rule two"));
}

// The sync asked of `staging`'s tip leaves the tip and the tier's tree as they stand.
fn left(w: &World) {
    let s = staging_at(w);
    let tree = brought(&w.common, "").unwrap();
    assert_eq!(synced(&tree, &develop_at(w), s.clone()), Ok(s.clone()));
    assert_eq!(staging_at(w), s);
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
}

// A page's change whose copies a hook of the repository `w` refuses to have committed.
pub(super) fn refused_by_a_hook(w: World) {
    let w = paged(w, true);
    hand(&w, "a page", &|side| put(side, PAGE, "rule two\n"));
    let hook = w.common.join("hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    l7r_gate_core::write_executable(&hook, HOOK);
    left(&w);
}

// Would catch: copies written by a rule the snapshot replaces or `develop` does not hold, and a page taken away stopping the runner.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn a_sync_that_is_not_this_build_s_leaves_the_tip_as_it_stands() {
    let w = world("tier-copies-older", false);
    hand(&w, "a page", &|side| put(side, PAGE, "rule two\n"));
    left(&w);
    let w = world("tier-copies-rule", true);
    hand(&w, "a page and the rule", &|side| {
        put(side, PAGE, "rule two\n");
        put(side, RULE, "// another rule\n");
    });
    left(&w);
    let w = world("tier-copies-gone", true);
    // a page taken away: nothing to write the copy from
    hand(&w, "a page gone", &|side| {
        std::fs::remove_file(side.join(PAGE)).unwrap();
    });
    left(&w);
}

// Would catch: a copy written past the size bar, which no check asks of the runner's commit before validation refuses `develop` for it.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
// Asserts MARKDOWN_SIZE_CAPPED.bar_refused.
#[test]
fn a_copy_past_the_size_bar_is_not_written() {
    let w = world("tier-copies-bar", true);
    let long = |lines: usize| "rule two, at some length\n".repeat(lines);
    let tree = brought(&w.common, "").unwrap();
    // the page is within the bar, and its agent file with the contract and the other pages is not
    let s = hand(&w, "a long page", &|side| put(side, PAGE, &long(799)));
    assert_eq!(synced(&tree, &develop_at(&w), s.clone()), Ok(s.clone()));
    assert_eq!(
        (staging_at(&w), git(&tree, &["status", "--porcelain"])),
        (s, String::new())
    );
    let s = hand(&w, "a shorter page", &|side| put(side, PAGE, &long(600)));
    assert_ne!(synced(&tree, &develop_at(&w), s.clone()), Ok(s));
    assert_eq!(stale_at(&w, STAGING), 0);
}

// Would catch: a hand-in that lands while the copies are written overwritten or left out, and a runner that never gives up.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn a_tip_that_moves_meanwhile_is_asked_again_and_then_taken_as_it_stands() {
    let w = world("tier-copies-moved", true);
    let page = || hand(&w, "a page", &|side| put(side, PAGE, "rule two\n"));
    let s = page();
    let tree = brought(&w.common, "").unwrap();
    let later = RefCell::new(Vec::new());
    let ask = |s: String, most: usize| {
        synced_by(&tree, &develop_at(&w), s, &|| {
            let n = later.borrow().len();
            if n < most {
                later.borrow_mut().push(w.hand_in(&format!("l{n}.txt")));
            }
        })
        .unwrap()
    };
    let to = ask(s, 1);
    assert_eq!(to, staging_at(&w));
    assert_eq!(git(&w.root, &["rev-parse", "staging^"]), later.borrow()[0]);
    assert_eq!(stale_at(&w, STAGING), 0);
    // every swap lost: the last tip is taken, unwritten
    let s = hand(&w, "a page again", &|side| put(side, PAGE, "rule three\n"));
    let to = ask(s, usize::MAX);
    assert_eq!(Some(&to), later.borrow().last());
    assert_eq!((staging_at(&w), stale_at(&w, STAGING)), (to, 3));
}

// Would catch: a runner killed once its commit is made, or once `staging` holds it, that writes the copies twice, loses the page's change
// or names no file on the row.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn a_runner_killed_while_it_writes_the_copies_ends_with_one_commit_of_them() {
    for swapped in [false, true] {
        let w = world(&format!("tier-copies-killed-{swapped}"), true);
        let change = hand(&w, "a page", &|side| put(side, PAGE, "rule two\n"));
        let tree = brought(&w.common, "").unwrap();
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            synced_by(&tree, &develop_at(&w), change.clone(), &|| {
                assert!(swapped);
            })
        }));
        assert_eq!(ended.is_ok(), swapped);
        assert_eq!(staging_at(&w) == change, !swapped);
        assert!(step_by(&w, &ByFile::new(&[]), &mut None));
        assert_eq!(git(&w.root, &["rev-parse", "staging^"]), change);
        assert_eq!((develop_at(&w), stale_at(&w, DEVELOP)), (staging_at(&w), 0));
        assert_eq!(of(&w, "snapshot")[0]["synced"].as_array().unwrap().len(), 3);
    }
}
