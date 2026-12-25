// The carried batch's red, on descriptions built from real reds held in memory: no git, no `make`.

use super::super::fixup::tests::{changes, gap, phase, redden, reds, strings};
use super::*;

fn batch(changes: usize) -> Desc {
    Desc {
        changes,
        ..Desc::default()
    }
}

fn not_owed(out: &Redden) -> Outcome {
    Outcome::Fixup {
        owed: false,
        verdict: out.verdict.clone(),
        held: fixup::held(out),
    }
}

#[test]
fn a_red_is_re_run_then_read_as_the_fix_up_s_own_then_asked_the_fix_up() {
    let d = batch(1);
    assert_eq!(next(&d, &[]), Action::Do(Do::Flaky));
    let flaky = Outcome::Flaky(false);
    assert_eq!(next(&d, &[flaky]), Action::Do(Do::OwnRed));
    assert_eq!(next(&d, &[Outcome::Own(false)]), Action::Do(Do::Fixup));
}

#[test]
fn a_green_re_run_a_dropped_fix_up_and_a_fix_up_asked_eject_nothing() {
    let owed = Outcome::Fixup {
        owed: true,
        verdict: Verdict::Unplaced,
        held: false,
    };
    for out in [Outcome::Flaky(true), Outcome::Own(true), owed] {
        assert_eq!(next(&batch(2), &[out]), Action::End(Fin::Done));
    }
}

// The fix-up is spent and the gap red again: each change it is placed on is ejected.
#[test]
fn a_placed_red_ejects_each_change_it_is_placed_on() {
    let text = gap("a.txt") + &gap("b.txt");
    let out = redden(&reds(&[], &text), &changes(&["a.txt", "b.txt"]));
    let on = vec![
        (0, strings(&["a.txt cover-run"])),
        (1, strings(&["b.txt cover-run"])),
    ];
    let end = next(&batch(2), &[not_owed(&out)]);
    assert_eq!(end, Action::End(Fin::Eject(on)));
}

#[test]
fn candidates_are_halved_with_the_others_riding_and_a_red_on_no_change_over_every_change() {
    let out = Outcome::Fixup {
        owed: false,
        verdict: Verdict::Candidates(vec![1, 2]),
        held: false,
    };
    let halve = |named: &[usize], riders: &[usize], how| {
        Action::End(Fin::Halve {
            named: named.to_vec(),
            riders: riders.to_vec(),
            how,
        })
    };
    let end = next(&batch(3), &[out]);
    assert_eq!(end, halve(&[1, 2], &[0], "candidates"));
    let out = redden(&reds(&[], &gap("z.txt")), &changes(&["a.txt", "b.txt"]));
    let end = next(&batch(2), &[not_owed(&out)]);
    assert_eq!(end, halve(&[0, 1], &[], "none"));
}

// Inside a halving, a set red only in one-pass reds placed on its changes reads green before the batch's fix-up and red once that
// is spent. Any other red reads red.
#[test]
fn a_halving_reads_a_set_red_only_in_its_own_one_pass_reds_green_until_the_fix_up_is_spent() {
    let halving = Desc {
        halving: true,
        ..batch(1)
    };
    let file = changes(&["lib/two/y.rs"]);
    let gapped = not_owed(&redden(&reds(&[], &gap("lib/two/y.rs")), &file));
    let record = |green| Action::End(Fin::Record(green));
    assert_eq!(next(&halving, &[gapped.clone()]), record(true));
    let spent = Desc {
        spent: true,
        ..halving.clone()
    };
    assert_eq!(next(&spent, &[gapped]), record(false));
    let failing = not_owed(&redden(&reds(&[phase("test", "lib/two")], ""), &file));
    assert_eq!(next(&halving, &[failing]), record(false));
    let elsewhere = not_owed(&redden(&reds(&[], &gap("z.txt")), &file));
    assert_eq!(next(&halving, &[elsewhere]), record(false));
}

// A red that names no unit is never halved: the set that ran is filed whole, and the batch ends. That holds inside a halving too,
// whose halves would be red in no unit again, down to one change. A placed red is ejected.
// Asserts RED_BATCH_SEARCH.unnamed_red_not_split.
#[test]
fn a_red_in_no_unit_is_one_repair_never_halved() {
    let out = redden(&reds(&[], ""), &changes(&["a.txt", "b.txt"]));
    assert!(out.units.is_empty());
    assert_eq!(out.verdict, Verdict::Unplaced);
    let unnamed = Desc {
        unnamed: true,
        ..batch(2)
    };
    let end = next(&unnamed, &[not_owed(&out)]);
    assert_eq!(end, Action::End(Fin::Whole));
    let halving = Desc {
        halving: true,
        ..unnamed.clone()
    };
    assert_eq!(next(&halving, &[not_owed(&out)]), Action::End(Fin::Whole));
    let placed = Outcome::Fixup {
        owed: false,
        verdict: Verdict::Placed(vec![(1, strings(&["b.txt cover-run"]))]),
        held: false,
    };
    let on = vec![(1, strings(&["b.txt cover-run"]))];
    assert_eq!(next(&unnamed, &[placed]), Action::End(Fin::Eject(on)));
}
