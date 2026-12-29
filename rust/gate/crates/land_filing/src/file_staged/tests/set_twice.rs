// One setting given one value twice, on `staging` and in the clone: the clone files on (S1976).

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_reviews::reviews::clone_kept::{every, keep};
use karo_text::settings_file::SWITCHES;

use super::super::super::branches::STAGING;
use super::super::file_committed;
use super::{at_tip, World};

const HEAD: &str = "# the switches\n";

fn set(why: &str, utc: &str) -> String {
    format!("{HEAD}\n[small-change-lines]\nstate = \"100\"\nwhy = \"{why}\"\nutc = \"{utc}\"\n")
}

// The clone's commit of the setting, kept as `make tiers` keeps it, after `staging` took another of the same value; and a commit
// after it, which the stop held too.
fn twice(tag: &str, mine: &str, theirs: &str) -> World {
    let w = World::new(tag, HEAD);
    put(&w.root, SWITCHES, mine);
    git(&w.root, &["commit", "-qam", "chore: tiers"]);
    keep(&w.root, "HEAD").unwrap();
    w.hand_in(&[(SWITCHES, theirs)]);
    w
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn a_setting_given_one_value_twice_stops_no_filing_of_the_clone() {
    let (first, second) = (set("a", "2026-12-26T15:27Z"), set("b", "2026-12-26T15:28Z"));
    for (tag, mine, theirs) in [
        ("set-twice-later", &second, &first),
        ("set-twice-earlier", &first, &second),
    ] {
        let w = twice(tag, mine, theirs);
        put(&w.root, "specs/open/features/451-x/next.jsonl", "{}\n");
        git(&w.root, &["add", "-A", "--", "specs"]);
        git(&w.root, &["commit", "-qm", "the next filing"]);
        let said = file_committed(&w.root, None);
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert_eq!(at_tip(&w, SWITCHES), second.trim());
        assert_eq!(at_tip(&w, "specs/open/features/451-x/next.jsonl"), "{}");
        assert!(every(&w.root).is_empty());
    }
}

// The commit the clone was moved off, which every filing tried again: `staging` holds the later entry, so its ref goes.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept.
#[test]
fn a_kept_commit_of_a_setting_staging_holds_since_is_let_go() {
    let (first, second) = (set("a", "2026-12-26T15:27Z"), set("b", "2026-12-26T15:28Z"));
    let w = twice("set-twice-kept", &first, &second);
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    let was = w.rev(STAGING);
    let said = file_committed(&w.root, None);
    assert_eq!((said.code, &*said.stderr), (0, ""));
    assert_eq!((w.rev(STAGING), every(&w.root)), (was, vec![]));
}
