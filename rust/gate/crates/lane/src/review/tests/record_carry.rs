//! 468 T165: a batch review's edge and prose findings carried as tasks when the reply is recorded.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{put, repo};
use serde_json::json;

use super::{hand_in, run};

/// 468 T165 (the GM, 2026-12-05, his fifty-fourth message and follow-up; a trial): a batch review's `edge` or `prose` finding is
/// CARRIED as a task tied to its commit when the reply is recorded - an edge one filed under its change's feature and deferred to
/// that task, a prose one folded (468 T152's trivial rule) - so it holds nothing and gets no fix-up; a `scope` one beside them stays
/// the batch's red, fix-in-place. A filing that fails leaves its finding red, said with its `make task-add`.
#[test]
fn a_batch_review_s_edge_and_prose_findings_are_carried_as_tasks_and_only_the_others_hold_the_batch(
) {
    use std::cell::RefCell;
    let dir = repo("lane-review-carry");
    let tree = dir.path();
    let common = tree.join(".git");
    let a = hand_in(tree, "rust/a.rs", "468: T01 a\n\nDecisions: none");
    let b = hand_in(tree, "rust/b.rs", "470: T02 b\n\nDecisions: none");
    let pool = [(&a, "468 T01"), (&b, "470 T02")].iter().fold(
        String::new(),
        |mut out, (sha, t)| {
            let _ = writeln!(
                out,
                "{}",
                json!({"event": "done", "handed_in": true, "detail": t, "commit": sha, "utc": "u"})
            );
            out
        },
    );
    put(&common, l7r_shared::builder_queue::LOG, &pool);
    for id in ["lane-1", "lane-2", "lane-3"] {
        crate::log::append(
            &common,
            "u",
            "batch",
            &json!({"batch": id, "changes": [a, b]}),
        )
        .unwrap();
    }
    let asked = RefCell::new(Vec::new());
    let file = |_: &Path, f: &str, t: &str| {
        asked.borrow_mut().push((f.to_owned(), t.to_owned()));
        if t.contains("refused") {
            Err("task-add: refused".to_owned())
        } else {
            Ok("T9".to_owned())
        }
    };
    let reply = |name: &str, text: String| {
        let p = tree.join(name);
        std::fs::write(&p, text).unwrap();
        p
    };
    let three = reply("r1", format!(
        "FINDING {} | edge | dependent: no | occurred: no | an empty list passes\n\
         FINDING {} | prose | dependent: no | occurred: no | a doc line names the wrong function\n\
         FINDING {} | scope | dependent: no | occurred: no | did more than its line\nVERDICT: FINDINGS\n",
        &a[..8], &a[..8], &b[..8]
    ));
    let (said, code) =
        crate::review::record(&common, tree, "u", "lane-1", &three, &[], &file).unwrap();
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("3 finding(s), f1, f2, f3 - f3 a red of the tier"),
        "{said}"
    );
    assert!(said.contains("  carried: f1 filed as 468 T9\n"), "{said}");
    assert!(said.contains("  folded: f2 (trivial: `prose`)"), "{said}");
    let asked_now = asked.borrow().clone();
    assert_eq!(asked_now.len(), 1, "{asked_now:?}");
    assert_eq!(asked_now[0].0, "468");
    let tied = asked_now[0]
        .1
        .contains(&format!("finding f1 (edge, on {}, 468 T01;", &a[..10]));
    assert!(tied, "{asked_now:?}");
    assert_eq!(
        run(&["state", "lane-1"], &common, tree).stdout,
        "tier review: lane-1 red - review f3 scope\n"
    );
    // edge alone: green at once, no fix-up owed
    let one = reply(
        "r2",
        format!(
            "FINDING {} | edge | dependent: no | occurred: yes | x\nVERDICT: FINDINGS\n",
            &b[..8]
        ),
    );
    let (said, code) =
        crate::review::record(&common, tree, "u", "lane-2", &one, &[], &file).unwrap();
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("1 finding(s), f4 - each carried, the review green (468 T165: edge or prose"),
        "{said}"
    );
    assert!(said.contains("  carried: f4 filed as 470 T9\n"), "{said}");
    assert_eq!(run(&["state", "lane-2"], &common, tree).code, 0);
    // a filing refused: the finding stays red, its filing named
    let refused = reply(
        "r3",
        format!(
            "FINDING {} | edge | dependent: no | occurred: no | refused here\nVERDICT: FINDINGS\n",
            &a[..8]
        ),
    );
    let (said, code) =
        crate::review::record(&common, tree, "u", "lane-3", &refused, &[], &file).unwrap();
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains(
            "  carried: f5 NOT filed (task-add: refused) - file it by hand: make task-add F=468"
        ),
        "{said}"
    );
    assert_eq!(
        run(&["state", "lane-3"], &common, tree).stdout,
        "tier review: lane-3 red - review f5 edge\n"
    );
}
