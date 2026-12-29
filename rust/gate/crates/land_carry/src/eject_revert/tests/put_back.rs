// The record put back in one pass, and a lock of the tree's index that another process holds for a moment.

use std::cell::Cell;
use std::process::Command;
use std::rc::Rc;

use super::super::eject;
use super::{reverted, World, NOW};

type Files = Vec<(String, String)>;

fn named(files: &Files) -> Vec<(&str, &str)> {
    files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect()
}

// The git commands started by the ejection of a change that moved `files` record files and edited as many more.
fn started_for(files: usize) -> usize {
    let old = |n: usize| format!("specs/open/features/451-x/{n}.md");
    let new = |n: usize| format!("specs/closed/features/451-x/{n}.md");
    let kept = |n: usize| format!("specs/open/features/452-y/{n}.md");
    let text = |n: usize| format!("file {n}\nof the record\nthree lines long\n");
    let mut before = Files::new();
    let mut change = vec![("rust/c.rs".to_owned(), "fn c() {}\n".to_owned())];
    for n in 0..files {
        before.extend([(old(n), text(n)), (kept(n), text(n + files))]);
        change.extend([
            (old(n), String::new()),
            (new(n), text(n)),
            (kept(n), "edited\n".to_owned()),
        ]);
    }
    let w = World::new("eject-many", &named(&before));
    let c = w.on_staging("451 T2: c", &named(&change));
    let started = Rc::new(Cell::new(0));
    let count = Rc::clone(&started);
    karo_os::spawn::answering(Some(Rc::new(move |cmd: &Command, input: &str| {
        count.set(count.get() + 1);
        karo_held_git::output(cmd, input)
    })));
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let asked = started.get();
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    assert_eq!(w.at(&revert, "rust/c.rs"), None);
    for n in 0..files {
        assert_eq!(w.at(&revert, &old(n)), None);
        assert_eq!(w.at(&revert, &new(n)), Some(text(n)));
        assert_eq!(w.at(&revert, &kept(n)).as_deref(), Some("edited\n"));
    }
    asked
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.record_stays.
#[test]
fn a_record_of_many_files_is_put_back_by_as_many_git_calls_as_one_of_two() {
    assert_eq!(started_for(2), started_for(20));
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn an_ejection_goes_on_once_the_index_lock_it_met_is_let_go() {
    let w = World::new("eject-lock-passes", &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let lock = w.common().join("worktrees/tool/index.lock");
    std::fs::write(&lock, "").unwrap();
    let met = Rc::new(Cell::new(0));
    let count = Rc::clone(&met);
    karo_os::spawn::answering(Some(Rc::new(move |cmd: &Command, input: &str| {
        let out = karo_held_git::output(cmd, input)?;
        if String::from_utf8_lossy(&out.stderr).contains("index.lock") {
            count.set(count.get() + 1);
            // its holder is done
            std::fs::remove_file(&lock).unwrap();
        }
        Some(out)
    })));
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    assert_eq!(met.get(), 1);
}
