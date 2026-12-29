// `karo-gate measure <name>`: what things cost, and the other figures read from the logs, the transcripts and git. [`cli`] is the
// dispatch; the reports are the modules below and those of the crates re-exported here.

use std::path::Path;

use karo_project::listed::MEASURES;

pub mod audit;
pub mod bug_origins;
pub mod builders_table;
pub mod docs_audit;
pub mod gatecost;
pub mod process_changes;
pub mod push_check_times;
pub mod runstats;
pub mod spec;
pub mod tier_findings;

// The reports of the lane and the pool, and those of the sessions and their reviews, are crates of their own, named here so that
// every report is `measure::<name>`.
pub use karo_gate_measure_lane::measure::{
    census, check_changes, cover_builds, crate_split, fixup_builders, fixup_reruns, holders,
    pool_count, slot_tell, tier_counts, tool_builds, tree_idle,
};
pub use karo_gate_measure_session::measure::{
    builder_context, builder_turns, event_log, fix_yield, guard_log, handover, hook_output,
    pre_review, reads, review_yield, standard_change, stepback_bundle, tool_yield, turn_time,
    wave_report,
};
// The reports of task and gate time are four crates, cut by who else reads them: the sessions' reports read `measure_where` alone, and the
// hand-in that and `measure_usage`.
use karo_gate_core::measure::time_kind;
pub use karo_gate_measure_sampler::measure::sampler;
pub use karo_gate_measure_time::measure::{figures, prompt_head, spent, task_time};
pub use karo_gate_measure_usage::measure::usage_log;
pub use karo_gate_measure_where::measure::{
    events, feature_report, filing_labels, lean, regressions, spec_figures, task_phases, where_time,
};
pub use karo_gate_tree::measure::*;
pub use karo_gate_trials::measure::*;
pub use karo_gate_trials::record::agent_census;

// `karo-gate measure ...`.
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    time_kind::headed(args, false, report(args, root))
}

