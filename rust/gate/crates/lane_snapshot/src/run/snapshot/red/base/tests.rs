// Which placed units the base is asked of, on a directory with no repository, and what its run comes to, the run handed in; the
// bringing, the run and the whole step on real git are `run::tests::snapshot::red`'s.

use super::*;
use crate::run::bare::{bare, gap, phase, redden, reds, strings, Bare, ID};

const TEST: &str = "lib/two test";

fn snap(b: &Bare) -> Snap<'_> {
    Snap {
        id: ID,
        d: "0123456789abcdef",
        tree: &b.tree,
    }
}

// A crate the tree holds, red in its tests beside a coverage gap and a crate the tree lacks.
fn a_red(b: &Bare) -> Redden {
    std::fs::create_dir_all(b.tree.join("lib/two")).unwrap();
    let events = [phase("test", "lib/two"), phase("test", "lib/new")];
    redden(&reds(&events, &gap("a.txt")), &[])
}

// A unit no run of a crate or a suite answers is never asked of the base: a coverage gap, a crate it lacks, a review's finding.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn only_what_a_crate_s_or_a_suite_s_run_answers_is_asked() {
    let b = bare("lane-base-answered");
    let r = a_red(&b);
    let mut units = r.units.clone();
    assert_eq!(units.len(), 3, "{units:?}");
    units.push("a finding".to_owned());
    assert_eq!(answered(&r, &units, &b.tree), strings(&[TEST]));
    let mut runs = 4;
    let none = strings(&["a finding"]);
    let run = |_: &Redden, _: usize| unreachable!();
    let came = asked_by(&b.lane(), &snap(&b), &r, &none, &mut runs, &run);
    assert_eq!((came, runs), (Ok(Vec::new()), 4));
}

// The base's run counted, and its red read by the case it names: the change's own test is the base's, another test of its crate not.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_red_run_of_the_base_is_read_by_its_failing_case() {
    let b = bare("lane-base-asked");
    let mut r = a_red(&b);
    let said = |test: &str| format!("thread '{test}' panicked at lib/two/src/lib.rs:1:1:");
    let whole = b.dir.path().join("whole.log");
    // cargo's paths are from the workspace's root, the unit's from the tree's
    let crate_dir = "rust/lib/two";
    let kept = b.common.join(log::DIR).join(ATTEMPTS);
    for d in [&b.tree.join(crate_dir), &kept] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(&whole, format!("{}\n", said("one"))).unwrap();
    r.attempt = whole.to_string_lossy().into_owned();
    r.reds = reds(&[phase("test", crate_dir)], "");
    let units = strings(&[&format!("{crate_dir} test")]);
    let mut runs = 1;
    // the base's run ends `green`, its output `text`
    let mut ask = |green: bool, text: &str| {
        let run = |red: &Redden, n: usize| {
            assert_eq!(red.units, units);
            std::fs::write(kept.join(format!("{ID}-{n}.log")), text).unwrap();
            Ok(green)
        };
        asked_by(&b.lane(), &snap(&b), &r, &units, &mut runs, &run).unwrap()
    };
    assert_eq!(ask(true, ""), Vec::<String>::new());
    assert_eq!(ask(false, &said("one")), units);
    assert_eq!(ask(false, &said("two")), Vec::<String>::new());
    assert_eq!(ask(false, "no build"), units);
    assert_eq!(runs, 5);
}
