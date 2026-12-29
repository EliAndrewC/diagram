// The GM's open questions hold the tasks they name, and an answered one holds nothing.

use serde_json::json;

use super::{said, world};

// An open question of the GM-review queue that names a task in its text holds the task from being named next, until his answer
// closes it. A cut question, or one that names a task in its source alone, holds nothing.
// Asserts SESSION_SET_DOWN_CHECKED.waiting_unnamed.
#[test]
fn a_task_an_open_gm_question_names_is_never_the_next() {
    let (_dir, c, tr) = world("gm-wait", "no");
    karo_os::testkit::tasks::put(
        &c.join("specs/open/features/385-x"),
        "- [ ] T04 on the GM's answer\n- [ ] T05 five\n- [ ] T06 six\n",
    );
    let queue = |status: &str| {
        [
            json!({"kind": "question", "status": status, "question": "One command or two? A MINOR amendment either way (T04).", "source": "385 T05, escalation-check KEEP"}),
            json!({"kind": "question", "status": "cut", "question": "Was T05 right?", "source": "x"}),
            json!({"kind": "decision", "status": "kept", "question": "T05 again", "source": "x"}),
        ]
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
    };
    std::fs::write(
        c.join("specs/open/features/385-x/gm-review.jsonl"),
        queue("kept"),
    )
    .unwrap();
    let text = said(&c, &tr).unwrap();
    let fifth =
        text.contains("start the next (T05 [touches: none] five: make task-start F=385 T=T05)");
    assert!(fifth, "{text}");
    std::fs::write(
        c.join("specs/open/features/385-x/gm-review.jsonl"),
        queue("owed"),
    )
    .unwrap();
    let still = said(&c, &tr)
        .unwrap()
        .contains("(T05 [touches: none] five: make task-start F=385 T=T05)");
    assert!(still);
    // his answer closes it on the list, whatever its old row says
    let common = karo_text::layout::common_dir(&c).unwrap();
    karo_records::gm_questions::close(&common, "385#0", "answered", &[], "").unwrap();
    let text = said(&c, &tr).unwrap();
    let fourth =
        text.contains("(T04 [touches: none] on the GM's answer: make task-start F=385 T=T04)");
    assert!(fourth, "{text}");
}
