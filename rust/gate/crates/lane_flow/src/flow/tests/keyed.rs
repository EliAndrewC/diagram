// A file a tool writes as records under keys, changed by a builder's work and on `staging` both.

use l7r_gate_core::ci::fixtures::{git, put};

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
