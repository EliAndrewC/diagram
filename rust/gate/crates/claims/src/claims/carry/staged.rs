// A carry or a known drift filed on `staging` answers the claims gate. The landing writes no tracked file onto main: what its
// first pass and its claims wait record is filed onto `staging` (`rust/gate/crates/land_run/src/carry_filed.rs`) and reaches main
// with the next batch. The gate the landing runs again reads the rows there beside its own tree's, or the wait would meet its own
// `carry:` refusal again: a carry's row in `staging`'s `claims-carried.jsonl` whose task `staging`'s tasks.md holds open, and a
// known drift's row in any `gm-review.jsonl` of `staging`. A repository with no `staging` reads nothing here.

use std::path::Path;
use std::process::Command;

use l7r_records::features::{lookup, rulings};

const STAGING: &str = "refs/heads/staging";

// `staging`'s whole tasks.md (its rolled-over parts too) and carry record of the feature directory `d` names; "" for each it lacks.
// PROCESS: LANDING_WRITES_NO_TRACKED_FILE.filed_claims_row_answers
pub(super) fn carried(d: &Path) -> (String, String) {
    let read = |rel: &str| {
        let text = git(d, &["show", &format!("{STAGING}:./{rel}")]);
        (!text.is_empty()).then_some(text)
    };
    let name = l7r_records::features::spec_dir::name(d);
    let files = l7r_records::features::task_view::of_named(d, STAGING, &name);
    let tasks = l7r_records::features::tasks::joined(
        &l7r_records::features::archive::tasks_parts::full_with(&read),
        &l7r_records::features::task_view::lines(&files, true),
    );
    (tasks, read(super::RECORD).unwrap_or_default())
}

// The text of each file that holds a known drift on `staging`, in the repository `root` stands in: its task's own or its subject's, and
// each feature's `gm-review.jsonl` of before, in either layout.
// PROCESS: LANDING_WRITES_NO_TRACKED_FILE.filed_claims_row_answers
pub(super) fn gm_reviews(root: &Path) -> Vec<String> {
    // a drift's row in its task's own file, or in its subject's
    let named = format!("\"kind\": \"{}\"", super::KNOWN_KIND);
    let holding = git(root, &["grep", "-l", "-F", &named, STAGING, "--", "specs"]);
    let drifts: Vec<&str> = holding
        .lines()
        .filter_map(|l| Some(l.split_once(':')?.1))
        .filter(|f| rulings::is_place(f))
        .collect();
    git(
        root,
        &["ls-tree", "-r", "--name-only", STAGING, "--", "specs"],
    )
    .lines()
    .filter(|f| {
        drifts.contains(f)
            || lookup::read(f).is_some_and(|r| r.file == "gm-review.jsonl")
            || f.strip_suffix("/gm-review.jsonl")
                .is_some_and(|d| lookup::is_home_dir(Path::new(d)))
    })
    .map(|f| {
        let text = git(root, &["show", &format!("{STAGING}:{f}")]);
        if rulings::is_place(f) {
            rulings::in_file(f, &text)
        } else {
            text
        }
    })
    .collect()
}

// `git -C <at> <args>`'s stdout, "" where it fails.
fn git(at: &Path, args: &[&str]) -> String {
    l7r_base::spawn::output(Command::new("git").arg("-C").arg(at).args(args))
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
