// THE ONE WRITER'S ROLL-OVER AND ARCHIVE (477 T588): a feature's open plan.md and tasks.md are archived and rolled over by the
// writer onto `staging` alone, after its merge. The clone's `make task-add` and `make tick` write into plan.md and tasks.md
// alone, and the filing - on the commit `staging` would take, its merge with the tip done - moves each finished plan section and
// ticked box to the archive (the tick's own step, `l7r_gate_task::tick::archived`, which rolls tasks.md over too) and rolls a
// plan.md past the md-size bar over into its `plan/` parts (`make plan-split`'s step, `plan_parts::write`), in a commit of its
// own on that merge, in the filing's scratch tree. The clone's own commit keeps what it wrote, below `staging`'s. The hand-in, the
// other writer onto `staging`, does the same on the tip it applies onto (`hand_in/plan.rs`, its own tick's archive).
//
// WHY: each side rolled over and archived itself, so two sides held the same sections in parts each had named (add/add), or an
// edit of a section met its move to the archive: 12 of the 27 merge episodes of 2026-12-15, 82% of the coordinator's merge cost
// (66 messages, 15.2 minutes, 43.9M cache-read tokens; 477 T577,
// `docs/records/measurements/2026-12-15/477-t577-merge-stops/results.md`). A part made by one writer, after the merge, is made once.

use std::path::Path;

use l7r_records::features::archive::{plan_parts, tasks_parts, MD_BOUND};

use super::super::branches::STAGING;
use super::{must, rolled};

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

// `to`, the commit `staging` would move to from `tip`, with each feature whose open plan or tasks it changes archived and rolled
// over, in the scratch tree `aside` (checked out at `to` for it): a commit of its own on `to` where anything moved, with the line
// that says what; `to` itself and "" where nothing did. A roll-over that fails is the filing's error, `staging` unmoved.
pub(super) fn after(aside: &Path, tip: &str, to: &str) -> Result<(String, String), String> {
    let changed = must(aside, &["diff", "--name-only", "--no-renames", tip, to])?;
    let features = features(&changed);
    if features.is_empty() {
        return Ok((to.to_owned(), String::new()));
    }
    must(aside, &["checkout", "-q", "--detach", to])?;
    let mut said = Vec::new();
    for f in &features {
        let d = aside.join("specs").join(f);
        let (mut out, mut err) = (String::new(), String::new());
        l7r_gate_task::tick::archived(&d, "file-staged", true, &mut out, &mut err);
        said.extend(
            out.lines()
                .chain(err.lines())
                .map(|l| l.trim_start_matches("file-staged: ").to_owned()),
        );
        if d.join(plan_parts::PLAN).is_file() {
            let parts = plan_parts::write(&d)?;
            if !parts.is_empty() {
                said.push(format!(
                    "specs/{f}/plan.md was past the {MD_BOUND}-byte md-size bar, so it rolled over (make plan-split, 477 T328): its oldest open sections moved whole into {}",
                    parts.iter().map(|p| format!("specs/{f}/{p}")).collect::<Vec<_>>().join(", ")
                ));
            }
        }
        must(aside, &["add", "-A", "--", &format!("specs/{f}")])?;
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
