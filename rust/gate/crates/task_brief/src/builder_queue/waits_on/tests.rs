// The wait a builder writes on its own task's queue line, as `make queue-add` writes one, over the queue `staging` holds.

use l7r_gate_core::ci::fixtures::{git, put};

use super::*;
use crate::told::layout_world;

fn tasks(all: &[&str]) -> Vec<String> {
    all.iter().map(|t| (*t).to_owned()).collect()
}

fn entry(line: &str) -> queue::Entry {
    queue::parse(line).unwrap().remove(0)
}

#[test]
fn the_wait_joins_the_task_s_last_line_of_its_kind_or_makes_one() {
    let old = "# head\nT1,T2 fix crates=a files=b note=kept\nT1 closing-half crates=- files=-\n";
    let new = entry("T1 fix crates=- files=- waits=T8,7:T9");
    // a bundle's own line, its kind; the last line's end missing
    let bundle = entry("T2,T1 fix crates=- files=- waits=T8");
    let (text, stood) = with(old.trim_end(), &bundle).unwrap();
    let want = old.replace("files=b note", "files=b waits=T8 note");
    assert_eq!((text.as_str(), stood), (want.as_str(), false));
    // there already
    assert_eq!(with(&want, &bundle).unwrap(), (want.clone(), true));
    // no line of its kind: the last that holds it
    let half = entry("T1 build-half crates=- files=- waits=T8");
    let (text, _) = with(old, &half).unwrap();
    assert!(text.ends_with("T1 closing-half crates=- files=- waits=T8\n"));
    // the kind's own line before a later one of another kind
    let (text, _) = with(old, &new).unwrap();
    assert!(text.contains("T1,T2 fix crates=a files=b waits=T8,7:T9 note=kept\n"));
    // no line at all, in a file with no last newline and in an empty one
    let none = entry("T5 fix crates=- files=- waits=T8");
    let line = format!("{}\n", none.text());
    assert_eq!(with("# head", &none).unwrap().0, format!("# head\n{line}"));
    assert_eq!(with("", &none).unwrap(), (line, false));
    assert!(with("a page session's queue\n", &none).is_err());
}

#[test]
fn only_another_task_is_waited_on() {
    let mine = tasks(&["T1", "T2"]);
    let on = |w: &str| asked("9001", &mine, w);
    assert_eq!(on("T8, 9001:T8 7:T1").unwrap(), ["T8", "7:T1"]);
    assert!(on("GM").unwrap_err().contains("WAITS=GM is no task"));
    assert!(on("9001:T2").unwrap_err().ends_with("is the task itself"));
    assert!(on(" , ").unwrap_err().contains("names no task"));
}

#[test]
fn the_queue_written_is_staging_s_of_the_task_s_feature() {
    let (_dir, root) = layout_world("queue-waits-on");
    let p = crate::builder_tree::pool(&root).unwrap();
    let at = root.join("specs/9001-x/tasks.md");
    let was = std::fs::read_to_string(&at).unwrap();
    let more = format!("{was}- [ ] T10 the first\n- [ ] T11 the second\n");
    put(&root, "specs/9001-x/tasks.md", &more);
    let _ = std::fs::remove_file(root.join("specs/9001-x/queue.txt"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "filed"]);
    let mine = tasks(&["T11"]);
    let ask = |key: &str, kind: Option<&str>, on: &str| written(&p, (key, &mine, kind), on, "HEAD");
    // no queue there yet: one begun, the kind the briefed one
    let w = ask("9001", Some("build-half"), "T10").unwrap();
    assert_eq!(w.path, "specs/9001-x/queue.txt");
    let line = "T11 build-half crates=- files=- waits=T10\n";
    assert_eq!(w.text, format!("{HEADER}{line}"));
    assert_eq!((w.on.as_str(), w.stood), ("T10", false));
    // a kind no queue line takes is a fix's
    let w = ask("9001", Some("fixup"), "T10").unwrap();
    assert!(w.text.ends_with("T11 fix crates=- files=- waits=T10\n"));
    assert!(ask("9001", None, "T99")
        .unwrap_err()
        .contains("T99 has no box"));
    assert!(ask("8999", None, "T10").is_err());
    // the clone holds the feature, the revision asked does not
    let gone = written(&p, ("9001", &mine, None), "T10", "no-such-rev");
    assert!(gone
        .unwrap_err()
        .contains("holds no directory of feature 9001"));
}
