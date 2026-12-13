//! THE GM'S QUESTIONS HOLD THE TASKS THEY NAME (449 T268), and an answered one holds nothing (477 T507); moved out of `tests.rs` past
//! the file-scale bar.

use serde_json::json;

use super::{said, world};

/// 449 T268 (the session's note, 2026-11-22): A TASK THE GM IS ASKED ABOUT WAITS. An open question of the GM-review queue naming the task
/// in its text holds it from being named next, until his answer moves the row on; a cut question, or one whose source alone names a
/// task, holds nothing.
#[test]
fn a_task_an_open_gm_question_names_is_never_the_next() {
    let (_dir, c, tr) = world("gm-wait", "no");
    std::fs::write(
        c.join("specs/385-x/tasks.md"),
        "- [ ] T04 on the GM's answer\n- [ ] T05 five\n- [ ] T06 six\n",
    )
    .unwrap();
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
    std::fs::write(c.join("specs/385-x/gm-review.jsonl"), queue("kept")).unwrap();
    let text = said(&c, &tr).unwrap();
    let fifth = text.contains("start the next (T05 five: make task-start F=385 T=T05)");
    assert!(fifth, "{text}");
    std::fs::write(c.join("specs/385-x/gm-review.jsonl"), queue("owed")).unwrap();
    let still = said(&c, &tr)
        .unwrap()
        .contains("(T05 five: make task-start F=385 T=T05)");
    assert!(still);
    std::fs::write(c.join("specs/385-x/gm-review.jsonl"), queue("answered")).unwrap();
    let text = said(&c, &tr).unwrap();
    let fourth = text.contains("(T04 on the GM's answer: make task-start F=385 T=T04)");
    assert!(fourth, "{text}");
    // 477 T507: a question the GM has reviewed (`make gm-reviewed`: his words and a date, its status left kept) holds nothing
    let reviewed = queue("kept").replacen(
        "\"status\":\"kept\"",
        "\"gm_words\":\"Yes.\",\"reviewed\":\"2026-12-13\",\"status\":\"kept\"",
        1,
    );
    std::fs::write(c.join("specs/385-x/gm-review.jsonl"), reviewed).unwrap();
    let text = said(&c, &tr).unwrap();
    let answered = text.contains("(T04 on the GM's answer: make task-start F=385 T=T04)");
    assert!(answered, "{text}");
}
