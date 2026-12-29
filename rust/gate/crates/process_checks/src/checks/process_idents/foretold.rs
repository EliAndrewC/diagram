// What the hand-in would refuse of the tasks this tree holds, told by the builder's own checks before it: a question, or an item of the
// approach checklist, not answered (its tick's asks), and a process change's record not written (`finished.rs`).
//
// It is told and never refused, since most runs of `make builder-checks` come while the work goes on, when an answer due after the work
// cannot stand yet. A section nobody has begun is passed over: its builder knows it is owed. A build half is not known here, as the pool's
// log alone says it and is too long to read at every check; the line says so.

use std::path::Path;

use karo_gate_plan::plan::questions::{aims_refusal, refusal};
use karo_gate_plan::plan::{
    approach_refusal, builds, not_small, replaces_plan_review, says_small_change, size_note,
    small_change, task_section,
};
use karo_records::features::task_view;
use karo_text::names::{own, STANDALONE};
use karo_text::{builder_pool, layout};

use super::{capture, finished};

// What the tick will refuse of `task`, planned in the feature at `dir`, and of each task built inside its section.
fn section_owes(root: &Path, dir: &Path, task: &str) -> Vec<String> {
    // none is given of an unfilled stub
    let Some((_, section)) = task_section(dir, task) else {
        return Vec::new();
    };
    let procedure = replaces_plan_review(dir, task);
    let small = !procedure && small_change(root, &section);
    let planned = karo_lane_facts::knobs::review_tier_at(root).at_builder();
    let ask = if small { aims_refusal } else { refusal };
    let of = |t: &str, host: Option<&str>| {
        let part_a = planned && !procedure && !small;
        let approach = approach_refusal(dir, root, t, host, part_a);
        approach.into_iter().chain(ask(dir, t, host, true))
    };
    let mut out: Vec<String> = of(task, None).collect();
    for inside in builds(dir, task) {
        out.extend(of(&inside, Some(task)));
    }
    // the size first, since it is why the rest is asked
    let size = not_small(root, &section).filter(|_| planned && !procedure);
    if let Some(size) = size.filter(|_| !out.is_empty()) {
        out.insert(0, format!("{task}: {size}"));
    }
    out
}

// The code lines the tree changes beside the bound of a small change, so that a builder knows them before the section is written, and a
// line for each thing the hand-in of the tasks held in `root` would refuse as they stand, `changed` the files its work changes; "" where `root` is no builder's held tree.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
pub(super) fn notice(root: &Path, changed: &[String]) -> String {
    let trees = layout::common_dir(root).map_or_else(Vec::new, |c| builder_pool::read(&c));
    let Some(hold) = trees.into_iter().find(|t| !t.free() && t.tree == root) else {
        return String::new();
    };
    karo_os::held::held(|| told_of(root, changed, &hold))
}

// The crates that hold the lane's steps, by how their folders open.
const STEPS: [&str; 3] = [
    "rust/gate/crates/land",
    "rust/gate/crates/lane",
    "rust/gate/crates/task_tick/",
];
const FLOW: &str = "rust/gate/crates/lane_flow/src/flow/";

// The line for a change of the lane's steps that changes no case of the flow test: told, since a rename or a split owes none and only its
// builder can say so. "" for any other change.
// PROCESS: FLOW_TEST_EXTENDED_WITH_LANE.lane_change_extends_flow
pub(super) fn flow_note(changed: &[String]) -> String {
    let rust = |f: &&String| f.ends_with(".rs");
    let test = |f: &str| f.contains("/tests/") || f.ends_with("tests.rs");
    let step = |f: &String| STEPS.iter().any(|s| f.starts_with(s)) && !test(f);
    if changed.iter().filter(rust).any(|f| f.starts_with(FLOW))
        || !changed.iter().filter(rust).any(step)
    {
        return String::new();
    }
    format!("check-process-idents: not refused: a step of the lane changed and no case of the flow test: extend or add the one it alters in this commit ({FLOW}CLAUDE.md says which); a change no case could show owes none\n")
}

// The line that names the guard files among `changed`, whose reason the hand-in asks as `GUARD=`; "" where there is none.
// PROCESS: GUARD_EDIT_STATES_REASON.builders_source_at_hand_in
fn guard_note(changed: &[String]) -> String {
    let named = |f: &&String| karo_paths::guard_files::named(&format!("/{f}"));
    let guards: Vec<&str> = changed.iter().filter(named).map(String::as_str).collect();
    if guards.is_empty() {
        return String::new();
    }
    format!("check-process-idents: the hand-in will ask `GUARD=\"<what the edit does, and why it is legitimate>\"` beside `MSG=`, for {}\n", guards.join(", "))
}

// [`notice`]'s lines for the tree `hold` says is held.
fn told_of(root: &Path, changed: &[String], hold: &builder_pool::Tree) -> String {
    let dirs = capture::features(root);
    // of over a thousand standalone tasks, those these name: each reader below asks for them all, once a run of the checks
    if let Some((_, home)) = dirs.iter().find(|(f, _)| f == STANDALONE) {
        if hold
            .tasks
            .iter()
            .all(|t| own(&hold.feature, t).1.starts_with('S'))
        {
            let ids: Vec<&str> = hold.tasks.iter().map(|t| own(&hold.feature, t).1).collect();
            task_view::hold_named(&root.join(home), &ids);
        }
    }
    // a section that says small change is told its size and not its form again
    let mut said = false;
    let mut whys = finished::owed_of(root, changed, &hold.feature, &hold.tasks, "");
    for held in &hold.tasks {
        let (feature, task) = own(&hold.feature, held);
        let feature = if task.starts_with('S') {
            STANDALONE
        } else {
            feature
        };
        let home = dirs.iter().find(|(f, _)| f == feature);
        let Some(dir) = home.map(|(_, d)| root.join(d)) else {
            continue;
        };
        said |= task_section(&dir, task).is_some_and(|(_, s)| says_small_change(&s));
        whys.extend(section_owes(root, &dir, task));
    }
    let told: String = whys.iter()
        .map(|why| format!("check-process-idents: not refused here, but the hand-in will refuse it unless this is a build half: {why}\n"))
        .collect();
    // past the builder's review tier no section is written
    let planned = karo_lane_facts::knobs::review_tier_at(root).at_builder();
    let size = Some(size_note(root, said)).filter(|s| planned && !s.is_empty());
    size.map_or_else(String::new, |s| format!("check-process-idents: {s}\n"))
        + &told
        + &guard_note(changed)
        + &flow_note(changed)
}
