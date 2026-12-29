// Whether a push asks a feature's plan review at all, and the features it brings that hold no record of one. WHY: a feature whose plan was
// never reviewed would otherwise hold a push, and every other change in it, where the push only rewords an open task's line.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_os::plan_text::{led_spans, section_places};
use karo_records::features::{archive, review_record, spec_dir, task_view, tasks::joined};

use super::super::git_line;
use super::super::sections::{blocks, heading_text, leading_tasks, strip_archive};
use super::super::status::{at_texts, only_opened, scope_of};
use super::{range_base, touched_features};

// A feature's tasks and plan as one commit holds them, each read whole: its rolled-over parts, and its archive in either layout.
pub(super) struct Side {
    // the open tasks and the archived ones joined
    pub(super) tasks: String,
    pub(super) plan: String,
    // the archived plan sections
    pub(super) done: String,
    pub(super) review: Option<String>,
    // the tasks that are files of their own
    files: Vec<karo_records::features::task_file::Listed>,
}

// Whether `rev` holds the feature at `feature` with tasks: the files in its `tasks/`, or the `tasks.md` of one that closed before a task was
// a file.
pub(super) fn listed(root: &Path, rev: &str, feature: &str) -> bool {
    [
        karo_records::features::tasks::DIR,
        karo_records::features::tasks::OPEN,
    ]
    .iter()
    .any(|at| {
        let named = format!("{rev}:{feature}/{at}");
        !git_line(root, &["rev-parse", "--verify", "-q", &named]).is_empty()
    })
}

// Where `rev` holds the feature whose directory is `feature` now: a feature that closed or reopened since stood in the other folder.
fn stood_at(root: &Path, rev: &str, feature: &str) -> String {
    match spec_dir::feature_of(feature) {
        Some((name, _)) if !listed(root, rev, feature) => spec_dir::rel_at(root, rev, name),
        _ => feature.to_owned(),
    }
}

// Whether [`Side::at`] reads the file `rel` of a feature: its plan and its parts, its tasks, or their archive.
fn read_here(rel: &str) -> bool {
    let parts = [
        archive::plan_parts::DIR,
        karo_records::features::tasks::DIR,
        archive::DIR,
    ];
    let own = [
        archive::plan_parts::PLAN,
        karo_records::features::tasks::OPEN,
        archive::PLAN_DONE,
        archive::TASKS_DONE,
    ];
    own.contains(&rel) || rel.split_once('/').is_some_and(|(d, _)| parts.contains(&d))
}

impl Side {
    pub(super) fn at(root: &Path, rev: &str, feature: &str) -> Self {
        let feature = &stood_at(root, rev, feature);
        // read in one go: the archive of a long feature is hundreds of parts
        let held = spec_dir::texts_at(root, rev, feature, &read_here);
        let at = |rel: &str| held.get(rel).cloned();
        let home = feature.strip_prefix("specs/").unwrap_or(feature);
        let files = task_view::of_revision(root, rev, &[home]).concat();
        let own = task_view::apart(&archive::plan_parts::full_with(&at), &files);
        let plan = task_view::with_sections(own, &files, true);
        let done = task_view::with_sections(archive::text(&at, archive::PLAN_DONE), &files, false);
        // the verdicts stand outside git, whatever the revision
        let own = std::fs::read_to_string(review_record::path(&root.join(feature))).ok();
        let review = at_texts(own, || [plan.clone(), done.clone()]);
        Self {
            tasks: joined(
                &joined(
                    &at(karo_records::features::tasks::OPEN).unwrap_or_default(),
                    &task_view::lines(&files, true),
                ),
                &joined(
                    &archive::text(&at, archive::TASKS_DONE),
                    &task_view::lines(&files, false),
                ),
            ),
            plan,
            done,
            review,
            files,
        }
    }

