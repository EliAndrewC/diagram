// The feature's own files rolled over at the hand-in, before the first pass, so that the commit holds each within the md-size bar.
// A builder's plan section is appended by hand, and other sections land on the base while its tree is out, so the plan can pass the
// bar with nobody having written a file too long; on `staging` it would turn every batch of the lane red. Past the bar, plan.md
// rolls over into its `plan/` parts (`archive::plan_parts` of `l7r_records`, `make plan-split`'s own step, which stages them); the
// open tasks and the request likewise, each below. The crates' row indexes are sorted into their parts here too, past the bar or
// not ([`guides_rolled`]).

use std::fmt::Write as _;

use l7r_records::features::archive::{plan_parts, request, tasks_parts, MD_BOUND};

use super::Hand;
use crate::guides;

// The stubs dropped and each file rolled over in `hand`'s tree; what the hand-in says of it, "" where nothing changed.
// PROCESS: MARKDOWN_SIZE_CAPPED.one_writer_rolls
pub(super) fn rolled(hand: &Hand) -> Result<String, String> {
    // no stub of a task the base closed meanwhile comes back with the work
    let back = stubs::brought_back(&hand.tree)?;
    // a filled section takes the place of its task's stub filed meanwhile, before the plan's size is read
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

// The open tasks rolled over, as the plan is: the feature's tasks.md past the bar, with the boxes the builder filed or those landed
// on the base since, into its `tasks/` parts (`archive::tasks_parts`, which stages them); what the hand-in says of it, "" where it
// stood within the bar.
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
    // the directory from the root, whichever layout of `specs/` it stands in
    let rel = l7r_records::features::lookup::place_of(&dir).1;
    Ok(format!(
        "hand-in: {rel}/tasks.md was past the {MD_BOUND}-byte md-size bar, so it rolled over (477 T330): its oldest open tasks moved whole into {}\n",
        parts.iter().map(|p| format!("{rel}/{p}")).collect::<Vec<_>>().join(", ")
    ))
}

// The plan's roll-over; what the hand-in says of it, "" where it stood within the bar or the tree holds no plan of the feature.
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
    // the directory from the root, whichever layout of `specs/` it stands in
    let rel = l7r_records::features::lookup::place_of(&dir).1;
    let mut said = String::new();
    let _ = writeln!(
        said,
        "hand-in: {rel}/plan.md was past the {MD_BOUND}-byte md-size bar, so it rolled over (make plan-split, 477 T328): its oldest open sections moved whole into {}",
        parts.iter().map(|p| format!("{rel}/{p}")).collect::<Vec<_>>().join(", ")
    );
    Ok(said)
}

// The request split, as the plan and the open tasks roll: the feature's request.md past the bar, with the GM's words a builder
// quoted in or those filed on the base since, cut into its `request/` parts by `make request-split`'s own step
// (`archive::request::write`, which stages them); what the hand-in says of it, "" where it stood within the bar.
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
    // the directory from the root, whichever layout of `specs/` it stands in
    let rel = l7r_records::features::lookup::place_of(&dir).1;
    Ok(format!(
        "hand-in: {rel}/request.md was past the {MD_BOUND}-byte md-size bar, so it was split (make request-split, 477 T294): its oldest dated sections moved whole into {}\n",
        parts.iter().map(|p| format!("{rel}/{p}")).collect::<Vec<_>>().join(", ")
    ))
}

// The crates' row indexes rolled over by topic: for each `rust/gate/crates/<crate>/CLAUDE.md` or `guide/` part the work changed
// against the base, its rows moved by topic into the parts its index lists ([`guides::roll`]) and the files written staged; what
// the hand-in says of each crate, "" where none moved. It runs on every hand-in touching an index, within the bar or not, so a row
// written in the index for a topic a part claims goes there.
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
