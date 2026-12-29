// What the real `make` lists of a quick, and what reaches a check through the real `make` and `sh`.

use super::super::{again, lines, run};
use crate::held::real_quick;
use crate::task_add::tests::quick_repo;

// `make quick` is one wrapper line, `$(MAKE) _quick` between two clock reads, and `make -n quick` lists that line before the sub-make's
// own. Taken for a check it would run every check again, write the stamp and run the check set aside; and as `make -n` runs that line for
// real, the listing would log a Phase line. Nor is the judgment of its time a check of what is written. The checks alone are listed and run.
#[test]
fn a_timed_quick_lists_its_checks_and_not_the_make_that_runs_them() {
    let (_dir, root) = quick_repo("task-add-quick-timed");
    real_quick();
    karo_gate_core::ci::fixtures::put(&root, "early.sh", "exit 0\n");
    let checks = "\t@sh early.sh\n\t@touch ruffed # python3 -m ruff check karo/\n\t@touch unread # building-maps building-programs --check\n";
    karo_gate_core::ci::fixtures::put(
        &root,
        "Makefile",
        &format!("TIMED = t0=0; $(3); rc=$$?; touch phased; exit $$rc\nquick:\n\t@$(call TIMED,quick,quick,$(MAKE) --no-print-directory _quick)\n\t$(if $(FROM_PREFLIGHT),,@touch judged)\n_quick:\n{checks}\t@printf 'clean\\n' > printed\n\t@touch stamped # state write green-local quick\n"),
    );
    let lines = lines(&root).unwrap();
    assert_eq!(
        lines,
        ["sh early.sh", "touch ruffed # python3 -m ruff check karo/"]
    );
    assert!(run(&root, &lines).is_empty());
    let ran: Vec<_> = ["ruffed", "phased", "judged", "stamped", "unread", "printed"]
        .into_iter()
        .filter(|f| root.join(f).exists())
        .collect();
    assert_eq!(ran, ["ruffed"]);
}

// Asserts WORK_COMPARED_WITH_DEVELOP.handed_in_from_staging.
// A filing's checks read what `staging` lacks, and the run without the filing asks the red ones alone: each check notes the base it was
// handed, none where there is no `staging`, and the green one runs once where the red one runs twice.
#[test]
fn a_filing_s_checks_are_handed_staging_s_base_and_its_second_run_is_the_red_ones() {
    let (_dir, root) = quick_repo("task-add-quick-base");
    real_quick();
    let git = |args: &[&str]| karo_gate_core::record::repo::git(&root, args);
    let note = |to: &str| format!("\t@echo \"$${{KARO_DELTA_BASE-unset}}\" >> {to}");
    let make = format!("quick:\n{}\n{}; false\n", note("green"), note("red"));
    karo_gate_core::ci::fixtures::put(&root, "Makefile", &make);
    let lines = lines(&root).unwrap();
    let ran = || {
        let with = run(&root, &lines);
        assert_eq!(again(&root, &lines, &with), with);
        ["green", "red"].map(|f| {
            let said = std::fs::read_to_string(root.join(f)).unwrap();
            std::fs::remove_file(root.join(f)).unwrap();
            said
        })
    };
    git(&["update-ref", "-d", "refs/heads/staging"]);
    let unset = karo_gate_core::delta_base::VAR;
    assert!(std::env::var(unset).is_err(), "{unset} stands in the run");
    assert_eq!(ran(), ["unset\n", "unset\nunset\n"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let base = git(&["rev-parse", "HEAD"]);
    let base = base.trim();
    assert_eq!(ran(), [format!("{base}\n"), format!("{base}\n{base}\n")]);
}
