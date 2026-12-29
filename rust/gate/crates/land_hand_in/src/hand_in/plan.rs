// The feature's own files rolled over at the hand-in, before the first pass, so that the commit holds each within the md-size bar.
// A builder's plan section is appended by hand, and other sections land on the base while its tree is out, so the plan can pass the
// bar with nobody having written a file too long; on `staging` it would turn every batch of the lane red. Past the bar, plan.md
// rolls over into its `plan/` parts (`archive::plan_parts` of `karo_records`, `make plan-split`'s own step, which stages them); the
// open tasks, the request and the histories of the process decisions it changes likewise, each below. The crates' row indexes are sorted into their parts here too, past the bar or
// not ([`guides_rolled`]).

use std::fmt::Write as _;
use std::path::Path;

use karo_records::features::archive::{history_parts, plan_parts, request, MD_BOUND};

use crate::guides;

// The stubs dropped and each file rolled over in `tree`, which holds the work of `tasks` of `feature` staged on its base; what the
// hand-in says of it, "" where nothing changed.
// PROCESS: MARKDOWN_SIZE_CAPPED.one_writer_rolls
pub(super) fn rolled(tree: &Path, feature: &str, tasks: &[String]) -> Result<String, String> {
    // no stub of a task the base closed meanwhile comes back with the work
    let back = stubs::brought_back(tree)?;
    // a filled section takes the place of its task's stub filed meanwhile, before the plan's size is read
    let stubs = match karo_gate_task_base::place::spec_dir(tree, feature) {
        Some(dir) => stubs::dropped(tree, &dir, tasks)?,
        None => String::new(),
    };
    Ok(back
        + &stubs
        + &plan_rolled(tree, feature)?
        + &request_rolled(tree, feature)?
        + &histories_rolled(tree)?
        + &guides_rolled(tree)?)
}

// The plan's roll-over; what the hand-in says of it, "" where it stood within the bar or the tree holds no plan of the feature.
fn plan_rolled(tree: &Path, feature: &str) -> Result<String, String> {
    let Some(dir) = karo_gate_task_base::place::spec_dir(tree, feature)
        .filter(|d| d.join(plan_parts::PLAN).is_file())
    else {
        return Ok(String::new());
    };
    let parts = plan_parts::write(&dir)?;
    if parts.is_empty() {
        return Ok(String::new());
    }
    // the directory from the root, open or closed
    let rel = karo_records::features::lookup::place_of(&dir).1;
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
fn request_rolled(tree: &Path, feature: &str) -> Result<String, String> {
    let Some(dir) = karo_gate_task_base::place::spec_dir(tree, feature)
        .filter(|d| d.join(request::REQUEST).is_file())
    else {
        return Ok(String::new());
    };
    let parts = request::write(&dir)?;
    if parts.is_empty() {
        return Ok(String::new());
    }
    // the directory from the root, open or closed
    let rel = karo_records::features::lookup::place_of(&dir).1;
    Ok(format!(
        "hand-in: {rel}/request.md was past the {MD_BOUND}-byte md-size bar, so it was split (make request-split, 477 T294): its oldest dated sections moved whole into {}\n",
        parts.iter().map(|p| format!("{rel}/{p}")).collect::<Vec<_>>().join(", ")
    ))
}

// Each process decision's history the work changed, past the bar, rolled over into its `history/` parts ([`history_parts`]); what the
// hand-in says of each.
fn histories_rolled(tree: &Path) -> Result<String, String> {
    let under = "docs/process/";
    let args = ["diff", "--cached", "--name-only", "HEAD", "--", under];
    let changed = super::must(tree, &args)?;
    let said = history_parts::rolled(tree, changed.lines())?;
    Ok(said.iter().map(|l| format!("hand-in: {l}\n")).collect())
}

// The crates' row indexes rolled over by topic: for each `rust/gate/crates/<crate>/CLAUDE.md` or `guide/` part the work changed
// against the base, its rows moved by topic into the parts its index lists ([`guides::roll`]) and the files written staged; what
// the hand-in says of each crate, "" where none moved. It runs on every hand-in touching an index, within the bar or not, so a row
// written in the index for a topic a part claims goes there.
fn guides_rolled(tree: &Path) -> Result<String, String> {
    let changed = super::must(
        tree,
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
        let written = guides::roll(&tree.join(&dir))?;
        if written.is_empty() {
            continue;
        }
        let paths: Vec<String> = written.iter().map(|w| format!("{dir}/{w}")).collect();
        let mut add = vec!["add", "--"];
        add.extend(paths.iter().map(String::as_str));
        super::must(tree, &add)?;
        let _ = writeln!(
            said,
            "hand-in: {dir}/CLAUDE.md, a crate's row index, rolled over by topic (477 T423): rows moved into {}",
            paths.iter().filter(|p| !p.ends_with("/CLAUDE.md")).cloned().collect::<Vec<_>>().join(", ")
        );
    }
    Ok(said)
}

mod stubs;
