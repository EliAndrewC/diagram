// `l7r-gate check tree-scans [--root ROOT]`: every rule about the repository that only a read of the whole of it can ask, a step of
// `make static`.
//
// They were unit tests, each reading every spec, page or source of a kind in an unoptimized build, so a builder's run of a crate paid for
// the size of the repository. Here they run once a landing, side by side, in the optimized build. Each is a function of the tree's root
// that returns its problems, each naming its fix; its unit tests seed the defects on a small tree. A new one is a function and a row here.

use std::fmt::Write as _;
use std::path::Path;

use super::Outcome;
use super::{documents, guard_deps};

// The name its runs are recorded under in the `usage_log`.
pub(super) const USAGE_LOG_TOOL: &str = "check-tree-scans";

// A scan: its name, and what it asks of the tree at a root.
type Scan = (&'static str, fn(&Path) -> Vec<String>);

pub(super) const SCANS: &[Scan] = &[
    ("agent-models", documents::agent_models::scan),
    ("agent-waves", documents::agent_waves::scan),
    ("build-closure", l7r_gate_core::build::closure::scan),
    ("citation-inventory", documents::citation_inventory::scan),
    ("claude-md-quotes", documents::claude_md_quotes::scan),
    ("constant-tiers", documents::constant_tiers::scan),
    ("derived-quick", documents::derived_quick::scan),
    ("docs-mechanism", documents::docs_mechanism::scan),
    ("dry-run-floor", super::run_plausible::history::scan),
    ("escape-records", documents::escape_records::scan),
    ("feature-sets", guard_deps::feature_sets::scan),
    ("item-labels", documents::item_labels::scan),
    ("main-refs", super::main_refs::scan),
    ("md-links", documents::md_links::scan),
    ("measurement-doc", super::measurement_doc::scan),
    ("modal-files", l7r_gate_registry::scan::files),
    ("modal-labels", l7r_gate_registry::scan::labels),
    ("modal-split-pointer", documents::modal_split_pointer::scan),
    ("one-root-claude-md", documents::one_root_claude_md::scan),
    ("outside-sets", guard_deps::outside_sets::scan),
    ("question-pages", super::question_size::scan),
    ("regex-scans", documents::regex_scans::scan),
    ("research-boxes", documents::research_boxes::scan),
    (
        "review-contracts",
        documents::settlement_review_contract::scan,
    ),
    ("rust-readers", super::rust_tooling::scan),
    ("source-tags", documents::source_tags_file::scan),
    ("stale-dirs", super::stale_dirs::over),
    ("task-readers", documents::task_readers::scan),
    ("typed-costs", documents::typed_costs::scan),
];

// The problems of a scan that asks another tool: its words where it refused (its code and what it said), or could not run at all.
pub(super) fn told<E: std::fmt::Display>(said: Result<(i32, String), E>) -> Vec<String> {
    match said {
        Ok((0, _)) => Vec::new(),
        Ok((_, words)) => vec![words.trim_end().to_owned()],
        Err(e) => vec![format!("it cannot be asked: {e}")],
    }
}

// Each of `scans` asked of the tree at `root`, side by side: its name and its problems, in the table's order.
fn asked(scans: &[Scan], root: &Path) -> Vec<(&'static str, Vec<String>)> {
    std::thread::scope(|threads| {
        let running: Vec<_> = scans
            .iter()
            .map(|(name, scan)| (*name, threads.spawn(|| scan(root))))
            .collect();
        running
            .into_iter()
            .map(|(name, run)| {
                let fell = |_| vec!["the scan panicked; its words are above".to_owned()];
                (name, run.join().unwrap_or_else(fell))
            })
            .collect()
    })
}

fn run(scans: &[Scan], root: &Path) -> Outcome {
    let said = asked(scans, root);
    let red: Vec<&str> = said
        .iter()
        .filter(|s| !s.1.is_empty())
        .map(|s| s.0)
        .collect();
    if red.is_empty() {
        return Outcome::out(format!("tree-scans: all {} scans clean\n", scans.len()));
    }
    let mut err = String::new();
    for (name, problems) in &said {
        for p in problems {
            let _ = writeln!(err, "tree-scans: {name}: {p}");
        }
    }
    let _ = writeln!(
        err,
        "tree-scans: {} of {} scans red: {}",
        red.len(),
        scans.len(),
        red.join(", ")
    );
    Outcome::refuse(err)
}

// `l7r-gate check tree-scans [--root ROOT]`.
pub(super) fn cli(args: &[String], root: &Path) -> Outcome {
    match args {
        [] => run(SCANS, root),
        [flag, at] if flag == "--root" => run(SCANS, Path::new(at)),
        _ => Outcome::usage("usage: l7r-gate check tree-scans [--root ROOT]\n"),
    }
}

#[cfg(test)]
mod tests;
