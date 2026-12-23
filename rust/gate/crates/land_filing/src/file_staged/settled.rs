// THE ONE WRITER'S ROLL-OVER AND ARCHIVE (477 T588): a feature's open plan.md and tasks.md are archived and rolled over by the
// writer onto `staging` alone, after its merge. The clone's `make task-add` and `make tick` write into plan.md and tasks.md
// alone, and the filing - on the commit `staging` would take, its merge with the tip done - moves each finished plan section and
// ticked box to the archive (the tick's own step, `l7r_gate_task_tick::tick::archived`, which rolls tasks.md over too) and rolls a
// plan.md past the md-size bar over into its `plan/` parts (`make plan-split`'s step, `plan_parts::write`), in a commit of its
// own on that merge, in the filing's scratch tree. The clone's own commit keeps what it wrote, below `staging`'s. The hand-in, the
// other writer onto `staging`, does the same on the tip it applies onto (`hand_in/plan.rs`, its own tick's archive).
//
// WHY: each side rolled over and archived itself, so two sides held the same sections in parts each had named (add/add), or an
// edit of a section met its move to the archive: 12 of the 27 merge episodes of 2026-12-15, 82% of the coordinator's merge cost
// (66 messages, 15.2 minutes, 43.9M cache-read tokens; 477 T577,
// `docs/records/measurements/2026-12-15/477-t577-merge-stops/results.md`). A part made by one writer, after the merge, is made once.

use std::path::Path;

use l7r_records::features::archive::{plan_parts, tasks_parts, MD_BOUND, RECORDS};

use super::super::branches::{DEVELOP, STAGING};
use super::super::carry;
use super::{must, rolled};

