// The running gate's reading, on numbers: a gate that ends at a second, its reds written at theirs and main taking its changes at
// its own, all read by the clock that stamps the outcomes. No gate, no `git`, no time waited.

use super::super::super::fixup::tests::{changes, gap, phase, reds, row, strings};
use super::*;
use crate::run::seam::drive;

// A gate paced on numbers, and what the lane did beside it: each call that found or said something, at its second.
#[derive(Default)]
struct Paced {
    ends: f64,
    reds: Vec<(f64, &'static str)>,
    takes: Option<f64>,
    // the calls whose line cannot be written: a reading, a wake
    no_read: bool,
    no_say: bool,
    at: f64,
    repair: Vec<String>,
    readings: usize,
    did: Vec<String>,
}

impl Paced {
    fn of(ends: f64, reds: &[(f64, &'static str)]) -> Self {
        Self {
            ends,
            reds: reds.to_vec(),
            ..Self::default()
        }
    }

    // The reds written by now that the repair lacks, taken into it.
    fn read(&mut self) -> Vec<String> {
        self.readings += 1;
        let now = self.reds.iter().filter(|(t, _)| *t <= self.at);
        let all: Vec<String> = now.map(|(_, u)| (*u).to_owned()).collect();
        let new = all.into_iter().filter(|u| !self.repair.contains(u));
        let new: Vec<String> = new.collect();
        self.repair.extend(new.iter().cloned());
        new
    }

    fn note(&mut self, what: &str, units: &[String]) {
        if !units.is_empty() {
            self.did
                .push(format!("{} {what} {}", self.at, units.join("+")));
        }
    }

    fn act(&mut self, a: Do) -> What {
        match a {
            Do::Watch(until) => {
                assert!(until > self.at || until >= self.ends, "{until} is past");
                if self.ends <= until {
                    self.at = self.ends;
                    return What::Ended;
                }
                self.at = until;
                What::Due
            }
            Do::Main => What::Main(self.takes.is_some_and(|t| t <= self.at)),
            Do::Stop => {
                self.did.push(format!("{} stopped", self.at));
                What::Stopped
            }
            Do::Say(held) => {
                self.note(held.how, &held.units);
                What::Said(!self.no_say)
            }
            Do::Early | Do::Later if self.no_read => {
                self.readings += 1;
                What::Failed
            }
            Do::Early => {
                let new = self.read();
                self.note("owed", &new);
                What::Owed(!new.is_empty())
            }
            Do::Later => {
                let new = self.read();
                self.note("added", &new);
                What::Added("r1".to_owned(), new)
            }
        }
    }

    fn run(mut self, d: &Desc) -> Self {
        let end = drive(d, next, |a| {
            let what = self.act(a);
            Ok(Outcome { at: self.at, what })
        });
        assert_eq!(end, Ok(()));
        self
    }
}

// Read every 5 s, a wake held `hold`, main never looked at.
fn every_5(hold: f64) -> Desc {
    Desc {
        every: 5.0,
        hold,
        main: f64::INFINITY,
        reads: true,
    }
}

#[test]
fn the_first_red_owes_the_fix_up_while_the_gate_runs_and_the_end_owes_nothing_again() {
    let p = Paced::of(100.0, &[(12.0, "lib lint")]).run(&every_5(90.0));
    assert_eq!(p.did, ["15 owed lib lint"]);
    // read every 5 s to 95 s, and once more at the gate's end
    assert_eq!((p.at, p.readings), (100.0, 20));
}

#[test]
fn a_gate_with_no_red_is_read_to_its_end_and_owes_nothing() {
    let p = Paced::of(12.0, &[]).run(&every_5(90.0));
    assert_eq!((p.did.len(), p.readings), (0, 2));
}

#[test]
fn a_later_red_is_added_while_the_gate_runs_and_said_once_its_hold_is_quiet() {
    let reds = [(1.0, "lib lint"), (22.0, "lib/a.txt cover-run")];
    let p = Paced::of(100.0, &reds).run(&every_5(30.0));
    assert_eq!(
        p.did,
        [
            "5 owed lib lint",
            "25 added lib/a.txt cover-run",
            "55 its gate still running lib/a.txt cover-run"
        ]
    );
}

#[test]
fn a_red_written_as_the_gate_ends_is_added_by_the_reading_at_its_end_once() {
    let reds = [(1.0, "lib lint"), (12.0, "lib/a.txt cover-run")];
    let p = Paced::of(12.0, &reds).run(&every_5(90.0));
    assert_eq!(
        p.did,
        [
            "5 owed lib lint",
            "12 added lib/a.txt cover-run",
            "12 read at its gate's end lib/a.txt cover-run"
        ]
    );
}

#[test]
fn reds_within_the_hold_are_said_in_one_wake_and_reds_farther_apart_in_one_each() {
    let reds = [(1.0, "lib lint"), (9.0, "a lint"), (14.0, "b lint")];
    let p = Paced::of(100.0, &reds).run(&every_5(10.0));
    assert_eq!(
        p.did[1..],
        [
            "10 added a lint",
            "15 added b lint",
            "25 its gate still running a lint+b lint"
        ]
    );
    let reds = [(1.0, "lib lint"), (9.0, "a lint"), (30.0, "z lint")];
    let p = Paced::of(100.0, &reds).run(&every_5(10.0));
    assert_eq!(
        p.did[1..],
        [
            "10 added a lint",
            "20 its gate still running a lint",
            "30 added z lint",
            "40 its gate still running z lint"
        ]
    );
}

#[test]
fn a_hold_the_gate_does_not_outlast_is_said_at_its_end() {
    let reds = [(1.0, "lib lint"), (9.0, "a lint")];
    let p = Paced::of(20.0, &reds).run(&every_5(90.0));
    assert_eq!(p.did[2..], ["20 its gate still running a lint"]);
}

// Main is read at its own pace beside the attempt. The gate is stopped once main holds every change, what is held is said, and
// nothing more is read.
#[test]
fn a_gate_main_overtakes_is_stopped_and_one_it_does_not_runs_to_its_end() {
    let d = Desc {
        main: 30.0,
        ..every_5(90.0)
    };
    let reds = [(1.0, "lib lint"), (31.0, "a lint"), (58.0, "b lint")];
    let gate = || Paced::of(200.0, &reds);
    let p = Paced {
        takes: Some(40.0),
        ..gate()
    }
    .run(&d);
    assert_eq!(
        p.did,
        [
            "5 owed lib lint",
            "35 added a lint",
            "60 stopped",
            "60 its gate still running a lint"
        ]
    );
    let p = gate().run(&d);
    assert_eq!((p.at, p.repair.len()), (200.0, 3));
}

#[test]
fn a_halving_or_a_fix_up_already_spent_reads_nothing_of_the_attempt() {
    let d = Desc {
        reads: false,
        ..every_5(0.0)
    };
    let p = Paced::of(100.0, &[(1.0, "lib lint")]).run(&d);
    assert_eq!((p.at, p.readings), (100.0, 0));
}

#[test]
fn a_line_that_cannot_be_written_ends_the_reading_and_never_the_gate() {
    let p = Paced {
        no_read: true,
        ..Paced::of(100.0, &[(1.0, "lib lint")])
    }
    .run(&every_5(90.0));
    assert_eq!((p.at, p.readings), (100.0, 1));
    let reds = [(1.0, "lib lint"), (9.0, "a lint"), (50.0, "z lint")];
    let p = Paced {
        no_say: true,
        ..Paced::of(100.0, &reds)
    }
    .run(&every_5(10.0));
    let last = p.did.last().unwrap().as_str();
    assert_eq!((p.at, last), (100.0, "20 its gate still running a lint"));
}

const MESSAGE: &str = "GUARD MESSAGE NEW OR CHANGED, NOT REVIEWED: no-branch-hooks refuse, key 36ecfd27bbce1891, 642 characters, budget 1800 (a GUESS, suite_tools/messages.rs):\n  | BLOCKED (no-branch): ...\n";

#[test]
fn only_a_red_one_pass_fixes_placed_on_a_change_owes_the_fix_up_early_the_review_s_units_after_it()
{
    let set = changes(&["lib/a.txt"]);
    let also = strings(&["review f1 scope"]);
    let lint = reds(&[phase("lint", "lib")], "");
    assert_eq!(owing(&lint, &set, &[]), ["lib lint"]);
    assert_eq!(owing(&lint, &set, &also), ["lib lint", "review f1 scope"]);
    let cover = reds(&[], &gap("lib/a.txt"));
    assert_eq!(owing(&cover, &set, &[]), ["lib/a.txt cover-run"]);
    // another kind's red, one on no change, a first-pass row and an owed guard message: each the attempt's end's
    assert!(owing(&reds(&[phase("test", "lib")], ""), &set, &also).is_empty());
    assert!(owing(&lint, &changes(&["z.txt"]), &also).is_empty());
    let claim = "claims-gate.sh: a claim owed (lib/a.txt::reach#the-reach): make claims-owed";
    assert!(owing(&reds(&[], &row(claim)), &set, &also).is_empty());
    let message = reds(&[], MESSAGE);
    assert!(message[0].rides() && owing(&message, &set, &also).is_empty());
}

#[test]
fn a_later_reading_adds_every_red_one_pass_fixes_wherever_it_is_placed_but_a_first_pass_row() {
    let events = [phase("lint", "lib"), phase("test", "lib")];
    let read = reds(&events, &(gap("z.txt") + MESSAGE));
    let joins = joining(&read, "");
    assert_eq!(joins.len(), 3, "{joins:?}");
    assert!(joins[0] == "lib lint" || joins.contains(&"lib lint".to_owned()));
    assert!(joins.contains(&"z.txt cover-run".to_owned()));
    assert!(joins.iter().any(|u| u.starts_with("guard-message ")));
    let claim = "claims-gate.sh: a claim owed (lib/a.txt::reach#the-reach): make claims-owed";
    assert!(joining(&reds(&[], &row(claim)), "").is_empty());
}

// A first-pass row one pass fixes is the attempt's end's too, though it is placed on a change.
#[test]
fn a_first_pass_row_one_pass_fixes_owes_nothing_while_the_gate_runs() {
    let text = "push-checks: sync-with-main: spec-lint found something - it said: specs/open/features/1-a/spec.md:2: no label";
    let read = reds(&[], &row(text));
    assert!(read[0].one_pass() && read[0].is_row());
    assert!(owing(&read, &changes(&["specs/open/features/1-a/spec.md"]), &[]).is_empty());
}

// A hooks-test that ended with no summary: each red suite is added by its log, and the phase that named no red is added too.
#[test]
fn a_later_reading_adds_each_red_suite_by_its_log_and_a_failed_phase_that_named_no_red() {
    let lint = [phase("lint", "lib")];
    let unread = "phase hooks-test unread: it failed and named no red, so this list is not whole";
    let ended =
        "GATE FAILED: static hooks-test (every phase ran - fix them together, then re-run once)\n";
    assert_eq!(joining(&reds(&lint, ended), ended), ["lib lint", unread]);
    let kept = "HOOK TESTS FAILED: g.sh.1 (whole log kept: /c/a.log)\nHOOK TESTS FAILED: g.sh.5 (whole log kept: /c/b.log)\n";
    let text = format!("{kept}{ended}");
    assert_eq!(
        joining(&reds(&lint, &text), &text),
        [
            "lib lint",
            "hooks g.sh.1 (log /c/a.log)",
            "hooks g.sh.5 (log /c/b.log)"
        ]
    );
}

#[test]
fn main_takes_the_batch_only_where_it_holds_its_every_change() {
    let (one, two) = ("c1".to_owned(), "c2".to_owned());
    let held = |of: &[&String]| of.iter().map(|c| (*c).clone()).collect();
    let set = [one.clone(), two.clone()];
    assert!(takes_all(&set, &held(&[&one, &two])));
    assert!(!takes_all(&set, &held(&[&one])));
    assert!(!takes_all(&[], &held(&[&one])));
}
