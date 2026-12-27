use std::cell::RefCell;
use std::path::Path;
use std::time::Duration;

use super::{heavy, held, held_in_push, push_var, take, Wait, DIR_VAR, HEAVY, MOST_VAR};
use crate::checks::TempDir;

// The record's verbs that hold no place, each with why: its peak in MB, measured 2026-12-23 on the whole record (`/usr/bin/time`), or
// what it reads where it was not run for this list.
const LIGHT: &[(&str, &str)] = &[
    ("access-tags", "33"),
    ("americanize", "not measured: the text it is given"),
    (
        "archive",
        "149 and 133 (find, at the bar and not past it); 91 archiving a PDF of 40 MB",
    ),
    ("attempts", "114"),
    ("canon", "9"),
    ("downloads", "11"),
    ("edit-route", "not measured: one edit"),
    ("footnote-census", "25"),
    ("found", "8"),
    ("fragment-move", "20"),
    ("glossary", "69"),
    ("merge-answers", "8, of two trees with no answers apart"),
    ("modal-owed", "36"),
    ("money-candidates", "32"),
    ("money-conversions", "8"),
    ("moved-only", "not measured: one edit"),
    ("quote-verbatim", "37"),
    ("record-prepass", "54"),
    ("reserve", "not measured: the registry's keys"),
    (
        "search",
        "34 by terms; its model has the archive searches' own places",
    ),
    (
        "semantic",
        "not measured: its model has the archive searches' own places",
    ),
    ("source-pages", "43, given a PDF of 40 MB"),
    ("source-tags-contract", "10"),
    ("sources", "67"),
    ("stale-dirs", "29"),
    ("stale-terms", "not measured: git's own search"),
    ("style-prepass", "under 70"),
    ("uncited", "75"),
];

// `f` with a wait of its own times (its notice and its longest, in ms; no longest, no end), and what it said. No time passes between
// two looks.
fn said<T>(notice: u64, most: Option<u64>, f: impl FnOnce(&Wait) -> T) -> (T, Vec<String>) {
    said_while(notice, most, &|_| {}, f)
}

// [`said`], `pause` called between two looks.
fn said_while<T>(
    notice: u64,
    most: Option<u64>,
    pause: &dyn Fn(Duration),
    f: impl FnOnce(&Wait) -> T,
) -> (T, Vec<String>) {
    let lines = RefCell::new(Vec::new());
    let say = |l: &str| lines.borrow_mut().push(l.to_owned());
    let got = f(&Wait {
        poll: Duration::from_millis(5),
        notice: Duration::from_millis(notice),
        most: most.map(Duration::from_millis),
        say: &say,
        pause,
    });
    (got, lines.into_inner())
}

// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
#[test]
fn a_call_past_the_count_waits_naming_the_holders_and_takes_the_place_let_go() {
    let tmp = TempDir::new("record-places");
    let dir = tmp.path().join("places");
    let ((first, second), quiet) = said(0, None, |w| {
        (take(&dir, 2, "one", w), take(&dir, 2, "two", w))
    });
    assert!(first.is_some() && second.is_some() && quiet.is_empty());
    // let go at the third's second pause: the wait is said at each notice, and the place is the third's
    let (first, pauses) = (RefCell::new(first), RefCell::new(Vec::new()));
    let pause = |poll| {
        pauses.borrow_mut().push(poll);
        if pauses.borrow().len() == 2 {
            first.borrow_mut().take();
        }
    };
    let (third, lines) = said_while(0, None, &pause, |w| take(&dir, 2, "three", w));
    assert!(third.is_some() && lines.len() == 2, "{lines:?}");
    assert_eq!(pauses.into_inner(), [Duration::from_millis(5); 2]);
    assert!(lines[0].contains("waiting - 2 of") && lines[0].ends_with("held by one; two"));
    let mark = std::fs::read_to_string(dir.join("place-0")).unwrap();
    assert_eq!(mark, "three");
}

// Catches a place let go by its file's closing alone: a child another thread is starting has a copy of the open file until its exec,
// and the next call then waits on a place no one holds.
// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
#[test]
fn a_place_let_go_is_free_at_once_though_a_copy_of_its_file_is_open() {
    let tmp = TempDir::new("record-places-copy");
    let (first, _) = said(0, None, |w| take(tmp.path(), 1, "one", w));
    let first = first.unwrap();
    let _copy = first.0.try_clone().unwrap();
    drop(first);
    let (next, lines) = said(0, Some(0), |w| take(tmp.path(), 1, "two", w));
    assert!(next.is_some() && lines.is_empty(), "{lines:?}");
}

// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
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

// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
#[test]
fn a_heavy_command_alone_holds_a_place_and_only_where_the_wrapper_names_the_directory() {
    let tmp = TempDir::new("record-places-verb");
    let dir = tmp.path().display().to_string();
    let named = |k: &str| {
        if k == DIR_VAR {
            dir.clone()
        } else {
            String::new()
        }
    };
    let asked = |line: &str, var: &dyn Fn(&str) -> String| {
        let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
        held(
            &words[0],
            &words[1..],
            var,
            Path::new("/no/such/tree"),
            (&|_| {}, &|_| {}),
        )
    };
    for &command in HEAVY {
        assert!(asked(command, &named).is_some(), "{command}");
    }
    // each let its place go, so the last took the first one again
    let mark = std::fs::read_to_string(tmp.path().join("place-0")).unwrap();
    let last = "(arbiter bundle in /no/such/tree)";
    assert!(mark.ends_with(last), "{mark}");
    assert!(!tmp.path().join("place-1").exists());
    // a stamped check of another command, which may be a heavy one itself, holds none: that command takes its own
    for command in [
        "record search",
        "record check glossary",
        "record check site --inputs x -- record site",
        "record check",
        "record",
        "arbiter gate-held",
        "bundle check-bundle",
    ] {
        assert!(asked(command, &named).is_none(), "{command}");
    }
    assert!(asked("record check-bundle", &|_| String::new()).is_none());
}

// A verb added to the record's command line is measured and listed, or this fails (511 T93: four heavy ones stood outside the list).
// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
#[test]
fn every_verb_of_the_record_is_listed_as_heavy_or_as_light() {
    let source = include_str!("../../record.rs");
    let body = source.split_once("pub fn cli(").unwrap().1;
    let arms = body.split_once("mod tests;").unwrap().0;
    // the quoted words of the arms, a usage line's own words left out
    let mut verbs: Vec<&str> = arms
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|w| !w.contains(' '))
        .collect();
    // the area's name and the paths the arms hand on are no verbs
    verbs.retain(|v| *v != "record" && *v != ".");
    verbs.sort_unstable();
    let mut listed: Vec<&str> = LIGHT.iter().map(|(verb, _)| *verb).collect();
    listed.extend(
        HEAVY
            .iter()
            .filter_map(|c| c.strip_prefix("record ")?.split(' ').next()),
    );
    listed.sort_unstable();
    assert_eq!(verbs, listed);
    let light = |verb: &str| heavy("record", &[verb.to_owned()]).is_none();
    assert!(LIGHT
        .iter()
        .all(|(verb, why)| light(verb) && !why.is_empty()));
}

// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
#[test]
fn the_record_gate_s_longest_wait_alone_ends_a_wait() {
    let tmp = TempDir::new("record-places-most");
    let dir = tmp.path().display().to_string();
    // every place of the default count held, by files of this test's own
    let holders: Vec<_> = (0..3)
        .map(|_| said(0, None, |w| take(tmp.path(), 3, "a holder", w)).0)
        .collect();
    assert!(holders.iter().all(Option::is_some));
    let paused = RefCell::new(Vec::new());
    let asked = |most: &'static str, say: &dyn Fn(&str)| {
        let var = |k: &str| match k {
            DIR_VAR => dir.clone(),
            MOST_VAR => most.to_owned(),
            _ => String::new(),
        };
        held(
            "record",
            &["record-owed".to_owned()],
            &var,
            Path::new("/no"),
            (say, &|poll| paused.borrow_mut().push(poll)),
        )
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
    assert_eq!(paused.take(), [super::POLL]);
}

// A landing's push checks, told no base, wait 15 minutes at most; a hand-in's, told one, wait with no end; a wait the call names
// stands, and every other variable is read as it is.
// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
#[test]
fn a_landing_s_push_checks_end_their_wait_and_a_hand_in_s_do_not() {
    let read = |base: &'static str, most: &'static str, key: &str| {
        let var = |k: &str| match k {
            "L7R_DELTA_BASE" => base.to_owned(),
            MOST_VAR => most.to_owned(),
            _ => "as it is".to_owned(),
        };
        push_var(&var, key)
    };
    assert_eq!(read("", "", MOST_VAR), "900");
    assert_eq!(read("abc123", "", MOST_VAR), "");
    assert_eq!(read("", "60", MOST_VAR), "60");
    assert_eq!(read("", "", DIR_VAR), "as it is");
    // a light row of the push, and no words at all, need no place
    assert!(held_in_push(&["record", "check", "glossary"]).is_none());
    assert!(held_in_push(&[]).is_none());
}
