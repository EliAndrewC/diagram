// A file a tool writes as records under keys, changed by a builder's work and on `staging` both.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_filing::file_staged::file_committed;

use super::hand_in::filed;
use super::{handed, World, DEVELOP, SPEC, STAGING};

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
// A builder's work and a filing on `staging` meanwhile each add a row to the guard messages' verdicts and an entry to a queue, at one place
// of each file. The hand-in goes on with no stop, both sides' records in its commit and on `develop` once promoted: merged as lines, each
// file would wait for a hand though no record is in question (485 T64, 477 T65).
#[test]
fn a_hand_in_and_a_filing_that_add_records_at_one_place_of_a_file_keep_both() {
    let w = World::new("flow-hand-in-keyed");
    let (messages, map) = (".tooling/logs/guard-messages.tsv", "specs/task-map.tsv");
    let files = |row: &str, entry: &str| {
        (
            format!("key\tverdict\na1\tPASS\n{row}"),
            format!("470 T1\t480 T1\t2026-12-01\n{entry}"),
        )
    };
    let write = |(row, entry): &(String, String)| [(messages, row.clone()), (map, entry.clone())];
    let put_all = |tree: &std::path::Path, side: &(String, String)| {
        for (path, text) in write(side) {
            put(tree, path, &text);
        }
    };
    let base = files("", "");
    let tip = filed(&w, &[(messages, &base.0), (map, &base.1)]);
    git(&w.tree, &["checkout", "-q", "--detach", &tip]);
    let work = files("b2\tPASS\n", "470 T8\t480 T8\t2026-12-02\n");
    put_all(&w.tree, &work);
    let other = files("b1\tPASS\n", "470 T9\t480 T9\t2026-12-02\n");
    filed(&w, &[(messages, &other.0), (map, &other.1)]);
    handed(&w.hand_in());
    assert!(w.promote());
    let both = files(
        "b1\tPASS\nb2\tPASS\n",
        "470 T9\t480 T9\t2026-12-02\n470 T8\t480 T8\t2026-12-02\n",
    );
    for tip in [w.tip(STAGING), w.tip(DEVELOP)] {
        for (path, text) in write(&both) {
            let held = git(&w.root, &["show", &format!("{tip}:{path}")]);
            assert_eq!(held.trim_end(), text.trim_end(), "{path}");
        }
    }
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
// `make tiers` given one value twice: `staging` holds the first, the coordinator's tree commits the second on a record that lacks it
// (2026-12-26). The filing goes on, and the later entry stands alone in the record on `staging`.
#[test]
fn a_setting_given_one_value_twice_is_filed_with_the_later_reason() {
    use karo_text::settings_file::{entries, with, SWITCHES};
    let w = World::new("flow-set-twice");
    let c = &w.coordinator;
    let was = "# the switches\n";
    put(c, SWITCHES, was);
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "the record"]);
    w.answered();
    let said = file_committed(c, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let set = |why: &str| {
        let entry = serde_json::json!({"state": "100", "why": why, "utc": why});
        with(was, "small-change-lines", entry.as_object()).unwrap()
    };
    filed(&w, &[(SWITCHES, &set("1"))]);
    put(c, SWITCHES, &set("2"));
    git(
        c,
        &["commit", "-qam", "chore: tiers small-change-lines=100"],
    );
    let said = file_committed(c, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let tip = w.tip(STAGING);
    let held = git(&w.root, &["show", &format!("{tip}:{SWITCHES}")]);
    assert_eq!(entries(&held), entries(&set("2")));
}
