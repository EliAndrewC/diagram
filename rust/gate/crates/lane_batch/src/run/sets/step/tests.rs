// The carried batch's sets on a world held in memory: which changes are red, held, on main or in conflict is a closure, and what
// the decider asked of it is read. No git, no `make`.

use super::super::super::seam::drive;
use super::*;

// What the run asked: each set that ran, each ejection of a halving, each set filed as a repair, and its end.
#[derive(Debug)]
struct Seen {
    sets: Vec<Vec<usize>>,
    out: Vec<(usize, Why, usize)>,
    filed: Vec<Vec<usize>>,
    fin: Fin,
}

// The world: what `origin/main` holds and which changes' carries stop, each after so many runs, and how a set's attempt comes
// back, given its number, the set and whether a halving is under way.
struct World<'a> {
    main: &'a dyn Fn(usize) -> Vec<usize>,
    clash: &'a dyn Fn(usize) -> Vec<usize>,
    came: &'a dyn Fn(usize, &[usize], bool) -> Came,
}

fn none(_: usize) -> Vec<usize> {
    Vec::new()
}

impl World<'_> {
    fn run(&self, d: Desc) -> Seen {
        let (mut sets, mut out, mut filed) = (Vec::new(), Vec::new(), Vec::new());
        let act = |a: Do| {
            assert!(sets.len() < 40, "the run never ends: {sets:?}");
            let runs = d.runs + sets.len();
            Ok(match a {
                Do::Eject { change, why, at } => {
                    out.push((change, why, at));
                    Outcome::Ejected(vec![change])
                }
                Do::Bring(_) => Outcome::OnMain((self.main)(runs)),
                Do::Carry(set) => {
                    let gone = (self.clash)(runs);
                    Outcome::Carried(set.into_iter().filter(|i| !gone.contains(i)).collect())
                }
                Do::Land { set, n, halving } => {
                    assert_eq!(n, runs + 1);
                    let came = (self.came)(n, &set, halving);
                    sets.push(set);
                    Outcome::Landed(came)
                }
                Do::Integrate(set) => {
                    filed.push(set);
                    Outcome::Integrated
                }
            })
        };
        let fin = drive(&d, next, act).unwrap();
        Seen {
            sets,
            out,
            filed,
            fin,
        }
    }
}

fn of(changes: usize) -> Desc {
    Desc {
        changes,
        ..Desc::default()
    }
}

// A set that holds one of `bad` is red on no change the record places; any other is green.
fn unplaced(bad: &[usize], set: &[usize], halving: bool) -> Came {
    match (set.iter().any(|i| bad.contains(i)), halving) {
        (false, _) => Came::Pushed,
        (true, true) => Came::Record(false),
        (true, false) => Came::Halve {
            named: set.to_vec(),
            riders: Vec::new(),
        },
    }
}

fn pushed(_: usize, _: &[usize], _: bool) -> Came {
    Came::Pushed
}

fn came(changes: usize, came: &dyn Fn(usize, &[usize], bool) -> Came) -> Seen {
    World {
        main: &none,
        clash: &none,
        came,
    }
    .run(of(changes))
}

fn ended(landed: &[usize], waited: &[usize], runs: usize) -> Fin {
    Fin::Ended {
        landed: landed.to_vec(),
        waited: waited.to_vec(),
        runs,
    }
}

// The most runs that finding one bad change among `n` may take after the batch's first red run: the base-2 logarithm of `n`,
// rounded up, and one more.
fn bound(n: usize) -> usize {
    (n.next_power_of_two().trailing_zeros() + 1) as usize
}

#[test]
fn a_green_batch_is_one_run_and_lands_whole() {
    let s = came(2, &pushed);
    assert_eq!(s.sets, [[0, 1]]);
    assert_eq!(s.fin, ended(&[0, 1], &[], 1));
}

