//! The checks the gate runs over text (feature 449 T065, from `scripts/gates/check-*.py`; `ask:449-T065-scope` says which of the twelve are here). `l7r-gate check <name> ...`; each is one module and records its run.

use std::path::Path;
use std::process::Command;

pub use l7r_gate_tree::checks::*;

mod audit_register;
mod comment_form;
mod conflict;
mod decision_quiz;
#[cfg(test)]
mod documents;
mod file_scale;
mod gm_attributions;
mod guard_deps;
mod house_style_delta;
mod md_size;
mod measurement_doc;
mod partial_citations;
mod pipe_race;
mod procedures;
pub mod process_coverage;
pub mod process_idents;
pub mod process_self_assessment;
mod question_size;
mod research_pointers;
mod run_plausible;
mod rust_tooling;
mod spec_figures;
mod spec_lint;
mod stale_dirs;
mod tool_signals;

/// What a check answered.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    stdout: String,
    stderr: String,
    code: i32,
}

impl Outcome {
    /// A self-test's verdict.
    fn selftest(passed: bool, ok: &str, failed: String) -> Self {
        if passed {
            Self::out(ok.to_owned())
        } else {
            Self::refuse(failed)
        }
    }

    fn out(stdout: String) -> Self {
        Self {
            stdout,
            stderr: String::new(),
            code: 0,
        }
    }

    fn usage(stderr: &str) -> Self {
        Self {
            stdout: String::new(),
            stderr: stderr.to_owned(),
            code: 2,
        }
    }

    fn refuse(stderr: String) -> Self {
        Self {
            stdout: String::new(),
            stderr,
            code: 1,
        }
    }
}

/// `git <args>`'s NUL-separated output, or None where git cannot answer (not a repository).
fn git_z(root: &Path, args: &[&str]) -> Option<Vec<String>> {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(
        String::from_utf8_lossy(&done.stdout)
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// `text` with each match of `pattern` overwritten by as many spaces as it has characters.
fn blank_matches(pattern: &fancy_regex::Regex, text: &str) -> String {
    pattern
        .replace_all(text, |c: &fancy_regex::Captures<'_>| {
            " ".repeat(c[0].chars().count())
        })
        .into_owned()
}

/// `l7r-gate check <name> [args]`.
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    let rest = args.get(1..).unwrap_or(&[]);
    let (tool, outcome) = match args.first().map(String::as_str) {
        Some("file-scale") => (file_scale::USAGE_LOG_TOOL, file_scale::cli(rest)),
        Some("stale-dirs") => (stale_dirs::USAGE_LOG_TOOL, stale_dirs::cli(rest)),
        Some("question-size") => (question_size::USAGE_LOG_TOOL, question_size::cli(rest, root)),
        Some("md-size") => (md_size::USAGE_LOG_TOOL, md_size::cli(rest, root)),
        Some("rust-tooling") => (rust_tooling::USAGE_LOG_TOOL, rust_tooling::cli(rest, root)),
        Some("audit-register") => (audit_register::USAGE_LOG_TOOL, audit_register::cli(rest, root)),
        Some("guard-deps") => (guard_deps::USAGE_LOG_TOOL, guard_deps::cli(rest, root)),
        Some("research-pointers") => (research_pointers::USAGE_LOG_TOOL, research_pointers::cli(rest)),
        Some("house-style-delta") => (house_style_delta::USAGE_LOG_TOOL, house_style_delta::cli(rest)),
        Some("comment-form") => (comment_form::USAGE_LOG_TOOL, comment_form::cli(rest)),
        Some("measurement-doc") => (measurement_doc::USAGE_LOG_TOOL, measurement_doc::cli(rest, &measurement_doc::NAMED)),
        Some("conflict") => (conflict::USAGE_LOG_TOOL, conflict::cli(rest)),
        Some("spec-lint") => (spec_lint::USAGE_LOG_TOOL, spec_lint::cli(rest)),
        Some("run-plausible") => (run_plausible::USAGE_LOG_TOOL, run_plausible::cli(rest, root, &std::env::var("MAKEFLAGS").unwrap_or_default())),
        Some("tool-signals") => (tool_signals::USAGE_LOG_TOOL, tool_signals::cli(rest, root)),
        Some("pipe-race") => (pipe_race::USAGE_LOG_TOOL, pipe_race::cli(rest, root)),
        Some("partial-citations") => (partial_citations::USAGE_LOG_TOOL, partial_citations::cli(rest)),
        Some("gm-attributions") => (gm_attributions::USAGE_LOG_TOOL, gm_attributions::cli(rest)),
        Some("process-coverage") => (process_coverage::USAGE_LOG_TOOL, process_coverage::cli(rest)),
        Some("process-idents") => (process_idents::USAGE_LOG_TOOL, process_idents::cli(rest)),
        Some("process-self-assessment") => (process_self_assessment::USAGE_LOG_TOOL, process_self_assessment::cli(rest)),
        Some("procedures") => (procedures::USAGE_LOG_TOOL, procedures::cli(rest)),
        Some("decision-quiz") => (decision_quiz::USAGE_LOG_TOOL, decision_quiz::cli(rest)),
        // the registry's half of feature 234, ported with it by feature 449 T149 (`ask:449-T065-scope` placed it in phase 4)
        Some("entry-headings") => {
            let (said, recorded) = l7r_gate_registry::headings::cli(rest, root);
            if !recorded {
                // the Python raised before it recorded its run: a failed assertion or a registry that does not load records none
                return said;
            }
            (l7r_gate_registry::headings::USAGE_LOG_TOOL, Outcome { stdout: said.stdout, stderr: said.stderr, code: said.code })
        }
        Some("needs") => {
            let code = needs(rest.first().map_or("", String::as_str), root);
            return crate::Reply { stdout: String::new(), stderr: String::new(), code };
        }
        _ => return crate::Reply { stdout: String::new(), stderr: "usage: l7r-gate check file-scale | stale-dirs | question-size | md-size | rust-tooling | guard-deps | audit-register | research-pointers | house-style-delta | comment-form | gm-attributions | process-coverage | process-idents | process-self-assessment | decision-quiz | procedures | measurement-doc | pipe-race [args]\n".to_owned(), code: 2 },
    };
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