fn report(args: &[String], root: &Path) -> crate::Reply {
    let rest = args.get(1..).unwrap_or(&[]);
    match args.first().map(String::as_str) {
        Some("figures") => figures::cli(rest, root),
        Some("gatecost") => gatecost::cli(rest, root),
        Some("ratchet") => ratchet::cli(rest, root),
        Some("runstats") => runstats::cli(rest),
        Some("sampler") => sampler::cli(rest, root),
        // a live census of the compiler processes, ended at its window
        Some("how-sure") => how_sure::cli(rest, tool_yield::now()),
        Some("tasks-landed") => tasks_landed::cli(rest, tool_yield::now()),
        Some("trials") => {
            setting_trials::cli(rest, &setting_trials::Place::of(root), tool_yield::now())
        }
        Some("census") => census::cli(rest),
        Some("guard-log") => guard_log::cli(rest, &home()),
        Some("review-yield") => review_yield::cli(rest, root),
        // the tier review's findings by class
        Some("tier-findings") => tier_findings::cli(rest, root),
        Some("wave-report") => wave_report::cli(rest, &home()),
        Some("subagent-cache") => subagent_cache::cli(rest, &home(), &a_week_ago()),
        // PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind
        // what each type of subagent has cost, any project's, so asked here and not of `record`; its place on the machine taken before a transcript is read
        Some("agent-census") => {
            let _place = karo_gate_places::held_here("measure", args);
            agent_census::cli(rest, &home())
        }
        Some("push-check-times") => push_check_times::cli(rest, root, root),
        Some("model-trial") => model_trial::cli(rest, &model_trial::live(&home(), root)),
        // the review passes are costed from the process's own directory and `$HOME`
        Some("feature-report") => feature_report::cli(
            rest,
            &karo_gate_review_ledger::reviews::ledger_passes::Env::of_process(),
        ),
        Some("filing-labels") => filing_labels::cli(rest),
        Some("task-time") => {
            task_time::cli(rest, &home().join(".claude/projects"), tool_yield::now())
        }
        // two windows of `task-time` side by side
        Some("compare") => {
            task_time::compare::cli(rest, &home().join(".claude/projects"), tool_yield::now())
        }
        // the counts of the lane's tiers before and since hand-ins went onto `staging` (feature 461)
        Some("tier-counts") => tier_counts::cli(
            rest,
            root,
            &home().join(".claude/projects"),
            tool_yield::now(),
        ),
        // the coordinating session's state, written down so that it outlives a compaction's summary
        Some("handover") => handover::cli(rest, now_secs()),
        Some("task-progress") => {
            task_time::progress::cli(rest, &home().join(".claude/projects"), tool_yield::now())
        }
        Some("where-time") => where_time::cli(rest, &home().join(".claude/projects")),
        Some("event-log") => event_log::cli(rest, &mut std::io::stdin()),
        Some("step-back") => stepback_bundle::cli(
            rest,
            &stepback_bundle::Env {
                home: home(),
                now: tool_yield::now(),
                base: karo_text::env::Rooted::process("."),
            },
        ),
        Some("fix-yield") => fix_yield::cli(rest, &home()),
        Some("tool-yield") => tool_yield::cli(rest, root, &home()),
        Some("turn-time") => turn_time::cli(rest),
        // a pass's spent tokens, its transcripts folded by message id
        Some("spent") => spent::cli(rest, &home().join(".claude/projects")),
        // a transcript's task prompt, read past the frame a workflow puts around it
        Some("prompt-head") => prompt_head::cli(rest),
        // the usage log's lines for the tasks that have none, from the transcripts that still stand
        Some("usage-fill") => usage_log::after::cli(rest, &karo_text::env::var, now_secs()),
        // what the tasks done on develop took and what used the week, from that log
        Some("task-time-turns-and-tokens") => usage_log::report::cli(rest, now_secs()),
        // the points of the week's usage risen an hour, from that log
        Some("week-usage") => usage_log::report::rate::cli(rest, now_secs()),
        // the tokens spent an hour, whichever account or key paid, from that log
        Some("token-spend") => usage_log::report::token_spend::cli(rest, now_secs(), &home()),
        // the tokens spent in six builder-hours, from that log and the builders' transcripts
        Some("throttle-spend") => usage_log::report::throttle_spend::cli(rest, now_secs(), &home()),
        // the builder pre-review trial's five figures
        Some("pre-review") => pre_review::cli(
            rest,
            root,
            &home().join(".claude/projects"),
            tool_yield::now(),
        ),
        // every `docs/` path kept or deleted by its live citations
        Some("docs-audit") => docs_audit::cli(rest, root),
        // which commit brought each bug that was mended, caught up from its last run
        Some("bug-origins") => {
            let model = bug_origins::read::model(root);
            bug_origins::cli(rest, root, &|p| bug_origins::read::small(root, &model, p))
        }
        // what the read bar of a builder's call does
        Some("builder-context") => builder_context::cli(rest, &home().join(".claude/projects")),
        // where the fix builders' turns went
        Some("builder-turns") => builder_turns::cli(rest, &home().join(".claude/projects")),
        // the standard 4-line change, timed step by step
        Some("standard-change") => standard_change::cli(rest, &home().join(".claude/projects")),
        // the bytes builders' tool calls return from named files
        Some("reads") => reads::cli(rest, &home()),
        // the trees held against the builder count, replayed from the pool's log
        Some("pool-count") => pool_count::cli(rest, tool_yield::now()),
        // staging's changes per correctness snapshot by kind, and the tier minutes each cost
        Some("check-changes") => check_changes::cli(rest, tool_yield::now()),
        // a crate split's compile peaks, and what a commit compiles
        Some("crate-split") => crate_split::cli(rest),
        // each build-slot holder kind's memory over its base, from the event logs and the sampler
        Some("holders") => holders::cli(rest, tool_yield::now()),
        // each builder tree's busy and idle minutes, the idle classed by what the coordinating session was doing
        Some("tree-idle") => tree_idle::cli(rest),
        // the builder trees' builds of the gate's tools, and why a kept build did not spare those whose own crates were not edited
        Some("tool-builds") => tool_builds::cli(rest, root, &home(), tool_yield::now()),
        // each task a pool tree held in the window: its time, tokens and size, its compiles asked and run
        Some("builders-table") => builders_table::cli(rest, tool_yield::now()),
        // whether each one-crate build or check was given a small build slot or a wide one, and why
        Some("slot-tell") => slot_tell::cli(rest, tool_yield::now()),
        // a transcript's hook-output firings and bytes per window
        Some("hook-output") => hook_output::cli(rest),
        // the workspace coverage builds of a window, with its peak memory and kills
        Some("cover-builds") => cover_builds::cli(rest, tool_yield::now()),
        // the partial re-runs' table, a batch with a fix-up at a time
        Some("fixup-reruns") => fixup_reruns::cli(rest, root, tool_yield::now()),
        // a fix-up builder's minutes by make target, its steps, rest, kills and repeats
        Some("fixup-builders") => fixup_builders::cli(rest, root, &home(), tool_yield::now()),
        // the past features' measurements that still run: some read the tree's top, some the working directory
        Some("spec") => spec::cli(rest, root, &std::env::current_dir().unwrap_or_default())
            .unwrap_or_else(|| projects("spec", rest, root, spec::USAGE)),
        // the changes to our process: their repeats, what their questions took, what their reviewer's blocks were worth
        Some("process-changes") => process_changes::cli(rest, root),
        // three of `make audit`'s sections, from the recipe's own working directory
        Some("audit") => audit::cli(
            rest,
            &std::env::current_dir().unwrap_or_default(),
            &audit::guard_dir(std::env::var("GUARD_LOG_DIR").ok().as_deref(), &home()),
        ),
        Some(name) => projects(name, rest, root, USAGE),
        None => reply(String::new(), USAGE.to_owned(), 2),
    }
}

