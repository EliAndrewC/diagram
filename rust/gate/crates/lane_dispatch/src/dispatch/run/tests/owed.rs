// Would catch `make lane-wait` waking the session for run-list lines that owe it nothing: a report whose `FOR THE SESSION:`
// heading stands blank with nothing under it, one written `none`, and a refused brief that the runner tries again itself. A blank
// heading with items under it does wake, and the line carries the items, so that the session need not open the report to learn
// what it owes.

use l7r_lane::lane_wake::take_unread_split;

use super::super::{next, notes, owes};
use super::{repo, run_list, PROGRAM};

// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_blank_or_none_for_the_session_owes_nothing_and_bullets_under_it_are_its_items() {
    let blank = "STATE: 477 T9; handed in: x\nFOR THE SESSION:\n\nCANDIDATES: none\n";
    assert_eq!(owes(Some(blank)), None);
    let none = "STATE: 477 T9; handed in: x\nFOR THE SESSION: none\nCANDIDATES: none\n";
    assert_eq!(owes(Some(none)), None);
    let bulleted = "STATE: 477 T477; handed in: x\nFOR THE SESSION:\n- T462's review owes its tripwire\n- the aside: nothing for T450\n\nCANDIDATES: none\n";
    assert_eq!(
        owes(Some(bulleted)),
        Some(
            "FOR THE SESSION: T462's review owes its tripwire | the aside: nothing for T450"
                .to_owned()
        )
    );
    // the next field ends the items, a blank line or not
    let tight =
        "STATE: 477 T1; handed in: x\nFOR THE SESSION:\n- tick 483 T15\nCANDIDATES:\n- filed: T9\n";
    assert_eq!(
        owes(Some(tight)),
        Some("FOR THE SESSION: tick 483 T15".to_owned())
    );
    // not handed in: still owed, said with its state
    let open = "STATE: 477 T1; NOT met: the review\nFOR THE SESSION:\n";
    assert_eq!(
        owes(Some(open)),
        Some("STATE: 477 T1; NOT met: the review - FOR THE SESSION: none".to_owned())
    );
}

// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_refused_run_list_brief_is_written_info_and_wakes_no_one() {
    let (_t, common) = repo("t486-refused");
    run_list(&common, &["477 T450"], "2026-12-13T04:52:52Z");
    let env = |k: &str| (k == PROGRAM).then(|| "/no/such/claude".to_owned());
    let refusing = "echo 'builder-tree: refused - memory'; exit 2";
    let pick = Some(("477 T450".to_owned(), refusing.to_owned()));
    assert_eq!(
        next(&common, &env, "2026-12-13T07:42:51Z", pick.clone()).len(),
        1
    );
    // past its bound
    assert_eq!(next(&common, &env, "2026-12-13T07:52:51Z", pick).len(), 2);
    let read = take_unread_split(&common);
    assert_eq!(read.len(), 1);
    assert!(read[0].0.contains("477 T450 has started no builder"));
    assert!(read[0].1, "a refused brief owes nothing: {read:?}");
}

// A report asks the session something where its field holds more than `nothing owed` or `none`, in its heading or under it.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_report_asks_where_its_field_says_something() {
    let of =
        |field: &str| super::super::asks(&format!("STATE: stopped\nFOR THE SESSION:{field}\n"));
    assert!(of(" which of the two?") && of("\n- which of the two?"));
    assert!(!of(" nothing owed") && !of(" none.") && !of(""));
    assert!(!super::super::asks("STATE: stopped\n"));
}

// Notes ask nothing of the session, and an ask among them still wakes: the reports of 527 T26 and T36 on 2026-12-25 held facts alone, and
// each woke it. Would catch an ask under a note, in the heading or below it, read as more of the note.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_report_of_notes_alone_owes_nothing_and_its_notes_are_kept() {
    let of = |field: &str| {
        format!("STATE: 527 T26; handed in: x\nFOR THE SESSION:{field}\n\nCANDIDATES: none\n")
    };
    for (field, kept) in [
        (" NOTE: T29 is partly built", "T29 is partly built"),
        (" NOTE: a | NOTE: b", "a | b"),
        ("\n- NOTE: a\n- NOTE: b", "a | b"),
        ("\nNOTE: a\nNOTE: b", "a | b"),
        (" nothing owed\n- NOTE: a", "a"),
    ] {
        let text = of(field);
        assert_eq!(owes(Some(&text)), None, "{field}");
        assert_eq!(notes(Some(&text)).as_deref(), Some(kept), "{field}");
        assert!(!super::super::asks(&text), "{field}");
    }
    for field in [
        " NOTE: a | file T9",
        " NOTE: a\n- file T9",
        "\n- NOTE: a\nfile T9",
    ] {
        let text = of(field);
        let said = "FOR THE SESSION: NOTE: a | file T9".to_owned();
        assert_eq!(owes(Some(&text)), Some(said), "{field}");
        assert_eq!(notes(Some(&text)), None, "{field}");
    }
    assert_eq!(notes(Some(&of(" nothing owed"))), None);
    assert_eq!(notes(Some("STATE: x\n")), None);
    assert_eq!(notes(None), None);
}
