// The bisection's decider on chains held in memory, and what a gate run alone says: no git, no `make`.

use super::*;
use crate::run::bare::strings;

// The chain of `names`, each its own change but those in capitals, which no change of the batch is (a filing, a revert).
fn desc(names: &[&str]) -> Desc {
    let point = |n: &&str| Point {
        sha: (*n).to_owned(),
        change: n.chars().all(char::is_lowercase).then(|| (*n).to_owned()),
        merge: false,
    };
    Desc {
        chain: names.iter().map(point).collect(),
        ..Desc::default()
    }
}

// The line an ending call returns.
fn line(a: &Do) -> Outcome {
    Outcome::Said(format!("{a:?}"))
}

// The decider walked over `d`, `answer` giving a call's outcome, or none: each prefix brought, landed green and gated green, the red
// `staging`'s still, an ejection its change out, and any other end its line. The calls, and the bisection's reading.
fn walk(d: &Desc, answer: impl Fn(&Do) -> Option<Outcome>) -> (Vec<Do>, Result<Out, String>) {
    let (mut calls, mut outs) = (Vec::new(), Vec::new());
    loop {
        let a = match next(d, &outs) {
            Action::Do(a) => a,
            Action::End(end) => return (calls, end),
        };
        outs.push(answer(&a).unwrap_or_else(|| match &a {
            Do::Bring(_) => Outcome::Brought(true),
            Do::Land(_) => Outcome::Landed(Prefix::Landed),
            Do::Gate { .. } => Outcome::Gated(true),
            Do::Recheck => Outcome::Recheck(None),
            Do::Eject(c) => Outcome::Ejected(Out {
                gone: vec![c.clone()],
                ..Out::default()
            }),
            end => line(end),
        }));
        calls.push(a);
    }
}

// Every landing that holds `bad` read as `read`.
fn landing<'a>(bad: &'a str, read: &'a Prefix) -> impl Fn(&Do) -> Option<Outcome> + 'a {
    move |a| match a {
        Do::Land(set) if set.iter().any(|c| c == bad) => Some(Outcome::Landed(read.clone())),
        _ => None,
    }
}

fn red() -> Prefix {
    Prefix::Red(strings(&["x test"]))
}

fn land(of: &[&str]) -> Do {
    Do::Land(strings(of))
}

fn gate(k: usize, again: bool) -> Do {
    Do::Gate {
        k,
        spans: Vec::new(),
        again,
    }
}

// The green prefix is landed at once and its changes never landed again; the bad change alone is ejected, after the re-check.
#[test]
fn one_bad_change_among_four_is_ejected_past_the_green_prefix_landed() {
    let (calls, end) = walk(&desc(&["a", "b", "c", "d"]), landing("c", &red()));
    let want = [
        Do::Bring(2),
        land(&["a", "b"]),
        Do::Bring(3),
        land(&["c"]),
        Do::Recheck,
        Do::Eject("c".to_owned()),
    ];
    assert_eq!(calls, want);
    let end = end.unwrap();
    assert_eq!(
        (end.landed, end.gone),
        (strings(&["a", "b"]), strings(&["c"]))
    );
    assert_eq!(end.end, None);
}

// A red `staging`'s tip no longer has by the bisection's end ejects nothing, the green prefix landed all the same.
#[test]
fn a_red_mended_on_staging_meanwhile_ejects_nothing_and_keeps_the_green_prefix() {
    let bad = red();
    let reds = landing("b", &bad);
    let (calls, end) = walk(&desc(&["a", "b"]), |a| match a {
        Do::Recheck => Some(Outcome::Recheck(Some("mended".to_owned()))),
        _ => reds(a),
    });
    assert_eq!(calls.last(), Some(&Do::Recheck));
    let end = end.unwrap();
    assert_eq!(end.end.as_deref(), Some("mended"));
    assert_eq!(end.landed, ["a"]);
    assert!(end.gone.is_empty());
}

