// The checks the gate runs over text: `l7r-gate check <name> ...`. Each check is one module and its run is recorded; `needs`,
// `claims-rekey` and `agent-models` are no checks of their own, and record none here.

use std::path::Path;

pub use l7r_gate_tree::checks::*;

// The process checks are a crate of their own (`l7r_gate_process_checks`), and are asked by name here as every other check is.
use l7r_gate_process_checks::checks::{
    decision_quiz, process_coverage, process_idents, process_self_assessment,
};

mod audit_register;
pub use audit_register::TOLD as REGISTER_TOLD;
pub mod builder_steps;
mod comment_form;
mod conflict;
mod coverage_marks;
mod documents;
mod file_scale;
mod gm_attributions;
mod guard_deps;
mod house_style_delta;
mod ledger_readers;
mod main_refs;
mod make_lists;
mod marks;
mod md_size;
mod measurement_doc;
mod named_root;
mod partial_citations;
mod pipe_race;
mod procedures;
mod question_size;
mod research_pointers;
mod run_plausible;
mod rust_tooling;
mod spec_figures;
mod spec_lint;
mod spec_paths;
mod spec_rows;
mod stale_dirs;
mod tool_signals;
mod tree_scans;

use named_root::named_root;
pub use spec_lint::introduced;
pub use spec_rows::{brought as spec_rows_brought, RECORD_READ as SPEC_ROWS_RECORD};

// `text` with each match of `pattern` overwritten by as many spaces as it has characters.
fn blank_matches(pattern: &fancy_regex::Regex, text: &str) -> String {
    pattern
        .replace_all(text, |c: &fancy_regex::Captures<'_>| {
            " ".repeat(c[0].chars().count())
        })
        .into_owned()
}

// A builder's check timed: its `Phase` line, `check:<name>`, so that what every builder pays for it can be read by the day
// (`builder_steps.rs`), with the processor seconds it and the git it asked used (`cpu`), since its time by the clock is mostly how busy
// the machine was. A check asked by anything else writes none.
fn timed(root: &Path, name: &str, (began, cpu): (std::time::SystemTime, Option<f64>), code: i32) {
    let goal = l7r_base::make::outermost_goal(Path::new("/proc"), std::process::id());
    if let Some(make) = goal.filter(|g| l7r_lane_facts::call_time::MAKES.contains(&g.as_str())) {
        line(
            &l7r_text::env::Rooted::process(root),
            (&make, name),
            (began, cpu),
            code,
        );
    }
}

fn line(
    root: &l7r_text::env::Rooted,
    (make, name): (&str, &str),
    (began, cpu): (std::time::SystemTime, Option<f64>),
    code: i32,
) {
    use l7r_event_log::guards::event_log_hooks::{append_row_with, phase_row};
    let span = (began, std::time::SystemTime::now());
    let mut row = phase_row("check", &format!("check:{name}"), span, code, make, root);
    row.extend(cpu.map(|s| ("cpu".to_owned(), serde_json::Value::from(s))));
    let _ = append_row_with(root, None, row, root.reader());
}

