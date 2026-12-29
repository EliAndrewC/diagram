// A batch review's edge findings are carried as tasks when the reply is recorded. A prose one is not: it stays to be fixed in
// place, because so many tasks were already filed for each one closed that carrying these too would only add to the pile.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_gate_task_tree::told::{repo, Told};
use serde_json::json;

use super::{hand_in, run};

// The world: hand-ins `a` (468 T01) and `b` (470 T02) on the pool's log, `c` handed in with no `done` line, and batches lane-1 to
// lane-4 each holding all three.
struct World {
    dir: Told,
    a: String,
    b: String,
    c: String,
}

impl World {
    fn new(tag: &str) -> Self {
        let dir = repo(tag);
        let root = dir.path();
        let a = hand_in(root, "rust/a.rs", "468: T01 a\n\nDecisions: none");
        let b = hand_in(root, "rust/b.rs", "470: T02 b\n\nDecisions: none");
        let c = hand_in(root, "rust/c.rs", "c, no done line\n\nDecisions: none");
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
        put(&root.join(".git"), karo_text::names::POOL_LOG, &pool);
        for id in ["lane-1", "lane-2", "lane-3", "lane-4"] {
            crate::log::append(
                &root.join(".git"),
                "u",
                "batch",
                &json!({"batch": id, "changes": [a, b, c]}),
            )
            .unwrap();
        }
        Self { dir, a, b, c }
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn common(&self) -> PathBuf {
        self.root().join(".git")
    }

    // The reply `text` written as `name`, recorded for batch `id` with a filer that keeps each ask (a title with `refused` in it
    // refused): what the record said, its code, and the filings asked.
    fn record(&self, id: &str, name: &str, text: &str) -> (String, i32, Vec<(String, String)>) {
        let asked = RefCell::new(Vec::new());
        let file = |_: &Path, f: &str, t: &str, _: &[String]| {
            asked.borrow_mut().push((f.to_owned(), t.to_owned()));
            if t.contains("refused") {
                Err(crate::review::Refused::from("task-add: refused"))
            } else {
                Ok(crate::review::Filed::bare("T9"))
            }
        };
        let p = self.root().join(name);
        std::fs::write(&p, text).unwrap();
        let (said, code) =
            crate::review::record(&self.common(), self.root(), "u", id, &p, &[], &file).unwrap();
        (said, code, asked.into_inner())
    }

    fn state(&self, id: &str) -> karo_gate_core::Reply {
        run(&["state", id], &self.common(), self.root())
    }
}

// A batch review's `edge` finding is carried as a task tied to its commit when the reply is recorded: filed under its change's
// feature (as a standalone task here, where neither 468 nor 470 is there to take it) and deferred to that task, so it holds nothing and gets no fix-up. A `prose` one and a
// `scope` one beside it keep the batch red and are fixed in place.
// Asserts EDGE_FINDING_CARRIED_AS_TASK.edge_carried.
// Asserts EDGE_FINDING_CARRIED_AS_TASK.others_in_place.
// Asserts EDGE_FINDING_CARRIED_AS_TASK.prose_held_back.
#[test]
fn a_batch_review_s_edge_findings_are_carried_as_tasks_and_prose_and_scope_hold_the_batch() {
    let w = World::new("lane-review-carry");
    let (said, code, asked) = w.record(
        "lane-1",
        "r1",
        &format!(
            "FINDING {} | edge | dependent: no | occurred: no | an empty list passes\n\
             FINDING {} | prose | dependent: no | occurred: no | a doc line names the wrong function\n\
             FINDING {} | scope | dependent: no | occurred: no | did more than its line\nVERDICT: FINDINGS\n",
            &w.a[..8],
            &w.a[..8],
            &w.b[..8]
        ),
    );
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("3 finding(s), f1, f2, f3 - f2, f3 a red of the tier"),
        "{said}"
    );
    assert!(said.contains("carried (edge, 468 T165): f1"), "{said}");
    assert!(
        said.contains("  carried: f1 filed as standalone T9\n"),
        "{said}"
    );
    assert!(!said.contains("folded"), "{said}");
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].0, "standalone");
    let tied = asked[0]
        .1
        .contains(&format!("finding f1 (edge, on {}, 468 T01;", &w.a[..10]));
    assert!(tied, "{asked:?}");
    assert_eq!(
        w.state("lane-1").stdout,
        "tier review: lane-1 red - review f2 prose; review f3 scope\n"
    );
}