// A prefix inside a span, or holding no change left to land, is gated alone with the span's revert, never landed; a filing found red
// cannot be ejected, and a merge that took main files main's repair.
#[test]
fn a_span_is_gated_with_its_revert_and_a_filing_or_a_merge_is_never_ejected() {
    // [a, e, the revert of e, c]: prefix 2 lies inside e's span
    let mut d = desc(&["a", "e", "R", "c"]);
    let span: Span = (1, "e".to_owned(), 2, "R".to_owned());
    d.spans = vec![span.clone()];
    let inside = Do::Gate {
        k: 2,
        spans: vec![span],
        again: false,
    };
    let (calls, end) = walk(&d, landing("c", &red()));
    assert_eq!(calls[..2], [Do::Bring(2), inside]);
    assert!(calls.contains(&Do::Eject("c".to_owned())), "{calls:?}");
    assert_eq!(end.unwrap().landed, ["a", "e"]);
    // [a, F, b]: F's own prefix holds nothing left to land once a's landed, so it is gated alone, red
    for merge in [false, true] {
        let mut d = desc(&["a", "F", "b"]);
        d.chain[1].merge = merge;
        let (calls, end) = walk(&d, |a| match a {
            Do::Gate { k: 2, .. } => Some(Outcome::Gated(false)),
            _ => None,
        });
        let ends = if merge {
            Do::Merge("F".to_owned())
        } else {
            Do::Cannot("F".to_owned())
        };
        assert!(calls.contains(&gate(2, false)), "{calls:?}");
        assert_eq!(calls.last(), Some(&ends));
        assert_eq!(line(&ends), Outcome::Said(end.unwrap().end.unwrap()));
    }
}

// A red on the first change asks the base alone first, its own tip brought and gated. Red there, the red is the base's and nothing
// is ejected; green, or main not to be brought, the first change is ejected.
#[test]
fn a_first_change_red_asks_the_base_before_it_is_blamed() {
    let bad = red();
    let reds = landing("a", &bad);
    let d = desc(&["a", "b"]);
    for (brought, green) in [(true, false), (true, true), (false, true)] {
        let (calls, end) = walk(&d, |a| match a {
            Do::Bring(0) => Some(Outcome::Brought(brought)),
            Do::Gate { k: 0, .. } => Some(Outcome::Gated(green)),
            _ => reds(a),
        });
        let end = end.unwrap();
        assert_eq!(calls.contains(&gate(0, false)), brought);
        if green {
            assert_eq!((end.gone, end.end), (strings(&["a"]), None));
        } else {
            assert_eq!(calls.last(), Some(&Do::Base));
            assert!(end.gone.is_empty() && end.end.is_some());
        }
    }
}

// What each landing of the first prefix makes of it (`b` bad past it, or `a`): one that cannot take main is red; a push that failed
// is green, its changes not landed; one the gate's lock refused is gated again in its tree, with no second bringing; one the first
// pass refused is brought again and gated alone; one red only in what the fix-up fixed is green.
#[test]
fn a_prefix_is_read_by_what_its_landing_said() {
    let mut d = desc(&["a", "b"]);
    d.fixed = strings(&["y lint"]);
    let bad = red();
    let reds = landing("b", &bad);
    let first = |read: Prefix| walk(&d, |a| reds(a).or_else(|| landing("a", &read)(a)));
    let (calls, end) = walk(&d, |a| {
        (*a == Do::Bring(1)).then_some(Outcome::Brought(false))
    });
    assert_eq!(calls[..2], [Do::Bring(1), Do::Recheck]);
    assert_eq!(end.unwrap().gone, ["a"]);
    let one = |read: Prefix, then: &[Do]| {
        let (calls, end) = first(read);
        assert_eq!(calls[..2], [Do::Bring(1), land(&["a"])]);
        assert_eq!(calls[2..2 + then.len()], *then);
        assert_eq!(calls[2 + then.len()], Do::Recheck, "{calls:?}");
        let end = end.unwrap();
        assert_eq!((end.gone, end.landed), (strings(&["b"]), Vec::new()));
    };
    one(Prefix::Green, &[]);
    one(Prefix::Red(strings(&["y lint"])), &[]);
    one(Prefix::Gate, &[gate(1, true)]);
    one(Prefix::Alone, &[Do::Bring(1), gate(1, false)]);
}

