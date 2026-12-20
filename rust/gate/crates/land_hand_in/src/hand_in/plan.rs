// THE OPEN PLAN ROLLED OVER AT THE HAND-IN (477 T328): a builder's plan section is appended by hand, so after the work is applied
// onto the base, the hand-in's feature's plan.md past the md-size bar - the builder's own section, or the sections landed on the
// base since its tree was handed out - rolls over into its `plan/` parts (`l7r_records`'s `archive::plan_parts`, 477 T238, `make
// plan-split`'s own step, which stages them) before the first pass, so the commit holds plan.md within the bar. WHY: 477 T238's
// hand-in split 477's plan.md by hand on `staging`'s text, at 48,580 bytes against its 25,108-byte row (2026-12-09), every lane batch
// red on it meanwhile (ask:lane-370-stuck-on-rows-naming-no-change).

use std::fmt::Write as _;

use l7r_records::features::archive::{plan_parts, request, tasks_parts, MD_BOUND};

use super::Hand;
use crate::guides;

// The roll-over of `hand`'s feature's plan in its tree; what the hand-in says of it, "" where it stood within the bar (or the tree
// holds no spec directory of the feature).
pub(super) fn rolled(hand: &Hand) -> Result<String, String> {
    // 494 T68: no stub of a task the base closed meanwhile comes back with the work
    let back = stubs::brought_back(&hand.tree)?;
    // 477 T542: a filled section takes the place of its task's stub filed meanwhile, before the plan's size is read
    let stubs = match l7r_gate_task_base::place::spec_dir(&hand.tree, hand.f.feature()) {
        Some(dir) => stubs::dropped(&hand.tree, &dir, hand.f.tasks())?,
        None => String::new(),
    };
    Ok(back
        + &stubs
        + &plan_rolled(hand)?
        + &tasks_rolled(hand)?
        + &request_rolled(hand)?
        + &guides_rolled(hand)?)
}

// THE OPEN TASKS ROLLED OVER AT THE HAND-IN (477 T330), as the plan is: the hand-in's feature's tasks.md past the md-size bar - the
// boxes the builder filed, or those landed on the base since - rolls over into its `tasks/` parts (`l7r_records`'s
// `archive::tasks_parts`, which stages them); what the hand-in says of it, "" where it stood within the bar.
fn tasks_rolled(hand: &Hand) -> Result<String, String> {
    let Some(dir) = l7r_gate_task_base::place::spec_dir(&hand.tree, hand.f.feature())
        .filter(|d| d.join(tasks_parts::SERIES.file).is_file())
    else {
        return Ok(String::new());
    };
    let parts = tasks_parts::write(&dir)?;
    if parts.is_empty() {
        return Ok(String::new());
    }
    // the directory from the root, either layout (498 T03)
    let rel = l7r_records::features::lookup::place_of(&dir).1;
    Ok(format!(
        "hand-in: {rel}/tasks.md was past the {MD_BOUND}-byte md-size bar, so it rolled over (477 T330): its oldest open tasks moved whole into {}\n",
        parts.iter().map(|p| format!("{rel}/{p}")).collect::<Vec<_>>().join(", ")
    ))
}

// The plan's roll-over (477 T328), [`rolled`]'s first half.
fn plan_rolled(hand: &Hand) -> Result<String, String> {
    let Some(dir) = l7r_gate_task_base::place::spec_dir(&hand.tree, hand.f.feature())
        .filter(|d| d.join(plan_parts::PLAN).is_file())
    else {
        return Ok(String::new());
    };
    let parts = plan_parts::write(&dir)?;
    if parts.is_empty() {
        return Ok(String::new());
    }
    // the directory from the root, either layout (498 T03)
    let rel = l7r_records::features::lookup::place_of(&dir).1;
    let mut said = String::new();
    let _ = writeln!(
        said,
        "hand-in: {rel}/plan.md was past the {MD_BOUND}-byte md-size bar, so it rolled over (make plan-split, 477 T328): its oldest open sections moved whole into {}",
        parts.iter().map(|p| format!("{rel}/{p}")).collect::<Vec<_>>().join(", ")
    );
    Ok(said)
}

// THE REQUEST SPLIT AT THE HAND-IN (477 T411, RN-190), as the plan and the open tasks roll: the hand-in's feature's request.md past the
// md-size bar - the GM's words a builder quoted in, or those filed on the base since - cut into its `request/` parts by `make
// request-split`'s own step (`l7r_records`'s `archive::request::write`, 477 T294, which stages them); what the hand-in says of it, ""
// where it stood within the bar.
fn request_rolled(hand: &Hand) -> Result<String, String> {
    let Some(dir) = l7r_gate_task_base::place::spec_dir(&hand.tree, hand.f.feature())
        .filter(|d| d.join(request::REQUEST).is_file())
    else {
        return Ok(String::new());
    };
    let parts = request::write(&dir)?;
    if parts.is_empty() {
        return Ok(String::new());
    }
    // the directory from the root, either layout (498 T03)
    let rel = l7r_records::features::lookup::place_of(&dir).1;
    Ok(format!(
        "hand-in: {rel}/request.md was past the {MD_BOUND}-byte md-size bar, so it was split (make request-split, 477 T294): its oldest dated sections moved whole into {}\n",
        parts.iter().map(|p| format!("{rel}/{p}")).collect::<Vec<_>>().join(", ")
    ))
}

// THE CRATES' ROW INDEXES ROLLED OVER BY TOPIC AT THE HAND-IN (477 T423, RN-190): each `rust/gate/crates/<crate>/CLAUDE.md` or `guide/`
// part the work changed against the base, its rows moved by topic into the parts its index lists ([`guides::roll`]) and the files
// written staged; what the hand-in says of each crate, "" where none moved. Run on every hand-in touching an index, within the bar
// or not, so a row written in the index for a topic a part claims goes there.
fn guides_rolled(hand: &Hand) -> Result<String, String> {
    let changed = super::must(
        &hand.tree,
        &[
            "diff",
            "--cached",
            "--name-only",
            "HEAD",
            "--",
            guides::CRATES,
        ],
    )?;
    let mut said = String::new();
    for dir in guides::crates_of(&changed.lines().map(str::to_owned).collect::<Vec<_>>()) {
        let written = guides::roll(&hand.tree.join(&dir))?;
        if written.is_empty() {
            continue;
        }
        let paths: Vec<String> = written.iter().map(|w| format!("{dir}/{w}")).collect();
        let mut add = vec!["add", "--"];
        add.extend(paths.iter().map(String::as_str));
        super::must(&hand.tree, &add)?;
        let _ = writeln!(
            said,
            "hand-in: {dir}/CLAUDE.md, a crate's row index, rolled over by topic (477 T423): rows moved into {}",
            paths.iter().filter(|p| !p.ends_with("/CLAUDE.md")).cloned().collect::<Vec<_>>().join(", ")
        );
    }
    Ok(said)
}

mod stubs;
