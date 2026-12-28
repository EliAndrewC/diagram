// Where the record of each escape is kept that the reading file does not record under the token's own rule.

// Where a place's record is kept.
#[derive(Clone, Copy)]
pub(super) enum Kept {
    // In the file itself, on the line holding these words.
    Here(&'static str),
    // In another file, on the line holding these words.
    At(&'static str, &'static str),
    // No record is owed there, and why.
    NoneOwed(&'static str),
}

use Kept::{At, Here, NoneOwed};

// The files that ask two words of a text that is no escape's reason, each with what it is.
pub(super) const OTHER_FLOORS: &[(&str, &str)] = &[
    (
        "rust/gate/crates/downloads/src/record/access_tags.rs",
        "what a source's recorded state rests on",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/gm_review.rs",
        "an accepted finding's reason and the GM's own words, both in a record",
    ),
    (
        "rust/gate/crates/reviews/src/reviews/gm_review/questions.rs",
        "the words of a question's record",
    ),
];

// Names of the same shape that let nothing through, each with its reason.
pub(super) const NOT_ESCAPES: &[(&str, &str)] = &[
    ("FOO_OK", "a seeded name of the close-out's dry run"),
    ("KWARG_OK", "a pattern of the Python reader's"),
    (
        "L7R_GATE_STALE_OK",
        "a launcher's setting: run the gate binary there is",
    ),
    ("NOT_OK", "the words of a red test run"),
    (
        "OWED_OK",
        "read no more: a message that carries it is told so",
    ),
    (
        "REVIEW_ROUNDS_OK",
        "retired: read of old transcripts alone, for the event log",
    ),
    ("SAID_OK", "a pattern for what a suite prints"),
    ("STALE_OK", "short for L7R_GATE_STALE_OK in a recipe's note"),
    (
        "UNFILED_OK",
        "read no more: a message that carries it is told so",
    ),
    ("X_OK", "Python's test for an executable file"),
];

const ASKS: &str = "rust/gate/crates/task_add/src/task_add/asks.rs";
const BUILDERS_MK: &str = "scripts/make/builders.mk";
const CONFINE: &str = "rust/guard/builders/src/guards/builder_confine_hooks.rs";
// The words on the line where the builders' confinement records any of its escapes, its rule handed in.
const CONFINE_RECORD: &str = "why, passed";
const HANDLE: &str = "rust/guard/shared/check_rounds/src/checks/handle.rs";
const MAKE_ONLY: &str = "rust/guard/command_rules/src/guards/make_only_hooks.rs";
const PROMISE: &str = "rust/guard/questions/src/guards/escalation_hooks/promise.rs";
const ROUNDS: &str = "rust/guard/session/src/guards/review_round_hooks.rs";
const STOP: &str = "rust/guard/builders/src/guards/builder_stop_hooks.rs";
const TASK_START: &str = "rust/gate/crates/task_tick/src/task_start.rs";
const TASKS_MK: &str = "scripts/make/tasks.mk";
const TREE_ENV: &str = "rust/gate/crates/task_tree/src/builder_tree/env.rs";
// The words on the line where the promise rules, one function of them all, record an escape under the token's own name.
const BY_TOKEN: &str = "why, token";

// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
// Each place that does not record its token under the token's own rule: the token, the file that reads it, and where the record is.
pub(super) const PLACES: &[super::Row] = &[
    // a guard that records under a rule of another name
    (
        "AGENT_PREFIX_OK",
        "rust/guard/session/src/guards/agent_prefix_hooks.rs",
        Here("\"escape\""),
    ),
    (
        "BY_HAND_OK",
        "rust/guard/questions/src/guards/wake_calls_hooks/by_hand.rs",
        At(
            "rust/guard/questions/src/guards/wake_calls_hooks.rs",
            "\"by-hand\"",
        ),
    ),
    (
        "DOWNLOAD_COPY_OK",
        "rust/guard/tree_rules/src/guards/download_copy_hooks.rs",
        Here("\"gm-authorized\""),
    ),
    (
        "FILING_WAITS_OK",
        "rust/guard/questions/src/guards/escalation_hooks/owed/filing.rs",
        Here("why, TOKEN"),
    ),
    (
        "GP_OK",
        "rust/guard/session/src/guards/workflow_hooks.rs",
        Here("\"escape\""),
    ),
    (
        "OWN_BUILD_OK",
        "rust/guard/command_rules/src/guards/make_only_hooks/own_build.rs",
        At(MAKE_ONLY, "\"own-build\""),
    ),
    (
        "PHASE_SOURCE_OK",
        "rust/guard/run_state/src/guards/phase_source_hooks.rs",
        Here("phase"),
    ),
    (
        "README_OK",
        "rust/guard/command_rules/src/guards/readme_hooks.rs",
        Here("\"gm-authorized\""),
    ),
    (
        "RESEARCH_OK",
        "rust/guard/tree_rules/src/guards/research_switch_hooks.rs",
        Here("held"),
    ),
    (
        "RESERVE_OK",
        "rust/guard/run_state/src/guards/new_file_hooks.rs",
        Here("\"unreserved\""),
    ),
    (
        "SPEC_COMMIT_OK",
        "rust/guard/tree_rules/src/guards/spec_commit_hooks.rs",
        Here("why, TOKEN"),
    ),
    (
        "SPEC_CYCLE_OK",
        "rust/guard/builders/src/guards/pool_idle_hooks/amending.rs",
        Here("\"spec-cycle-twice-ok\""),
    ),
    (
        "SWEEP_OK",
        "rust/guard/tree_rules/src/guards/spec_commit_hooks/swept.rs",
        Here("why, TOKEN"),
    ),
    (
        "TIER_CYCLE_OK",
        "rust/guard/builders/src/guards/pool_idle_hooks/twice.rs",
        Here("\"tier-cycle-twice-ok\""),
    ),
    // a guard whose record one line of its writes for several tokens, or another of its files writes
    ("ARBITER_OK", HANDLE, Here("&token.to_lowercase()")),
    ("BATCH_OK", HANDLE, Here("&token.to_lowercase()")),
    ("FREEZE_OK", HANDLE, Here("&token.to_lowercase()")),
    ("ARBITER_OK", ROUNDS, Here("\"plan-round-cap\"")),
    ("STALE_TERMS_OK", ROUNDS, Here("unheld named{note}")),
    (
        "BACKGROUND_STOP_OK",
        "rust/guard/builders/src/guards/builder_stop_hooks/background.rs",
        At(STOP, "rule"),
    ),
    ("STOP_OK", STOP, Here("rule")),
    (
        "COVERAGE_ASK_OK",
        "rust/guard/session/src/guards/builder_brief_hooks/coverage.rs",
        At(
            "rust/guard/session/src/guards/builder_brief_hooks.rs",
            "\"coverage-ask-ok\"",
        ),
    ),
    (
        "DEFER_OK",
        "rust/guard/questions/src/guards/escalation_hooks/promise/defer.rs",
        At(PROMISE, BY_TOKEN),
    ),
    (
        "ESTIMATE_OK",
        "rust/guard/questions/src/guards/escalation_hooks/promise/estimate.rs",
        At(PROMISE, BY_TOKEN),
    ),
    (
        "LANDING_OK",
        "rust/guard/questions/src/guards/escalation_hooks/promise/landing.rs",
        At(PROMISE, BY_TOKEN),
    ),
    ("PROMISE_OK", PROMISE, Here(BY_TOKEN)),
    (
        "UNDERWAY_OK",
        "rust/guard/questions/src/guards/escalation_hooks/promise/underway.rs",
        At(PROMISE, BY_TOKEN),
    ),
    (
        "FOREGROUND_OK",
        "rust/guard/command_rules/src/guards/static_runs_hooks/order.rs",
        At(
            "rust/guard/command_rules/src/guards/static_runs_hooks.rs",
            "\"foreground-ok\"",
        ),
    ),
    (
        "LANE_WAIT_OK",
        "rust/guard/builders/src/guards/pool_idle_hooks/lane.rs",
        At(
            "rust/guard/builders/src/guards/pool_idle_hooks.rs",
            "why, LANE_TOKEN",
        ),
    ),
    (
        "MAIN_PUSH_OK",
        "rust/guard/tree_rules/src/guards/no_branch_hooks/main_push.rs",
        At(
            "rust/guard/tree_rules/src/guards/no_branch_hooks.rs",
            "\"main-push-ok\"",
        ),
    ),
    (
        "NO_BRANCH_REWIND_OK",
        "rust/guard/tree_rules/src/guards/no_branch_hooks/descent.rs",
        At(
            "rust/guard/tree_rules/src/guards/no_branch_hooks.rs",
            "\"no-branch-rewind-ok\"",
        ),
    ),
    (
        "PLAN_READ_OK",
        "rust/guard/builders/src/guards/builder_confine_hooks/plan.rs",
        At(CONFINE, "\"plan-read-ok\""),
    ),
    (
        "REVIEW_SLEEP_OK",
        "rust/guard/builders/src/guards/builder_confine_hooks/sleep.rs",
        At(CONFINE, CONFINE_RECORD),
    ),
    (
        "TRIAL_OK",
        "rust/guard/builders/src/guards/builder_confine_hooks/trial.rs",
        At(CONFINE, CONFINE_RECORD),
    ),
    (
        "WAKE_OK",
        "rust/guard/session/src/guards/foreground_hooks/kept.rs",
        At(
            "rust/guard/session/src/guards/foreground_hooks.rs",
            "\"wake-ok\"",
        ),
    ),
    (
        "README_OK",
        "rust/guard/command_rules/src/guards/readme_hooks/after.rs",
        At(
            "rust/guard/command_rules/src/guards/readme_hooks.rs",
            "\"gm-authorized\"",
        ),
    ),
    (
        "WHOLE_READ_OK",
        "rust/guard/builders/src/guards/builder_confine_hooks/whole.rs",
        At(CONFINE, "\"whole-read-ok\""),
    ),
    (
        "SPLIT_OK",
        "rust/guard/command_rules/src/guards/context_cap_hooks/split.rs",
        At(
            "rust/guard/command_rules/src/guards/context_cap_hooks.rs",
            "\"split-ok\"",
        ),
    ),
    // a guard's file that names the token and lets nothing through on it
    (
        "GATE_OK",
        MAKE_ONLY,
        NoneOwed("a command that spells it as a make variable is told how to write it"),
    ),
    (
        "GATE_OK",
        "rust/guard/shared/base/src/make.rs",
        NoneOwed("asks only whether a command needs its words read"),
    ),
    (
        "POLL_OK",
        "rust/guard/shared/base/src/wait.rs",
        NoneOwed("reads the reason for the guard that records it"),
    ),
    (
        "SCHED_OK",
        "rust/guard/shared/queue/src/sched_escape.rs",
        NoneOwed("reads whether the start's reason names what it passes; the start records it"),
    ),
    // the gate's tools
    (
        "FREEZE_OK",
        "rust/gate/crates/record/src/record/apply_edits/frozen.rs",
        At(
            "rust/guard/shared/check_rounds/src/checks/handle/verb.rs",
            "\"escaped\", reason",
        ),
    ),
    (
        "STALE_TERMS_OK",
        "rust/gate/crates/lane_dispatch/src/spec_cycle.rs",
        At(ROUNDS, "unheld named{note}"),
    ),
    (
        "AUDIT_ENTRY_OK",
        "rust/gate/crates/checks/src/checks/audit_register.rs",
        Here("reason, json!"),
    ),
    (
        "BENEFIT_OK",
        "rust/gate/crates/task_add/src/task_add.rs",
        Here("\"BENEFIT_OK\""),
    ),
    (
        "BENEFIT_OK",
        ASKS,
        At(
            "rust/gate/crates/task_add/src/task_add.rs",
            "\"BENEFIT_OK\"",
        ),
    ),
    (
        "DUPLICATE_OK",
        "rust/gate/crates/task_add/src/task_add/carried.rs",
        Here("\"DUPLICATE_OK\""),
    ),
    (
        "DUPLICATE_OK",
        ASKS,
        At(
            "rust/gate/crates/task_add/src/task_add/carried.rs",
            "\"DUPLICATE_OK\"",
        ),
    ),
    (
        "QUICK_OK",
        "rust/gate/crates/task_add/src/task_add.rs",
        At(
            "rust/gate/crates/task_add/src/task_add/checked.rs",
            "\"quick-ok\"",
        ),
    ),
    (
        "QUICK_OK",
        ASKS,
        At(
            "rust/gate/crates/task_add/src/task_add/checked.rs",
            "\"quick-ok\"",
        ),
    ),
    (
        "TRIVIAL_TASK_OK",
        "rust/gate/crates/task_add/src/task_add/trivial.rs",
        Here("escape, ESCAPE"),
    ),
    (
        "KEY_CAP_OK",
        "rust/gate/crates/record/src/record/reserve.rs",
        Here("\"key-cap\""),
    ),
    (
        "WRITE_CAP_OK",
        "rust/gate/crates/pages/src/runner.rs",
        Here("\"write-cap\""),
    ),
    (
        "LEDGER_ROWS_OK",
        "rust/gate/crates/land_filing/src/file_staged.rs",
        At(
            "rust/gate/crates/land_filing/src/file_staged/own_passes.rs",
            "\"ledger-rows-ok\"",
        ),
    ),
    ("PERF_LATER_OK", TASK_START, Here("\"sched-ok\"")),
    (
        "FILE_SIZE_OK",
        "rust/gate/crates/checks/src/checks/file_scale.rs",
        NoneOwed("the reason stands in the long file itself, which git keeps"),
    ),
    (
        "GUARD_EDIT_OK",
        "rust/gate/crates/task_brief/src/builder_done.rs",
        NoneOwed("writes the reason into the commit's own message, which git keeps"),
    ),
    (
        "SCHED_OK",
        "rust/gate/crates/measure_lane/src/measure/pool_count.rs",
        NoneOwed("counts past starts"),
    ),
    (
        "STOP_OK",
        "rust/gate/crates/wait_reply/src/wait_reply/close_out_dry.rs",
        NoneOwed("reads a guard's refusal in a dry run"),
    ),
    // a tool whose recipe or launching script records the escape before it runs
    (
        "ARBITER_OK",
        "rust/gate/crates/land_run/src/lib.rs",
        At("scripts/make/gate.mk", "$(LOGESCAPE) ARBITER_OK"),
    ),
    (
        "BUILT_OK",
        TREE_ENV,
        At(BUILDERS_MK, "$(LOGESCAPE) BUILT_OK"),
    ),
    (
        "HOLDER_OK",
        TREE_ENV,
        At(BUILDERS_MK, "$(LOGESCAPE) HOLDER_OK"),
    ),
    (
        "REPAIR_HAND_OK",
        TREE_ENV,
        At(BUILDERS_MK, "$(LOGESCAPE) REPAIR_HAND_OK"),
    ),
    (
        "SCHED_OK",
        TREE_ENV,
        At(BUILDERS_MK, "$(LOGESCAPE) SCHED_OK"),
    ),
    (
        "SIZING_OK",
        "rust/gate/crates/task_brief/src/builder_brief.rs",
        At(BUILDERS_MK, "$(LOGESCAPE) SIZING_OK"),
    ),
    (
        "RELEASE_OK",
        TREE_ENV,
        At("scripts/make/trees.mk", "$(LOGESCAPE) RELEASE_OK"),
    ),
    ("HOLD_OK", TASK_START, At(TASKS_MK, "$(LOGESCAPE) HOLD_OK")),
    (
        "SET_DOWN_OK",
        "rust/gate/crates/task_tick/src/set_down.rs",
        At(TASKS_MK, "$(LOGESCAPE) SET_DOWN_OK"),
    ),
    (
        "CHECK_ORDER_OK",
        "rust/gate/crates/bundle/src/record/bundle/modal.rs",
        At("scripts/make/reviews.mk", "$(LOGESCAPE) CHECK_ORDER_OK"),
    ),
    (
        "NOT_OWED_OK",
        "rust/gate/crates/bundle/src/record/bundle/owed.rs",
        At("scripts/make/reviews.mk", "$(LOGESCAPE) NOT_OWED_OK"),
    ),
    (
        "CLOSE_OK",
        "rust/gate/crates/land_run/src/cheap.rs",
        At("scripts/sync-with-main.sh", "close-ok"),
    ),
    (
        "PLAN_REVIEW_OK",
        "rust/gate/crates/task_tick/src/tick/refusal.rs",
        At("rust/gate/crates/plan/src/plan.rs", "\"plan-review-ok\""),
    ),
    // a recipe or script that hands the token on to the tool that records it, or runs beside the guard that does
    (
        "FILING_WAITS_OK",
        "scripts/make/gm.mk",
        At(
            "rust/guard/questions/src/guards/escalation_hooks/owed/filing.rs",
            "why, TOKEN",
        ),
    ),
    (
        "LAST_RUN_OK",
        "scripts/make/builder-checks.mk",
        At(
            "rust/guard/builders/src/guards/last_run_hooks.rs",
            "\"last-run-ok\"",
        ),
    ),
    (
        "LEDGER_ROWS_OK",
        "scripts/land-tooling.sh",
        At("scripts/sync-with-main.sh", "ledger-rows-ok"),
    ),
    (
        "OWN_BUILD_OK",
        "scripts/gates/l7r-gate.sh",
        At(MAKE_ONLY, "\"own-build\""),
    ),
    (
        "OWN_BUILD_OK",
        "scripts/hooks/l7r-guard.sh",
        At(MAKE_ONLY, "\"own-build\""),
    ),
    (
        "OWN_BUILD_OK",
        "scripts/hooks/lib/suite-build.sh",
        At(MAKE_ONLY, "\"own-build\""),
    ),
    (
        "OWN_BUILD_OK",
        "scripts/hooks/lib/tool-source.sh",
        At(MAKE_ONLY, "\"own-build\""),
    ),
    (
        "PLAN_REVIEW_OK",
        TASKS_MK,
        At("rust/gate/crates/plan/src/plan.rs", "\"plan-review-ok\""),
    ),
    (
        "RERUN_OK",
        "scripts/make/record.mk",
        At(
            "rust/gate/crates/record/src/record/apply_edits/rerun.rs",
            "\"apply-edits\"",
        ),
    ),
    (
        "REVIEW_TREE_OK",
        "scripts/make/gate.mk",
        At("scripts/gates/review-tree.sh", "log bypass review-tree"),
    ),
    ("SCHED_OK", TASKS_MK, At(TASK_START, "\"sched-ok\"")),
    // a script that records under the token's name spelled otherwise
    (
        "ENTRY_DRIFT_OK",
        "scripts/gates/entry-gate.sh",
        Here("guard_log entry-gate escaped"),
    ),
    (
        "RECORD_CHECKS_OK",
        "scripts/gates/entry-gate.sh",
        Here("guard_log entry-gate escaped"),
    ),
    (
        "REVIEW_TREE_OK",
        "scripts/gates/review-tree.sh",
        Here("log bypass review-tree"),
    ),
];
