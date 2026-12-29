// The attempt-log readers of `measure fixup-reruns` over lines in the forms the gate prints, each figure worked by hand.

use super::{checks, cover, hooks, plain, priced, shards, suite_of, Spent};
use std::collections::BTreeSet;

#[test]
fn color_codes_are_taken_out() {
    assert_eq!(
        plain("\u{1b}[1m== static: rust cover ==\u{1b}[0m green 1.0 s"),
        "== static: rust cover == green 1.0 s"
    );
    assert_eq!(plain("no codes"), "no codes");
    // a code with no letter to end it runs to the end
    assert_eq!(plain("a\u{1b}[1"), "a");
}

#[test]
fn shards_their_suites_and_their_price() {
    let log = "hooks-test: ran karo-gate.sh.3 530.3s, entry-gate.sh 45.4s, karo-gate.sh.2 14.5s, odd, bad x.ys\nother\n";
    let ran = shards(log);
    assert_eq!(ran.len(), 3);
    assert_eq!(suite_of("karo-gate.sh.3"), "karo-gate.sh");
    assert_eq!(suite_of("entry-gate.sh"), "entry-gate.sh");
    assert_eq!(suite_of("a."), "a.");
    let kept: BTreeSet<String> = ["karo-gate.sh".to_owned()].into();
    // the two karo-gate.sh shards: 530.3 + 14.5 = 544.8, the longest 530.3
    let p = priced(&ran, &kept);
    assert_eq!(p.shards, 2);
    assert!((p.seconds - 544.8).abs() < 1e-9 && (p.longest - 530.3).abs() < 1e-9);
    // both calls hand over a slice, so they share one instantiation of `of`: the empty one reaches the fold's seed, the other its closure,
    // and coverage counts each instantiation on its own
    let none: &[f64] = &[];
    assert_eq!(Spent::of(none), Spent::default());
    let two: &[f64] = &[2.0, 1.0];
    let s = Spent::of(two);
    assert_eq!(s.shards, 2);
    assert!((s.seconds - 3.0).abs() < 1e-9 && (s.longest - 2.0).abs() < 1e-9);
}

#[test]
fn the_hooks_lines() {
    let log = "hooks-test: a.sh kept across fix-up e45e240d44 - green at attempt lane-1-1 (key 1), not run again\n\
               hooks-test: b.sh kept across fix-up e45e240d44 - green at attempt lane-1-1 (key 2), not run again\n\
               hooks-test: 23 guard suites green, 4 unchanged since they last went green (hooks area stamped, 2 kept)\n\
               hooks-test: ran c.sh 64.4s, c.sh.2 1.0s\n\
               hooks-test FAILED: d.sh e.sh\n";
    let h = hooks(log);
    assert_eq!(h.kept.len(), 2);
    assert_eq!(h.counts, Some((23, 4)));
    assert_eq!(h.run(), Some(25));
    assert_eq!(h.ran.shards, 2);
    // a red run prints no summary
    let red = hooks("hooks-test FAILED: d.sh\nhooks-test: x guard suites green, y unchanged\n");
    assert_eq!((red.counts, red.run(), red.failed.len()), (None, None, 1));
}

#[test]
fn the_rust_checks_lines() {
    let log = "rust-checks: test-counters on rust/gate/crates/pool: test result: ok. 64 passed\n\
               rust-checks: test-counters unchanged on rust/phases - its last green result stands\n\
               rust-checks: test-counters clean on 35 crate(s)\n\
               rust-checks: test-counters clean on 3 crate(s)\n\
               rust-checks: cover kept across fix-up 261da96795 on rust/gate - green at attempt lane-215-1, not run again\n\
               rust-checks: cover kept across fix-up 261da96795 without a crate\n\
               rust-checks: cover report gate 5.1 s\n\
               rust-checks: cover report rustc 0.3 s\n\
               rust-checks: lint FAILED on rust/gate/crates/lane\n\
               rust-checks: waiting on the build slot\n\
               rust-checks: lint clean on many crate(s)\n\
               rust-checks: Odd line\n\
               rust-checks: cover tests and reports of 34 crate(s), 5 at a time 65.1 s\n\
               rust-checks: alone\n\
               not a check line\n";
    let c = checks(log);
    let names: Vec<&str> = c.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["test-counters", "cover", "lint"]);
    // 35 clean less 1 unchanged: 34, more than the 1 named
    assert_eq!(
        (c[0].run(), c[0].unchanged.len(), c[0].kept.len()),
        (34, 1, 0)
    );
    // no clean line: the 2 reports named
    assert_eq!((c[1].run(), c[1].kept.len()), (2, 1));
    // a red crate is a crate run
    assert_eq!((c[2].run(), c[2].failed.len()), (1, 1));
}

#[test]
fn the_cover_seconds() {
    let log = "rust-checks: cover build of 2 crate(s) 139.3 s\n\
               rust-checks: cover build of 32 crate(s) 143.5 s\n\
               rust-checks: cover build of 1 crate(s) soon\n\
               rust-checks: cover tests and reports of 34 crate(s), 5 at a time 65.1 s\n\
               == static: rust cover == green 418.6 s  \n";
    let got = cover(log);
    assert!((got.build.unwrap() - 282.8).abs() < 1e-9);
    assert_eq!((got.tests, got.whole), (Some(65.1), Some(418.6)));
    assert_eq!(cover("nothing"), super::Cover::default());
}
