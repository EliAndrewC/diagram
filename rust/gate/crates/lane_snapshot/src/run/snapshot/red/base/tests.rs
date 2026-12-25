// Which placed units the base is asked of, on a directory with no repository, and what its run comes to with a stand-in `make`; the
// bringing and the whole step on real git are `run::tests::snapshot::red`'s.

use super::*;
use crate::run::bare::{bare, gap, hand_ins, phase, redden, reds, strings, Bare, ID};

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
    let came = asked(&b.lane(), &snap(&b), &[], &r, ("m", &none), &mut runs);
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
    std::fs::create_dir_all(b.tree.join(crate_dir)).unwrap();
    std::fs::write(&whole, format!("{}\n", said("one"))).unwrap();
    r.attempt = whole.to_string_lossy().into_owned();
    r.reds = reds(&[phase("test", crate_dir)], "");
    let units = strings(&[&format!("{crate_dir} test")]);
    let all = hand_ins("a");
    let todo: Vec<&HandIn> = all.iter().collect();
    let mut runs = 1;
    let mut ask = |recipe: &str| {
        let makefile = format!("rust-test:\n\t@{recipe}\n");
        std::fs::write(b.tree.join("Makefile"), makefile).unwrap();
        asked(&b.lane(), &snap(&b), &todo, &r, ("m", &units), &mut runs).unwrap()
    };
    let red = |test: &str| format!("echo \"{}\"; exit 1", said(test));
    assert_eq!(ask("true"), Vec::<String>::new());
    assert_eq!(ask(&red("one")), units);
    assert_eq!(ask(&red("two")), Vec::<String>::new());
    assert_eq!(ask("echo no build; exit 1"), units);
    assert_eq!(runs, 5);
    let lines = b.lines();
    assert!(lines.iter().all(|x| x["k"] == 0 && x["prefix"] == "m"));
}
