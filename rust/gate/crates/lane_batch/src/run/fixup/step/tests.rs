// The fix-up's ask on descriptions built from real reds held in memory: each Phase line and output is read by the landing's own
// reader, so what a red is and where it is placed is checked with what the step decides of it.

use karo_gate_core::ci::fixtures::no_repo;

use super::super::tests::{
    changes, dispatching, entry, gap, lane, of, phase, redden, reds, strings,
};
use super::*;

const ID: &str = "lane-9";

// The description of a first red of `events` and `text` over changes writing `files`.
fn desc(events: &[Value], text: &str, files: &[&str]) -> Desc {
    Desc::read(
        &redden(&reds(events, text), &changes(files)),
        false,
        (false, false),
    )
}

// The step ends at its first reading, with `fin`.
#[track_caller]
fn ends(d: &Desc, fin: Fin) {
    assert_eq!(next(d, &[]), Action::End(fin));
}

fn asks(d: &Desc) -> bool {
    next(d, &[]) == Action::Do(Do::Ask)
}

fn placed(on: &[(usize, &[&str])]) -> Verdict {
    Verdict::Placed(on.iter().map(|(i, u)| (*i, strings(u))).collect())
}

fn asked() -> Asked {
    Asked {
        repair: "r1".to_owned(),
        name: "refs/karo/batch/lane-9".to_owned(),
        brief: "make builder-brief X".to_owned(),
    }
}

fn early(free: bool, started: bool) -> Early {
    Early {
        repair: "r1".to_owned(),
        free,
        started,
    }
}

// The gate's line for a guard message whose review is owed or failed, `why` saying which.
fn message(why: &str) -> String {
    format!("GUARD MESSAGE {why}: no-branch-hooks refuse, key 36ecfd27bbce1891, 642 characters, budget 1800 (a GUESS, suite_tools/messages.rs):\n  | BLOCKED (no-branch): ...\n")
}

const OWED: &str = "NEW OR CHANGED, NOT REVIEWED";
const UNIT: &str =
    "guard-message 36ecfd27bbce1891 no-branch-hooks refuse: NEW OR CHANGED, NOT REVIEWED";
const GUARD: &str = "rust/guard/src/guards/no_branch_hooks.rs";

#[test]
fn a_red_only_in_lines_no_test_reaches_asks_the_one_fix_up() {
    let text = gap("a.txt") + &gap("b.txt");
    assert!(asks(&desc(&[], &text, &["a.txt", "b.txt"])));
}

#[test]
fn a_lint_and_a_format_naming_several_changes_ask_it_too() {
    let events = [phase("lint", "lib/two"), phase("format", "lib/two")];
    let d = desc(&events, "", &["lib/two/x.rs", "lib/two/y.rs"]);
    assert_eq!(d.units, ["lib/two lint", "lib/two format"]);
    assert_eq!(d.verdict, Verdict::Candidates(vec![0, 1]));
    assert!(asks(&d));
}

#[test]
fn a_red_in_both_kinds_goes_on_placed_on_the_other_kind_s_change_alone() {
    let events = [phase("test", "lib/two")];
    let d = desc(&events, &gap("a.txt"), &["a.txt", "lib/two/x.rs"]);
    ends(&d, Fin::On(placed(&[(1, &["lib/two test"])])));
}

// Mixed reds on several changes: the other kind's candidates alone, the change red only in its gap riding. The gap is read at the
// gate's end, with no fix-up owed while it ran.
#[test]
fn a_mixed_red_on_several_changes_goes_on_over_the_other_kind_s_candidates_alone() {
    let events = [phase("test", "lib/two")];
    let files = ["a.txt", "lib/two/x.rs", "lib/two/y.rs"];
    let d = desc(&events, &gap("a.txt"), &files);
    assert_eq!(d.verdict, Verdict::Candidates(vec![0, 1, 2]));
    ends(&d, Fin::On(Verdict::Candidates(vec![1, 2])));
}

