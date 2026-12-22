// The lint head start's decisions on descriptions held in memory (491 T07, plan D1, D4): no `git`, no `make`. The real-git tests
// these stand in for are the rows of `specs/491-fast-tests/plan/map-runner-run.tsv`.

use super::super::super::tests::{phase, reds, strings};
use super::*;
use crate::run::seam::drive;

const TOOL: &str = "rust/gate/crates/x";
const BASE: &str = "b0b0b0b0b0b0b0b0";
const SHA: &str = "c0ffee0123456789";

// The head start asked for the red `step` lines of crate `dir`, no builder at work, a whole commit taken.
fn desc(red: &[(&str, &str)]) -> Desc {
    let events: Vec<Value> = red.iter().map(|(step, dir)| phase(step, dir)).collect();
    Desc {
        batch: "lane-9".to_owned(),
        repair: "r1".to_owned(),
        dirty: false,
        base: BASE.to_owned(),
        lint: super::super::of(&reds(&events, "")),
        cap: 8,
        free: true,
        take: true,
    }
}

// What the calls return: the crates whose fix fails, what the fixes left, the first pass clear, a commit made, the ref moved.
struct World {
    fails: Vec<&'static str>,
    left: Left,
    clear: bool,
    changed: bool,
    moves: bool,
}

// Every call as it should go, the repair's units `units`, more than whitespace changed.
fn well(units: &[&str]) -> World {
    World {
        fails: Vec::new(),
        left: Left {
            changed: true,
            spaces: false,
            units: strings(units),
            asked: true,
        },
        clear: true,
        changed: true,
        moves: true,
    }
}

// The calls made in `w`, a message cut to its first line's end from `taken` on, and the end.
fn walk(d: &Desc, w: &World) -> (Vec<Do>, Option<Made>) {
    let mut did = Vec::new();
    let end = drive(d, next, |a| {
        did.push(a.clone());
        Ok(match a {
            Do::Fix(c) => {
                let ok = !w.fails.contains(&c.as_str());
                Outcome::Fixed(c, ok)
            }
            Do::Read => Outcome::Read(Left {
                changed: w.changed,
                ..w.left.clone()
            }),
            Do::Pass(_) => Outcome::Passed(w.clear),
            Do::Commit(_) => Outcome::Committed(w.changed.then(|| SHA.to_owned())),
            Do::Take(_) => Outcome::Took(w.moves),
        })
    });
    (did, end.unwrap())
}

// The end's kind, and the commit's message.
fn ended(d: &Desc, w: &World) -> (Option<End>, String) {
    let (did, made) = walk(d, w);
    let message = did.iter().find_map(|a| match a {
        Do::Commit(m) => Some(m.clone()),
        _ => None,
    });
    (made.map(|m| m.end), message.unwrap_or_default())
}

#[test]
fn nothing_is_made_with_no_red_crate_over_uncommitted_changes_or_where_the_fixes_changed_nothing() {
    let none = desc(&[("test", "lib")]);
    assert_eq!(walk(&none, &well(&[])), (Vec::new(), None));
    let dirty = Desc {
        dirty: true,
        ..desc(&[("lint", "lib")])
    };
    assert_eq!(walk(&dirty, &well(&[])), (Vec::new(), None));
    let clean = World {
        changed: false,
        ..well(&["lib lint"])
    };
    let (did, made) = walk(&desc(&[("lint", TOOL)]), &clean);
    // the fixes and the read alone: no first pass, no commit asked
    assert_eq!(did, [Do::Fix(TOOL.to_owned()), Do::Read]);
    assert_eq!(made, None);
    // a commit git did not make ends it, nothing made
    let outs = [Outcome::Committed(None)];
    assert!(matches!(next(&dirty, &outs), Action::End(None)));
}

