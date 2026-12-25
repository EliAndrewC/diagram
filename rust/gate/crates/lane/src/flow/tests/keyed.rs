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
    let (messages, queue) = (
        "docs/records/guard-messages.tsv",
        format!("{SPEC}/queue.txt"),
    );
    let files = |row: &str, entry: &str| {
        (
            format!("key\tverdict\na1\tPASS\n{row}"),
            format!("# the queue\nT01 fix crates=- files=-\n{entry}"),
        )
    };
    let write =
        |(row, entry): &(String, String)| [(messages, row.clone()), (&*queue, entry.clone())];
    let put_all = |tree: &std::path::Path, side: &(String, String)| {
        for (path, text) in write(side) {
            put(tree, path, &text);
        }
    };
    let base = files("", "");
    let tip = filed(&w, &[(messages, &base.0), (&queue, &base.1)]);
    git(&w.tree, &["checkout", "-q", "--detach", &tip]);
    let work = files("b2\tPASS\n", "T08 fix crates=- files=-\n");
    put_all(&w.tree, &work);
    let other = files("b1\tPASS\n", "T09 fix crates=- files=-\n");
    filed(&w, &[(messages, &other.0), (&queue, &other.1)]);
    handed(&w.hand_in());
    assert!(w.promote());
    let mut both = files(
        "b1\tPASS\nb2\tPASS\n",
        "T09 fix crates=- files=-\nT08 fix crates=- files=-\n",
    );
    // the task handed in, its own entry goes with its tick (S1612)
    both.1 = both.1.replace("T01 fix crates=- files=-\n", "");
    for tip in [w.tip(STAGING), w.tip(DEVELOP)] {
        for (path, text) in write(&both) {
            let held = git(&w.root, &["show", &format!("{tip}:{path}")]);
            assert_eq!(held.trim_end(), text.trim_end(), "{path}");
        }
    }
}