#[test]
fn a_chain_of_no_commit_is_an_error() {
    let first = next(&Desc::default(), &[]);
    assert!(matches!(first, Action::End(Err(_))));
}

// A gate's exit and output read: green, refused by the tree's lock or the disk floor before it judged, red, or red only in what the
// fix-up fixed.
#[test]
fn a_gate_is_green_refused_or_red() {
    use crate::run::{disk_floor, gate_lock};
    let of = strings(&["a lint"]);
    assert_eq!(judged(0, "", &of, &[]), Judged::Green(true));
    assert_eq!(judged(1, "", &of, &[]), Judged::Green(false));
    assert_eq!(judged(1, "", &of, &of), Judged::Green(true));
    assert_eq!(judged(1, "", &[], &of), Judged::Green(false));
    let lock = gate_lock::GATE_REFUSED;
    assert_eq!(
        judged(2, &format!("x\n{lock}\n"), &of, &of),
        Judged::Lock(lock)
    );
    let floor = format!("REFUSED: 1 GB {} 20 GB", disk_floor::FLOOR_REFUSED);
    assert_eq!(
        judged(2, &format!("{floor}\n"), &[], &[]),
        Judged::Floor(&floor)
    );
    // Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
    let gone = format!("build folder: x: {}", karo_lane_facts::builds_outside::WENT);
    assert_eq!(judged(2, &gone, &[], &[]), Judged::Drive(&gone));
}

// A part over with its batch ends the search there, the green prefix before it landed and nothing ejected.
#[test]
fn a_part_that_ends_the_batch_ends_the_bisection_with_what_landed() {
    let over = Prefix::Over("re-formed".to_owned());
    let (calls, end) = walk(&desc(&["a", "b", "c", "d"]), landing("c", &over));
    let want = [Do::Bring(2), land(&["a", "b"]), Do::Bring(3), land(&["c"])];
    assert_eq!(calls, want);
    let end = end.unwrap();
    assert_eq!(end.end.as_deref(), Some("re-formed"));
    assert_eq!(end.landed, ["a", "b"]);
    assert!(end.gone.is_empty());
}

// The repair chain from `first` to `last`, its repair at `repair`.
fn chain(first: usize, repair: usize, last: usize) -> Chain {
    Chain {
        first,
        repair,
        last,
    }
}

// The cuts a split may take are a chain's ends: none inside a repair chain, the whole always one.
// Asserts RED_BATCH_SEARCH.cut_at_chain_ends.
#[test]
fn a_split_cuts_only_at_a_chain_s_ends() {
    assert_eq!(cuts(6, &[]), [1, 2, 3, 4, 5, 6]);
    assert_eq!(cuts(6, &[chain(1, 2, 3)]), [1, 4, 5, 6]);
    assert_eq!(cuts(6, &[chain(1, 2, 3), chain(2, 4, 5)]), [1, 6]);
    assert_eq!(cuts(3, &[chain(0, 1, 2)]), [3]);
    assert!(cuts(0, &[chain(0, 1, 2)]).is_empty());
}

// A chain of [b, c, d] (a change, its repair, the commit that mends it) is never cut: the search runs no prefix ending at b or c,
// and a red in it is read on its repair, never on the mender that closes it. A chain at the front asks the base, as the first
// change does.
// Asserts RED_BATCH_SEARCH.cut_at_chain_ends.
#[test]
fn a_red_inside_a_repair_chain_is_searched_by_the_chain_s_ends_alone() {
    let mut d = desc(&["a", "b", "c", "d", "e", "f"]);
    d.chains = vec![chain(1, 2, 3)];
    let (calls, end) = walk(&d, landing("c", &red()));
    for inside in [Do::Bring(2), Do::Bring(3)] {
        assert!(!calls.contains(&inside), "{calls:?}");
    }
    assert_eq!(calls[..2], [Do::Bring(4), land(&["a", "b", "c", "d"])]);
    assert_eq!(calls.last(), Some(&Do::Eject("c".to_owned())));
    assert_eq!(end.unwrap().landed, ["a"]);
    // the chain first: the base asked before its repair is blamed
    d.chains = vec![chain(0, 1, 2)];
    let (calls, end) = walk(&d, landing("b", &red()));
    assert!(calls.contains(&gate(0, false)), "{calls:?}");
    assert_eq!(end.unwrap().gone, ["b"]);
}

