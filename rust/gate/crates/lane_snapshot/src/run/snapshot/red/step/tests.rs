// The red step's decisions on descriptions held in memory: no git, no `make`. Each test names the decision it checks.

use super::*;
use crate::run::fixup::head::Lint;

fn on(i: usize, units: &[&str]) -> On {
    vec![(i, units.iter().map(|u| (*u).to_owned()).collect())]
}

fn placed_on(o: On) -> Placement {
    Placement {
        placed: Some(o),
        asks: false,
        review: Vec::new(),
    }
}

// The prefix before the change `on` asked for the units `of`.
fn before(on: usize, of: &[&str]) -> Do {
    Do::Before {
        on,
        units: units(of),
    }
}

fn not_owed(at: Placement) -> Outcome {
    Outcome::Fixup { owed: false, at }
}

// A scripted actor's walk: each action the decider asks, answered from `script` in order, and the step's end.
fn walk(desc: &Desc, script: Vec<Outcome>) -> (Vec<Do>, Fin) {
    let mut asked = Vec::new();
    let mut script = script.into_iter();
    let end = drive(desc, next, |a| {
        asked.push(a);
        Ok(script.next().unwrap())
    })
    .unwrap();
    (asked, end)
}

fn red_of(verdict: Verdict, review: Vec<(Option<usize>, String)>) -> Redden {
    Redden {
        n: 1,
        attempt: "/a/lane-1-1.log".to_owned(),
        units: vec!["u".to_owned()],
        reds: Vec::new(),
        one_pass: Vec::new(),
        verdict,
        review,
        own: Vec::new(),
        stray: Verdict::Unplaced,
        lint: Lint::default(),
    }
}

#[test]
fn a_red_is_first_re_run_where_only_hooks_are_red() {
    assert_eq!(next(&Desc::default(), &[]), Action::Do(Do::Flaky));
}

#[test]
fn a_hooks_only_red_green_on_its_re_run_runs_the_candidate_again() {
    let (asked, end) = walk(&Desc::default(), vec![Outcome::Flaky(true)]);
    assert_eq!(asked, vec![Do::Flaky]);
    assert_eq!(end, Fin::Again);
}

