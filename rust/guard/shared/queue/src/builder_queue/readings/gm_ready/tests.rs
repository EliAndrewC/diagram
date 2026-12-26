// The ready-for-the-GM list's tests, over a throwaway `specs/` alone: the list reads no git and no log for a landing clause.

use serde_json::json;

use super::{ready_for_gm, Ready};
use l7r_base::state::field;

// A TASK HELD FOR THE GM WHOSE WAITS HAVE LANDED IS READY FOR HIM. The list names it once its landing clause is met, the open
// question holding it alone; not while its wait is open, not a named task with no clause, not one no question names, not after
// `make gm-answered`, and nothing of a closed feature.
// Asserts GM_REVIEW_AFTER_LANDING.ready_task_named.
#[test]
fn a_gm_held_task_whose_waits_landed_is_ready_for_him() {
    l7r_os::log::quiet();
    let d = l7r_os::tempdir::TempDir::new("queue-gm-ready");
    let f = d.join("specs/open/features/385-x");
    std::fs::create_dir_all(&f).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/386-none")).unwrap();
    std::fs::create_dir_all(d.join(".git")).unwrap();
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
    let spec = f.join("spec.md");
    std::fs::write(&spec, "# F\n\n**Status**: Done (2026-12-21)\n").unwrap();
    assert_eq!(ready_for_gm(&d).unwrap(), Vec::new());
    std::fs::remove_file(&spec).unwrap();
    assert_eq!(ready_for_gm(&d).unwrap().len(), 1);
    let common = d.join(".git");
    l7r_records::gm_questions::close(&common, "385#1", "answered", &[], "t").unwrap();
    assert_eq!(ready_for_gm(&d).unwrap(), Vec::new());
}
