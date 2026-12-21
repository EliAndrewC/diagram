// What things cost (feature 449 T75, the second slice of `scripts/measure/`, `ask:449-T068-scope`): the recorded figures re-run, the time
// ratchets and what a gate run costs. `probe`, which set each seed's verdict beside HEAD's, was removed by T230: no seed is let fail
// now (`make seeds` refuses any), so worse than HEAD is any failure, which `make cohort` names.

use std::path::Path;

pub mod audit;
pub mod docs_audit;
pub mod gatecost;
pub mod maps_moved;
pub mod push_check_times;
pub mod runstats;
pub mod spec;
pub mod tier_findings;
pub mod work_budget_review;

// The lane's and the pool's reports, and the sessions' and the reviews' (494 T35), each a crate of its own, named here for the same.
pub use l7r_gate_measure_lane::measure::{
    census, check_changes, cover_builds, crate_split, fixup_builders, fixup_prewarm, fixup_reruns,
    holders, pool_count, slot_tell, tier_counts, tool_builds, tree_idle,
};
pub use l7r_gate_measure_session::measure::{
    event_log, fix_yield, fresh_tally, guard_log, handover, hook_output, pre_review, reads,
    review_yield, stepback_bundle, tool_yield, turn_time, wave_report,
};
// The time half (477 T703): task and gate time, its events and reports, and the sampler, a crate of their own (`l7r_gate_measure_time`)
// so neither half's test build passes 1 GB of rustc memory; named here so `measure::task_time` and its kin read as before.
pub use l7r_gate_measure_time::measure::{
    events, feature_report, figures, lean, prompt_head, regressions, sampler, spent, task_phases,
    task_time, usage_log, where_time,
};
pub use l7r_gate_tree::measure::*;
pub use l7r_gate_trials::measure::popup_rounds;
pub use l7r_gate_trials::measure::*;

