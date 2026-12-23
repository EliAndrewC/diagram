// Whether a push asks a feature's plan review at all, and the features it brings that hold no record of one. WHY: a feature whose plan was
// never reviewed would otherwise hold a push, and every other change in it, where the push only rewords an open task's line.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_records::features::{archive, task_view, tasks::joined};

use super::super::sections::{blocks, heading_text, leading_tasks, strip_archive};
use super::super::status::{scope_of, RECORD};
use super::{range_base, show, touched_features};

// A feature's tasks and plan as one commit holds them, each read whole: its rolled-over parts, and its archive in either layout.
pub(super) struct Side {
    // the open tasks and the archived ones joined
    pub(super) tasks: String,
    pub(super) plan: String,
    // the archived plan sections
    pub(super) done: String,
    pub(super) review: Option<String>,
}

impl Side {
    pub(super) fn at(root: &Path, rev: &str, feature: &str) -> Self {
        let at = |rel: &str| {
            show(root, rev, &format!("{feature}/{rel}"))
                .map(|b| String::from_utf8_lossy(&b).into_owned())
        };
        let home = feature.strip_prefix("specs/").unwrap_or(feature);
        let files = task_view::of_revision(root, rev, &[home]).concat();
        Self {
            tasks: joined(
                &joined(
                    &archive::tasks_parts::full_with(&at),
                    &task_view::lines(&files, true),
                ),
                &joined(
                    &archive::text(&at, archive::TASKS_DONE),
                    &task_view::lines(&files, false),
                ),
            ),
            plan: task_view::with_sections(archive::plan_parts::full_with(&at), &files, true),
            done: task_view::with_sections(archive::text(&at, archive::PLAN_DONE), &files, false),
            review: at(RECORD),
        }
    }

    // Each block of the plan and its archive as it reads, wherever it stands: the archive's markers and own head aside, and an unfilled
    // `make task-add` stub, which decides nothing.
    fn written(&self) -> BTreeSet<String> {
        let archived = blocks(&self.done)
            .into_iter()
            .filter(|(key, ..)| key != "preamble");
        blocks(&self.plan)
            .into_iter()
            .chain(archived)
            .filter(|(key, body, _)| {
                let title = heading_text(key);
                !matches!(&leading_tasks(&title)[..], [t] if super::super::template::stub_block(t, body))
            })
            .map(|(_, body, _)| strip_archive(&body).trim().to_owned())
            .filter(|body| !body.is_empty())
            .collect()
    }
}

// Whether a push from `then` to `now` asks the feature's plan review: it ticks a task, changes a section of the plan, or takes the
// review's record away. An open task's line reworded, and text moved unchanged between plan.md, its parts and the archive, ask none.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_scope`
pub(super) fn asks(now: &Side, then: &Side) -> bool {
    let ticked = |side: &Side| scope_of(&side.tasks, &[]).tasks;
    !ticked(now).is_subset(&ticked(then))
        || now.written() != then.written()
        || (now.review.is_none() && then.review.is_some())
}

// Each feature the push of `range` touches that has a ticked task and no plan review at `reference`, with the gate's reason where it would
// hold the push for it, None where it asks none ([`asks`]); nothing past review-tier `builder`, where the gate asks no builder's review.
// The hand-in tells its builder of them, who would otherwise first meet the refusal at the lane.
#[must_use]
pub fn unreviewed(root: &Path, range: &str, reference: &str) -> Vec<(String, Option<String>)> {
    if !l7r_lane::tiers::review_tier_at(root).at_builder() {
        return Vec::new();
    }
    let base = range_base(root, range);
    touched_features(root, range)
        .into_iter()
        .filter(|feature| {
            show(root, reference, &format!("{feature}/tasks.md")).is_some()
                && show(root, reference, &format!("{feature}/{RECORD}")).is_none()
                && super::has_ticked(&Side::at(root, reference, feature).tasks)
        })
        .map(|feature| {
            let held = super::held_row(root, base.as_deref(), reference, &feature);
            (feature, held.map(|(_, reason, _)| reason))
        })
        .collect()
}
