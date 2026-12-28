// The loop over hands that answer from a script: no agent starts, and what each was asked is read back.

use std::sync::Mutex;

use super::*;

const DIR: &str = "specs/open/features/900-x";

// What the agents, the guard, `make` and git answer, each taken in turn, and what they were asked.
#[derive(Default)]
struct Script {
    drafts: Mutex<Vec<Result<&'static str, String>>>,
    reviews: Mutex<Vec<&'static str>>,
    makes: Mutex<Vec<(&'static str, i32, &'static str)>>,
    // The guard's refusals, each taken in turn; it passes once they are spent.
    guard: Mutex<Vec<&'static str>>,
    moved: i32,
    asked: Mutex<Vec<String>>,
}

impl Script {
    fn of(drafts: &[&'static str], reviews: &[&'static str]) -> Self {
        Self {
            drafts: Mutex::new(drafts.iter().map(|d| Ok(*d)).collect()),
            reviews: Mutex::new(reviews.to_vec()),
            ..Self::default()
        }
    }
    fn said(&self) -> String {
        self.asked.lock().unwrap().join("\n")
    }
    fn count(&self, what: &str) -> usize {
        self.asked
            .lock()
            .unwrap()
            .iter()
            .filter(|a| a.starts_with(what))
            .count()
    }
}

impl Hands for Script {
    fn agent(&self, s: Start<'_>) -> Result<Said, String> {
        let to = s.resume.unwrap_or("fresh");
        self.asked
            .lock()
            .unwrap()
            .push(format!("{} {to}: {}", s.agent, s.prompt));
        if s.name == "plan-draft" {
            return Ok(Said {
                id: to.to_owned(),
                text: "COMMIT: none".to_owned(),
            });
        }
        if s.agent == DRAFTER {
            let text = self.drafts.lock().unwrap().remove(0)?;
            return Ok(Said {
                id: "d1".to_owned(),
                text: text.to_owned(),
            });
        }
        let text = self.reviews.lock().unwrap().remove(0).to_owned();
        Ok(Said {
            id: format!("v{}", self.count("spec-fidelity")),
            text,
        })
    }
    fn routed(&self, prompt: &str) -> Result<(String, String), String> {
        self.asked.lock().unwrap().push(format!("routed {prompt}"));
        let refusal = self.guard.lock().unwrap().pop();
        refusal.map_or_else(
            || Ok((REVIEWER.to_owned(), prompt.to_owned())),
            |why| Err(why.to_owned()),
        )
    }
    fn make(&self, args: &[&str]) -> (i32, String) {
        self.asked
            .lock()
            .unwrap()
            .push(format!("make {}", args.join(" ")));
        let mut makes = self.makes.lock().unwrap();
        let at = makes.iter().position(|(verb, ..)| *verb == args[0]);
        let none = if args[0] == "plan-delta" {
            "plan-delta: no block of 900-x's plan is owed a review"
        } else {
            ""
        };
        at.map_or((0, none.to_owned()), |i| {
            let (_, code, said) = makes.remove(i);
            (code, said.to_owned())
        })
    }
    fn git(&self, args: &[&str]) -> (i32, String) {
        if args[0] == "diff" {
            (self.moved, String::new())
        } else {
            (0, "5a5a5a5a\n".to_owned())
        }
    }
}

const D1: &str = "COMMIT: aaaaaaa1 the draft\nFOR REVIEW: nothing\nNOT SETTLED: nothing";
const D2: &str = "**COMMIT:** bbbbbbb2 applied\nNOT SETTLED: \"nothing\"";
const NO: &str = "## Verdict: CHANGES REQUIRED\n1. FR-3 widens the ask";

fn asked() -> Ask {
    let [feature, what, heading] = ["900", "a point added", "The GM, today"].map(str::to_owned);
    Ask {
        feature,
        what,
        heading,
        ..Ask::default()
    }
}

fn cycle(s: &Script, ask: &Ask) -> (String, bool) {
    run(s, ask, "/t", DIR)
}

// A cycle taken through a verdict and to its filing: a verdict paraphrased on its way to the drafter, a later round that starts a fresh
// drafter, or an unfrozen request would each fail here.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.one_drafter_kept.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.request_frozen.
#[test]
fn a_verdict_goes_whole_to_the_one_drafter_and_faithful_is_filed() {
    let s = Script::of(&[D1, D2, "COMMIT: ccccccc3 recorded"], &[NO, "FAITHFUL"]);
    let ask = Ask {
        task: "T7".to_owned(),
        lines: "**Approved**: yes".to_owned(),
        ..asked()
    };
    let (line, done) = cycle(&s, &ask);
    assert!(done);
    assert_eq!(line, "spec-cycle 900: FAITHFUL at round 2, ccccccc3, filed; plan review none owed; ledger written; later words none");
    let all = s.said();
    assert_eq!(s.count("spec-amend fresh"), 1);
    assert_eq!(s.count("spec-amend d1"), 2);
    assert!(all.contains(NO));
    assert!(all.contains("**Approved**: yes"));
    assert!(all.contains("tasks/F900.T7.md"));
    assert!(all.contains("AGENT=v1 v2"));
    // the five agents' prompts, and the two reviews as the guard was asked them
    assert_eq!(all.matches("REQUEST_AT=5a5a5a5a").count(), 7);
}

