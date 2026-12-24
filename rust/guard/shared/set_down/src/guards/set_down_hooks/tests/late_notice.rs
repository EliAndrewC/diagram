// A notice delivered after a resume ends nothing the resume started. An agent's "finished" can be queued, the session resume the
// agent, and the harness only then write the notice's dequeue (a `queue-operation` `remove`) and its mid-turn delivery (an
// `attachment` of type `queued_command`, stamped with the time it was queued). In file order the agent's last word would be that
// stale "finished", and its runs would read as a stopped agent's. The shapes below are such lines of a session's transcript, cut.

use std::path::Path;

use super::super::{last_words, running, still_running};
use super::{agent, append, world};

const ID: &str = "abb4c436946c34944";

fn body(summary: &str) -> String {
    format!(
        r#"<task-notification>\n<task-id>{ID}</task-id>\n<output-file>/tmp/x/tasks/{ID}.output</output-file>\n<status>completed</status>\n<summary>Agent \"483 amendment\" {summary}</summary>\n<result>done</result>\n</task-notification>"#
    )
}

fn queued(op: &str, at: &str, summary: &str) -> String {
    format!(
        r#"{{"type":"queue-operation","operation":"{op}","timestamp":"{at}","sessionId":"s1","content":"{}"}}"#,
        body(summary)
    )
}

fn delivered(at: &str, summary: &str) -> String {
    format!(
        r#"{{"parentUuid":"p","isSidechain":false,"attachment":{{"type":"queued_command","prompt":"{}","timestamp":"{at}"}},"type":"attachment","timestamp":"{at}"}}"#,
        body(summary)
    )
}

fn told(at: &str, summary: &str) -> String {
    format!(
        r#"{{"type":"user","message":{{"role":"user","content":"{}"}},"timestamp":"{at}"}}"#,
        body(summary)
    )
}

fn resumed(at: &str) -> String {
    format!(
        r#"{{"type":"user","message":{{"role":"user","content":[{{"type":"tool_result","content":[{{"type":"text","text":"{{\"success\":true,\"resumedAgentId\":\"{ID}\"}}"}}]}}]}},"timestamp":"{at}","toolUseResult":{{"success":true,"message":"Resuming agent abb4c43","resumedAgentId":"{ID}"}}}}"#
    )
}

// Whether the agent runs by each asker of the reading: `still_running` for one id, and `running` for every id.
fn runs(tr: &Path) -> (bool, bool) {
    (
        still_running(tr, ID).unwrap(),
        running(tr).unwrap().contains(ID),
    )
}

// A "finished" queued, the agent resumed, then the notice's dequeue and its stale delivery: the agent reads as running, by both
// askers.
// Asserts LIVE_RUN_NOT_ABANDONED.starter_waits.
// Asserts SESSION_SET_DOWN_CHECKED.running_read_in_order.
#[test]
fn a_notice_enqueued_before_a_resume_and_delivered_after_it_ends_nothing() {
    let (_dir, _c, tr) = world("late-notice", "no");
    agent(&tr, ID, 1, "483 amendment");
    append(
        &tr,
        &queued(
            "enqueue",
            "2026-12-09T13:50:48.513Z",
            "is waiting on its own background work",
        ),
    );
    append(
        &tr,
        &queued("enqueue", "2026-12-09T13:50:53.452Z", "finished"),
    );
    append(
        &tr,
        &told(
            "2026-12-09T13:50:48.684Z",
            "is waiting on its own background work",
        ),
    );
    assert_eq!(runs(&tr), (false, false));
    append(&tr, &resumed("2026-12-09T13:51:18.813Z"));
    append(
        &tr,
        &queued("remove", "2026-12-09T13:51:21.363Z", "finished"),
    );
    append(&tr, &delivered("2026-12-09T13:50:53.452Z", "finished"));
    assert_eq!(runs(&tr), (true, true));
    // the resumed run's own end, enqueued and delivered after the resume, ends it
    append(
        &tr,
        &queued("enqueue", "2026-12-09T14:09:38.784Z", "finished"),
    );
    append(&tr, &told("2026-12-09T14:09:38.972Z", "finished"));
    assert_eq!(runs(&tr), (false, false));
}

// A late delivery ends nothing that a later resume started, and each reading folds only what was appended since the last. The
// first alone folds the transcript whole.
#[test]
fn a_delivered_notice_is_read_back_only_to_its_enqueue() {
    let (_dir, _c, tr) = world("late-notice-read", "no");
    agent(&tr, ID, 1, "483 amendment");
    let filler = format!(
        "{}\n",
        r#"{"type":"assistant","message":{"content":"filler"}}"#
    )
    .repeat(60_000);
    append(&tr, &filler);
    append(
        &tr,
        &queued("enqueue", "2026-12-09T13:50:53.452Z", "finished"),
    );
    append(&tr, &told("2026-12-09T13:50:53.600Z", "finished"));
    let size = std::fs::metadata(&tr).unwrap().len();
    let (is, read) = last_words::still_running(&tr, ID).unwrap();
    assert_eq!((is, read <= size), (false, true), "{read} of {size}");
    // a launch is never delivered late: it is the last word at once
    append(&tr, &resumed("2026-12-09T13:51:18.813Z"));
    let (is, read) = last_words::still_running(&tr, ID).unwrap();
    let grown = std::fs::metadata(&tr).unwrap().len() - size;
    assert_eq!((is, read), (true, grown));
}

// A line with no time of its own is read in file order.
// Asserts LIVE_RUN_NOT_ABANDONED.starter_waits.
// Asserts SESSION_SET_DOWN_CHECKED.running_read_in_order.
#[test]
fn a_notice_with_no_time_is_read_in_file_order() {
    let (_dir, _c, tr) = world("late-notice-untimed", "no");
    agent(&tr, ID, 1, "483 amendment");
    append(&tr, &resumed("2026-12-09T13:51:18.813Z"));
    append(&tr, &told("", "finished").replace(r#","timestamp":"""#, ""));
    assert_eq!(runs(&tr), (false, false));
}

// A line that names the id but says no word of it is read past, so the answer stays as it was. Asked again with nothing appended,
// the reading folds no bytes.
#[test]
fn a_line_naming_the_id_without_a_word_of_it_is_read_past() {
    let (_dir, _c, tr) = world("late-notice-named", "no");
    agent(&tr, ID, 1, "483 amendment");
    let before = last_words::still_running(&tr, ID).unwrap().0;
    append(
        &tr,
        &format!(r#"{{"type":"assistant","message":{{"content":"about {ID}"}}}}"#),
    );
    assert_eq!(last_words::still_running(&tr, ID).unwrap().0, before);
    assert_eq!(last_words::still_running(&tr, "").unwrap().1, 0);
}
