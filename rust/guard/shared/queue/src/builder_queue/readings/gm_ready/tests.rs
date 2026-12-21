// The ready-for-the-GM list's tests (501 T17), over a throwaway `specs/` alone: the list reads no git and no log for a landing clause.

use serde_json::json;

use super::{ready_for_gm, Ready};
use l7r_base::state::field;

// 501 T17: A TASK HELD FOR THE GM WHOSE WAITS HAVE LANDED IS READY FOR HIM. 495 T43 waited on T42's landing and on the GM; T42 landed and
// nobody told him for two days. The list names it once its landing clause is met, the open question holding it alone; not while its
// wait is open, not a named task with no clause, not one no question names, not after `make gm-reviewed`, and nothing of a closed
// feature.
#[test]
fn a_gm_held_task_whose_waits_landed_is_ready_for_him() {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new("queue-gm-ready");
    let f = d.join("specs/385-x");
    std::fs::create_dir_all(&f).unwrap();
    std::fs::create_dir_all(d.join("specs/386-none")).unwrap();
    let tasks = |t42: &str| {
        format!("- [{t42}] T42 lists\n- [ ] T43 [kind: docs/tooling] (waits: T42 lands) HELD FOR THE GM: his review\n- [ ] T44 (waits: T43 lands) after his sign-off\n- [ ] T45 no wait\n- [ ] T46 (waits: T42 lands) no question names it\n")
    };
    let question = json!({"kind": "question", "status": "kept", "question": "the lists are ready for the GM's review (385 T43); T44 and T45 wait on his sign-off", "source": "x"});
    let decision = json!({"kind": "decision", "status": "kept", "question": "T43 T46"});
    let log = format!("{decision}\n{question}\n");
    std::fs::write(f.join("gm-review.jsonl"), &log).unwrap();
    std::fs::write(f.join("tasks.md"), tasks(" ")).unwrap();
    assert_eq!(ready_for_gm(&d).unwrap(), Vec::new());
    std::fs::write(f.join("tasks.md"), tasks("x")).unwrap();
    let want = Ready {
        feature: "385".to_owned(),
        id: "T43".to_owned(),
        question: "385#1".to_owned(),
        words: field(&question, "question").to_owned(),
    };
    assert_eq!(ready_for_gm(&d).unwrap(), vec![want]);
    let reviewed = json!({"kind": "question", "status": "kept", "reviewed": "2026-12-21", "question": question["question"]});
    std::fs::write(
        f.join("gm-review.jsonl"),
        format!("{decision}\n{reviewed}\n"),
    )
    .unwrap();
    assert_eq!(ready_for_gm(&d).unwrap(), Vec::new());
    std::fs::write(f.join("gm-review.jsonl"), &log).unwrap();
    std::fs::write(f.join("spec.md"), "# F\n\n**Status**: Done (2026-12-21)\n").unwrap();
    assert_eq!(ready_for_gm(&d).unwrap(), Vec::new());
}
