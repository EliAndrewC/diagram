// The task the promotion's runner files when a look at how rightly new tasks are typed is due (`lane_tier`'s `snapshot/look.rs`), put
// through this crate's own refusals: the runner's own tests file it with a stand-in, which asks nothing. With it the types the
// close-out script gives its own filings, which the first look found wrong.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;
use karo_gate_measure_where::measure::filing_look::{answers, TEXT};

use super::close_out_filings::{filed, rendered_in};
use super::own_file::{put_lists, world};
use super::{landed, quick_repo};
use crate::held::one_check;
use crate::tests::env_of;

// Would catch a look refused for an answer `make task-add` has begun to ask, so that none is ever filed.
// Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
#[test]
fn a_look_the_runner_files_is_asked_for_nothing_more() {
    let (_dir, root) = world("own-file-look");
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n",
    );
    put_lists(&root);
    put(&root, "look.md", TEXT);
    landed(&root);
    let given = answers(1000);
    let env: Vec<(&str, &str)> = given.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let words = super::words(&["--form", "file", "--section", "look.md"]);
    let said = super::super::cli_kind_with(&words, &root, &given[0].1, &env_of(&env));
    assert_eq!(said.code, 0, "{}", said.stderr);
    let made = std::fs::read_dir(root.join("specs/open/standalone-tasks")).unwrap();
    let texts: Vec<String> = made
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();
    assert_eq!(texts.len(), 1);
    assert!(texts[0].contains("\nlook: filing-labels\n"), "{}", texts[0]);
}

// Would catch a code fault of a hook, the lane or a check filed as Rule text again, or with a sort its list does not have.
// Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
#[test]
fn a_code_fault_s_filing_is_typed_by_the_file_it_is_in() {
    let (_dir, root) = quick_repo("task-add-close-out-types");
    one_check("true", |_| (0, String::new()));
    let home = "specs/open/features/9001-x";
    std::fs::create_dir_all(root.join("specs/open/features")).unwrap();
    std::fs::rename(root.join("specs/open/features/9001-x"), root.join(home)).unwrap();
    task_files(&root.join(home), "- [ ] T05 the close-out\n");
    put(&root, &format!("{home}/plan.md"), "");
    put_lists(&root);
    landed(&root);
    let hook = "rust/guard/command_rules/src/guards/a.rs";
    let lane = "rust/gate/crates/lane_tier/src/a.rs";
    let check = "rust/gate/crates/checks/src/a.rs";
    for (one, two, types) in [
        (hook, lane, [" TYPE=\"Hook\" ", " TYPE=\"Lane\" "]),
        (
            check,
            "rust/guard/b.rs",
            [" TYPE=\"Check\" ", " TYPE=\"Rule text\" "],
        ),
    ] {
        let commands = rendered_in(one, two);
        for (file, kind) in [one, two].iter().zip(types) {
            let command = commands.iter().find(|c| c.contains(file)).unwrap();
            assert!(command.contains(kind), "{command}");
            let r = filed(command, &root);
            assert_eq!(r.code, 0, "{command}: {}", r.stderr);
        }
    }
}
