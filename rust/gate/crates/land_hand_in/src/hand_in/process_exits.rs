// Which rule does this change? A hand-in whose work adds or changes an exit, a refusal or a setting that a new-layout process
// decision governs (`check process-idents`' `exits.rs` says which) is refused until the work answers for each decision: its
// history.md in the same work, naming the task, or the message's line `Rule unchanged: <IDENT> - <why>`. Unasked, most changes of a
// refusal leave the decision's files as they were, and nobody says whether they should.
//
// A lane's repair and a fix-up are asked about what their own delta changes, and an entry naming any task answers for them; a
// merge, about what neither parent holds. The lane's own lint fixes (no task, no builder: `lane_pass`) are not asked: a machine fix
// keeps what the code does.

use l7r_gate_core::delta_base::with;
use l7r_gate_process_checks::checks::process_idents::{exits_owed, finished_owed};

use super::Asked;

// A refusal for each decision the work changes and does not answer for, and for each process change that lacks what it owes (`finished.rs`).
// PROCESS: DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in
pub(super) fn refusals(asked: &Asked) -> Vec<String> {
    let mut whys = merged(asked, None);
    if asked.kind != "fixup" {
        whys.extend(with(asked.base, || {
            finished_owed(asked.tree, asked.feature, &of_tasks(asked), asked.kind)
        }));
    }
    whys
}

// The tasks handed in, a lane's repair being none.
fn of_tasks(asked: &Asked) -> Vec<String> {
    let tasks = asked.tasks.iter().filter(|t| t.starts_with(['T', 'S']));
    tasks.cloned().collect()
}

// [`refusals`] of a merge whose other parent is `tip`, where one is named.
pub(super) fn merged(asked: &Asked, tip: Option<&str>) -> Vec<String> {
    if asked.tasks.is_empty() {
        return Vec::new();
    }
    let tasks = of_tasks(asked);
    with(asked.base, || {
        exits_owed(asked.tree, tip, asked.feature, &tasks, asked.message)
    })
}

#[cfg(test)]
mod tests {
    use l7r_gate_core::ci::fixtures::put;

    use super::super::tests::pool;
    use super::{refusals, Asked};

    // Would catch a changed refusal handed in with its decision's files untouched and nothing said, a history.md entry or the
    // message's line not taken as the answer, a fix-up or a lane's repair not asked, or the lane's own lint fixes
    // asked.
    // Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
    #[test]
    fn a_changed_refusal_is_handed_in_only_with_its_decision_answered_for() {
        let (_dir, _root, tree) = pool("hand-in-process-exits");
        let own = "docs/process/NEW_RULE";
        put(
            &tree,
            &format!("{own}/CLAUDE.md"),
            "The rule.\n\n- `bites`: it bites.\n",
        );
        put(&tree, &format!("{own}/why.md"), "Why.\n");
        let code = format!(
            "// {}: NEW_RULE.bites\nfn f() {{\n    refuse(1);\n}}\n",
            "PROCESS"
        );
        put(&tree, "rust/gate/new.rs", &code);
        let ask = |tasks: &[&str], message: &str, kind: &str| {
            let tasks: Vec<String> = tasks.iter().map(|t| (*t).to_owned()).collect();
            refusals(&Asked {
                tree: &tree,
                base: "HEAD",
                feature: "901",
                tasks: &tasks,
                note: "the work",
                message,
                kind,
                staged: true,
            })
        };
        let why = ask(&["T01"], "the work", "fix").concat();
        assert!(why.contains("rust/gate/new.rs:3 (`f`)"), "{why}");
        assert!(why.contains("a history.md entry naming 901 T01"), "{why}");
        let none: Vec<String> = Vec::new();
        assert_eq!(ask(&["r12"], "the work", "fixup").len(), 1);
        assert_eq!(ask(&[], "the work", "fixup"), none);
        let said = "the work\n\nRule unchanged: NEW_RULE - its message reworded alone";
        assert_eq!(ask(&["T01"], said, "fix"), none);
        put(&tree, &format!("{own}/history.md"), "## A bite (901 T01)\n");
        assert_eq!(ask(&["T01"], "the work", "fix"), none);
        assert_eq!(ask(&["r12"], "the work", "fixup"), none);
    }
}
