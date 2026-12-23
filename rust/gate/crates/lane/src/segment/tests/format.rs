// 499 T44, 502 T02: the line rendered from the switch home's `docs/settings/status-line.jinja` - its words and order changed by that
// file alone, the last good one used, said after the line, where it does not read; and the values the lane fills it with.

use l7r_gate_core::ci::fixtures::{git, put, repo};
use serde_json::json;

use super::super::format::FILE;
use super::slots::whole;

#[test]
fn the_line_takes_its_words_and_order_from_the_settings_file() {
    let dir = repo("lane-segment-format-file");
    let root = dir.path();
    let n = l7r_queue::builder_queue::builders(Some(root));
    let text = "# reordered\n{% if validation_queued %}{{ validation_queued }} to land{% else %}nothing to land{% endif %}\n| {{ builders }} of {{ max }}, {{ max - builders }} free\n";
    put(root, FILE, text);
    let line = format!("nothing to land | 0 of {n}, {n} free");
    assert_eq!(whole(root), format!("{line}\n"));
    // 501 T02: a field this build does not name reads as nothing, with no note; a broken file is said, the last good one used
    let newer = format!("{text}{{% if nope %}}{{{{ nope }}}} newer{{% endif %}}\n");
    put(root, FILE, &newer);
    assert_eq!(whole(root), format!("{line}\n"));
    put(root, FILE, "{{ builders }} of {{ max\n");
    let said = whole(root);
    let note = said.strip_prefix(&format!(
        "{line} · docs/settings/status-line.jinja does not read (syntax error: "
    ));
    assert!(note.is_some_and(|n| n.ends_with(": the last one that did is used\n")));
}

// 502 T02: the minutes since a snapshot's start and the run's number reach the template, as plain numbers.
#[test]
fn the_minutes_since_a_start_reach_the_template_as_a_number() {
    let dir = repo("lane-segment-format-minutes");
    let root = dir.path();
    let base = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &base]);
    let ago = |minutes: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a time of this century, in seconds"
        )]
        let at = (l7r_base::iso::now() - minutes * 60.0) as u64;
        l7r_base::iso::utc(at)
    };
    super::lines(
        root,
        &[
            json!({"utc": ago(95.5), "event": "snapshot", "tier": "check", "id": "check-1", "snapshot": base, "changes": ["p"]}),
            json!({"utc": ago(12.5), "event": "rebuild", "pid": 9911}),
        ],
    );
    put(
        root,
        FILE,
        "{{ promoting_state }} #{{ promoting_run }} for {{ promoting_minutes // 60 }}h{{ promoting_minutes % 60 }}{% if validation_rebuilding_minutes > 10 %}, slow rebuild: {{ validation_rebuilding_minutes }} min{% endif %}\n",
    );
    assert_eq!(whole(root), "checking #1 for 1h35, slow rebuild: 12 min\n");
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
