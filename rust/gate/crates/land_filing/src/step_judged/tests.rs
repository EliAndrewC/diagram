// A reader's verdict reaches `staging` by its own command.

use karo_gate_core::ci::fixtures::{git, put};

use super::super::file_staged::tests::{World, UNSET};
use super::*;

const LISTED: &str = "{\"steps\": [{\"step\": \"one\", \"minutes_day\": 2}]}\n";

fn asked(w: &World, words: [&str; 4]) -> Reply {
    cli(&w.root, &words.map(str::to_owned))
}

// 46d713b9d1 (2026-12-28) replayed: a verdict refused at its filing for want of a hand fix's answers. Would catch that, a commit that moves the
// caller's tree or holds more than the list, a verdict filed on changed answers, and one filed twice.
// Asserts BUILDER_STEP_WEIGHED.verdict_files_itself
#[test]
fn a_verdict_is_filed_onto_staging_in_a_commit_of_its_own() {
    let w = World::new("step-judged", UNSET);
    let head = w.rev("HEAD");
    // the row landed by a hand-in, which the caller's tree does not have
    let landed = w.hand_in(&[(PATH, LISTED)]);
    let key = key_of(LISTED, "one").unwrap();
    let said = asked(&w, ["one", "adopt", "r1", &key]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let tip = w.rev(STAGING);
    assert_eq!(
        (w.rev(&format!("{STAGING}^")), w.rev("HEAD")),
        (landed, head)
    );
    let files = git(&w.root, &["diff", "--name-only", &format!("{tip}^"), &tip]);
    assert_eq!(files, PATH);
    let subject = git(&w.root, &["log", "-1", "--format=%s", &tip]);
    assert_eq!(subject, "builder-steps: \"one\" - adopt by its reader (r1)");
    assert!(git_show(&w.root, STAGING, PATH)
        .unwrap()
        .contains("\"adopt\""));
    let again = asked(&w, ["one", "adopt", "r2", &key]);
    assert_eq!((again.code, w.rev(STAGING)), (0, tip.clone()));
    let other = asked(&w, ["one", "refuse", "r2", "another"]);
    assert_eq!((other.code, w.rev(STAGING)), (1, tip));
    assert!(other.stderr.contains("no row on staging with the answers"));
}

// Would catch a verdict on a row not yet handed in lost or refused, one on a landed row left in the tree, and words that name no verdict taken.
// Asserts BUILDER_STEP_WEIGHED.verdict_files_itself
#[test]
fn a_verdict_on_a_row_not_handed_in_stands_in_its_tree() {
    let w = World::new("step-judged-tree", UNSET);
    put(&w.root, PATH, LISTED);
    let tip = w.rev(STAGING);
    let said = asked(&w, ["one", "adopt", "r1", ""]);
    assert_eq!((said.code, w.rev(STAGING)), (0, tip), "{}", said.stderr);
    assert!(said.stdout.contains("goes in with it"), "{}", said.stdout);
    let own = std::fs::read_to_string(w.root.join(PATH)).unwrap();
    assert!(own.contains("\"by\": \"r1\""), "{own}");
    let landed = w.hand_in(&[(PATH, LISTED)]);
    let said = asked(&w, ["one", "refuse", "r2", ""]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_ne!(w.rev(STAGING), landed);
    assert_eq!(asked(&w, ["none", "adopt", "r1", ""]).code, 1);
    assert_eq!(asked(&w, ["one", "maybe", "r1", ""]).code, 2);
    assert_eq!(cli(&w.root, &[]).code, 2);
}