#[test]
fn a_red_the_fix_up_s_own_delta_holds_reforms_the_candidate_without_it_and_runs_again() {
    let (asked, end) = walk(
        &Desc::default(),
        vec![
            Outcome::Flaky(false),
            Outcome::Own(Some("f1".to_owned())),
            Outcome::Reformed,
        ],
    );
    assert_eq!(
        asked,
        vec![Do::Flaky, Do::OwnRed, Do::Reform("f1".to_owned())]
    );
    assert_eq!(end, Fin::Again);
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_red_staging_s_tip_no_longer_has_ends_the_batch_with_its_line_and_asks_no_fix_up() {
    let (asked, end) = walk(
        &Desc::default(),
        vec![
            Outcome::Flaky(false),
            Outcome::Own(None),
            Outcome::Recheck(Some("dropped".to_owned())),
        ],
    );
    assert_eq!(asked, vec![Do::Flaky, Do::OwnRed, Do::Recheck]);
    assert_eq!(end, Fin::Said("dropped".to_owned()));
}

#[test]
fn no_re_check_where_the_fix_up_was_owed_while_the_gate_ran() {
    let early = Desc {
        early: true,
        ..Desc::default()
    };
    assert_eq!(
        next(&early, &[Outcome::Flaky(false), Outcome::Own(None)]),
        Action::Do(Do::Fixup)
    );
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_red_staging_s_tip_still_has_goes_on_to_the_fix_up() {
    let outs = [
        Outcome::Flaky(false),
        Outcome::Own(None),
        Outcome::Recheck(None),
    ];
    assert_eq!(next(&Desc::default(), &outs), Action::Do(Do::Fixup));
}

#[test]
fn a_red_only_in_what_one_pass_fixes_waits_for_its_one_fix_up_with_the_batch_open() {
    let outs = [Outcome::Fixup {
        owed: true,
        at: placed_on(on(0, &["cover"])),
    }];
    assert_eq!(next(&Desc::default(), &outs), Action::End(Fin::Wait));
}

#[test]
fn a_red_the_fix_up_fixed_ends_the_batch_with_no_change_blamed() {
    let outs = [
        not_owed(placed_on(on(0, &["lint"]))),
        Outcome::Unblamed(Some("fixed".to_owned())),
    ];
    assert_eq!(
        next(&Desc::default(), &outs),
        Action::End(Fin::Said("fixed".to_owned()))
    );
    assert_eq!(next(&Desc::default(), &outs[..1]), Action::Do(Do::Unblamed));
}

#[test]
fn a_placed_red_ejects_the_changes_it_is_placed_on_before_a_red_review_s() {
    let at = Placement {
        placed: Some(on(1, &["test"])),
        asks: false,
        review: on(0, &["review"]),
    };
    let outs = [
        not_owed(at),
        Outcome::Unblamed(None),
        Outcome::Recheck(None),
    ];
    assert_eq!(
        next(&Desc::default(), &outs),
        Action::Do(before(1, &["test"]))
    );
}

#[test]
fn a_red_placed_on_no_change_ejects_a_red_review_s_changes_first() {
    let at = Placement {
        placed: None,
        asks: false,
        review: on(2, &["review"]),
    };
    let outs = [
        not_owed(at),
        Outcome::Unblamed(None),
        Outcome::Recheck(None),
    ];
    assert_eq!(
        next(&Desc::default(), &outs),
        Action::Do(Do::Eject(on(2, &["review"])))
    );
}

#[test]
fn a_red_placed_on_no_change_and_no_review_is_bisected_unless_its_content_is_no_change_s() {
    let outs = [
        not_owed(Placement::default()),
        Outcome::Unblamed(None),
        Outcome::Recheck(None),
    ];
    assert_eq!(next(&Desc::default(), &outs), Action::Do(Do::Foreign));
    let end = |o: Outcome| next(&Desc::default(), &[o]);
    assert_eq!(end(Outcome::Foreign(None)), Action::Do(Do::Bisect));
    // a red on content no change wrote, `develop` past the snapshot: no bisection
    let said = || "re-formed".to_owned();
    let ends = Action::End(Fin::Said(said()));
    assert_eq!(end(Outcome::Foreign(Some(said()))), ends);
}

// A red that names no unit, as when cargo cannot load the workspace, is never bisected, since it points at no change and a search
// cannot find a fault that no change holds alone: one repair on the whole candidate, whose line ends the batch. A red on content no
// change wrote still ends it first where `develop` is past the snapshot.
// Asserts RED_BATCH_SEARCH.unnamed_red_not_split.
#[test]
fn a_red_that_names_no_unit_files_one_repair_on_the_whole_candidate_and_is_not_bisected() {
    let unnamed = Desc {
        early: false,
        unnamed: true,
    };
    let (asked, end) = walk(
        &unnamed,
        vec![
            Outcome::Flaky(false),
            Outcome::Own(None),
            Outcome::Recheck(None),
            not_owed(Placement::default()),
            Outcome::Unblamed(None),
            Outcome::Recheck(None),
            Outcome::Foreign(None),
            Outcome::Whole("filed".to_owned()),
        ],
    );
    assert_eq!(asked[6..], [Do::Foreign, Do::Whole]);
    assert!(!asked.contains(&Do::Bisect));
    assert_eq!(end, Fin::Said("filed".to_owned()));
    let said = || "re-formed".to_owned();
    let foreign = next(&unnamed, &[Outcome::Foreign(Some(said()))]);
    assert_eq!(foreign, Action::End(Fin::Said(said())));
}

// The walk's outcomes up to step 6 for a red placed `on` that a run of its crates answers.
fn asking(on: On) -> Vec<Outcome> {
    let at = Placement {
        asks: true,
        ..placed_on(on)
    };
    vec![
        Outcome::Flaky(false),
        Outcome::Own(None),
        Outcome::Recheck(None),
        not_owed(at),
        Outcome::Unblamed(None),
        Outcome::Recheck(None),
    ]
}

fn units(of: &[&str]) -> Vec<String> {
    of.iter().map(|u| (*u).to_owned()).collect()
}

fn ask(of: &[&str]) -> Do {
    Do::Ask {
        main: "m".to_owned(),
        units: units(of),
    }
}

// A change is not ejected for a red `origin/main` has without it: each placed change is asked of in turn, and where the base is red
// in every unit the batch ends with main's repair over them, nothing ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_placed_red_the_base_has_too_files_main_s_repair_and_ejects_nothing() {
    let mut script = asking(vec![(0, units(&["a test"])), (2, units(&["b test"]))]);
    script.extend([
        Outcome::Base("m".to_owned()),
        Outcome::Asked(units(&["a test"])),
        Outcome::Asked(units(&["b test"])),
        Outcome::Main("filed".to_owned()),
    ]);
    let (asked, end) = walk(&Desc::default(), script);
    let main = Do::Main {
        main: "m".to_owned(),
        units: units(&["a test", "b test"]),
    };
    assert_eq!(
        asked[6..],
        [Do::Base, ask(&["a test"]), ask(&["b test"]), main]
    );
    assert_eq!(end, Fin::Said("filed".to_owned()));
}

// A red the base does not have still ejects its change, and a unit the base is red in is taken off a change that has another.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn what_the_base_does_not_have_of_a_placed_red_is_ejected() {
    let on = || vec![(0, units(&["a test"])), (1, units(&["b lint", "b test"]))];
    let after = |more: Vec<Outcome>| {
        let outs: Vec<Outcome> = asking(on()).into_iter().chain(more).collect();
        next(&Desc::default(), &outs)
    };
    let main = || Outcome::Base("m".to_owned());
    let none = || Outcome::Asked(Vec::new());
    let green = || Outcome::Stood(Vec::new());
    assert_eq!(
        after(vec![main(), none(), none(), green(), green()]),
        Action::Do(Do::Eject(on()))
    );
    let of_b = || Outcome::Asked(units(&["b test"]));
    let left = vec![(0, units(&["a test"])), (1, units(&["b lint"]))];
    assert_eq!(
        after(vec![main(), none(), of_b(), green(), green()]),
        Action::Do(Do::Eject(left))
    );
    let of_a = Outcome::Asked(units(&["a test"]));
    let left = vec![(1, units(&["b lint"]))];
    assert_eq!(
        after(vec![main(), of_a, of_b(), green()]),
        Action::Do(Do::Eject(left))
    );
}