// A red of another kind, or a one-pass one, on no change beside a placed gap: unplaced, every change halved.
#[test]
fn a_red_on_no_change_beside_a_placed_one_pass_red_is_read_alone_and_unplaced() {
    let test = desc(
        &[phase("test", "lib/zzz")],
        &gap("a.txt"),
        &["a.txt", "b.txt"],
    );
    ends(&test, Fin::On(Verdict::Unplaced));
    let lint = desc(
        &[phase("lint", "lib/zzz")],
        &gap("a.txt"),
        &["a.txt", "b.txt"],
    );
    assert_eq!(lint.units, ["lib/zzz lint", "a.txt cover-run"]);
    ends(&lint, Fin::On(Verdict::Unplaced));
}

// A lint on several changes beside a failing test on one: that one placed directly, no halving.
#[test]
fn another_kind_s_red_on_one_change_beside_a_lint_on_several_is_placed_on_that_one() {
    let events = [phase("test", "lib/one"), phase("lint", "lib/two")];
    let files = ["lib/one/x.rs", "lib/two/x.rs", "lib/two/y.rs"];
    let d = desc(&events, "", &files);
    ends(&d, Fin::On(placed(&[(0, &["lib/one test"])])));
}

#[test]
fn a_one_pass_red_on_no_change_asks_no_fix_up_unless_a_red_review_rides_it() {
    let mut d = desc(&[], &gap("z.txt"), &["a.txt", "b.txt"]);
    ends(&d, Fin::On(Verdict::Unplaced));
    d.review = true;
    assert!(asks(&d));
}

#[test]
fn a_halving_a_spent_fix_up_and_a_red_one_pass_fixes_nothing_of_go_on_unchanged() {
    let d = desc(&[], &gap("a.txt"), &["a.txt", "b.txt"]);
    let same = || Fin::On(placed(&[(0, &["a.txt cover-run"])]));
    let halving = Desc {
        halving: true,
        ..d.clone()
    };
    ends(&halving, same());
    let spent = Desc { spent: true, ..d };
    ends(&spent, same());
    let test = desc(&[phase("test", "lib/two")], "", &["lib/two/x.rs"]);
    ends(&test, Fin::On(placed(&[(0, &["lib/two test"])])));
}

// A guard message whose review is owed goes to the fix-up, whether a change of the set carries it or none does. With the fix-up
// spent, one that no change carries stops the runner (but not inside a halving), and one that a change carries ejects that change.
#[test]
fn an_owed_guard_message_asks_the_fix_up_wherever_it_is_placed_and_stops_the_runner_once_it_is_spent(
) {
    let base = desc(&[], &message(OWED), &["a.txt", "b.txt"]);
    assert_eq!(
        (&base.units[..], &base.verdict),
        (&strings(&[UNIT])[..], &Verdict::Unplaced)
    );
    assert!(asks(&base));
    let spent = Desc {
        spent: true,
        ..base
    };
    ends(&spent, Fin::Stop(strings(&[UNIT])));
    let halving = Desc {
        halving: true,
        ..spent
    };
    ends(&halving, Fin::On(Verdict::Unplaced));
    let carried = desc(&[], &message(OWED), &[GUARD, "b.txt"]);
    assert!(asks(&carried));
    let spent = Desc {
        spent: true,
        ..carried
    };
    ends(&spent, Fin::On(placed(&[(0, &[UNIT])])));
}

// A guard message that failed its review is not for the fix-up: it is placed on the change that carries its guard's source.
#[test]
fn a_guard_message_its_review_failed_is_its_change_s_red() {
    let d = desc(&[], &message("FAILED ITS REVIEW"), &[GUARD, "b.txt"]);
    let unit = "guard-message 36ecfd27bbce1891 no-branch-hooks refuse: FAILED ITS REVIEW";
    assert!(d.one_pass.is_empty());
    ends(&d, Fin::On(placed(&[(0, &[unit])])));
}

#[test]
fn a_fix_up_asked_makes_its_head_start_and_owes_its_builder_unless_that_was_taken_whole() {
    let d = desc(&[], &gap("a.txt"), &["a.txt"]);
    let of = For::Asked(asked());
    assert!(of.free());
    let on = next(&d, &[Outcome::Asked(Some(asked()))]);
    assert_eq!(on, Action::Do(Do::Head(of.clone())));
    let words = Outcome::Head(of.clone(), Head::Words("; w".to_owned()));
    let owe = Do::Owe(asked(), "; w".to_owned());
    assert_eq!(next(&d, &[words]), Action::Do(owe));
    let whole = Outcome::Head(of, Head::Taken);
    assert_eq!(next(&d, &[whole]), Action::End(Fin::Wait));
    assert_eq!(next(&d, &[Outcome::Said]), Action::End(Fin::Wait));
}