#[test]
fn each_red_crate_is_fixed_up_to_the_cap_a_failing_one_named_and_the_rest_left() {
    let red = [("lint", "lib"), ("format", "z"), ("lint", "y")];
    let d = Desc {
        cap: 2,
        ..desc(&red)
    };
    let w = World {
        fails: vec!["lib"],
        ..well(&["lib lint", "z format", "y lint"])
    };
    let (did, made) = walk(&d, &w);
    let fixed = [Do::Fix("lib".to_owned()), Do::Fix("z".to_owned()), Do::Read];
    assert_eq!(did[..3], fixed);
    let made = made.unwrap();
    assert_eq!((made.end, &made.failed), (End::Pick, &strings(&["lib"])));
    assert_eq!(
        fields(&d, &made),
        json!({"repair": "r1", "batch": "lane-9", "commit": SHA, "base": BASE, "crates": ["lib", "z"], "failed": ["lib"], "left": ["y"]})
    );
    assert_eq!(words(&d, &made), format!("; the lane's clippy --fix and format of 2 crate(s) committed at {} ({KEPT}lane-9, 1 crate(s) past its cap left whole): its builder takes it first - git cherry-pick -n {SHA} - and mends only what is still red", &SHA[..10]));
    let one = desc(&[("lint", "lib")]);
    let said = words(&one, &made);
    let want = format!(
        "of 1 crate(s) committed at {} ({KEPT}lane-9): its builder",
        &SHA[..10]
    );
    assert!(said.contains(&want), "{said}");
}

// 468 T93.
#[test]
fn a_tooling_crate_s_lint_fixed_clean_is_taken_whole_and_the_first_pass_is_not_asked() {
    let d = desc(&[("lint", TOOL)]);
    let w = well(&["rust/gate/crates/x lint"]);
    let (did, made) = walk(&d, &w);
    assert!(!did.iter().any(|a| matches!(a, Do::Pass(_))));
    assert_eq!(did.last(), Some(&Do::Take(SHA.to_owned())));
    let made = made.unwrap();
    assert_eq!(made.end, End::Taken);
    assert_eq!(fields(&d, &made)["fixup"], "refs/l7r/batch/lane-9");
    let (_, message) = ended(&d, &w);
    assert!(message.starts_with("lane: clippy --fix and format of rust/gate/crates/x - the head start of fix-up r1 (batch lane-9, 468 T73), taken whole as the fix-up (468 T93)"), "{message}");
    // the crate beside the tooling's by its name's opening alone is none of it
    assert!(tooling("rust/gate") && !tooling("rust/gateway"));
}

// Each condition of TAKEN WHOLE missing: the builder's first pick.
#[test]
fn a_head_start_is_the_builder_s_where_any_condition_of_taking_it_whole_is_missing() {
    let units = ["rust/gate/crates/x lint"];
    let d = desc(&[("lint", TOOL)]);
    let pick = |d: &Desc, w: &World| {
        let (end, message) = ended(d, w);
        assert!(!message.contains("taken whole"), "{message}");
        assert_eq!(end, Some(End::Pick));
    };
    // a builder may be at work (the knob at `session`), a call failed, a crate past the cap
    let busy = Desc {
        free: false,
        ..d.clone()
    };
    pick(&busy, &well(&units));
    let failing = World {
        fails: vec![TOOL],
        ..well(&units)
    };
    pick(&d, &failing);
    let capped = Desc {
        cap: 1,
        ..desc(&[("lint", TOOL), ("lint", "rust/guard")])
    };
    pick(&capped, &well(&units));
    // another red in the repair, none there, the batch's line at another base
    pick(&d, &well(&["rust/gate/crates/x lint", "lib lint"]));
    pick(&d, &well(&[]));
    let mut elsewhere = well(&units);
    elsewhere.left.asked = false;
    pick(&d, &elsewhere);
    // whole, but the ref moved meanwhile
    let moved = World {
        moves: false,
        ..well(&units)
    };
    assert_eq!(ended(&d, &moved).0, Some(End::Pick));
}

// 468 T207: outside the tooling a format red alone whose fix is whitespace alone.
#[test]
fn a_format_red_alone_fixed_by_whitespace_alone_is_taken_whole_in_any_crate() {
    let d = desc(&[("format", "lib")]);
    let mut w = well(&["lib format"]);
    w.left.spaces = true;
    let (end, message) = ended(&d, &w);
    assert_eq!(end, Some(End::Taken));
    let want = "taken whole as the fix-up (468 T207): a format red alone, its fix whitespace alone";
    assert!(message.contains(want), "{message}");
    // a lint's whitespace, or a format that moved tokens, asks the first pass
    let lint = desc(&[("lint", "lib")]);
    let mut spaces = well(&["lib lint"]);
    spaces.left.spaces = true;
    w.left.spaces = false;
    for (d, w) in [(&lint, &spaces), (&d, &w)] {
        assert!(walk(d, w).0.iter().any(|a| matches!(a, Do::Pass(_))));
    }
}