// `l7r-gate check <name> [args]`.
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    let rest = args.get(1..).unwrap_or(&[]);
    let began = l7r_event_log::guards::event_log_hooks::began();
    let spending = l7r_os::cpu::began();
    let (tool, outcome) = match args.first().map(String::as_str) {
        Some("file-scale") => (file_scale::USAGE_LOG_TOOL, file_scale::cli(rest)),
        Some("stale-dirs") => (stale_dirs::USAGE_LOG_TOOL, stale_dirs::cli(rest)),
        Some("question-size") => (question_size::USAGE_LOG_TOOL, question_size::cli(rest, root)),
        Some("md-size") => (md_size::USAGE_LOG_TOOL, md_size::cli(rest, root)),
        Some("rust-tooling") => (rust_tooling::USAGE_LOG_TOOL, rust_tooling::cli(rest, root)),
        Some("audit-register") => (audit_register::USAGE_LOG_TOOL, audit_register::cli(rest, root)),
        Some("guard-deps") => (guard_deps::USAGE_LOG_TOOL, guard_deps::cli(rest, root)),
        Some("coverage-marks") => (coverage_marks::USAGE_LOG_TOOL, coverage_marks::cli(rest, root)),
        Some("research-pointers") => (research_pointers::USAGE_LOG_TOOL, research_pointers::cli(rest)),
        Some("house-style-delta") => (house_style_delta::USAGE_LOG_TOOL, house_style_delta::cli(rest)),
        Some("comment-form") => (comment_form::USAGE_LOG_TOOL, comment_form::cli(rest)),
        Some("ledger-readers") => (ledger_readers::USAGE_LOG_TOOL, ledger_readers::cli(rest, root)),
        Some("measurement-doc") => (measurement_doc::USAGE_LOG_TOOL, measurement_doc::cli(rest, measurement_doc::NAMED)),
        Some("conflict") => (conflict::USAGE_LOG_TOOL, conflict::cli(rest)),
        Some("spec-lint") => (spec_lint::USAGE_LOG_TOOL, spec_lint::cli(rest)),
        Some("spec-paths") => (spec_paths::USAGE_LOG_TOOL, spec_paths::cli(rest)),
        Some("run-plausible") => (run_plausible::USAGE_LOG_TOOL, run_plausible::cli(rest, root, &std::env::var("MAKEFLAGS").unwrap_or_default())),
        Some("tool-signals") => (tool_signals::USAGE_LOG_TOOL, tool_signals::cli(rest, root)),
        Some("feature-sets") => (guard_deps::feature_sets::USAGE_LOG_TOOL, guard_deps::feature_sets::cli(rest)),
        Some("make-lists") => (make_lists::USAGE_LOG_TOOL, make_lists::cli(rest)),
        // the factory's ties to the project it works on that a change adds, by the code that counts them (F532)
        Some("split-ties") => {
            let said = l7r_gate_split::added::cli(rest);
            ("check-split-ties", Outcome { stdout: said.stdout, stderr: said.stderr, code: said.code })
        }
        Some("tree-scans") => (tree_scans::USAGE_LOG_TOOL, tree_scans::cli(rest, root)),
        Some("pipe-race") => (pipe_race::USAGE_LOG_TOOL, pipe_race::cli(rest, root)),
        Some("partial-citations") => (partial_citations::USAGE_LOG_TOOL, partial_citations::cli(rest)),
        Some("gm-attributions") => (gm_attributions::USAGE_LOG_TOOL, gm_attributions::cli(rest)),
        Some("process-coverage") => (process_coverage::USAGE_LOG_TOOL, process_coverage::cli(rest)),
        Some("process-idents") => (process_idents::USAGE_LOG_TOOL, process_idents::cli(rest)),
        Some("process-self-assessment") => (process_self_assessment::USAGE_LOG_TOOL, process_self_assessment::cli(rest)),
        Some("builder-steps") => (builder_steps::USAGE_LOG_TOOL, builder_steps::cli(rest)),
        Some("procedures") => (procedures::USAGE_LOG_TOOL, procedures::cli(rest)),
        Some("decision-quiz") => (decision_quiz::USAGE_LOG_TOOL, decision_quiz::cli(rest)),
        // whether each map feature's `Entry:` names research questions that exist, checked in the `registry` crate
        Some("entry-headings") => {
            let (said, recorded) = l7r_gate_registry::headings::cli(rest, root);
            if !recorded {
                // a run whose registry did not load, or whose self-test failed, is not recorded
                return said;
            }
            (l7r_gate_registry::headings::USAGE_LOG_TOOL, Outcome { stdout: said.stdout, stderr: said.stderr, code: said.code })
        }
        // the claims index's moved rows: asked here too, so that a hand-in, which builds this program for its checks, need not build
        // another
        Some("claims-rekey") => return l7r_gate_claims::claims::cli(rest),
        // the agents' models listed, and one set (`make agent-model`)
        Some("agent-models") => return documents::agent_models::set::cli(rest, root, &l7r_gate_core::record::repo::utc_now()[..10]),
        Some("needs") => {
            let code = needs(rest.first().map_or("", String::as_str), root);
            return crate::Reply { stdout: String::new(), stderr: String::new(), code };
        }
        _ => return crate::Reply { stdout: String::new(), stderr: "usage: l7r-gate check file-scale | stale-dirs | question-size | md-size | rust-tooling | guard-deps | feature-sets | make-lists | split-ties | coverage-marks | audit-register | research-pointers | house-style-delta | comment-form | ledger-readers | spec-paths | gm-attributions | process-coverage | process-idents | process-self-assessment | decision-quiz | procedures | builder-steps | measurement-doc | pipe-race | tree-scans | agent-models | claims-rekey [args]\n".to_owned(), code: 2 },
    };
    timed(
        root,
        args.first().map_or("", String::as_str),
        (began, l7r_os::cpu::since(spending)),
        outcome.code,
    );
    crate::stamp::record_for(
        root,
        tool,
        if outcome.code == 0 {
            "passed"
        } else {
            "refused"
        },
    );
    crate::Reply {
        stdout: outcome.stdout,
        stderr: outcome.stderr,
        code: outcome.code,
    }
}

#[cfg(test)]
mod tests;
