// The plan review's two asks outlive their call as a check does: each builds the tree's `l7r-gate` before it answers, and a call cut in
// that build would leave nothing carrying it on.

use super::{built, cut, first, put, shell, start_of, World, SIGTERM};

const DECIDE: &str = "make decide F=497 T=T64";

// A tree whose `decide` and `plan-delta` say they were asked, wait for the gate, and end green.
fn planned(tag: &str) -> World {
    let w = built(tag);
    let base = w.base.display();
    let stands = l7r_base::poll::stands(&w.base);
    let recipe = format!(
        "decide plan-delta:\n\t@echo $@ >> {base}/count; echo $@ asked; until [ -e {base}/gate ] || ! {stands}; do sleep 0.05; done; echo $@ ended\n"
    );
    put(&w.tree.join("Makefile"), &recipe);
    w
}

// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_cut_decide_goes_on_and_the_same_words_follow_it_then_read_its_answer() {
    let w = planned("last-run-decide");
    let mut call = start_of(&w, &format!("timeout 170 {DECIDE}"), "30");
    assert_eq!(first(&mut call), "decide asked\n");
    let said = cut(call, SIGTERM);
    assert!(said.contains("its check goes on"), "{said}");
    put(&w.base.join("gate"), "");
    let (text, runs) = shell(&w, &format!("timeout 60 {DECIDE}; echo $?"));
    assert!(text.ends_with("decide ended\n0") && runs == 1, "{text}");
    // the same words on the same plan: the kept answer, nothing run
    assert_eq!(shell(&w, DECIDE).1, 1);
    // the plan edited: asked anew
    put(&w.tree.join("specs/497-x/plan.md"), "### T64\n");
    assert_eq!(shell(&w, DECIDE).1, 2);
    // the escape it reads from the environment is another ask
    let escaped = format!("DEFER_FORM_OK='a reason given' {DECIDE}");
    assert_eq!(shell(&w, &escaped).1, 3);
    assert_eq!(shell(&w, &escaped).1, 3);
    // plan-delta the same way
    assert_eq!(shell(&w, "make plan-delta F=497").1, 4);
    let (text, runs) = shell(&w, "make plan-delta F=497");
    assert_eq!(
        (text.as_str(), runs),
        ("plan-delta asked\nplan-delta ended", 4)
    );
}

// `make process-refs` builds its tree's tool first, which can outlast its call. Catches one that dies with its call, and one whose own
// write under docs/ leaves the next ask an older answer.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_cut_process_refs_goes_on_and_is_asked_once_more_for_what_it_wrote() {
    let w = built("last-run-refs");
    let base = w.base.display();
    let stands = l7r_base::poll::stands(&w.base);
    let recipe = format!(
        "process-refs:\n\t@echo ran >> {base}/count; echo asked; until [ -e {base}/gate ] || ! {stands}; do sleep 0.05; done; mkdir -p docs/process/X; echo '{{}}' > docs/process/X/refs.json; echo wrote\n"
    );
    put(&w.tree.join("Makefile"), &recipe);
    let refs = "timeout 170 make process-refs IDENT=X";
    let mut call = start_of(&w, refs, "30");
    assert_eq!(first(&mut call), "asked\n");
    assert!(cut(call, SIGTERM).contains("its check goes on"));
    put(&w.base.join("gate"), "");
    let (text, runs) = shell(&w, refs);
    assert!(text.ends_with("wrote") && runs == 2, "{runs}: {text}");
    // nothing moved since: the kept answer
    assert_eq!(shell(&w, refs).1, 2);
}