// 468 T209: outside the tooling the landing's first pass settles it.
#[test]
fn a_lint_outside_the_tooling_is_taken_whole_only_where_the_first_pass_is_clear() {
    let d = desc(&[("lint", "lib")]);
    let w = well(&["lib lint"]);
    let (end, message) = ended(&d, &w);
    assert_eq!(end, Some(End::Taken));
    let want = "taken whole as the fix-up (468 T209): the landing's first pass asks nothing of it";
    assert!(message.contains(want), "{message}");
    let refused = World { clear: false, ..w };
    let (end, message) = ended(&d, &refused);
    assert_eq!(end, Some(End::Pick));
    assert!(!message.contains("taken whole"), "{message}");
}

// 468 T207: beside the review a whole one moves no ref, its line naming the reds it answers.
#[test]
fn a_whole_head_start_beside_the_review_is_held_and_one_not_whole_is_the_builder_s() {
    let d = Desc {
        take: false,
        ..desc(&[("lint", TOOL)])
    };
    let (did, made) = walk(&d, &well(&["rust/gate/crates/x lint"]));
    assert!(!did.iter().any(|a| matches!(a, Do::Take(_))));
    let made = made.unwrap();
    assert_eq!(made.end, End::Held);
    let line = fields(&d, &made);
    assert_eq!(line["held"], true);
    assert_eq!(line["units"], json!(["rust/gate/crates/x lint"]));
    assert!(line.get("fixup").is_none());
    let (end, _) = ended(&d, &well(&["rust/gate/crates/x lint", "lib lint"]));
    assert_eq!(end, Some(End::Pick));
}

// The lane's lines with a head start held beside the review: the early `fixup` line, the `linted` one, then `more`.
fn lines(more: &[Value]) -> Vec<Value> {
    let early = json!({"event": "fixup", "batch": "lane-9", "repair": "r1", "early": true, "attempt": "/a/lane-9.beside-1.log"});
    let linted = json!({"event": EVENT, "batch": "lane-9", "repair": "r1", "held": true, "units": ["x lint"], "commit": SHA, "base": BASE});
    [&[early, linted], more].concat()
}

#[test]
fn a_held_head_start_is_taken_once_its_gate_has_ended_and_the_reply_is_in_with_no_other_red_joined()
{
    let own = |_: &str| strings(&["x lint"]);
    let end = json!({"event": "beside", "batch": "lane-9", "attempt": "/a/lane-9.beside-1.log"});
    // its gate still running, then ended with the reply still waited for, then both in
    assert_eq!(stand(&lines(&[]), "lane-9", own, false), Stand::Held);
    let ended = lines(&[end]);
    assert_eq!(stand(&ended, "lane-9", own, true), Stand::Held);
    assert_eq!(stand(&ended, "lane-9", own, false), Stand::Take(&ended[1]));
    // a red reply or a later red joined its repair: the builder's
    let joined = |_: &str| strings(&["x lint", "review f1 scope"]);
    assert_eq!(stand(&ended, "lane-9", joined, false), Stand::None);
    // no early fix-up, no head start, one not held
    assert_eq!(stand(&ended, "lane-8", own, false), Stand::None);
    assert_eq!(stand(&ended[..1], "lane-9", own, false), Stand::None);
    let plain = json!({"event": EVENT, "repair": "r1", "units": ["x lint"]});
    assert_eq!(stand(&lines(&[plain]), "lane-9", own, false), Stand::None);
}

#[test]
fn a_held_line_taken_names_the_ref_and_holds_no_more() {
    let held = json!({"utc": "t", "event": EVENT, "held": true, "units": ["x lint"], "commit": SHA, "base": BASE});
    assert_eq!(
        taken(&held, "refs/l7r/batch/lane-9"),
        json!({"commit": SHA, "base": BASE, "fixup": "refs/l7r/batch/lane-9"})
    );
}

// 491 T21 (D5's branch figure): a held line that is no object has no hold to drop and is taken as it stands.
#[test]
fn a_held_line_that_is_no_object_is_taken_as_it_stands() {
    assert_eq!(
        taken(&json!("held"), "refs/l7r/batch/lane-9"),
        json!("held")
    );
}
