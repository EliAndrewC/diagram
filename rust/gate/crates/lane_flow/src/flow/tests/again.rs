// A TEST THAT FAILED AND PASSED WHEN RUN AGAIN ALONE, THROUGH THE FLOW: T01's hand-in is promoted with its check's rerun line printed, the
// test's task is filed from the coordinator's tree as the next batch begins and stands on `staging`; that batch, in which the test does so
// again, puts a note in the task as the one after it begins, on `staging` too, with nothing left uncommitted in the coordinator's tree. The filing program is a stand-in for `make task-add`'s
// own writing; what commits its file and puts it on `staging` is the lane's.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;
use karo_gate_task_add::task_add::wrote::{Moved, Wrote};

use super::{handed, World, DEVELOP, STAGING, WORK};

pub(super) const TASK: &str = "specs/open/standalone-tasks/S5.md";

const SAID: &str = "rust-checks: AGAIN {\"crate\":\"notes\",\"passed\":[\"t::held\"],\"failed\":[],\"first\":\"\",\"second\":\"\",\"load\":\"1 1 1\",\"left\":[]}\n";

// What `make task-add` does with `words` in the coordinator's tree `c`: S5's file written from its section, or a note put in it, committed
// and put on `staging` as the lane does it.
pub(super) fn file(c: &Path, gate: &Path, words: &[&str]) -> Reply {
    let told = |key: &str| words.iter().find_map(|w| w.strip_prefix(key));
    let path = c.join(TASK);
    let before = std::fs::read_to_string(&path).ok();
    let (text, said) = if let Some(into) = told("TASK_FOLD_INTO=") {
        let note = told("TASK_TITLE=").unwrap();
        let had = before.clone().unwrap();
        let said = format!("folded into {into} - a note in its file {TASK}");
        (format!("{had}      folded in: {note}\n"), said)
    } else {
        let at = words.iter().position(|w| *w == "--section").unwrap();
        let text = std::fs::read_to_string(words[at + 1]).unwrap();
        let types = told("TASK_TYPE=").unwrap_or("Check");
        let head = format!(
            "---\nid: S5\ntitle: a test\ntype: {types}\nkind: local/tooling\nresearch: rendering\n"
        );
        let text = text.replacen("---\n", &head, 1).replace("{T}", "S5");
        (text, format!("S5 filed in {TASK}"))
    };
    put(c, TASK, &text);
    let wrote = Wrote {
        moved: vec![Moved {
            path,
            before,
            after: Some(text),
        }],
    };
    let reply = Reply {
        stdout: format!("task-add: {said}\n"),
        stderr: String::new(),
        code: 0,
    };
    let kept = crate::review::at_once::filed(c, (reply, wrote), true, gate);
    let filed = karo_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(filed.code, 0, "{}\n{}", filed.stdout, filed.stderr);
    kept
}