// An edge finding alone: green at once, no fix-up owed; one on a change no `done` line names is filed as a standalone
// task; a filing refused leaves its finding red, said with its `make task-add`.
// Asserts EDGE_FINDING_CARRIED_AS_TASK.edge_carried.
// Asserts EDGE_FINDING_CARRIED_AS_TASK.refused_filing_red.
#[test]
fn an_edge_finding_alone_is_green_at_once_and_a_refused_filing_stays_red() {
    let w = World::new("lane-review-carry-edge");
    let (said, code, _) = w.record(
        "lane-2",
        "r2",
        &format!(
            "FINDING {} | edge | dependent: no | occurred: yes | x\nVERDICT: FINDINGS\n",
            &w.b[..8]
        ),
    );
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("1 finding(s), f1 - each carried, the review green (468 T165: edge is"),
        "{said}"
    );
    assert!(
        said.contains("  carried: f1 filed as standalone T9\n"),
        "{said}"
    );
    assert_eq!(w.state("lane-2").code, 0);
    let (said, code, asked) = w.record(
        "lane-4",
        "r4",
        &format!(
            "FINDING {} | edge | dependent: no | occurred: no | homeless\nVERDICT: FINDINGS\n",
            &w.c[..8]
        ),
    );
    assert_eq!(code, 0, "{said}");
    assert_eq!(asked[0].0, crate::review::HOME, "{asked:?}");
    let home = format!("  carried: f2 filed as {} T9\n", crate::review::HOME);
    assert!(said.contains(&home), "{said}");
    let (said, code, _) = w.record(
        "lane-3",
        "r3",
        &format!(
            "FINDING {} | edge | dependent: no | occurred: no | refused here\nVERDICT: FINDINGS\n",
            &w.a[..8]
        ),
    );
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains(
            "  carried: f3 NOT filed (task-add: refused) - file it by hand: make task-add F=standalone KIND=<kind>/<domain> TITLE="
        ),
        "{said}"
    );
    assert_eq!(
        w.state("lane-3").stdout,
        "tier review: lane-3 red - review f3 edge\n"
    );
}

// A finding carried from a hand-in's commit is filed with that commit's tasks as its FOLLOW parents, so that a `make pool-run
// FOLLOW=1` list takes it as the listed task's follow-up; a finding on a commit of no task names none.
#[test]
fn a_carried_finding_names_its_commit_s_tasks_as_its_parents() {
    let w = World::new("lane-review-parents");
    let named = RefCell::new(Vec::new());
    let file = |_: &Path, _: &str, _: &str, p: &[String]| {
        named.borrow_mut().push(p.to_vec());
        Ok(crate::review::Filed::bare("T9"))
    };
    let p = w.root().join("r1");
    let text = format!(
        "FINDING {} | edge | dependent: no | occurred: no | an empty list passes\n\
         FINDING {} | edge | dependent: no | occurred: no | no task's commit\nVERDICT: FINDINGS\n",
        &w.a[..8],
        &w.c[..8]
    );
    std::fs::write(&p, text).unwrap();
    let (said, code) =
        crate::review::record(&w.common(), w.root(), "u", "lane-1", &p, &[], &file).unwrap();
    assert_eq!(code, 0, "{said}");
    assert_eq!(named.into_inner(), [vec!["468 T01".to_owned()], Vec::new()]);
}
