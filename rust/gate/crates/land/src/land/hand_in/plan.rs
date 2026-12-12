//! THE OPEN PLAN ROLLED OVER AT THE HAND-IN (477 T328): a builder's plan section is appended by hand, so after the work is applied
//! onto the base, the hand-in's feature's plan.md past the md-size bar - the builder's own section, or the sections landed on the
//! base since its tree was handed out - rolls over into its `plan/` parts (`l7r_shared`'s `archive::plan_parts`, 477 T238, `make
//! plan-split`'s own step, which stages them) before the first pass, so the commit holds plan.md within the bar. WHY: 477 T238's
//! hand-in split 477's plan.md by hand on `staging`'s text, at 48,580 bytes against its 25,108-byte row (2026-12-09), every lane batch
//! red on it meanwhile (ask:lane-370-stuck-on-rows-naming-no-change).

use std::fmt::Write as _;

use l7r_shared::speckit::archive::{plan_parts, request, tasks_parts, MD_BOUND};

use super::Hand;

/// The roll-over of `hand`'s feature's plan in its tree; what the hand-in says of it, "" where it stood within the bar (or the tree
/// holds no spec directory of the feature).
pub(super) fn rolled(hand: &Hand) -> Result<String, String> {
    Ok(plan_rolled(hand)? + &tasks_rolled(hand)? + &request_rolled(hand)?)
}

/// THE OPEN TASKS ROLLED OVER AT THE HAND-IN (477 T330), as the plan is: the hand-in's feature's tasks.md past the md-size bar - the
/// boxes the builder filed, or those landed on the base since - rolls over into its `tasks/` parts (`l7r_shared`'s
/// `archive::tasks_parts`, which stages them); what the hand-in says of it, "" where it stood within the bar.
fn tasks_rolled(hand: &Hand) -> Result<String, String> {
    let Some(dir) = l7r_gate_task::tick::spec_dir(&hand.tree, hand.f.feature())
        .filter(|d| d.join(tasks_parts::SERIES.file).is_file())
    else {
        return Ok(String::new());
    };
    let parts = tasks_parts::write(&dir)?;
    if parts.is_empty() {
        return Ok(String::new());
    }
    let rel = format!("specs/{}", super::super::name_of(&dir));
    Ok(format!(
        "hand-in: {rel}/tasks.md was past the {MD_BOUND}-byte md-size bar, so it rolled over (477 T330): its oldest open tasks moved whole into {}\n",
        parts.iter().map(|p| format!("{rel}/{p}")).collect::<Vec<_>>().join(", ")
    ))
}

/// The plan's roll-over (477 T328), [`rolled`]'s first half.
fn plan_rolled(hand: &Hand) -> Result<String, String> {
    let Some(dir) = l7r_gate_task::tick::spec_dir(&hand.tree, hand.f.feature())
        .filter(|d| d.join(plan_parts::PLAN).is_file())
    else {
        return Ok(String::new());
    };
    let parts = plan_parts::write(&dir)?;
    if parts.is_empty() {
        return Ok(String::new());
    }
    let rel = format!("specs/{}", super::super::name_of(&dir));
    let mut said = String::new();
    let _ = writeln!(
        said,
        "hand-in: {rel}/plan.md was past the {MD_BOUND}-byte md-size bar, so it rolled over (make plan-split, 477 T328): its oldest open sections moved whole into {}",
        parts.iter().map(|p| format!("{rel}/{p}")).collect::<Vec<_>>().join(", ")
    );
    Ok(said)
}

/// THE REQUEST SPLIT AT THE HAND-IN (477 T411, RN-190), as the plan and the open tasks roll: the hand-in's feature's request.md past the
/// md-size bar - the GM's words a builder quoted in, or those filed on the base since - cut into its `request/` parts by `make
/// request-split`'s own step (`l7r_shared`'s `archive::request::write`, 477 T294, which stages them); what the hand-in says of it, ""
/// where it stood within the bar.
fn request_rolled(hand: &Hand) -> Result<String, String> {
    let Some(dir) = l7r_gate_task::tick::spec_dir(&hand.tree, hand.f.feature())
        .filter(|d| d.join(request::REQUEST).is_file())
    else {
        return Ok(String::new());
    };
    let parts = request::write(&dir)?;
    if parts.is_empty() {
        return Ok(String::new());
    }
    let rel = format!("specs/{}", super::super::name_of(&dir));
    Ok(format!(
        "hand-in: {rel}/request.md was past the {MD_BOUND}-byte md-size bar, so it was split (make request-split, 477 T294): its oldest dated sections moved whole into {}\n",
        parts.iter().map(|p| format!("{rel}/{p}")).collect::<Vec<_>>().join(", ")
    ))
}