// Each change left is asked of the prefix before it for the units left on it. A unit red there is taken off its change, and where
// nothing is left the red is bisected, which finds the earlier change that brought it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn what_stood_before_a_change_is_not_charged_to_it() {
    let on = || vec![(1, units(&["a test"])), (2, units(&["b lint", "b test"]))];
    let after = |more: &[Outcome]| {
        let outs = [&asking(on())[..], more].concat();
        next(&Desc::default(), &outs)
    };
    let stood = |of: &[&str]| Outcome::Stood(units(of));
    let asked = [
        Outcome::Base("m".to_owned()),
        Outcome::Asked(Vec::new()),
        Outcome::Asked(units(&["b lint"])),
    ];
    let then = |more: &[Outcome]| after(&[&asked[..], more].concat());
    assert_eq!(then(&[]), Action::Do(before(1, &["a test"])));
    let a = stood(&["a test"]);
    assert_eq!(then(&[a.clone()]), Action::Do(before(2, &["b test"])));
    assert_eq!(
        then(&[a.clone(), stood(&[])]),
        Action::Do(Do::Eject(vec![(2, units(&["b test"]))]))
    );
    assert_eq!(then(&[a, stood(&["b test"])]), Action::Do(Do::Bisect));
}

// `staging` may have moved since the first re-check, so it is asked again before anything is ejected or bisected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_red_staging_s_tip_mended_since_its_re_check_ends_the_batch_before_any_ejection() {
    let (asked, end) = walk(
        &Desc::default(),
        vec![
            Outcome::Flaky(false),
            Outcome::Own(None),
            Outcome::Recheck(None),
            not_owed(placed_on(on(0, &["test"]))),
            Outcome::Unblamed(None),
            Outcome::Recheck(Some("dropped".to_owned())),
        ],
    );
    assert_eq!(asked[4..], [Do::Unblamed, Do::Recheck]);
    assert_eq!(end, Fin::Said("dropped".to_owned()));
}

#[test]
fn the_ejection_reads_the_red_as_the_fix_up_s_call_narrowed_it() {
    // the fix-up's call narrows a red in both kinds to the changes holding one no fix-up answers
    let outs = [
        Outcome::Flaky(false),
        Outcome::Own(None),
        Outcome::Recheck(None),
        not_owed(placed_on(on(3, &["test"]))),
        Outcome::Unblamed(None),
        Outcome::Recheck(None),
    ];
    assert_eq!(
        next(&Desc::default(), &outs),
        Action::Do(before(3, &["test"]))
    );
}