// `l7r-gate measure ...`.
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    let rest = args.get(1..).unwrap_or(&[]);
    match args.first().map(String::as_str) {
        Some("figures") => figures::cli(rest, root),
        Some("gatecost") => gatecost::cli(rest, root),
        Some("ratchet") => ratchet::cli(rest, root),
        Some("runstats") => runstats::cli(rest),
        Some("sampler") => sampler::cli(rest, root),
        // a live census of the compiler processes, ended at its window (461 T210, 461 T162's script)
        Some("census") => census::cli(rest),
        Some("guard-log") => guard_log::cli(rest, &home()),
        Some("review-yield") => review_yield::cli(rest, root),
        // the tier review's findings by class (464 T06)
        Some("tier-findings") => tier_findings::cli(rest, root),
        Some("wave-report") => wave_report::cli(rest, &home()),
        Some("subagent-cache") => subagent_cache::cli(rest, &home(), &a_week_ago()),
        Some("fresh-tally") => fresh_tally::cli(rest, root),
        Some("maps-moved") => maps_moved::cli(rest, root),
        Some("popup-rounds") => popup_rounds::cli(rest),
        Some("work-budget") => work_budget::cli(rest, root),
        // the push's ratchet on it (feature 443 FR-006; 449 T224)
        Some("work-budget-review") => work_budget_review::cli(rest, root),
        Some("push-check-times") => push_check_times::cli(rest, root, root),
        Some("depiction-replay") => depiction_replay::cli(rest, root),
        Some("model-trial") => model_trial::cli(rest, &model_trial::live(&home(), root)),
        // the measure chain (feature 449 T119): the review passes are costed from the process's own directory and `$HOME`, as the
        // Python's `l7r-gate reviews ledger-passes` run read them
        Some("feature-report") => feature_report::cli(
            rest,
            &l7r_gate_reviews::reviews::ledger_passes::Env::of_process(),
        ),
        Some("task-time") => task_time::cli(rest, &home().join(".claude/projects"), tool_yield::now()),
        // two windows of it side by side (461 T210)
        Some("compare") => task_time::compare::cli(rest, &home().join(".claude/projects"), tool_yield::now()),
        // the tiers' counts under both settings (feature 464 T04, FR-012)
        Some("tier-counts") => tier_counts::cli(rest, root, &home().join(".claude/projects"), tool_yield::now()),
        // the coordinator's handover, the state a fresh session restarts from (470 T59)
        Some("handover") => handover::cli(rest, now_secs()),
        Some("task-progress") => task_time::progress::cli(rest, &home().join(".claude/projects"), tool_yield::now()),
        Some("where-time") => where_time::cli(rest, &home().join(".claude/projects")),
        Some("event-log") => event_log::cli(rest, &mut std::io::stdin()),
        // T83's fourth slice (feature 449 T120): the step-back bundle and the yield reports, the step-back reading the reviews crate in
        // process where `stepback_bundle.py` reached it through `reviews_door.py`
        Some("step-back") => stepback_bundle::cli(
            rest,
            &stepback_bundle::Env {
                home: home(),
                now: tool_yield::now(),
                base: l7r_base::env::Rooted::process("."),
            },
        ),
        Some("fix-yield") => fix_yield::cli(rest, &home()),
        Some("tool-yield") => tool_yield::cli(rest, root, &home()),
        Some("turn-time") => turn_time::cli(rest),
        // a pass's spent tokens, its transcripts folded by message id (477 T165, first built as 484 T09; 484 T01's spent.sh)
        Some("spent") => spent::cli(rest),
        // a transcript's task head past the workflow harness's frame, the close-out's figures step's (495 T51)
        Some("prompt-head") => prompt_head::cli(rest),
        // the usage log's lines for the tasks that have none, from the transcripts that still stand (494 T87)
        Some("usage-fill") => usage_log::after::cli(rest, &l7r_base::env::var, now_secs()),
        // what the tasks done on develop took and what used the week, from that log (494 T84)
        Some("task-time-turns-and-tokens") => usage_log::report::cli(rest, now_secs()),
        // the builder pre-review trial's five figures (477 T296, 477 T289's baseline.sh)
        Some("pre-review") => pre_review::cli(rest, root, &home().join(".claude/projects"), tool_yield::now()),
        // the per-file docs audit, every docs/ path kept or deleted by its live citations (484 T30, 484 T29's t29-audit.sh)
        Some("docs-audit") => docs_audit::cli(rest, root),
        // the bytes builders' tool calls return from named files (472 T24, the third copy of a scratch analysis)
        Some("reads") => reads::cli(rest, &home()),
        // the trees held against the builder count, replayed from the pool's log (470 T67, 470 T66's replay)
        Some("pool-count") => pool_count::cli(rest, tool_yield::now()),
        // staging's changes per correctness snapshot by kind and the tier minutes each cost (477 T620, 477 T616's count.py)
        Some("check-changes") => check_changes::cli(rest, tool_yield::now()),
        // a crate split's compile peaks and what a commit compiles (497 T26, 494 T16's, T40's and T41's scripts)
        Some("crate-split") => crate_split::cli(rest),
        // each build-slot holder kind's memory over its base, from the event logs and the sampler (470 T50, 470 T45's holders.py)
        Some("holders") => holders::cli(rest, tool_yield::now()),
        // each builder tree's busy and idle minutes, the idle classed by what the session was doing (472 T16, 472 T04's tree-idle.py)
        Some("tree-idle") => tree_idle::cli(rest),
        // the builder trees' tool builds, rows D and E, the kept-build runs and why each leftover built (499 T79, 497 T17's three scripts)
        Some("tool-builds") => tool_builds::cli(rest, root, &home(), tool_yield::now()),
        // the slot telling of one-crate builds and checks, joined and replayed from the reflogs (499 T46, 497 T51's tell.py, T46's why.py)
        Some("slot-tell") => slot_tell::cli(rest, tool_yield::now()),
        // a transcript's hook-output firings and bytes per window (468 T133, 468 T116's replay.py)
        Some("hook-output") => hook_output::cli(rest),
        // the workspace coverage builds of a window, with its peak memory and kills (470 T73, 470 T51's script)
        Some("cover-builds") => cover_builds::cli(rest, tool_yield::now()),
        // the partial re-run's table, a batch with a fix-up at a time (468 T251, 468 T223's method)
        Some("fixup-reruns") => fixup_reruns::cli(rest, root, tool_yield::now()),
        // a fix-up builder's minutes by make target, its steps, rest, kills and repeats (468 T264, 468 T252's method)
        Some("fixup-builders") => fixup_builders::cli(rest, root, &home(), tool_yield::now()),
        // a fix-up's pre-warm against its builder's coverage runs (468 T277, 468 T235's and T257's hand reading)
        Some("fixup-prewarm") => fixup_prewarm::cli(rest, tool_yield::now()),
        // the past features' measurement scripts that still run (feature 449 T139, `ask:449-phase3-remainder` Q4), from the tree's
        // top and the working directory, as each script read one or the other
        Some("spec") => spec::cli(rest, root, &std::env::current_dir().unwrap_or_default()),
        // three of `make audit`'s sections (feature 449 T121, `ask:449-T83-scope`), from the recipe's own working directory
        Some("audit") => audit::cli(
            rest,
            &std::env::current_dir().unwrap_or_default(),
            &audit::guard_dir(std::env::var("GUARD_LOG_DIR").ok().as_deref(), &home()),
        ),
        _ => reply(
            String::new(),
            "usage: l7r-gate measure figures | gatecost | ratchet | runstats | sampler | census | guard-log | review-yield | tier-findings | wave-report | subagent-cache | fresh-tally | maps-moved | popup-rounds | work-budget | push-check-times | model-trial | depiction-replay | feature-report | task-time | task-time-turns-and-tokens | compare | tier-counts | handover | where-time | event-log | step-back | fix-yield | tool-yield | turn-time | spent | prompt-head | usage-fill | pre-review | docs-audit | reads | pool-count | check-changes | crate-split | holders | tree-idle | tool-builds | slot-tell | hook-output | cover-builds | fixup-reruns | fixup-builders | fixup-prewarm | audit | spec\n"
                .to_owned(),
            2,
        ),
    }
}

