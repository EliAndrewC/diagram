// `make archive-split F=<feature>` (`karo-gate plan split`): a feature's records cut into parts a session can read. It can be run
// again, and works in this order: the finished plan.md sections (every task ticked) moved to plan-done.md, plan-done.md and
// tasks-done.md folded into parts (`archive::fold`), and the report cut at its tables' rows (`archive::report`).
//
// THE PLAN REVIEW IS CUT NO MORE: its record stands outside git (`features::review_record`), where its size conflicts with nothing. The parts
// cut before, under `archive/plan-review/`, are read still (`archive::review`).

use std::fmt::Write as _;
use std::path::Path;

use karo_records::features::archive;

use super::{fail, said, task};

// The verb: each step in order, its counts said; the first failure is the verb's.
pub(super) fn split(dir: &Path) -> crate::Reply {
    let moved = task::archive(dir, None);
    let step = archive::fold(dir, true).and_then(|mut parts| {
        let report = dir.join(archive::report::REPORT);
        if let Ok(text) = std::fs::read_to_string(&report) {
            parts.extend(archive::report::write(dir, &text)?);
        }
        // the parts are new files, staged because a filing carries tracked changes alone
        archive::stage(dir)?;
        Ok(parts)
    });
    match step {
        Ok(parts) => {
            let mut out = format!(
                "split: {} part(s) written under {}/archive/ (what is where: {}/{})\n",
                parts.len(),
                dir.display(),
                dir.display(),
                archive::NOTE
            );
            if !moved.is_empty() {
                let _ = writeln!(
                    out,
                    "split: {} finished section(s) (every task ticked) moved from plan.md first: {}",
                    moved.len(),
                    moved.join(", ")
                );
            }
            said(out)
        }
        Err(why) => fail(format!("split: {why}\n"), 1),
    }
}

// `make request-split F=` (`karo-gate plan request-split`): the feature's request.md past the size bar on Markdown files, cut into
// `request/` parts, whole dated sections each, the index left in request.md (`archive::request`).
pub(super) fn request(dir: &Path) -> crate::Reply {
    let at = dir.join(archive::request::REQUEST);
    match archive::request::write(dir) {
        Ok(parts) if parts.is_empty() => said(format!(
            "request-split: {} stands as it is - within the {}-byte bar, or no `## ` section left to move\n",
            at.display(),
            archive::MD_BOUND
        )),
        Ok(parts) => {
            let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
            let mut out = format!(
                "request-split: {} is now the index ({} bytes); {} part(s) written:\n",
                at.display(),
                size(&at),
                parts.len()
            );
            for p in &parts {
                let bytes = size(&dir.join(p));
                let over = if bytes > archive::MD_BOUND as u64 {
                    " - one section past the bar, never cut: the GM's words"
                } else {
                    ""
                };
                let _ = writeln!(out, "  {p} ({bytes} bytes){over}");
            }
            said(out)
        }
        Err(why) => fail(format!("request-split: {why}\n"), 1),
    }
}

// `make plan-split F=` (`karo-gate plan plan-split`): the feature's plan.md past the size bar on Markdown files, rolled over: its
// oldest open task sections and then, where that is not enough, the oldest decisions of its head are moved whole into `plan/` parts
// and listed where they stood (`archive::plan_parts`). Every reader of the plan reads the parts too.
pub(super) fn open_plan(dir: &Path) -> crate::Reply {
    use archive::plan_parts;
    let at = dir.join(plan_parts::PLAN);
    let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
    match plan_parts::write(dir) {
        Ok(parts) if parts.is_empty() => said(format!(
            "plan-split: {} stands as it is - within the {}-byte bar, or no open task section or head decision left to move\n",
            at.display(),
            archive::MD_BOUND
        )),
        Ok(parts) => {
            let mut out = format!(
                "plan-split: {} is {} bytes; {} part(s) written:\n",
                at.display(),
                size(&at),
                parts.len()
            );
            for p in &parts {
                let _ = writeln!(out, "  {p} ({} bytes)", size(&dir.join(p)));
            }
            said(out)
        }
        Err(why) => fail(format!("plan-split: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