#[test]
fn the_ejection_s_or_the_bisection_s_reading_ends_the_step() {
    let out = Out {
        gone: vec!["c1".to_owned()],
        landed: vec!["c0".to_owned()],
        end: None,
        dropped: true,
    };
    let (asked, end) = walk(
        &Desc::default(),
        vec![
            Outcome::Flaky(false),
            Outcome::Own(None),
            Outcome::Recheck(None),
            not_owed(Placement::default()),
            Outcome::Unblamed(None),
            Outcome::Recheck(None),
            Outcome::Foreign(None),
            Outcome::Out(out.clone()),
        ],
    );
    assert_eq!(
        asked,
        vec![
            Do::Flaky,
            Do::OwnRed,
            Do::Recheck,
            Do::Fixup,
            Do::Unblamed,
            Do::Recheck,
            Do::Foreign,
            Do::Bisect
        ]
    );
    assert_eq!(end, Fin::Out(out));
}

#[test]
fn the_reader_reads_the_record_s_placement_and_a_red_review_s_changes() {
    let r = red_of(
        Verdict::Placed(on(1, &["t"])),
        vec![
            (Some(2), "b".to_owned()),
            (None, "x".to_owned()),
            (Some(0), "a".to_owned()),
            (Some(2), "c".to_owned()),
        ],
    );
    let at = placement_of(&r, Path::new("/nonexistent"));
    assert_eq!(at.placed, Some(on(1, &["t"])));
    assert_eq!(
        at.review,
        vec![
            (0, vec!["a".to_owned()]),
            (2, vec!["b".to_owned(), "c".to_owned()])
        ]
    );
    for verdict in [Verdict::Unplaced, Verdict::Candidates(vec![0, 1])] {
        assert_eq!(
            placement_of(&red_of(verdict, Vec::new()), Path::new("/nonexistent")).placed,
            None
        );
    }
}

#[test]
fn a_prefix_s_landing_reads_pushed_green_red_gated_again_or_gated_alone() {
    let red = red_of(Verdict::Unplaced, Vec::new());
    assert_eq!(prefix(&Attempt::Pushed), Prefix::Landed);
    // a green gate whose push failed, or refused only on the ledger row before the push: no red prefix
    let failed = Attempt::PushFailed {
        line: "l".to_owned(),
        attempt: "a".to_owned(),
    };
    assert_eq!(prefix(&failed), Prefix::Green);
    assert_eq!(prefix(&Attempt::Again), Prefix::Green);
    assert_eq!(
        prefix(&Attempt::Red(red_of(Verdict::Unplaced, Vec::new()))),
        Prefix::Red(vec!["u".to_owned()])
    );
    // the gate lock's refusal: gated again in the same tree
    assert_eq!(prefix(&Attempt::Waited), Prefix::Gate);
    // a first-pass hold, refusal or row on files no change holds says nothing of the red sought
    let held = Attempt::Held {
        waiting: vec![0],
        rows: Vec::new(),
        commands: Vec::new(),
        attempt: "a".to_owned(),
    };
    assert_eq!(prefix(&held), Prefix::Alone);
    assert_eq!(
        prefix(&Attempt::Refused(red, on(0, &["row"]))),
        Prefix::Alone
    );
    assert_eq!(prefix(&Attempt::Unowned(None)), Prefix::Alone);
    let over = Attempt::Unowned(Some("over".to_owned()));
    assert_eq!(prefix(&over), Prefix::Over("over".to_owned()));
}

#[test]
fn a_prefix_inside_a_span_or_with_nothing_left_to_land_is_gated_alone_never_pushed() {
    assert!(lands(false, false));
    assert!(!lands(true, false));
    assert!(!lands(false, true));
    assert!(!lands(true, true));
}

#[test]
fn the_first_red_prefix_is_a_red_merge_an_ejected_change_or_one_it_cannot_eject() {
    assert_eq!(found(true, true), Found::Merge);
    assert_eq!(found(true, false), Found::Merge);
    assert_eq!(found(false, true), Found::Eject);
    // an earlier ejection or its revert, or a change a green prefix landed
    assert_eq!(found(false, false), Found::Cannot);
}
