// The one pick asked directly: a conflicted pick that drops task lines of the base is resolved by the rules, and a pick whose every
// change HEAD holds already is skipped as empty. Each is `Done`, with no pick left standing.

use karo_gate_core::ci::fixtures::git;

use super::super::pick::{pick, Lines, Picked};
use super::super::Rules;
use super::{commit, trees, with_line, TASKS_MD};

// Catches a pick whose conflict is left to a hand where the rules resolve it, whether or not it drops task lines of the base. A pick
// that drops them falls to the committed pick once its copy pick fails.
#[test]
fn a_conflicted_pick_is_resolved_by_the_rules() {
    resolved_by_the_rules("pick-resolved", Lines::Dropped);
    resolved_by_the_rules("pick-resolved-kept", Lines::Kept);
}

fn resolved_by_the_rules(tag: &str, lines_of: Lines) {
    let (_dir, root, builder) = trees(tag);
    commit(&builder, "T269", &[(TASKS_MD, &with_line("T269"))]);
    commit(&root, "T270 here first", &[(TASKS_MD, &with_line("T270"))]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    let Picked::Done { kept, conflicted } = pick(&root, &sha, lines_of, Rules::Every).unwrap()
    else {
        panic!("the pick stopped")
    };
    assert_eq!(conflicted, [TASKS_MD]);
    assert!(kept.iter().any(|k| k.starts_with(TASKS_MD)), "{kept:?}");
    let tasks = std::fs::read_to_string(root.join(TASKS_MD)).unwrap();
    assert!(tasks.contains("T269") && tasks.contains("T270"), "{tasks}");
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

// Catches a pick whose every change HEAD holds being read as a refusal to start: it is skipped, with no conflict and nothing standing.
#[test]
fn a_pick_head_holds_already_is_skipped() {
    let (_dir, root, builder) = trees("pick-empty");
    commit(&builder, "code", &[("rust/same.rs", "fn same() {}\n")]);
    commit(
        &root,
        "the same code",
        &[("rust/same.rs", "fn same() {}\n")],
    );
    let head = git(&root, &["rev-parse", "HEAD"]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    let Picked::Done { kept, conflicted } = pick(&root, &sha, Lines::Kept, Rules::Every).unwrap()
    else {
        panic!("the pick stopped")
    };
    assert!(kept.is_empty() && conflicted.is_empty());
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
    assert!(!root.join(".git/CHERRY_PICK_HEAD").exists());
}

// Catches a carry that leaves a conflicted checks brief to a hand, where both sides added it and one appended to the other's stub: the
// appended side is taken, and its rule said.
#[test]
fn a_carried_checks_brief_both_sides_added_takes_the_appended_side() {
    const BRIEF: &str = "specs/open/features/451-x/briefs/c8-checks.md";
    let (_dir, root, builder) = trees("pick-brief");
    commit(&builder, "appended", &[(BRIEF, "# checks\n- a check\n")]);
    commit(&root, "the stub", &[(BRIEF, "# checks\n")]);
    let (code, out, err) = super::carried_by_every_rule(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(
        out.contains(&format!("{BRIEF} ({})", super::super::crossed::APPENDED)),
        "{out}"
    );
    assert_eq!(
        std::fs::read_to_string(root.join(BRIEF)).unwrap(),
        "# checks\n- a check\n"
    );
}
