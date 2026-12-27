use std::path::Path;

use crate::asks::tests::{repo, Told};
use l7r_lane::pool_hold::run::set as set_list;
use l7r_lane::tiers::{set, By, RUN_DISPATCH};
use l7r_os::tempdir::TempDir;

const BY: By = By {
    why: "the trial of 477 T416",
    who: "test",
    utc: "2026-12-12T12:00:00Z",
};

// The run list of `names` set under `common` at `utc`.
fn run_list(common: &Path, names: &[&str], utc: &str) {
    let names: Vec<(String, Option<u64>)> = names.iter().map(|n| ((*n).to_owned(), None)).collect();
    set_list(common, &names, ("the GM's run", utc), (false, 2, 10)).unwrap();
}

// `make pool-run` setting a run list at `run-dispatch=runner` starts the lane's runner where none lives, as a hand-in does, so
// the list's next task is taken with no hand-in to start it. Nothing starts at the knob's default, at the `clone` base, with no
// run list standing, for a refused verb or for another verb.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_run_list_set_at_runner_starts_the_lane_s_runner_and_nothing_else_does() {
    use l7r_lane_facts::knobs::HAND_IN_BASE;
    let t = repo("t420-pool-run");
    let common = t.path().join(".git");
    let exe = t.path().join("fake-l7r-gate");
    l7r_gate_core::write_executable(
        &exe,
        "#!/bin/sh\nexec 9<>\"$3/l7r-lane/lane.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$3/l7r-lane/lane.lock\"\nexec sleep 30\n",
    );
    let ok = || l7r_gate_core::Reply {
        stdout: "pool-run: the run list is set\n".to_owned(),
        stderr: String::new(),
        code: 0,
    };
    let ask = |verb: &str, done| super::after_in(verb, done, &exe, &Told(t.path()));
    run_list(&common, &["477 T416"], "u");
    // the knob's default: the session dispatches, so no runner is started for the list
    assert_eq!(ask("pool-run", ok()), ok());
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    // another verb, or a refused pool-run, starts nothing
    assert_eq!(ask("pool-pause", ok()), ok());
    let refused = || l7r_gate_core::Reply { code: 2, ..ok() };
    assert_eq!(ask("pool-run", refused()), refused());
    // the `clone` base: the coordinator lands by hand, so no runner
    set(t.path(), HAND_IN_BASE, "clone", BY).unwrap();
    assert_eq!(ask("pool-run", ok()), ok());
    assert!(crate::locks::holder(&common).is_none());
    set(t.path(), HAND_IN_BASE, "staged", BY).unwrap();
    // no run list standing (CLEAR=1): nothing to take
    l7r_lane::pool_hold::run::clear(&common).unwrap();
    assert_eq!(ask("pool-run", ok()), ok());
    assert!(crate::locks::holder(&common).is_none());
    // the list set: the runner started, its line after the verb's
    run_list(&common, &["477 T416"], "u2");
    let started = ask("pool-run", ok());
    assert_eq!(started.code, 0, "{started:?}");
    let pid = crate::locks::holder(&common).unwrap();
    let (out, line) = (
        &started.stdout,
        format!("lane: the runner started (pid {pid})\n"),
    );
    let after = out.starts_with("pool-run: the run list is set\n") && out.ends_with(&line);
    assert!(after, "{started:?}");
    let again = ask("pool-run", ok()).stdout;
    let runs = again.ends_with(&format!("lane: the runner already runs (pid {pid})\n"));
    assert!(runs, "{again}");
    assert_eq!(crate::runner::stop(&common, true, 5.0).code, 0);
    // designated work starts one too, but none beside a pause, which it leaves standing
    use l7r_lane::pool_hold::{designated, pause, resume};
    let d = designated::Designated::default();
    designated::change(&common, |was| *was = Some(d)).unwrap();
    pause(&common, "the soft cap", "t").unwrap();
    assert_eq!(ask("designate", ok()), ok());
    resume(&common).unwrap();
    let started = ask("designate", ok()).stdout;
    assert!(started.contains("lane: the runner started"), "{started}");
    assert_eq!(crate::runner::stop(&common, true, 5.0).code, 0);
    // outside a repository the verb's reply stands
    let nowhere = TempDir::new("t420-pool-run-norepo");
    assert_eq!(
        super::after_verb("pool-run", ok(), nowhere.path(), &exe),
        ok()
    );
}