// Another change on `staging`, `name`, for a batch more: its commit.
pub(super) fn another(w: &World, name: &str) -> String {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    put(&lane, &format!("notes/{name}.txt"), "later\n");
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", &format!("900: {name}")]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    w.tip(STAGING)
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_flaky_test_is_filed_once_and_noted_the_next_time_its_batches_promoted() {
    let w = World::new("flow-again");
    let gate = w.root.parent().unwrap().join("gate.sh");
    karo_gate_core::write_executable(&gate, "#!/bin/sh\nexit 0\n");
    karo_os::testkit::program("timeout", move |c, words| {
        let said = file(c, &gate, words);
        karo_os::testkit::says(said.code, &said.stdout)
    });
    let run = |_: &Path, _: &str| (0, SAID.to_owned());
    handed(&w.hand_in());
    assert!(w.promote_saying(&run));
    // the batch promoted, and the task on `staging`
    git(&w.root, &["show", &format!("{DEVELOP}:{WORK}")]);
    let two = another(&w, "two");
    assert!(w.promote_saying(&run));
    let task = || git(&w.root, &["show", &format!("{STAGING}:{TASK}")]);
    let filed = task();
    assert!(filed.contains("\nagain: notes t::held\n"), "{filed}");
    assert!(filed.contains("the flow's work"), "{filed}");
    // another change, its batch's rerun a note in the task that stands
    another(&w, "three");
    assert!(w.promote_saying(&|_, _| (0, String::new())));
    git(&w.root, &["merge-base", "--is-ancestor", &two, DEVELOP]);
    let noted = task();
    let note = "folded in: it failed and passed again in check-2";
    assert_eq!(noted.matches("folded in:").count(), 1, "{noted}");
    assert!(noted.contains(note), "{noted}");
    let left = git(&w.coordinator, &["status", "--porcelain", "--", "specs"]);
    assert_eq!(left, "");
    let log = crate::log::read(&w.common).to_vec();
    let rows: Vec<_> = log.iter().filter(|r| r["event"] == "test-again").collect();
    let told: Vec<_> = rows.iter().map(|r| (&r["task"], &r["first"])).collect();
    assert_eq!(
        told,
        [(&"S5".into(), &false.into()), (&"S5".into(), &true.into())]
    );
    assert!(!log.iter().any(|r| r["event"] == "owed"));
}

// A MEND HANDED IN WHILE THE TEST FAILS: S5, filed from check-1, is closed on `staging` as check-2's run fails the same test, so that run lacks
// the mend. The batch after it files nothing, and its row says which change closed the task.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_test_mended_on_staging_since_its_run_is_not_filed_again() {
    let w = World::new("flow-again-mended");
    let gate = w.root.parent().unwrap().join("gate.sh");
    karo_gate_core::write_executable(&gate, "#!/bin/sh\nexit 0\n");
    karo_os::testkit::program("timeout", move |c, words| {
        let said = file(c, &gate, words);
        karo_os::testkit::says(said.code, &said.stdout)
    });
    handed(&w.hand_in());
    assert!(w.promote_saying(&|_, _| (0, SAID.to_owned())));
    another(&w, "two");
    let mend = std::cell::RefCell::new(String::new());
    let closes = |_: &Path, _: &str| {
        let lane = w.lane();
        let closed = TASK.replace("/open/", "/closed/");
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        std::fs::create_dir_all(lane.join(&closed).parent().unwrap()).unwrap();
        git(&lane, &["mv", TASK, &closed]);
        git(&lane, &["commit", "-qm", "S5: mended"]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
        *mend.borrow_mut() = w.tip(STAGING);
        (0, SAID.to_owned())
    };
    assert!(w.promote_saying(&closes));
    another(&w, "three");
    assert!(w.promote_saying(&|_, _| (0, String::new())));
    let log = crate::log::read(&w.common).to_vec();
    let rows: Vec<_> = log.iter().filter(|r| r["event"] == "test-again").collect();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(
        (&rows[0]["task"], &rows[1]["task"]),
        (&"S5".into(), &().into())
    );
    let why = rows[1]["why"].as_str().unwrap();
    let said = format!(
        "S5 was closed by {}, which the failed run, at ",
        &mend.borrow()[..10]
    );
    assert!(why.starts_with(&said), "{why}");
}

// AN INDEX LEFT BEHIND BETWEEN TWO NOTES OF ONE TASK: the coordinator's index is put back to the first note's copy by a program that read
// it before the second was committed. The next note reaches `staging` with both before it, and nothing is left staged.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick.
#[test]
fn a_note_is_filed_past_an_index_left_at_an_earlier_note() {
    let w = World::new("flow-index-left");
    let c = &w.coordinator;
    let gate = w.root.parent().unwrap().join("gate.sh");
    karo_gate_core::write_executable(&gate, "#!/bin/sh\nexit 0\n");
    let section = w.root.parent().unwrap().join("section.md");
    std::fs::write(&section, "---\ntype: Lane\n---\n\nWhy.\n").unwrap();
    let note = |n: &str| {
        let title = format!("TASK_TITLE={n}");
        let said = file(c, &gate, &["TASK_FOLD_INTO=S5", &title]);
        assert_eq!(said.code, 0, "{}", said.stderr);
    };
    let said = file(c, &gate, &["--section", section.to_str().unwrap()]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    note("the first");
    let early = git(c, &["rev-parse", &format!("HEAD:{TASK}")]);
    note("the second");
    let entry = format!("100644,{early},{TASK}");
    git(c, &["update-index", "--cacheinfo", &entry]);
    note("the third");
    let on = git(&w.root, &["show", &format!("{STAGING}:{TASK}")]);
    for n in ["the first", "the second", "the third"] {
        assert_eq!(
            on.matches(&format!("folded in: {n}\n")).count() + usize::from(on.ends_with(n)),
            1,
            "{on}"
        );
    }
    assert_eq!(git(c, &["status", "--porcelain", "--", "specs"]), "");
}
