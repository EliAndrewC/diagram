// `l7r-gate check tree-scans [--root ROOT]`: every rule about the repository that only a read of the whole of it can ask, a step of
// `make static`.
//
// They were unit tests, each reading every spec, page or source of a kind in an unoptimized build, so a builder's run of a crate paid for
// the size of the repository. Here they run once a landing, side by side, in the optimized build. Each is a function of the tree's root
// that returns its problems, each naming its fix; its unit tests seed the defects on a small tree. A new one is a function and a row here;
// one of the project's own work is a row of the program it lists as its `tree-scans`, which `both` starts.

use std::path::Path;

use l7r_gate_tree::scans::{run, Scan};
use l7r_os::listed::named;
use l7r_project::listed::CHECKS;

use super::Outcome;
use super::{documents, guard_deps};

// The name its runs are recorded under in the `usage_log`.
pub(super) const USAGE_LOG_TOOL: &str = "check-tree-scans";

pub(super) const SCANS: &[Scan] = &[
    ("agent-models", documents::agent_models::scan),
    ("agent-waves", documents::agent_waves::scan),
    ("build-closure", l7r_gate_core::build::closure::scan),
    ("claude-md-quotes", documents::claude_md_quotes::scan),
    ("constant-tiers", documents::constant_tiers::scan),
    ("derived-quick", documents::derived_quick::scan),
    ("docs-mechanism", documents::docs_mechanism::scan),
    ("dry-run-floor", super::run_plausible::history::scan),
    ("escape-records", documents::escape_records::scan),
    ("feature-sets", guard_deps::feature_sets::scan),
    ("main-refs", super::main_refs::scan),
    ("md-links", documents::md_links::scan),
    ("measurement-doc", super::measurement_doc::scan),
    ("one-root-claude-md", documents::one_root_claude_md::scan),
    ("outside-sets", guard_deps::outside_sets::scan),
    ("regex-scans", documents::regex_scans::scan),
    ("rust-readers", super::rust_tooling::scan),
    ("stale-dirs", super::stale_dirs::over),
    ("task-readers", documents::task_readers::scan),
    ("typed-costs", documents::typed_costs::scan),
];

// The tools' own scans of the tree at `root`, and beside them the `tree-scans` that its project lists as its own, both in one answer: red
// where either is, or where the project's gave none.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
fn both(scans: &[Scan], root: &Path) -> Outcome {
    let top = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let (own, said) = std::thread::scope(|threads| {
        let own = threads.spawn(|| run(scans, root));
        let said = named(&top, (CHECKS, "tree-scans"), &[]);
        let own = own.join().unwrap_or_else(|e| std::panic::resume_unwind(e));
        (own, said)
    });
    let theirs = match said {
        Ok(None) => return own,
        Ok(Some(said)) => said,
        Err(why) => l7r_os::tool::Said {
            code: 1,
            out: String::new(),
            err: format!("tree-scans: {why}\n"),
        },
    };
    Outcome {
        stdout: own.stdout + &theirs.out,
        stderr: own.stderr + &theirs.err,
        code: i32::from(own.code != 0 || theirs.code != 0),
    }
}

// `l7r-gate check tree-scans [--root ROOT]`.
pub(super) fn cli(args: &[String], root: &Path) -> Outcome {
    match args {
        [] => both(SCANS, root),
        [flag, at] if flag == "--root" => both(SCANS, Path::new(at)),
        _ => Outcome::usage("usage: l7r-gate check tree-scans [--root ROOT]\n"),
    }
}

#[cfg(test)]
mod tests;