// The drafter's open item reaches the reviewer.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.open_items_ruled_in_round.
#[test]
fn an_open_item_goes_to_the_reviewer_and_one_it_cannot_rule_stops_the_cycle() {
    let s = Script::of(
        &["COMMIT: aaaaaaa1 x\nFOR REVIEW: 1. is it 12 or 13?"],
        &["NOT RULABLE 1: his words are silent\nCHANGES REQUIRED"],
    );
    let (line, done) = cycle(&s, &asked());
    assert!(!done);
    assert!(s.said().contains("The items: 1. is it 12 or 13?"));
    assert!(line.contains("STOPPED at round 1 - NOT RULABLE 1: his words are silent; last commit aaaaaaa1; its tree /t; ledger written"), "{line}");
    assert_eq!(s.count("make file-staged"), 0);
}

// Each way a cycle stops says why, and files nothing.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.one_agent_runs_loop.
#[test]
fn a_cycle_that_cannot_go_on_says_why() {
    let of = |s: Script| {
        let (line, done) = cycle(&s, &asked());
        assert!(!done && s.count("make file-staged") == 0, "{line}");
        line
    };
    assert!(of(Script::of(&["NOT SETTLED: two readings"], &[]))
        .contains("round 1 - NOT SETTLED: two readings; last commit none"));
    assert!(of(Script::of(&["COMMIT: none"], &[])).contains("names no commit"));
    assert!(of(Script::of(&[D1], &["NOT-REVIEWABLE: no request"]))
        .contains("NOT-REVIEWABLE: NOT-REVIEWABLE: no request"));
    assert!(of(Script::of(&[D1; 5], &[NO; 5])).contains("round 5 - CHANGES REQUIRED past the cap"));
    let guard = Script {
        guard: Mutex::new(vec!["\nBLOCKED: round 6\nask the arbiter"]),
        moved: 1,
        ..Script::of(&[D1], &[])
    };
    let line = of(guard);
    assert!(line.contains("round: BLOCKED: round 6;"));
    assert!(line.contains("ledger none owed; later words request moved since 5a5a5a5a"));
}

const OLD: &str = "\nBLOCKED: feature 900-x still carries the OLD value of something this change moved.\nspec.md:4: twelve";

// A review refused for old values goes to the drafter whole, and goes out again on what the drafter answers: a new commit, or why the
// lines stand. Would catch a feature with standing candidates that no cycle gets through, and an open item lost on the way.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.one_agent_runs_loop.
#[test]
fn a_review_refused_for_old_values_is_answered_by_the_drafter() {
    let with = |answer: &'static str, refusals: &[&'static str]| {
        let s = Script {
            guard: Mutex::new(refusals.to_vec()),
            ..Script::of(
                &["COMMIT: aaaaaaa1 x\nFOR REVIEW: 1. is it 12?", answer, D2],
                &["FAITHFUL"],
            )
        };
        let (line, done) = cycle(&s, &asked());
        (line, done, s)
    };
    let (line, done, s) = with("COMMIT: ddddddd4 mended", &[OLD]);
    assert!(done, "{line}");
    let all = s.said();
    assert!(
        all.contains("spec-amend d1: The review of commit aaaaaaa1 was refused")
            && all.contains(OLD)
    );
    let last = all.rsplit("routed ").next().unwrap();
    assert!(
        last.contains("at commit ddddddd4")
            && last.contains("The items: 1. is it 12?")
            && !last.contains("STALE_TERMS_OK")
    );
    let (_, done, s) = with(
        "COMMIT: aaaaaaa1 x\nSTALE_TERMS_OK: they quote the \"old\" text",
        &[OLD],
    );
    assert!(
        done && s
            .said()
            .contains(" STALE_TERMS_OK=\"they quote the 'old' text\"")
    );
    let (line, done, s) = with("COMMIT: aaaaaaa1 x", &[OLD, OLD]);
    assert!(
        !done
            && line.contains(
                "round 1 - the guard on a review's round: BLOCKED: feature 900-x still carries"
            )
    );
    assert_eq!(s.count("spec-amend"), 2);
    // any other refusal is no question of the drafter's
    let (_, done, s) = with("COMMIT: aaaaaaa1 x", &["BLOCKED: round 6"]);
    assert!(!done && s.count("spec-amend") == 1);
}

// A drafter that cannot be resumed is replaced by a fresh one given the verdict and the diff; one that cannot start ends the cycle.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.one_drafter_kept.
#[test]
fn a_lost_drafter_is_replaced_by_a_fresh_one() {
    let s = Script::of(&[], &[NO, "FAITHFUL"]);
    *s.drafts.lock().unwrap() = vec![Ok(D1), Err("gone".to_owned()), Ok(D2), Ok(D2)];
    assert!(cycle(&s, &asked()).1);
    assert!(s.said().contains("spec-amend fresh: Feature 900 in /t: apply this spec-fidelity verdict, round 1, on commit aaaaaaa1"));
    let s = Script::of(&[], &[]);
    *s.drafts.lock().unwrap() = vec![Err("no reply".to_owned())];
    assert!(cycle(&s, &asked())
        .0
        .contains("STOPPED at round 1 - no reply"));
}