// Which change of a red chain is ejected. The chain [E, R, r, y, m] (an ejected change, its revert, the repair, a bystander, the
// mender) stands after the green `x`, a lone `z` past it.
// Asserts RED_BATCH_SEARCH.chain_red_read_on_repair.
#[test]
fn a_red_over_a_repair_chain_is_read_on_its_repair_or_the_changes_its_units_name() {
    let mut d = desc(&["x", "E", "R", "r", "y", "m", "z"]);
    d.chains = vec![chain(1, 3, 5)];
    let gone = |d: &Desc, bad: &str| walk(d, landing(bad, &red())).1.unwrap().gone;
    assert_eq!(gone(&d, "m"), ["r"]);
    // units that name the repair among others, or only a change outside the chain: the repair still
    for named in [&["m", "r"][..], &["x", "z"]] {
        d.named = strings(named);
        assert_eq!(gone(&d, "m"), ["r"], "{named:?}");
    }
    // units that name changes of the chain and not its repair: the last of those
    d.named = strings(&["m", "z"]);
    assert_eq!(gone(&d, "m"), ["m"]);
    d.named = strings(&["y", "x"]);
    assert_eq!(gone(&d, "m"), ["y"]);
    // a red cut of one commit is read on it, whatever the units name
    d.named = strings(&["r"]);
    assert_eq!(gone(&d, "z"), ["z"]);
    // two chains one cut closes: the earliest repair's hand-in
    d.named = Vec::new();
    d.chains = vec![chain(4, 5, 6), chain(1, 3, 5)];
    assert_eq!(gone(&d, "m"), ["r"]);
    // the repair ejected, its chain is none: the cuts run through its commits to the change that laid the red
    let rest = desc(&["x", "E", "R", "y", "m", "z"]);
    assert_eq!(gone(&rest, "m"), ["m"]);
}

// A red whose own crates and suites, run afresh, answer it whole asks the base past a green prefix too: red there it is the base's,
// the green prefix landed all the same; green there the change found is ejected. Where they do not, only a red first change asks.
#[test]
fn a_red_asked_afresh_asks_the_base_past_a_green_prefix_too() {
    let bad = red();
    let reds = landing("b", &bad);
    for (afresh, green) in [(true, false), (true, true), (false, false)] {
        let mut d = desc(&["a", "b"]);
        d.afresh = afresh;
        let (calls, end) = walk(&d, |a| match a {
            Do::Gate { k: 0, .. } => Some(Outcome::Gated(green)),
            _ => reds(a),
        });
        let end = end.unwrap();
        assert_eq!(calls.contains(&gate(0, false)), afresh);
        assert_eq!(end.landed, ["a"]);
        let of_the_base = afresh && !green;
        assert_eq!(calls.last() == Some(&Do::Base), of_the_base, "{calls:?}");
        assert_eq!(end.gone.is_empty(), of_the_base);
    }
}

// A part to be gated alone that can no longer be brought is red with no gate run over it.
#[test]
fn a_part_gated_alone_that_cannot_be_brought_again_is_red_ungated() {
    let asked = std::cell::Cell::new(0);
    let alone = Prefix::Alone;
    let lands = landing("a", &alone);
    let (calls, end) = walk(&desc(&["a", "b"]), |a| match a {
        Do::Bring(1) => {
            asked.set(asked.get() + 1);
            Some(Outcome::Brought(asked.get() == 1))
        }
        _ => lands(a),
    });
    assert_eq!(asked.get(), 2, "{calls:?}");
    assert!(!calls.contains(&gate(1, false)), "{calls:?}");
    assert_eq!(end.unwrap().gone, ["a"]);
}

// A span is owed its revert on a prefix that holds its ejected commit and not its revert.
#[test]
fn a_prefix_ends_inside_a_span_from_its_commit_to_its_revert() {
    let span = (1, "e".to_owned(), 3, "r".to_owned());
    let of = |k: usize| inside(&[span.clone()], k).len();
    assert_eq!([1, 2, 3, 4].map(of), [0, 1, 1, 0]);
}