#[test]
fn a_ref_that_cannot_be_kept_goes_on_by_the_rules_before_the_fix_up() {
    let d = desc(&[], &gap("a.txt"), &["a.txt"]);
    let on = next(&d, &[Outcome::Asked(None)]);
    assert_eq!(on, Action::End(Fin::On(d.verdict.clone())));
}

// The fix-up owed while the gate ran answers the attempt whatever it shows.
#[test]
fn an_early_fix_up_answers_the_attempt_and_its_builder_is_briefed_told_or_left_at_work() {
    let d = Desc {
        early: true,
        spent: true,
        ..desc(&[phase("test", "lib/two")], "", &["lib/two/x.rs"])
    };
    assert_eq!(next(&d, &[]), Action::Do(Do::Again));
    let started = Outcome::Again(early(false, true));
    assert_eq!(next(&d, &[started]), Action::End(Fin::Wait));
    let held = For::Early(early(true, false));
    let at_work = For::Early(early(false, false));
    assert!(held.free() && !at_work.free());
    assert_eq!((held.repair(), For::Asked(asked()).repair()), ("r1", "r1"));
    let on = next(&d, &[Outcome::Again(early(true, false))]);
    assert_eq!(on, Action::Do(Do::Head(held.clone())));
    let said =
        |of: &For, w: &str| next(&d, &[Outcome::Head(of.clone(), Head::Words(w.to_owned()))]);
    let brief = Do::Brief(early(true, false), String::new());
    assert_eq!(said(&held, ""), Action::Do(brief));
    let say = Do::Say(early(false, false), "w".to_owned());
    assert_eq!(said(&at_work, "; w"), Action::Do(say));
    assert_eq!(said(&at_work, ""), Action::End(Fin::Wait));
}

// A refusal is the fix-up's where its every unnamed row and every other red is one pass's and the fix-up is not spent.
#[test]
fn a_first_pass_refusal_is_the_fix_up_s_where_one_pass_fixes_all_of_it() {
    let one = strings(&["first-pass a", "x lint"]);
    let rows = strings(&["first-pass a"]);
    assert!(fixes(&rows, &one, &one, false));
    assert!(!fixes(&rows, &one, &one, true));
    assert!(!fixes(&[], &one, &one, false));
    assert!(!fixes(&strings(&["first-pass b"]), &one, &one, false));
    assert!(!fixes(&rows, &strings(&["x test"]), &one, false));
}

#[test]
fn the_early_line_written_again_holds_the_attempt_s_whole_red_and_says_it_ended() {
    let line = json!({"utc": "t", "event": KIND, EARLY: true, "repair": "r1", "units": ["a"]});
    let units = strings(&["a", "b"]);
    assert_eq!(
        again(&line, &units),
        json!({"repair": "r1", "units": ["a", "b"], "ended": true})
    );
    assert_eq!(again(&Value::Null, &units), Value::Null);
}

#[test]
fn the_owed_lines_name_the_reds_the_ref_the_attempt_and_the_brief() {
    let out = redden(&reds(&[], &gap("a.txt")), &changes(&["a.txt"]));
    assert_eq!(
        asked_words(ID, &out, 2, &asked(), "; head"),
        "lane: batch lane-9 red at attempt 1 only in what one pass fixes (a.txt cover-run) - nothing ejected, the batch open with its 2 change(s) carried at refs/karo/batch/lane-9: ONE fix-up builder is owed (repair r1, kind fixup), its one commit on top of that ref the batch's next attempt: /a/lane-9-1.log - brief it: make builder-brief X; head"
    );
    let line = json!({"ref": "refs/karo/batch/lane-9", FOLDED: "; folded"});
    assert_eq!(
        early_words(ID, &out, (&line, "r1", "make builder-brief X"), "; head"),
        "lane: batch lane-9's fix-up (repair r1), its gate ended (a.txt cover-run): /a/lane-9-1.log - ONE fix-up builder is owed (repair r1, kind fixup), its one commit on top of refs/karo/batch/lane-9 the batch's next attempt - brief it: make builder-brief X; folded; head"
    );
}