// Seconds since the epoch, now.
fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

// The date seven days before today, as `YYYY-MM-DD`: the default window of the subagent report.
fn a_week_ago() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, m, d, ..) = l7r_base::log::civil(now.saturating_sub(7 * 86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::{cli, json_files, median};

    #[test]
    fn the_door_says_how_to_use_it_and_the_helpers_hold() {
        let dir = crate::checks::scratch("measure");
        assert_eq!(cli(&["nonsense".to_owned()], &dir).code, 2);
        assert_eq!(cli(&[], &dir).code, 2);
        assert_eq!(cli(&["audit".to_owned()], &dir).code, 2);
        std::fs::create_dir_all(dir.join("a")).unwrap();
        std::fs::write(dir.join("a/x.json"), "{}").unwrap();
        std::fs::write(dir.join("y.txt"), "").unwrap();
        assert_eq!(json_files(&dir).len(), 1);
        assert!((median(&mut [3.0, 1.0, 2.0]) - 2.0).abs() < f64::EPSILON);
        assert!((median(&mut [4.0, 1.0]) - 2.5).abs() < f64::EPSILON);
        let there = dir.display().to_string();
        let ask = |words: &[&str]| {
            cli(
                &words.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
                &dir,
            )
            .code
        };
        assert_eq!(ask(&["runstats"]), 2);
        assert_eq!(ask(&["sampler", "status"]), 2);
        assert_eq!(ask(&["guard-log", "--dir", &there]), 0);
        assert_eq!(ask(&["review-yield"]), 0);
        assert_eq!(ask(&["wave-report", "--root", &there]), 1);
        assert_eq!(ask(&["subagent-cache", "--root", &there]), 0);
        assert_eq!(ask(&["fresh-tally", "--log", &there]), 0);
        assert_eq!(ask(&["feature-report"]), 2);
        assert_eq!(ask(&["where-time"]), 2);
        assert_eq!(ask(&["task-progress", "--nope"]), 2);
        assert_eq!(ask(&["event-log"]), 2);
        assert_eq!(ask(&["step-back"]), 2);
        assert_eq!(ask(&["fix-yield"]), 2);
        // the pre-review trial's figures (477 T296): a directory with no lane log is said, not the usage
        assert_eq!(ask(&["pre-review", "--common", &there]), 1);
        assert_eq!(ask(&["usage-fill"]), 2);
        assert_eq!(ask(&["tool-yield", "--kind", "x"]), 2);
        assert_eq!(ask(&["turn-time"]), 2);
        assert_eq!(ask(&["tier-counts", "--nope"]), 2);
        assert_eq!(ask(&["compare"]), 2);
        assert_eq!(ask(&["census"]), 2);
        assert_eq!(ask(&["reads"]), 2);
        assert_eq!(ask(&["pool-count"]), 2);
        assert_eq!(ask(&["check-changes"]), 2);
        assert_eq!(ask(&["crate-split"]), 2);
        assert_eq!(ask(&["slot-tell", "--common", &there]), 2);
        assert_eq!(ask(&["hook-output"]), 2);
        assert_eq!(ask(&["cover-builds"]), 2);
        assert_eq!(ask(&["handover"]), 2);
        std::fs::write(dir.join("lane.jsonl"), "").unwrap();
        assert_eq!(ask(&["fixup-reruns", "--lane", &there]), 0);
        assert_eq!(ask(&["fixup-builders", "--common", &there]), 2);
        assert_eq!(ask(&["fixup-prewarm", "--common", &there]), 2);
    }

    #[test]
    fn docs_audit_is_a_door_of_its_own() {
        let dir = crate::checks::scratch("measure-docs-audit-door");
        let git = |args: &[&str]| {
            let done = std::process::Command::new("git")
                .arg("-C")
                .arg(&*dir)
                .args(args)
                .output()
                .unwrap();
            let (ok, said) = (
                done.status.success(),
                String::from_utf8_lossy(&done.stderr).into_owned(),
            );
            assert!(ok, "{said}");
        };
        git(&["init", "-q"]);
        std::fs::create_dir_all(dir.join("docs")).unwrap();
        std::fs::write(dir.join("docs/a.md"), "x\n").unwrap();
        git(&["add", "-A"]);
        let reply = cli(&["docs-audit".to_owned()], &dir);
        let (code, row) = (
            reply.code,
            reply
                .stdout
                .contains("docs/a.md\t1\tdelete\tnamed by no live file\n"),
        );
        assert_eq!((code, row), (0, true), "{reply:?}");
    }

    #[test]
    fn spent_is_a_door_of_its_own() {
        let dir = crate::checks::scratch("measure-spent-door");
        let path = dir.join("agent.jsonl");
        std::fs::write(&path, "{\"type\":\"assistant\",\"message\":{\"id\":\"m\",\"usage\":{\"input_tokens\":2,\"output_tokens\":3}}}\n").unwrap();
        let got = cli(&["spent".to_owned(), path.display().to_string()], &dir);
        let (code, total) = (got.code, got.stdout.contains("\"total\":5"));
        assert_eq!((code, total), (0, true), "{got:?}");
    }

    #[test]
    fn prompt_head_is_a_door_of_its_own() {
        let got = cli(
            &["prompt-head".to_owned()],
            std::path::Path::new("/nonexistent"),
        );
        assert_eq!(got.code, 2);
    }

    #[test]
    fn tree_idle_is_a_door_of_its_own() {
        let root = std::path::Path::new("/nonexistent");
        let said = cli(&["tree-idle".to_owned()], root);
        assert_eq!(said.code, 2);
        assert!(
            said.stderr.starts_with("usage: l7r-gate measure tree-idle"),
            "{}",
            said.stderr
        );
    }
}
