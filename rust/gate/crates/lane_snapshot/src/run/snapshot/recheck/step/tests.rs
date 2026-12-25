// The re-check's decisions on descriptions held in memory: no git, no `make`.

use super::*;
use crate::run::seam::drive;

fn owned(xs: &[&str]) -> Vec<String> {
    xs.iter().map(|x| (*x).to_owned()).collect()
}

// A red of `step` over `lib/two`, `staging`'s tip `s1` past the snapshot `d1`.
fn red(step: &str) -> Desc {
    Desc {
        check: Some((step.to_owned(), owned(&["lib/two"]))),
        tip: Some("s1".to_owned()),
        snapshots: ["d1".to_owned(), "d1".to_owned()],
        done: false,
        back: "c1".to_owned(),
    }
}

fn tip(crates: Option<&[&str]>, cover: bool) -> Outcome {
    let crates = crates.map(owned);
    Outcome::Tip(Some(OnTip { crates, cover }))
}

fn ran(code: i32) -> Outcome {
    let crates = owned(&["lib/two"]);
    Outcome::Ran { code, crates }
}

// Each call asked for, answered from `script` in order, and the step's end.
fn walk(desc: &Desc, script: Vec<Outcome>) -> (Vec<Do>, bool) {
    let mut asked = Vec::new();
    let mut script = script.into_iter();
    let end = drive(desc, next, |a| {
        asked.push(a);
        Ok(script.next().unwrap())
    });
    (asked, end.unwrap())
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_red_is_re_checked_only_at_a_newer_staging_tip_not_yet_asked() {
    let asked = |d: &Desc| next(d, &[]) == Action::Do(Do::Tip("s1".to_owned()));
    assert!(asked(&red("test")));
    // no crate-scoped run answers it; `staging` has no tip; re-checked there already
    for d in [
        Desc {
            check: None,
            ..red("test")
        },
        Desc {
            tip: None,
            ..red("test")
        },
        Desc {
            done: true,
            ..red("test")
        },
    ] {
        assert_eq!(next(&d, &[]), Action::End(false), "{d:?}");
    }
    // the tip is the snapshot the batch runs, or the one it first froze
    for snapshots in [["s1", "d1"], ["d1", "s1"]] {
        let snapshots = snapshots.map(str::to_owned);
        let d = Desc {
            snapshots,
            ..red("test")
        };
        assert_eq!(next(&d, &[]), Action::End(false), "{d:?}");
    }
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_green_re_check_drops_the_repair_once_the_tree_is_back_and_a_red_one_drops_nothing() {
    for (code, dropped) in [(0, true), (1, false), (-1, false)] {
        let script = vec![
            tip(Some(&["lib/two"]), false),
            ran(code),
            Outcome::Back,
            Outcome::Line { code },
        ];
        let (asked, end) = walk(&red("test"), script);
        let crates = owned(&["lib/two"]);
        let step = "test".to_owned();
        let want = [
            Do::Tip("s1".to_owned()),
            Do::Run {
                step,
                crates: crates.clone(),
            },
            Do::Back { checked: true },
            Do::Line { code, crates },
        ];
        assert_eq!(asked, want);
        assert_eq!(end, dropped, "{code}");
    }
}

#[test]
fn a_checkout_that_fails_puts_head_back_discarding_nothing_and_drops_nothing() {
    let (asked, end) = walk(&red("lint"), vec![Outcome::Tip(None), Outcome::Back]);
    let back = Do::Back { checked: false };
    assert_eq!(asked, [Do::Tip("s1".to_owned()), back]);
    assert!(!end);
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_tip_whose_crates_the_run_cannot_answer_runs_nothing() {
    let none: &[&str] = &[];
    let two: &[&str] = &["lib/two"];
    // a path with no crate there, no crate at all, or a cover run that skips the red's test units
    for (step, on) in [
        ("lint", tip(None, true)),
        ("lint", tip(Some(none), true)),
        ("cover", tip(Some(two), false)),
    ] {
        let (asked, end) = walk(&red(step), vec![on, Outcome::Back]);
        assert_eq!(asked[1], Do::Back { checked: true });
        assert_eq!((asked.len(), end), (2, false));
    }
    let on = tip(Some(two), true);
    let runs = next(&red("cover"), &[on]);
    assert!(matches!(runs, Action::Do(Do::Run { .. })), "{runs:?}");
}
