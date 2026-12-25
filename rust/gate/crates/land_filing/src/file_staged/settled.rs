// A feature's finished plan sections and ticked boxes archived, and its open plan.md and tasks.md rolled over, by one writer: the filing,
// on the commit `staging` would take, once the clone's commits are laid on its tip. The clone's `make task-add` and `make tick` write into
// plan.md and tasks.md alone (but for `make tick`'s `--archive`, which archives in the clone), and the clone's own commit keeps what they
// wrote, below this one. The archive move is the tick's own step (`l7r_gate_task_tick::tick::archived`, which rolls tasks.md over too) and
// the plan's roll-over that of `make plan-split` (`plan_parts::write`), both in a commit of its own in the filing's scratch tree. The
// hand-in, the other writer onto `staging`, does the same on the tip it applies onto (in `rust/gate/crates/land_hand_in/src/hand_in/`,
// `plan.rs` rolls over and `own_tick.rs` archives).
//
// Were each side to roll over and archive for itself, two sides would hold the same sections in parts each had named (an add/add conflict),
// or an edit of a section would meet its move to the archive; while each side did, those two kinds took most of what settling merges by
// hand cost. A part made by one writer, on `staging`'s tip, is made once.

use std::path::Path;

use l7r_gate_plan::plan::{opened, RECORD};
use l7r_records::features::archive::{plan_parts, tasks_parts, MD_BOUND, RECORDS};
use l7r_records::features::shelf;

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

// Whether the filing from `tip` to `to` gives the writer something to settle in feature `f`, `changed` being the paths it changes:
// - a task it ticks, or one a hand-in ticked on `staging` since `develop` (a task withdrawn as already built), whose box and section belong
//   in the archive;
// - a flat archive record it made longer, which the archive step folds into parts;
// - a file of the open plan or tasks it made longer and left past the md-size bar.
//
// Any other feature is left alone, one with finished boxes that stand in its tasks.md on `develop` too among them. Otherwise a filing that
// changes one line of an old feature would split its whole archive and plan into parts, and that one line could no longer be told from the
// rest.
fn owed(aside: &Path, tip: &str, to: &str, f: &str, changed: &str) -> bool {
    let size = |rev: &str, p: &str| size(aside, rev, p);
    let grown = changed
        .lines()
        .filter(|p| features(p).iter().any(|of| of == f))
        .any(|p| size(to, p) > MD_BOUND.max(size(tip, p)));
    // where `to` holds the feature, in either layout of `specs/`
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

// Each feature of `features` whose tasks.md the filing from `tip` to `to` is the first to bring, with no review record beside it. The filing
// opens the record, so that the trees its tasks are built in share a base for it: else each one's first review adds the file, and their
// hand-ins meet in a file both sides added.
fn unopened(aside: &Path, tip: &str, to: &str, features: &[String]) -> Vec<String> {
    let lacks = |f: &str| {
        let record = format!("{}/{RECORD}", l7r_gate_core::spec_dir::rel_at(aside, to, f));
        must(aside, &["cat-file", "-e", &format!("{to}:{record}")]).is_err()
    };
    features
        .iter()
        .filter(|f| {
            rolled::tasks_at(aside, tip, f).is_none()
                && rolled::tasks_at(aside, to, f).is_some()
                && lacks(f)
        })
        .cloned()
        .collect()
}

// Whether `path` is of a feature that stands in `specs/open/features/` or `specs/closed/features/`.
fn in_folder(path: &str) -> bool {
    l7r_gate_core::spec_dir::feature_of(path).is_some()
        && l7r_gate_core::spec_dir::as_today(path) != path
}

// `to`, the commit `staging` would move to from `tip`, with each feature whose open plan or tasks it changes and leaves something to settle
// in ([`owed`]) archived and rolled over, and each part of the review ledger it brings past the md-size bar rolled over, and each
// feature it closes or reopens moved to the folder of its state (`features::shelf`, 498 FR-012), in the scratch tree `aside` (checked out at `to` for it): a commit of its own on `to` where anything moved, with the line that says what; `to` itself
// and "" where nothing did. A roll-over of a plan or of the ledger that fails is the filing's error, `staging` unmoved; an archive move or
// a roll-over of tasks.md that fails is said in the line, and the filing goes on. A feature it brings with no review record is given one
// ([`unopened`]).
// PROCESS: MARKDOWN_SIZE_CAPPED.one_writer_rolls
pub fn after(aside: &Path, tip: &str, to: &str) -> Result<(String, String), String> {
    let changed = must(aside, &["diff", "--name-only", "--no-renames", tip, to])?;
    let mut features = features(&changed);
    let unopened = unopened(aside, tip, to, &features);
    features.retain(|f| owed(aside, tip, to, f, &changed));
    // a part of the review ledger the filing brings past the bar, as where a pull merged two sides' rows in the clone
    let ledgers: Vec<&str> = changed
        .lines()
        .filter(|p| l7r_records::ledger::folder::is_ledger(p) && size(aside, to, p) > MD_BOUND)
        .collect();
    // the features that have a folder, each of which may have closed or reopened
    let shelved: Vec<&str> = changed.lines().filter(|p| in_folder(p)).collect();
    if [&features, &unopened].iter().all(|f| f.is_empty())
        && ledgers.is_empty()
        && shelved.is_empty()
    {
        return Ok((to.to_owned(), String::new()));
    }
    must(aside, &["checkout", "-q", "--detach", to])?;
    let mut said = Vec::new();
    for f in &unopened {
        let record = format!("{}/{RECORD}", l7r_gate_core::spec_dir::rel(aside, f));
        std::fs::write(aside.join(&record), opened(f)).map_err(super::super::io)?;
        must(aside, &["add", "--", &record])?;
        said.push(format!(
            "{record} opened, no review in it yet, so that its tasks' trees share it (527 T61)"
        ));
    }
    for f in &features {
        // where the feature stands, in either layout of `specs/`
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
    let moved = shelf::settle(aside, shelved)?;
    let rolled = carry::ledger::rolled(aside, &ledgers)?;
    if !rolled.is_empty() {
        features.push("the review ledger".to_owned());
        said.extend(rolled);
    }
    let mut did = Vec::new();
    if !features.is_empty() {
        did.push(format!("{} archived and rolled over", features.join(", ")));
    }
    if !unopened.is_empty() {
        did.push(format!("{}'s {RECORD} opened", unopened.join(", ")));
    }
    did.extend(moved.iter().cloned());
    said.extend(moved);
    if must(aside, &["diff", "--cached", "--name-only"])?.is_empty() {
        return Ok((to.to_owned(), String::new()));
    }
    let subject = format!(
        "file-staged: {} on the merged commit, its one writer (477 T588)",
        did.join("; ")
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
