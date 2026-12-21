// 499 T44: the line rendered from the switch home's `docs/settings/status-line.txt` - its words and order changed by that file
// alone, and a format that does not read set aside for the built-in one, said after the line.

use l7r_gate_core::ci::fixtures::{put, repo};

use super::slots::whole;

#[test]
fn the_line_takes_its_words_and_order_from_the_settings_file() {
    let dir = repo("lane-segment-format-file");
    let root = dir.path();
    let n = l7r_queue::builder_queue::builders(Some(root));
    put(
        root,
        super::super::format::FILE,
        "# reordered\n[{validation_queued} to land|nothing to land] | [{promotion_queued} to promote|nothing to promote] | {builders} of {max}[, {queued} waiting]\n",
    );
    assert_eq!(
        whole(root),
        format!("nothing to land | nothing to promote | 0 of {n}\n")
    );
    put(root, super::super::format::FILE, "{builders} of {nope}\n");
    let line = whole(root);
    let head = line.split_once(" · promotion queue empty").map(|(h, _)| h);
    assert_eq!(head, Some(format!("0 / {n} builders").as_str()));
    let note = line.rsplit_once(" · ").map(|(_, n)| n);
    let fields = super::super::format::NAMES.join(", ");
    let want = format!("docs/settings/status-line.txt does not read (no field `{{nope}}` (the fields: {fields})): the built-in format used\n");
    assert_eq!(note, Some(want.as_str()));
}

// `make lane-stop`'s words for a batch's state keep the built-in form: the lead word with its run past the first, then the rest.
#[test]
fn a_batch_state_s_words_for_lane_stop_keep_the_built_in_form() {
    use super::super::BatchState;
    let state = |lead, run, rest: &[&'static str]| BatchState {
        lead,
        run,
        rest: rest.to_vec(),
    };
    assert_eq!(
        state(Some("gate"), 2, &["review"]).words(),
        "gate run #2 + review"
    );
    assert_eq!(state(Some("pushing"), 1, &[]).words(), "pushing");
    assert_eq!(
        state(None, 3, &["review", "fix-up"]).words(),
        "review + fix-up"
    );
}
