use std::cell::RefCell;
use std::path::Path;
use std::time::Duration;

use super::{held, take, Wait, DIR_VAR, MOST_VAR};
use crate::checks::TempDir;

// `f` with a wait of short times (its notice and its longest, in ms; no longest, no end), and what it said.
fn said<T>(notice: u64, most: Option<u64>, f: impl FnOnce(&Wait) -> T) -> (T, Vec<String>) {
    let lines = RefCell::new(Vec::new());
    let say = |l: &str| lines.borrow_mut().push(l.to_owned());
    let got = f(&Wait {
        poll: Duration::from_millis(5),
        notice: Duration::from_millis(notice),
        most: most.map(Duration::from_millis),
        say: &say,
    });
    (got, lines.into_inner())
}

#[test]
fn a_call_past_the_count_waits_naming_the_holders_and_takes_the_place_let_go() {
    let tmp = TempDir::new("record-places");
    let dir = tmp.path().join("places");
    let ((first, second), quiet) = said(0, None, |w| {
        (take(&dir, 2, "one", w), take(&dir, 2, "two", w))
    });
    assert!(first.is_some() && second.is_some() && quiet.is_empty());
    // let go while the third waits: the wait is said at each notice, and the place is the third's
    let gone = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        drop(first);
    });
    let (third, lines) = said(0, None, |w| take(&dir, 2, "three", w));
    gone.join().unwrap();
    assert!(third.is_some() && !lines.is_empty(), "{lines:?}");
    assert!(lines[0].contains("waiting - 2 of") && lines[0].ends_with("held by one; two"));
    let mark = std::fs::read_to_string(dir.join("place-0")).unwrap();
    assert_eq!(mark, "three");
}

#[test]
fn a_wait_past_the_longest_and_a_directory_that_cannot_be_made_run_with_no_place() {
    let tmp = TempDir::new("record-places-none");
    let dir = tmp.path().join("places");
    let (_first, _) = said(0, None, |w| take(&dir, 1, "one", w));
    let (late, lines) = said(60_000, Some(0), |w| take(&dir, 1, "two", w));
    assert!(late.is_none() && lines.len() == 1, "{lines:?}");
    assert!(lines[0].contains("no place held") && lines[0].ends_with("waited on one"));
    std::fs::write(tmp.path().join("file"), "").unwrap();
    let (none, lines) = said(0, None, |w| take(&tmp.path().join("file"), 1, "one", w));
    assert!(none.is_none() && lines[0].contains("no place held"));
}

#[test]
fn a_heavy_verb_alone_holds_a_place_and_only_where_the_wrapper_names_the_directory() {
    let tmp = TempDir::new("record-places-verb");
    let dir = tmp.path().display().to_string();
    let named = |k: &str| {
        if k == DIR_VAR {
            dir.clone()
        } else {
            String::new()
        }
    };
    let asked = |verb: &str, var: &dyn Fn(&str) -> String| {
        held(&[verb.to_owned()], var, Path::new("/no/such/tree"), &|_| {})
    };
    for verb in super::HEAVY {
        assert!(asked(verb, &named).is_some(), "{verb}");
    }
    // in whichever place: a child another test starts holds a place let go until its exec
    let marks: Vec<String> = std::fs::read_dir(tmp.path())
        .unwrap()
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();
    let last = "(modal-triage in /no/such/tree)";
    assert!(marks.iter().any(|m| m.ends_with(last)), "{marks:?}");
    assert!(asked("search", &named).is_none());
    assert!(asked("check-bundle", &|_| String::new()).is_none());
}

#[test]
fn the_record_gate_s_longest_wait_alone_ends_a_wait() {
    let tmp = TempDir::new("record-places-most");
    let dir = tmp.path().display().to_string();
    // every place of the default count held, by files of this test's own
    let holders: Vec<_> = (0..3)
        .map(|_| said(0, None, |w| take(tmp.path(), 3, "a holder", w)).0)
        .collect();
    assert!(holders.iter().all(Option::is_some));
    let asked = |most: &'static str, say: &dyn Fn(&str)| {
        let var = |k: &str| match k {
            DIR_VAR => dir.clone(),
            MOST_VAR => most.to_owned(),
            _ => String::new(),
        };
        held(&["record-owed".to_owned()], &var, Path::new("/no"), say)
    };
    let lines = RefCell::new(Vec::new());
    let ended = asked("0", &|l| lines.borrow_mut().push(l.to_owned()));
    assert!(ended.is_none() && lines.borrow()[0].contains("no place held"));
    // no longest wait named: it waits, and the place is its own once the holders end as it says so
    let (holders, lines) = (RefCell::new(holders), RefCell::new(Vec::new()));
    let waited = asked("", &|l| {
        lines.borrow_mut().push(l.to_owned());
        holders.borrow_mut().clear();
    });
    assert!(waited.is_some() && lines.borrow()[0].contains("waiting - 3 of"));
}
