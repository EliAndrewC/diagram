// A BATCH'S LANDING REFUSED ON A FILE ITS OWN FIX-UP WROTE LAST: the batch ends and names the file main's own, never the fix-up's
// commit as a filing of the session's, which would send the session to mend a commit it never made. A batch so ended whose fix-up git
// cannot keep says so on its `owed` line. Refused on a file that only a review-only commit of the batch wrote, it names that commit.

use std::cell::RefCell;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_lane_snapshot::run::{resume, step};
use serde_json::json;

use super::bisect::{commit, env, handed, lines, world_of};
use super::{DEVELOP, STAGING};
use crate::run::Lane;

const FILE: &str = "notes/rows.md";

// The stand-in landing: refused on [`FILE`] whatever the tree holds.
const MAKEFILE: &str = concat!(
    "land:\n",
    "\t@echo 'land: refused before anything ran - nothing landed, nothing ticked. Every refusal:'; echo '  push-checks: notes/rows.md:1: no such page'; exit 1\n",
);

// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_batch_refused_on_the_file_its_fix_up_wrote_last_does_not_name_the_fix_up_a_filing() {
    let w = world_of("flow-fixup-owner", MAKEFILE, &|root| {
        put(root, FILE, "main's\n");
        git(root, &["add", FILE]);
    });
    let one = handed(&w, "T03", &[("notes/a.md", "a\n")], None);
    // the open batch of the one change, its fix-up arrived on its ref and `develop` as it was
    let fix = commit(&w, &[(FILE, "the fix-up's\n")], None, "the fix-up");
    for r in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", r, &one]);
    }
    let at = "refs/karo/batch/lane-1";
    git(&w.root, &["update-ref", at, &fix]);
    // a ref at the name the kept fix-ups stand below: git can write none of them
    git(&w.root, &["update-ref", "refs/karo/fixup-ended", &one]);
    let open = json!({"batch": "lane-1", "mode": "snapshot", "snapshot": one, "changes": [one]});
    let asked = json!({"batch": "lane-1", "n": 1, "repair": "r1", "base": one, "ref": at, "carried": [one]});
    for (event, fields) in [("batch", &open), ("fixup", &asked)] {
        crate::log::append(&w.common, "2026-12-20T00:00:02Z", event, fields).unwrap();
    }
    let moved = RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &|| 1000.0,
        env: &env,
        moved: &moved,
    };
    let stepped = step(&l);
    let log = crate::log::read(&w.common).to_vec();
    assert_eq!(stepped, Ok(true), "{log:#?}");
    let owners = lines(&w, "unowned")[0]["owners"].clone();
    assert_eq!(owners, format!("main's own file: {FILE}"), "{log:#?}");
    let lost = "BUT refs/karo/fixup-ended/lane-1 was NOT written (";
    let said = |x: &serde_json::Value| x["line"].as_str().is_some_and(|s| s.contains(lost));
    assert!(lines(&w, "owed").iter().any(said), "{log:#?}");
}

// Would catch such a file said to be main's own, where main never held it: the session would look for a fault of main's.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_batch_refused_on_a_file_only_its_review_only_commit_wrote_names_that_commit() {
    let w = world_of("flow-review-only-owner", MAKEFILE, &|_| {});
    let one = handed(&w, "T03", &[("notes/a.md", "a\n")], None);
    let by_hand = commit(&w, &[(FILE, "by hand\n")], None, "a repair by hand");
    for r in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", r, &by_hand]);
    }
    let open = json!({"batch": "lane-1", "mode": "snapshot", "snapshot": by_hand, "changes": [one], "review_only": [by_hand]});
    crate::log::append(&w.common, "2026-12-20T00:00:02Z", "batch", &open).unwrap();
    let moved = RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &|| 1000.0,
        env: &env,
        moved: &moved,
    };
    let batch = crate::log::batches(&crate::log::read(&w.common)).remove(0);
    let ran = resume(&l, &batch, &[one]);
    let log = crate::log::read(&w.common).to_vec();
    assert_eq!(ran, Ok(()), "{log:#?}");
    let commit = &by_hand[..10];
    let named =
        format!("the batch's own review-only commit {commit} (\"a repair by hand\"): {FILE}");
    assert_eq!(lines(&w, "unowned")[0]["owners"], named, "{log:#?}");
    let said = |x: &serde_json::Value| x["line"].as_str().is_some_and(|s| s.contains(&named));
    assert!(lines(&w, "owed").iter().any(said), "{log:#?}");
}