// The step over a directory no git answers in: the verdict narrowed, the ref that cannot be kept, and the runner's stop.
#[test]
fn the_step_narrows_the_verdict_asks_nothing_where_no_ref_is_kept_and_stops_on_a_spent_message() {
    let t = no_repo("lane-fixup-step");
    let l = lane(t.path());
    let files = changes(&["a.txt", "lib/two/x.rs"]);
    let ask = |out: &mut Redden, fix: &mut Fix| owed(&l, ID, t.path(), &[], out, false, fix);
    let mut fix = Fix::default();
    let mut mixed = redden(&reds(&[phase("test", "lib/two")], &gap("a.txt")), &files);
    assert_eq!(ask(&mut mixed, &mut fix), Ok(false));
    assert_eq!(mixed.verdict, placed(&[(1, &["lib/two test"])]));
    let mut one = redden(&reds(&[], &gap("a.txt")), &files);
    assert_eq!(ask(&mut one, &mut fix), Ok(false));
    assert!(!fix.spent && !fix.waiting);
    assert!(of(t.path(), KIND).is_empty());
    fix.spent = true;
    let mut spent = redden(&reds(&[], &message(OWED)), &files);
    let said = ask(&mut spent, &mut fix).unwrap_err();
    assert!(said.contains(&format!(
        "that no change of the set carries ({UNIT}), its one fix-up spent - the runner stopped, the batch open, nothing ejected: in {} run make guard-messages BUNDLE=1",
        t.path().display()
    )), "{said}");
    let line = of(t.path(), "owed").pop().unwrap();
    assert_eq!(
        (&line["stopped"], &line["line"]),
        (&json!(true), &json!(said))
    );
}

// An early fix-up the runner holds is briefed at its gate's end, its early line written again as ended.
#[test]
fn an_early_fix_up_the_runner_holds_starts_its_builder_at_its_gate_s_end() {
    let d = dispatching("lane-fixup-step-brief", "#!/bin/sh\necho started\n");
    let env = d.env();
    let l = d.lane(&env);
    let r = entry(&d.common, &["a.txt cover-run"]);
    let mut out = redden(&reds(&[], &gap("a.txt")), &changes(&["a.txt"]));
    let early = json!({"batch": ID, "n": 1, "repair": r, EARLY: true, "attempt": out.attempt, "ref": "refs/karo/batch/lane-9", FOLDED: "; folded"});
    l.append(KIND, &early).unwrap();
    let mut fix = Fix::default();
    let asked = owed(&l, ID, &d.common, &[], &mut out, false, &mut fix);
    assert_eq!(asked, Ok(true));
    assert!(fix.spent && fix.waiting);
    assert_eq!(of(&d.common, KIND).pop().unwrap()["ended"], true);
    let line = of(&d.common, "owed").pop().unwrap();
    assert_eq!(line["builder"], d.pool.to_string_lossy().as_ref());
    let brief = brief_of(&l, &r);
    let said = early_words(ID, &out, (&early, &r, &brief), "");
    assert_eq!(line["line"], said);
}

// The head start of a fix-up whose builder may be at work is told on one line, no builder started.
#[test]
fn an_early_fix_up_s_head_start_is_said_where_its_builder_was_briefed_before() {
    let t = no_repo("lane-fixup-step-say");
    let l = lane(t.path());
    let out = redden(&reds(&[], &gap("a.txt")), &changes(&["a.txt"]));
    let owing = Owing {
        l: &l,
        id: ID,
        tree: t.path(),
        todo: &[],
        out: &out,
        line: Value::Null,
    };
    let said = owing.act(Do::Say(early(false, false), "take it first".to_owned()));
    assert_eq!(said, Ok(Outcome::Said));
    let line = of(t.path(), "owed").pop().unwrap();
    assert_eq!(
        line["line"],
        "lane: batch lane-9's fix-up (repair r1), its gate ended: take it first"
    );
    assert!(line.get("builder").is_none());
}

// A first-pass row rides too, but only a guard message is counted among those no ejection answers.
#[test]
fn a_riding_row_is_no_unplaced_message() {
    let row = format!("{}claims-gate.sh: a claim owed", attribute::ROW_UNIT);
    let riding = strings(&[&row, UNIT]);
    assert_eq!(unplaced_messages(&riding, &Verdict::Unplaced), [UNIT]);
}