const USAGE: &str = "usage: karo-gate measure figures | gatecost | ratchet | runstats | sampler | census | guard-log | review-yield | tier-findings | wave-report | subagent-cache | agent-census | push-check-times | model-trial | feature-report | task-time | task-time-turns-and-tokens | week-usage | token-spend | throttle-spend | busy-spend | compare | how-sure | tasks-landed | process-changes | trials | tier-counts | handover | task-progress | where-time | event-log | step-back | fix-yield | tool-yield | turn-time | spent | prompt-head | usage-fill | pre-review | bug-origins | docs-audit | reads | builder-context | builder-turns | standard-change | pool-count | check-changes | crate-split | holders | tree-idle | tool-builds | builders-table | slot-tell | hook-output | cover-builds | fixup-reruns | fixup-builders | audit | spec\n";

// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
// The report `name` of the project's own list, started with the words `rest`; `usage` where the project lists none of that name either, and
// a failure where it gave no answer.
fn projects(name: &str, rest: &[String], root: &Path, usage: &str) -> crate::Reply {
    match karo_os::listed::named(root, (MEASURES, name), rest) {
        Ok(Some(said)) => reply(said.out, said.err, said.code),
        Ok(None) => reply(String::new(), usage.to_owned(), 2),
        Err(why) => reply(String::new(), format!("measure {name}: {why}\n"), 1),
    }
}

// Seconds since the epoch, now.
#[must_use]
pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