// A batch's size, its bad change, the sets it runs, and why and on which run that change is ejected.
type Case<'a> = (usize, usize, &'a [&'a [usize]], Why, usize);

// One bad change, in either half: the good ones land within the bound, and the bad one is ejected on the run its red rests on.
#[test]
fn a_batch_with_one_bad_change_halves_to_it_and_lands_the_rest_within_the_bound() {
    let cases: [Case; 5] = [
        (
            4,
            1,
            &[&[0, 1, 2, 3], &[0, 1], &[0], &[2, 3]],
            Why::Inferred,
            2,
        ),
        (4, 3, &[&[0, 1, 2, 3], &[0, 1], &[2]], Why::Inferred, 1),
        (4, 2, &[&[0, 1, 2, 3], &[0, 1], &[2], &[3]], Why::Red, 3),
        (
            6,
            2,
            &[&[0, 1, 2, 3, 4, 5], &[0, 1, 2], &[0], &[1], &[3, 4, 5]],
            Why::Inferred,
            2,
        ),
        (
            6,
            5,
            &[&[0, 1, 2, 3, 4, 5], &[0, 1, 2], &[3], &[4]],
            Why::Inferred,
            1,
        ),
    ];
    for (n, bad, sets, why, at) in cases {
        let s = came(n, &|_, set, halving| unplaced(&[bad], set, halving));
        assert_eq!(s.sets, sets, "{n} with {bad} bad");
        assert!(s.sets.len() - 1 <= bound(n));
        assert_eq!(s.out, [(bad, why, at)], "{n} with {bad} bad");
        let good: Vec<usize> = (0..n).filter(|i| *i != bad).collect();
        assert_eq!(s.fin, ended(&good, &[], s.sets.len()));
    }
}

#[test]
fn a_batch_every_change_of_which_is_red_ejects_each_after_its_own_run_and_lands_nothing() {
    let s = came(2, &|_, set, halving| unplaced(&[0, 1], set, halving));
    assert_eq!(s.sets, [vec![0, 1], vec![0], vec![1]]);
    assert_eq!(s.out, [(0, Why::Red, 2), (1, Why::Red, 3)]);
    assert_eq!(s.fin, ended(&[], &[], 3));
}

// Five changes, the first red naming the second and the fourth, `bad` red wherever they run.
fn two_of_five(bad: &[usize]) -> Seen {
    came(5, &|n, set, halving| match n {
        1 => Came::Halve {
            named: vec![1, 3],
            riders: vec![0, 2, 4],
        },
        _ => unplaced(bad, set, halving),
    })
}

// The halving runs over the two named changes alone, the others riding with the first half.
#[test]
fn a_red_naming_two_of_five_changes_halves_over_those_two_the_others_riding() {
    let s = two_of_five(&[3]);
    assert_eq!(s.sets, [vec![0, 1, 2, 3, 4], vec![0, 1, 2, 4]]);
    assert_eq!(s.out, [(3, Why::Inferred, 1)]);
}

#[test]
fn a_lone_candidate_red_beside_riders_is_ejected_red_and_the_riders_land_with_the_other() {
    let s = two_of_five(&[1]);
    let sets = [vec![0, 1, 2, 3, 4], vec![0, 1, 2, 4], vec![0, 2, 3, 4]];
    assert_eq!(s.sets, sets);
    assert_eq!(s.out, [(1, Why::Red, 2)]);
    assert_eq!(s.fin, ended(&[0, 2, 3, 4], &[], 3));
}

// A rider that is red after all costs each candidate run beside it its ejection. The halving done, the riders run again and are
// read afresh.
#[test]
fn a_red_rider_costs_its_candidates_their_ejection_and_is_read_afresh_after() {
    let s = two_of_five(&[0, 3]);
    let sets = [
        vec![0, 1, 2, 3, 4],
        vec![0, 1, 2, 4],
        vec![0, 2, 3, 4],
        vec![0, 2, 4],
        vec![0],
        vec![2, 4],
    ];
    assert_eq!(s.sets, sets);
    let out: Vec<usize> = s.out.iter().map(|(i, _, _)| *i).collect();
    assert_eq!(out, [1, 3, 0]);
    assert_eq!(s.fin, ended(&[2, 4], &[], 6));
}

// A carry that stops for a change already landed leaves the halving to run to its end. One that stops in the halving's first set
// ends the halving: what is left of that set runs, and then the rest as one, its red read afresh.
#[test]
fn a_conflict_in_a_halving_s_set_ends_the_halving_and_the_rest_runs_as_one() {
    let halvings = std::cell::RefCell::new(Vec::new());
    let s = World {
        main: &none,
        clash: &|runs| if runs >= 2 { vec![1] } else { Vec::new() },
        came: &|_, set, halving| {
            halvings.borrow_mut().push(halving);
            unplaced(&[3], set, halving)
        },
    }
    .run(of(4));
    // the clash from run 2 on touches no later set: the halving runs to its end
    assert_eq!(s.sets[..2], [vec![0, 1, 2, 3], vec![0, 1]]);
    assert_eq!(s.fin, ended(&[0, 1, 2], &[], s.sets.len()));

    // the first half loses change 1 at its carry: what is left of it runs, told of no halving, and so does the rest
    let s = World {
        main: &none,
        clash: &|runs| if runs >= 1 { vec![1] } else { Vec::new() },
        came: &|_, set, halving| unplaced(&[2], set, halving),
    }
    .run(of(3));
    assert_eq!(s.sets, [vec![0, 1, 2], vec![0], vec![2]]);
    assert_eq!(s.out, [(2, Why::Red, 3)]);
    assert_eq!(s.fin, ended(&[0], &[], 3));
    assert_eq!(halvings.borrow()[..2], [false, true]);
}

#[test]
fn a_batch_whose_every_change_conflicts_runs_no_landing() {
    let s = World {
        main: &none,
        clash: &|_| vec![0, 1],
        came: &pushed,
    }
    .run(of(2));
    assert!(s.sets.is_empty());
    assert_eq!(s.fin, ended(&[], &[], 0));
}

// A halving's first half that lands on main before it runs is dropped, and its sibling runs: it is never inferred red.
#[test]
fn a_halving_s_set_main_holds_before_its_run_is_dropped_and_its_sibling_runs() {
    let main = |runs| if runs >= 1 { vec![0] } else { Vec::new() };
    let s = World {
        main: &main,
        clash: &none,
        came: &|_, set, halving| unplaced(&[1], set, halving),
    }
    .run(of(2));
    assert_eq!(s.sets, [vec![0, 1], vec![1]]);
    assert_eq!(s.out, [(1, Why::Red, 2)]);
    assert_eq!(s.fin, ended(&[0], &[], 2));
}

// A change of the first half, read as landed beside its red sibling, is asked for again by the halving and counted as landed once.
#[test]
fn a_change_read_landed_beside_a_red_sibling_is_landed_once() {
    let main = |runs| if runs >= 1 { vec![0] } else { Vec::new() };
    let s = World {
        main: &main,
        clash: &none,
        came: &|_, set, halving| unplaced(&[1, 2, 3], set, halving),
    }
    .run(of(4));
    assert_eq!(s.fin, ended(&[0], &[], s.sets.len()));
    let mut out: Vec<usize> = s.out.iter().map(|(i, _, _)| *i).collect();
    out.sort_unstable();
    assert_eq!(out, [1, 2, 3]);
}

#[test]
fn a_resumed_batch_main_already_holds_lands_with_no_run() {
    let s = World {
        main: &|_| vec![0],
        clash: &none,
        came: &pushed,
    }
    .run(Desc { runs: 1, ..of(1) });
    assert!(s.sets.is_empty());
    assert_eq!(s.fin, ended(&[0], &[], 1));
}

// A hold met inside a halving leaves its change waiting, and the rest runs on without it.
#[test]
fn a_hold_met_inside_a_halving_leaves_its_change_waiting_and_the_rest_runs_on_without_it() {
    let s = came(4, &|_, set, halving| {
        if halving && set.contains(&0) {
            Came::Held(vec![0])
        } else {
            unplaced(&[3], set, halving)
        }
    });
    assert_eq!(s.sets[..3], [vec![0, 1, 2, 3], vec![0, 1], vec![1, 2, 3]]);
    assert_eq!(s.out.len(), 1);
    assert_eq!(s.out[0].0, 3);
    assert_eq!(s.fin, ended(&[1, 2], &[0], s.sets.len()));
}

#[test]
fn a_refusal_naming_changes_ejects_them_ends_a_halving_and_the_rest_lands() {
    let s = came(3, &|n, set, halving| match n {
        1 => unplaced(&[2], set, halving),
        2 => Came::Refused(vec![0]),
        _ => Came::Pushed,
    });
    assert_eq!(s.sets, [vec![0, 1, 2], vec![0], vec![1, 2]]);
    assert_eq!(s.fin, ended(&[1, 2], &[], 3));
}

#[test]
fn a_placed_red_leaves_and_the_rest_runs_as_the_next_attempt() {
    let s = came(2, &|n, _, _| match n {
        1 => Came::Out(vec![1]),
        _ => Came::Pushed,
    });
    assert_eq!(s.sets, [vec![0, 1], vec![0]]);
    assert_eq!(s.fin, ended(&[0], &[], 2));
}

// The first failed push runs the same set again and the second files it; a resumed batch's earlier failure counts.
#[test]
fn a_push_that_fails_once_runs_the_set_again_and_one_that_fails_twice_files_it() {
    let once = came(2, &|n, _, _| match n {
        1 => Came::PushFailed,
        _ => Came::Pushed,
    });
    assert_eq!(once.sets, [[0, 1], [0, 1]]);
    assert!(once.filed.is_empty());
    assert_eq!(once.fin, ended(&[0, 1], &[], 2));
    let failing = World {
        main: &none,
        clash: &none,
        came: &|_, _, _| Came::PushFailed,
    };
    let twice = failing.run(of(2));
    assert_eq!((twice.sets.len(), &twice.filed[..]), (2, &[vec![0, 1]][..]));
    assert_eq!(twice.fin, ended(&[], &[], 2));
    let resumed = failing.run(Desc {
        runs: 1,
        push_failures: 1,
        ..of(1)
    });
    assert_eq!(
        (resumed.sets.len(), &resumed.filed[..]),
        (1, &[vec![0]][..])
    );
    assert_eq!(resumed.fin, ended(&[], &[], 2));
}

// A halving's set whose push failed is asked for again, its result not recorded.
#[test]
fn a_set_that_runs_again_inside_a_halving_is_the_same_set() {
    for again in [Came::PushFailed, Came::Again] {
        let s = came(2, &|n, set, halving| match n {
            2 => again.clone(),
            _ => unplaced(&[1], set, halving),
        });
        assert_eq!(s.sets, [vec![0, 1], vec![0], vec![0]]);
        assert_eq!(s.out, [(1, Why::Inferred, 1)]);
        assert_eq!(s.fin, ended(&[0], &[], 3));
    }
}

// A half that the halving reads green, its changes kept, runs with the rest once the halving is done.
#[test]
fn a_half_read_green_keeps_its_changes_for_the_run_after_the_halving() {
    let s = came(2, &|n, set, halving| match n {
        2 => Came::Record(true),
        _ => unplaced(&[1], set, halving),
    });
    assert_eq!(s.sets, [vec![0, 1], vec![0], vec![0]]);
    assert_eq!(s.fin, ended(&[0], &[], 3));
}

#[test]
fn a_batch_that_waits_for_its_fix_up_ends_nothing_and_one_over_ends_as_it_stands() {
    assert_eq!(came(2, &|_, _, _| Came::Waits).fin, Fin::Waiting);
    let waiting = Desc {
        waiting: true,
        ..of(2)
    };
    assert_eq!(next(&waiting, &[]), Action::End(Fin::Waiting));
    assert_eq!(came(2, &|_, _, _| Came::Over).fin, ended(&[], &[], 1));
}