// The bytes `rev` holds at `p`, 0 where it holds none.
fn size(aside: &Path, rev: &str, p: &str) -> usize {
    must(aside, &["cat-file", "-s", &format!("{rev}:{p}")])
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

// Whether the filing from `tip` to `to` gives the writer something to settle in feature `f` (497 T71 (2)), `changed` its paths: a task
// it ticks, or one a hand-in ticked on `staging` since `develop` (a task withdrawn as already built, 489 T95), whose box and section
// are the archive's; a flat archive record it made longer, which the fold takes into parts (464 T95); or a file of the open plan or
// tasks it made longer and left past the md-size bar. Any other feature is left alone, one with finished boxes that stand in its
// tasks.md on `develop` too.
// WHY: `make file-staged` of one line of 476 put back, 3 bytes longer and its tasks.md 15,401 bytes, split 476 into 30 changed files
// (102d68ff39, 2026-12-20), so the line put back could not take 476 out of the lane's batch.
fn owed(aside: &Path, tip: &str, to: &str, f: &str, changed: &str) -> bool {
    let size = |rev: &str, p: &str| size(aside, rev, p);
    let grown = changed
        .lines()
        .filter(|p| features(p).iter().any(|of| of == f))
        .any(|p| size(to, p) > MD_BOUND.max(size(tip, p)));
    // where `to` holds the feature, either layout (498 T03)
    let home = l7r_gate_core::spec_dir::rel_at(aside, to, f);
    let recorded = RECORDS.iter().any(|r| {
        let record = format!("{home}/{r}");
        changed.lines().any(|p| p == record) && size(to, &record) > size(tip, &record)
    });
    let now = ticked(aside, to, f).unwrap_or_default();
    let anew = |before: Vec<String>| now.iter().any(|t| !before.contains(t));
    grown
        || recorded
        || anew(ticked(aside, tip, f).unwrap_or_default())
        || ticked(aside, DEVELOP, f).is_some_and(anew)
}

// The ids of feature `f`'s ticked boxes in its open tasks at `rev`, none where `rev` holds no tasks.md of it.
fn ticked(aside: &Path, rev: &str, f: &str) -> Option<Vec<String>> {
    let tasks = rolled::tasks_at(aside, rev, f)?;
    let ids = tasks
        .lines()
        .filter_map(|l| {
            l.strip_prefix("- [x] ")
                .or_else(|| l.strip_prefix("- [X] "))
        })
        .filter_map(|l| l.split_whitespace().next().map(str::to_owned))
        .collect();
    Some(ids)
}

// Each feature, once, whose plan.md, tasks.md or one of their parts a path of `changed` (one a line) is.
fn features(changed: &str) -> Vec<String> {
    let mut out: Vec<String> = changed
        .lines()
        .filter_map(|p| {
            rolled::feature_in(&plan_parts::SERIES, p)
                .or_else(|| rolled::feature_in(&tasks_parts::SERIES, p))
        })
        .map(str::to_owned)
        .collect();
    out.sort();
    out.dedup();
    out
}

// `to`, the commit `staging` would move to from `tip`, with each feature whose open plan or tasks it changes and leaves something to
// settle in ([`owed`]) archived and rolled over, in the scratch tree `aside` (checked out at `to` for it): a commit of its own on `to`
// where anything moved, with the line that says what; `to` itself and "" where nothing did. A roll-over that fails is the filing's
// error, `staging` unmoved.
pub fn after(aside: &Path, tip: &str, to: &str) -> Result<(String, String), String> {
    let changed = must(aside, &["diff", "--name-only", "--no-renames", tip, to])?;
    let mut features = features(&changed);
    features.retain(|f| owed(aside, tip, to, f, &changed));
    // a ledger part the filing brings past the bar - two sides' rows a pull merged in the clone (500 T97)
    let ledgers: Vec<&str> = changed
        .lines()
        .filter(|p| l7r_records::ledger::folder::is_ledger(p) && size(aside, to, p) > MD_BOUND)
        .collect();
    if features.is_empty() && ledgers.is_empty() {
        return Ok((to.to_owned(), String::new()));
    }
    must(aside, &["checkout", "-q", "--detach", to])?;
    let mut said = Vec::new();
    for f in &features {
        // where the feature stands, either layout (498 T03)
        let (d, home) = (
            l7r_gate_core::spec_dir::dir(aside, f),
            l7r_gate_core::spec_dir::rel(aside, f),
        );
        let (mut out, mut err) = (String::new(), String::new());
        l7r_gate_task_tick::tick::archived(&d, "file-staged", true, &mut out, &mut err);
        said.extend(
            out.lines()
                .chain(err.lines())
                .map(|l| l.trim_start_matches("file-staged: ").to_owned()),
        );
        if d.join(plan_parts::PLAN).is_file() {
            let parts = plan_parts::write(&d)?;
            if !parts.is_empty() {
                said.push(format!(
                    "{home}/plan.md was past the {MD_BOUND}-byte md-size bar, so it rolled over (make plan-split, 477 T328): its oldest open sections moved whole into {}",
                    parts.iter().map(|p| format!("{home}/{p}")).collect::<Vec<_>>().join(", ")
                ));
            }
        }
        must(aside, &["add", "-A", "--", &home])?;
    }
    let rolled = carry::ledger::rolled(aside, &ledgers)?;
    if !rolled.is_empty() {
        features.push("the review ledger".to_owned());
        said.extend(rolled);
    }
    if must(aside, &["diff", "--cached", "--name-only"])?.is_empty() {
        return Ok((to.to_owned(), String::new()));
    }
    let subject = format!(
        "file-staged: {} archived and rolled over on the merged commit, its one writer (477 T588)",
        features.join(", ")
    );
    must(aside, &["commit", "-q", "-m", &subject])?;
    let at = must(aside, &["rev-parse", "HEAD"])?;
    Ok((
        at,
        format!(
            "file-staged: on the commit {STAGING} took, after its merge (477 T588): {}\n",
            said.join("; ")
        ),
    ))
}

#[cfg(test)]
mod tests {
    // A feature's open plan, tasks and their parts name it once; any other path names none.
    #[test]
    fn the_open_plan_and_tasks_and_their_parts_name_their_feature_once() {
        let changed = "specs/2-y/tasks.md\nspecs/1-x/plan.md\nspecs/1-x/plan/01-t1.md\nspecs/1-x/tasks/01-t1.md\nspecs/3-z/spec.md\ndocs/plan.md\n";
        assert_eq!(super::features(changed), ["1-x", "2-y"]);
    }
}
