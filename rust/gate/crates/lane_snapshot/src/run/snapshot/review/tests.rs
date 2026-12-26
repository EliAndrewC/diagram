// The gated attempt's ends and the overtaken gate's, on a lane with no repository: what each writes and answers. What the review's
// step decides is `step`'s tests', how an attempt's text is read `gate`'s.

use super::*;
use crate::run::bare::{bare, changes, redden, reds, ID};

// A first pass's refusal as a batch's log held it, its batch id this lane's: its own review row beside a `push-checks` row red in
// spec-lint alone, cut so it names no path.
const LANE_63: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  plan-gate.sh: GATE: a feature with ticked tasks has no current CLEAR plan review.\u{1b}[0m | lane batch lane-1 (tier-review-red) | batch lane-1 has tier review findings open (review f1 scope) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH=lane-1 COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28) | The reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on | each one that narrows what was asked. If a case is genuinely exempt, set | PLAN_REVIEW_OK=\"<reason>\" so the reason ships with the push.\n  push-checks:  that measured it, or label it as a one-shot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)` | spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply). | audit-register: 77 entries well formed; the delta's 0 mechanism(s) each named by one | conflict-markers: none in 22343 tracked file(s) | record: builds cleanly (4426 page(s)) | money-candidates: 0 amount(s) owed a decision | glossary: in sync (2889 terms) | sync-with-main: spec-lint found something a review round would otherwise spend itself on (above) - feature 236, the GM: mistakes caught early and cheaply - it said: ot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)` | spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply).\n";

// Main takes the batch's every change while the gate beside its review runs: that batch is ended, and no other. While main lacks
// one, nothing is ended or written.
#[test]
fn a_gate_main_overtook_ends_its_own_batch_and_one_it_did_not_ends_none() {
    let b = bare("lane-review-overtook");
    for id in [ID, "lane-2"] {
        b.append("batch", &json!({"batch": id, "changes": ["c1"]}));
    }
    let l = b.lane();
    let ended = std::cell::RefCell::new(Vec::new());
    let end = |x: &Batch| {
        ended.borrow_mut().push(x.id.clone());
        Ok(true)
    };
    assert_eq!(overtook(&l, ID, false, &end), Ok(()));
    assert!(ended.borrow().is_empty());
    assert_eq!(overtook(&l, ID, true, &end), Ok(()));
    assert_eq!(*ended.borrow(), [ID]);
    assert_eq!(b.events(), ["batch", "batch"]);
}

// A gated attempt with no exit code stops the runner with the batch open, naming which `make` it was; any exit code goes on.
#[test]
fn a_first_pass_killed_under_a_red_review_stops_the_runner_naming_it() {
    let b = bare("lane-review-exited");
    let l = b.lane();
    assert_eq!(exited(&l, ID, 1, (1, 2), "/a.log"), Ok(()));
    assert!(b.lines().is_empty());
    let said = exited(&l, ID, 1, (-1, 0), "/a.log").unwrap_err();
    let named = "lane: batch lane-1: make land's first pass ended with no exit code at attempt 1";
    assert!(said.starts_with(named), "{said}");
    let owed = b.lines().pop().unwrap();
    assert_eq!(
        (&owed["event"], &owed["stopped"], &owed["line"]),
        (&json!("owed"), &json!(true), &json!(said))
    );
}

// The disk floor's refusal of the gate is answered by the wait it is handed, never read as a red; a red is the attempt's red.
#[test]
fn a_gated_attempt_the_disk_floor_refused_is_waited_on_and_never_read_red() {
    let b = bare("lane-review-floor");
    let l = b.lane();
    let floor = "REFUSED: 2.7 GB free on the build cache's disk, below the 15.0 GB floor";
    let wait = |stop: &Stop| {
        assert_eq!(*stop, Stop::Floor(floor));
        Err("the runner stopped".to_owned())
    };
    let of = |output: &str| {
        let red = redden(&[], &[]);
        let none = attribute::Refusal::None;
        come_to(&l, (ID, &b.tree), (1, output), none, red, &wait)
    };
    assert_eq!(of(floor).err().as_deref(), Some("the runner stopped"));
    assert!(matches!(of("a red"), Ok(Attempt::Red(_))));
    assert!(b.lines().is_empty());
}

// A first-pass refusal that names no change, on a row a fix-up can fix, is the batch's red, for its one fix-up, and stops no
// runner.
#[test]
fn a_first_pass_refused_on_spec_lint_beside_a_red_review_is_the_fix_up_s_red() {
    let b = bare("lane-review-spec-lint");
    let l = b.lane();
    let set = changes(&["a.txt", "b.txt"]);
    let mut red = reds(&[], LANE_63);
    // the batch's own review row rides as the review's units, so it refuses nothing
    assert_eq!(gate::code(true, &mut red, ID, (1, 0)), 1);
    let read = Read::of(&red, &set, &set, Vec::new());
    assert!(matches!(read.refused, attribute::Refusal::Unnamed(_)));
    let never = |_: &Stop| Err("no stop".to_owned());
    let of = (ID, b.tree.as_path());
    let came = come_to(
        &l,
        of,
        (1, LANE_63),
        read.refused,
        redden(&red, &set),
        &never,
    );
    let Ok(Attempt::Red(out)) = came else {
        panic!("not read as a red");
    };
    assert_eq!(out.units.len(), 1, "{:?}", out.units);
    assert!(out.units[0].starts_with("first-pass push-checks:"));
    assert_eq!(out.one_pass, out.units);
    assert!(b.lines().is_empty());
}