// The date seven days before today, as `YYYY-MM-DD`: the default window of the subagent report.
fn a_week_ago() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, m, d, ..) = karo_os::log::civil(now.saturating_sub(7 * 86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::{cli, json_files, median};

    // A report added here says which of its minutes block, or that it states none.
    // Asserts GATE_TIME_ATTRIBUTED.blocking_told_apart.
    #[test]
    fn each_subcommand_says_which_of_its_minutes_block_or_states_none() {
        use super::time_kind::{NO_TIME, REPORTS};
        let usage = cli(&[], &crate::checks::scratch("measure-kinds")).stderr;
        let listed = usage.trim().trim_start_matches("usage: karo-gate measure ");
        let timed = |c: &str| REPORTS.iter().any(|(n, _)| n.split(' ').next() == Some(c));
        for c in listed.split(" | ") {
            // these two are in both: the report of each states time, its other words none
            let both = ["sampler", "spent"].contains(&c);
            assert!(timed(c) != NO_TIME.contains(&c) || both, "{c}");
        }
        assert!(NO_TIME.iter().all(|c| listed.split(" | ").any(|l| l == *c)));
    }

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
        assert_eq!(ask(&["feature-report"]), 2);
        assert_eq!(ask(&["where-time"]), 2);
        assert_eq!(ask(&["task-progress", "--nope"]), 2);
        assert_eq!(ask(&["event-log"]), 2);
        assert_eq!(ask(&["step-back"]), 2);
        assert_eq!(ask(&["fix-yield"]), 2);
        // a directory with no lane log is said, not answered with the usage
        assert_eq!(ask(&["pre-review", "--common", &there]), 1);
        assert_eq!(ask(&["usage-fill"]), 2);
        assert_eq!(ask(&["tool-yield", "--kind", "x"]), 2);
        assert_eq!(ask(&["turn-time"]), 2);
        assert_eq!(ask(&["tier-counts", "--nope"]), 2);
        assert_eq!(ask(&["compare"]), 2);
        assert_eq!(ask(&["how-sure"]), 2);
        assert_eq!(ask(&["tasks-landed", "--nope"]), 2);
        assert_eq!(ask(&["census"]), 2);
        assert_eq!(ask(&["reads"]), 2);
        assert_eq!(ask(&["builder-context"]), 2);
        assert_eq!(ask(&["builder-turns"]), 2);
        assert_eq!(ask(&["standard-change"]), 2);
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
    }

    // Catches a project's report answered with the usage, its exit or its words lost, and one that never ran taken as done.
    // Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
    #[test]
    fn a_report_the_project_lists_is_started_and_its_answer_given() {
        let dir = crate::checks::scratch("measure-listed");
        let list = dir.join(".settings/project/measures.toml");
        std::fs::create_dir_all(list.parent().unwrap()).unwrap();
        std::fs::write(
            &list,
            "mine = \"sh mine.sh\"\nspec = \"echo\"\ngone = \"tools/gone\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("mine.sh"), "echo \"$1\"; exit 3\n").unwrap();
        let ask = |words: &[&str]| {
            let words: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
            let said = cli(&words, &dir);
            (said.code, said.stdout, said.stderr)
        };
        assert_eq!(ask(&["mine", "a b"]), (3, "a b\n".into(), String::new()));
        assert_eq!(ask(&["spec", "1", "x"]), (0, "1 x\n".into(), String::new()));
        let gone = ask(&["gone"]);
        assert_eq!((gone.0, gone.1.as_str()), (1, ""));
        assert!(gone.2.contains("it could not be started"), "{}", gone.2);
    }

    #[test]
    fn docs_audit_is_a_door_of_its_own() {
        let dir = crate::checks::scratch("measure-docs-audit-door");
        let git = |args: &[&str]| {
            let done = karo_os::spawn::output(
                std::process::Command::new("git")
                    .arg("-C")
                    .arg(&*dir)
                    .args(args),
            )
            .unwrap();
            let (ok, said) = (
                done.status.success(),
                String::from_utf8_lossy(&done.stderr).into_owned(),
            );
            assert!(ok, "{said}");
        };
        karo_gate_core::ci::fixtures::held(&dir, &[]);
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

    // Catches the census gone from this door, or its words read so that a project's line for it gives it no place.
    // Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
    #[test]
    fn agent_census_is_a_door_of_its_own_and_a_heavy_command() {
        let dir = crate::checks::scratch("measure-census-door");
        let words = |last: &str| ["agent-census", "--root", last].map(str::to_owned);
        let got = cli(&words(&dir.display().to_string()), &dir);
        assert_eq!((got.code, got.stderr.as_str()), (0, ""));
        let bad = cli(&["agent-census".to_owned(), "--nope".to_owned()], &dir);
        assert_eq!(bad.code, 2);
        assert!(bad.stderr.contains("measure agent-census"), "{bad:?}");
        let list = ["measure agent-census".to_owned()];
        assert!(karo_gate_places::heavy(&list, "measure", &words("x")).is_some());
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
            said.stderr
                .starts_with("usage: karo-gate measure tree-idle"),
            "{}",
            said.stderr
        );
    }
}