    // The standalone tasks' home, its plan with the section of each task it holds closed and `then` does not. A tick closes a standalone
    // task's file with its section in it, and a section read as archived is judged on no review: the push would never be asked of what it
    // ticks.
    pub(super) fn landing(mut self, then: Option<&Self>) -> Self {
        let before = then
            .map(|t| scope_of(&t.tasks, &[]).tasks)
            .unwrap_or_default();
        for file in &mut self.files {
            file.open = file.open || !before.contains(file.id());
        }
        self.plan = task_view::with_sections(String::new(), &self.files, true);
        self.done = task_view::with_sections(String::new(), &self.files, false);
        self
    }

    // The sections of tasks ticked before the push that it moves from the plan to the archive at another text than they had in `then`:
    // their tasks, those sections alone, and the archive without them, since a section is judged beside the rest of what is written. A
    // section moved as it was is not among them, nor one edited where the archive holds it already.
    // PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_scope`
    pub(super) fn rewritten(&self, then: &Self) -> Option<(BTreeSet<String>, String, String)> {
        let before = scope_of(&then.tasks, &[]);
        let (here, had) = (own_blocks(&self.plan), own_blocks(&then.plan));
        let (archive, archived) = (own_blocks(&self.done), own_blocks(&then.done));
        let mut tasks = BTreeSet::new();
        let (mut moved, mut rest) = (String::new(), self.done.clone());
        for (task, was) in had {
            let Some(now) = archive.get(&task).filter(|_| !here.contains_key(&task)) else {
                continue;
            };
            let mut stood = archived.get(&task).cloned().unwrap_or_default();
            stood.extend(was);
            if !before.tasks.contains(&task) || before.withdrawn.contains(&task) || *now == stood {
                continue;
            }
            for (from, to) in section_places(&rest, &task).into_iter().rev() {
                moved.insert_str(0, &rest[from..to]);
                rest.replace_range(from..to, "");
            }
            tasks.insert(task);
        }
        (!tasks.is_empty()).then_some((tasks, moved, rest))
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

// Each task that a heading of `text` opens with, and the texts of the blocks in its section, the archive's markers aside.
fn own_blocks(text: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut own: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (tasks, (from, to)) in led_spans(text) {
        let bodies: BTreeSet<String> = blocks(&text[from..to])
            .into_iter()
            .map(|(_, body, _)| strip_archive(&body).trim().to_owned())
            .filter(|body| !body.is_empty())
            .collect();
        for task in tasks {
            own.entry(task.to_owned())
                .or_default()
                .extend(bodies.clone());
        }
    }
    own
}

// The headings of the blocks that the plan of `dir` and its archive hold at HEAD, or None where no commit holds the plan.
pub(in super::super) fn headings_at_head(dir: &Path) -> Option<BTreeSet<String>> {
    let (root, feature) = karo_records::features::lookup::place_of(dir);
    let side = Side::at(&root, "HEAD", &feature);
    let keys = |text: &str| blocks(text).into_iter().map(|(key, ..)| key);
    let held: BTreeSet<String> = keys(&side.plan).chain(keys(&side.done)).collect();
    held.iter().any(|k| k != "preamble").then_some(held)
}

// Whether a push from `then` to `now` asks the feature's plan review: it ticks a task, changes a section of the plan, or takes the
// review's record away. A task withdrawn (or closed built inside another's section) decides nothing, so it asks none; nor does an open
// task's line reworded, or text moved unchanged between plan.md, its parts and the archive.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_scope`
pub(super) fn asks(now: &Side, then: &Side) -> bool {
    let ticked = |side: &Side| {
        let scope = scope_of(&side.tasks, &[]);
        &scope.tasks - &scope.withdrawn
    };
    !ticked(now).is_subset(&ticked(then))
        || now.written() != then.written()
        || (now.review.is_none() && then.review.is_some())
}

// A block as the gate names it, without the mark of one the plan no longer holds.
fn stands(block: &str) -> &str {
    block
        .strip_prefix(super::super::status::REMOVED)
        .unwrap_or(block)
}

// Each feature a move of a branch from commit `from` to `to` would bring the push gate to refuse, with the gate's reason:
// its row at `to` against main's merge base (`from`, where the clone knows no main), as the landing asks it, where the row at `from` does not hold
// the same: another rule, or a block it does not list, is the move's own. What is held at `from` already is refused there whatever
// this move does, and the move may be part of its cure. At a review tier past `builder` the gate's procedure close-outs alone, as [`super::super::procedure::push_rows`] keeps.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
// NAMES MAIN: asks at a promotion what validation will ask
#[must_use]
pub fn newly_held(root: &Path, from: &str, to: &str) -> Vec<(String, String)> {
    let builder = karo_lane_facts::knobs::review_tier_at(root).at_builder();
    let row = |at: &str, feature: &str| {
        let base = range_base(root, &format!("origin/main...{at}"))
            .or_else(|| range_base(root, &format!("{from}..{at}")));
        super::held_row(root, base.as_deref(), at, feature)
            .filter(|(rule, ..)| builder || *rule == "procedure-close-owed")
    };
    touched_features(root, &format!("{from}..{to}"))
        .into_iter()
        // a move that ticks nothing and changes no section brings nothing, so a feature that only moved to the closed ones is judged by
        // neither reading below: each seeks its blocks' earlier texts through the plan's whole history
        .filter(|feature| asks(&Side::at(root, to, feature), &Side::at(root, from, feature)))
        .filter_map(|feature| {
            let (rule, reason, blocks) = row(to, &feature)?;
            let stood = row(from, &stood_at(root, from, &feature)).is_some_and(|(was, _, had)| {
                // a section the move archives is the same block, said as removed
                let had: Vec<&str> = had.iter().map(|b| stands(b)).collect();
                was == rule && blocks.iter().all(|b| had.contains(&stands(b)))
            });
            (!stood).then_some((feature, reason))
        })
        .collect()
}

// Each feature the push of `range` touches that has a ticked task and no plan review at `reference` (no record, or one only opened), with
// the gate's reason where it would hold the push for it, None where it asks none ([`asks`]); nothing past review-tier `builder`, where the
// gate asks no builder's review. The hand-in tells its builder of them, who would otherwise first meet the refusal at the lane.
#[must_use]
pub fn unreviewed(root: &Path, range: &str, reference: &str) -> Vec<(String, Option<String>)> {
    if !karo_lane_facts::knobs::review_tier_at(root).at_builder() {
        return Vec::new();
    }
    let base = range_base(root, range);
    touched_features(root, range)
        .into_iter()
        .filter(|feature| {
            listed(root, reference, feature) && {
                let side = Side::at(root, reference, feature);
                let unbegun = side
                    .review
                    .is_none_or(|r| serde_json::from_str(&r).is_ok_and(|r| only_opened(&r)));
                unbegun && super::has_ticked(&side.tasks)
            }
        })
        .map(|feature| {
            let held = super::held_row(root, base.as_deref(), reference, &feature);
            (feature, held.map(|(_, reason, _)| reason))
        })
        .collect()
}

// Why the standalone tasks that the push of `range` ticks do not have their plan sections reviewed at `reference`, or None: the judgment a
// feature's push is asked ([`super::held_row`]), of the standalone tasks' home. A paid CI run asks it in place of the spec's verdict, since
// a standalone task has no spec. Past review-tier `builder` a task owes no review of its own, and a task whose procedure replaces the
// review still owes its close-out, as [`newly_held`] keeps.
#[must_use]
pub fn standalone_held(root: &Path, range: &str, reference: &str) -> Option<String> {
    let home = spec_dir::rel(root, karo_text::names::STANDALONE);
    let base = range_base(root, range);
    let builder = karo_lane_facts::knobs::review_tier_at(root).at_builder();
    super::held_row(root, base.as_deref(), reference, &home)
        .filter(|(rule, ..)| builder || *rule == "procedure-close-owed")
        .map(|(_, reason, _)| reason)
}