// Asserts SPEC_AMENDMENT_ONE_CYCLE.plan_drafted_beside_review.
#[test]
fn a_first_plan_is_drafted_beside_round_one_and_committed_after_faithful() {
    let s = Script::of(&[D1, D2], &["FAITHFUL"]);
    assert!(
        cycle(
            &s,
            &Ask {
                plan: true,
                ..asked()
            }
        )
        .1
    );
    let all = s.said();
    assert!(all.contains(
        "Draft the first plan on the spec at aaaaaaa1, to /tmp/spec-cycle-900/plan.md alone"
    ));
    assert!(all.contains("Then align the plan's draft at /tmp/spec-cycle-900/plan.md"));
}

// Asserts SPEC_AMENDMENT_ONE_CYCLE.plan_review_inside.
#[test]
fn a_changed_plan_block_is_judged_before_the_cycle_files() {
    let owed = ("plan-delta", 0, "bundled\nMODE 4: PLAN REVIEW of blocks");
    let with = |makes: &[(&'static str, i32, &'static str)], last| {
        let s = Script::of(&[D1, D2], &["FAITHFUL", last]);
        *s.makes.lock().unwrap() = makes.to_vec();
        let (line, _) = cycle(&s, &asked());
        (line, s.said())
    };
    let (line, all) = with(&[owed], "CLEAR");
    assert!(line.contains("FAITHFUL at round 1") && line.contains("plan review CLEAR"));
    assert!(all.contains("spec-fidelity fresh: MODE 4: PLAN REVIEW of blocks"));
    assert!(with(&[owed, owed], "BLOCKED: D2")
        .0
        .contains("STOPPED at round 1 - plan review not CLEAR: BLOCKED: D2, after FAITHFUL"));
    assert!(with(&[owed], "NOT RULABLE 1: silent")
        .0
        .contains("NOT RULABLE 1: silent, after FAITHFUL"));
    let red = [
        ("file-staged", 1, "held"),
        ("ledger-owed", 1, "no such pass"),
    ];
    let line = with(&red, "").0;
    assert!(
        line.contains("file-staged: held, after FAITHFUL")
            && line.contains("ledger NOT written: no such pass")
    );
}

// A plan the lint refuses goes back to the drafter whole, once, and the mended blocks are reviewed with the item it had left open. Would
// catch a finished cycle stopped by an unlabeled figure, and one that sends a refusal back for ever.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.plan_review_inside.
#[test]
fn a_plan_the_lint_refuses_is_mended_once_by_the_drafter() {
    let red = (
        "plan-delta",
        2,
        "plan-delta: refused, no bundle written - \"12 s\" is unlabeled",
    );
    let owed = ("plan-delta", 0, "MODE 4: PLAN REVIEW of blocks");
    let with = |makes: &[(&'static str, i32, &'static str)], mended| {
        let recorded = "COMMIT: bbbbbbb2 x\nFOR REVIEW: 1. is it 12?";
        let s = Script::of(&[D1, recorded, mended], &["FAITHFUL", "CLEAR"]);
        *s.makes.lock().unwrap() = makes.to_vec();
        let (line, done) = cycle(&s, &asked());
        (line, done, s)
    };
    let (line, done, s) = with(&[red, owed], "COMMIT: ccccccc3 labeled");
    assert!(done && line.contains("round 1, ccccccc3, filed; plan review CLEAR"));
    let all = s.said();
    assert!(all.contains("spec-amend d1: make plan-delta F=900 refused") && all.contains(red.2));
    let review = all.rsplit("routed ").next().unwrap();
    assert!(review.starts_with("MODE 4") && review.contains("The items: 1. is it 12?"));
    let (line, done, s) = with(&[red, red], "COMMIT: ccccccc3 labeled");
    assert!(
        !done
            && line
                .contains("plan-delta refused: plan-delta: refused, no bundle written - \"12 s\"")
    );
    assert_eq!(s.count("spec-amend"), 3);
    let (line, done, _) = with(&[red], "NOT SETTLED: no method is known");
    assert!(!done && line.contains("NOT SETTLED: no method is known, after FAITHFUL"));
    // what the drafter cannot mend is not sent to it: a build that fails, and a plan not written yet
    let (line, done, s) = with(&[("plan-delta", 2, "error: no space left")], "");
    assert!(!done && line.contains("plan-delta refused: error: no space left"));
    assert_eq!(s.count("spec-amend"), 2);
    let unwritten = "delta: no single feature 900 with a plan.md";
    let (line, done, _) = with(&[("plan-delta", 2, unwritten)], "");
    assert!(done && line.contains("plan review none owed"));
}

mod real;
