// The snapshot's cases kept on real `git` beside their described runs (at most five a module): a bisection that ejects one change, runs a
// prefix with a later repair applied and moves `develop`. The tier acts there on what `git` itself left in its tree one command
// before - an index with a revert or a pick in it, then put back - and nothing else asks the two together. And the direct route picking one change onto a main that lacks another, pushed to an `origin` of its own objects.

use super::*;

// Would catch: a command of the tier's that real `git` refuses or answers otherwise than the described repository does.
#[test]
fn a_bisection_past_a_repair_runs_on_real_git_as_it_does_described() {
    let w = waits::based(World::real("waits-bisect-real"));
    waits::bisected_past_a_repair(&w);
}

// Would catch: a pick or a push of the direct route's that real `git` refuses, or a commit it does not carry to `origin`.
#[test]
fn the_direct_route_picks_and_pushes_on_real_git_as_it_does_described() {
    direct::reaches_main_alone(World::real("direct-alone-real"));
}

// A merge of main stopped in conflict: its repair is owed on one line of the tier's, through the tier's repair builder, so that
// at `lane-dispatch=runner` its builder starts headless; and it is not owed again while the conflict stands.
// Real `git`: the merge stops half made and is put back, and what the carry reads of it between is git's own index, marks and merge
// drivers, which the description does not hold.
#[test]
fn a_take_main_conflict_owes_its_repair_once_through_the_tier_s_builder() {
    let w = World::real("check-take-main-conflict");
    let m = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    // both sides write a.txt over its first line
    w.hand_in("a.txt");
    commit(&w.root, "a.txt", "main\n");
    git(&w.root, &["update-ref", MAIN, "HEAD"]);
    let mut seen = None;
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    let r = repairs[0]["repair"].as_str().unwrap().to_owned();
    let owed = |w: &World| -> Vec<Value> {
        of(w, "owed")
            .into_iter()
            .filter(|l| l["repair"] == r.as_str())
            .collect()
    };
    let first = owed(&w);
    assert_eq!(first.len(), 1, "{:?}", lines(&w.common));
    assert_eq!(first[0]["tier"], TIER);
    assert_eq!(first[0]["why"], "main");
    let said = first[0]["line"].as_str().unwrap();
    let named = said.contains("could not take origin/main") && said.contains("a.txt");
    assert!(named, "{said}");
    one_step(&w, &m, 0.0, 200.0, &mut seen);
    assert_eq!(owed(&w).len(), 1);
}

// The blocking changes' pick onto main lays no box main holds again. Main holds T27 mid-file; picked onto it, a filing (T26
// appended) and then the change (T27 appended after it) would merge cleanly in git and leave T27 a second time at the end. So
// `pick` goes through `land`'s `pick_copy`, as the lane does when it picks a batch again without a red change; the change's subject
// is kept.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
// Real `git`: the case is how it merges two texts of one file by their lines, which the description refuses.
#[test]
fn the_blocking_pick_lays_no_box_main_already_holds_again() {
    let dir = karo_gate_core::ci::fixtures::repo("direct-pick-box");
    let rel = "specs/open/features/484-x/tasks.md";
    let at = |text: &str| {
        commit(&dir, rel, text);
        git(&dir, &["rev-parse", "HEAD"])
    };
    let b0 = at("- [ ] T01 one\n- [ ] T02 two\n");
    let boxed = "- [ ] T27 three\n      research: rendering\n";
    let main = at(&format!("- [ ] T01 one\n{boxed}- [ ] T02 two\n"));
    git(&dir, &["checkout", "-q", "--detach", &b0]);
    let filed = "- [ ] T01 one\n- [ ] T02 two\n- [ ] T26 four\n";
    let filing = at(filed);
    let change = at(&format!("{filed}{boxed}"));
    let of = |sha: &str| crate::log::HandIn {
        feature: "484".to_owned(),
        tasks: vec!["T27".to_owned()],
        commit: sha.to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    let (f, c) = (of(&filing), of(&change));
    let tip = super::super::direct::pick(&dir, &main, &[&f, &c], &[]).head;
    let text = git(&dir, &["show", &format!("{tip}:{rel}")]);
    assert_eq!(text.matches("T27").count(), 1, "{text}");
    let subject = |s: &str| git(&dir, &["log", "-1", "--format=%s%x00%at", s]);
    assert_eq!(subject(&tip), subject(&change));
}

// Would catch: a refused sync stopping the runner, and one leaving its half in the tree.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
// Real `git`: a hook of the repository's refuses the commit, and the description runs no hook.
#[test]
fn copies_whose_commit_is_refused_leave_the_tip_as_it_stands() {
    copies::refused_by_a_hook(World::real("tier-copies-refused"));
}
