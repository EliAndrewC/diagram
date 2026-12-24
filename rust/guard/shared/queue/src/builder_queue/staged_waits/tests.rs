// The waits `staging` alone holds, joined to the coordinator's queue text and read by the queue's own readers.

use std::path::{Path, PathBuf};

use super::*;
use crate::builder_queue::{board, queues, State};
use l7r_base::tempdir::TempDir;

const OWN: &str = "# head\nT1 fix crates=a files=- note=kept\nT2,T3 fix crates=- files=-\n";

fn lines(all: &[&str]) -> Vec<String> {
    all.iter().map(|l| (*l).to_owned()).collect()
}

#[test]
fn a_staged_wait_is_added_to_its_own_entry_or_after_the_last_line() {
    // its own entry's line, the other fields kept, a wait it has not named twice
    let own = OWN.replace("crates=a files=-", "crates=a files=- waits=T8");
    assert_eq!(
        joined(&own, &lines(&["T1 fix crates=- files=- waits=T8,T9"])),
        own.replace("waits=T8", "waits=T8,T9")
    );
    // a bundle in another order is the same entry
    let bundle = joined(OWN, &lines(&["T3,T2 fix crates=- files=- waits=7:T1"]));
    assert!(bundle.contains("\nT2,T3 fix crates=- files=- waits=7:T1\n"));
    // tasks no entry names: a line of its own at the end, and in an empty queue the first
    let new = "T4 fix crates=- files=- waits=T1";
    assert_eq!(joined(OWN, &lines(&[new])), format!("{OWN}{new}\n"));
    assert_eq!(joined("", &lines(&[new])), format!("{new}\n"));
    // beside a line that is no entry
    let both = lines(&["nonsense waits=T9", new]);
    assert_eq!(joined(OWN, &both), format!("{OWN}{new}\n"));
}

#[test]
fn any_other_staged_line_leaves_the_queue_as_it_is() {
    for l in [
        "T1 fix crates=a files=- waits=GM",         // no task waited on
        "# <task> <kind> waits=<T<n>>",             // a comment
        "T2 fix crates=- files=- waits=T9",         // one task of a bundle
        "T1 measurement crates=- files=- waits=T9", // another kind of the same task
        "nonsense waits=T9",                        // no entry
    ] {
        assert_eq!(joined(OWN, &lines(&[l])), OWN, "{l}");
    }
    let foreign = "page one of a session\n";
    let wait = lines(&["T1 fix crates=- files=- waits=T9"]);
    assert_eq!(joined(foreign, &wait), foreign);
}

fn git(root: &Path, args: &[&str]) {
    let o = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A clone whose features 1 (a queue here with no wait) and 2 (no queue here) each hold a wait on `staging`; `(guard, clone)`.
fn world(tag: &str) -> (TempDir, PathBuf) {
    let tmp = TempDir::new(tag);
    let c = tmp.join("clone");
    std::fs::create_dir_all(&c).unwrap();
    git(&c, &["init", "-q"]);
    let tasks = "# Tasks\n\n- [ ] T1 one\n- [ ] T2 two\n";
    for f in ["1-a", "2-b"] {
        put(&c.join(format!("specs/{f}/tasks.md")), tasks);
        let line = "T2 fix crates=- files=- waits=T1\n";
        put(&c.join(format!("specs/{f}/queue.txt")), line);
    }
    git(&c, &["add", "-A"]);
    git(&c, &["commit", "-qm", "the waits"]);
    git(&c, &["branch", "staging"]);
    put(&c.join("specs/1-a/queue.txt"), "T2 fix crates=- files=-\n");
    std::fs::remove_file(c.join("specs/2-b/queue.txt")).unwrap();
    (tmp, c)
}

fn at_staged(c: &Path) {
    let knob = "{\"hand-in-base\": {\"state\": \"staged\"}}\n";
    put(&c.join("docs/settings/switches.json"), knob);
}

#[test]
fn the_queue_waits_as_staging_says_at_staged_alone() {
    let (_tmp, c) = world("queue-staged-waits");
    let (a, b) = (c.join("specs/1-a"), c.join("specs/2-b"));
    let state = |d: &Path| board(&c, &c.join(".git"), d, &[]).map(|b| b.states[0].clone());
    // hand-ins elsewhere: the clone's own file
    assert_eq!(queues(&c), [a.as_path()]);
    assert_eq!(state(&a), Ok(State::Ready));
    assert!(state(&b).unwrap_err().starts_with("specs/2-b/queue.txt: "));
    at_staged(&c);
    assert_eq!(queues(&c), [a.as_path(), &b.join("")]);
    for d in [&a, &b] {
        assert!(format!("{:?}", state(d)).contains("T1"), "{:?}", state(d));
    }
}

#[test]
fn a_queue_that_cannot_be_read_is_an_error_whatever_staging_holds() {
    let (_tmp, c) = world("queue-staged-unread");
    at_staged(&c);
    std::fs::write(c.join("specs/1-a/queue.txt"), b"\xff\xfe").unwrap();
    let e = read(&c.join("specs/1-a")).unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::InvalidData);
}
