// THE EJECTION RECORDED (477 T644's fix-up r588), split from `eject_revert.rs` at the 1,000-line bar: a revert made and moved onto
// its branch written to the lane's log, its repair filed or its arbiter hold said, and the changes reverted beside it carried back.

use std::path::Path;

use l7r_lane::lane_log::write;
use serde_json::json;

use super::super::branches;
use super::untick::Untick;
use super::{back_to, carried_back, ticked_at, Ejected, Ejection};

// The revert `revert` of `e`'s change, moved onto its branch with `withs` reverted beside it and `undone` its untick, written to
// the lane's log - its `revert` line, its `eject` line and its repair (or its arbiter hold) - and each of `withs` carried back
// onto the branch's tip, the tree left detached there.
//
// # Errors
//
// The log or the repairs' file unwritable, or a change of `withs` that cannot be carried back - each a line saying which.
pub(super) fn recorded(
    tree: &Path,
    common: &Path,
    now: &str,
    e: &Ejection,
    revert: String,
    withs: &[String],
    undone: Untick,
) -> Result<Ejected, String> {
    write::append(
        common,
        now,
        "revert",
        &json!({"branch": e.branch, "reverted": e.change, "to": revert, "snapshot": e.snapshot, "with": withs}),
    )?;
    // the tasks the tip held ticked, unticked here or not: the repair stays open against a tick main may still hold (477 T264)
    let ticked = ticked_at(tree, &format!("{revert}^1"), e).join(" ");
    let (unticked, reopened) = (undone.tasks.join(" "), undone.reopened);
    if let Some(trigger) = &e.hold {
        write::append(
            common,
            now,
            "eject",
            &json!({"batch": e.batch, "change": e.change, "repair": null, "why": e.why, "arbiter": trigger,
                    "attempt": e.attempt, "revert": revert, "ticked": ticked, "unticked": unticked, "reopened": reopened}),
        )?;
        let under = json!({"repair": null, "arbiter": trigger});
        let with = withs
            .iter()
            .map(|sha| carried_back(tree, common, now, e, sha, &under))
            .collect::<Result<_, _>>()?;
        let tip = branches::tip(tree, &e.branch)?.unwrap_or_default();
        back_to(tree, &tip)?;
        return Ok(Ejected::Held {
            revert,
            trigger: trigger.clone(),
            with,
        });
    }
    let repair = match &e.repair {
        Some(id) => id.clone(),
        None => write::file_with(
            common,
            now,
            &write::Entry {
                feature: e.feature.clone(),
                tasks: e.tasks.clone(),
                kind: "fix".to_owned(),
                ejected: vec![e.change.clone()],
                batch: e.batch.clone(),
                why: e.why.clone(),
                units: e.units.clone(),
                attempt: e.attempt.clone(),
            },
            &[("ticked", ticked.as_str())][..usize::from(!ticked.is_empty())],
        )?,
    };
    write::append(
        common,
        now,
        "eject",
        &json!({"batch": e.batch, "change": e.change, "repair": repair, "why": e.why, "revert": revert, "ticked": ticked,
                "unticked": unticked, "reopened": reopened}),
    )?;
    // a change that stops is laid back by this same repair, after the failing one (497 T87)
    let under = json!({"repair": repair});
    let mut with = Vec::new();
    for sha in withs {
        with.push(carried_back(tree, common, now, e, sha, &under)?);
    }
    let tip = branches::tip(tree, &e.branch)?.unwrap_or_default();
    back_to(tree, &tip)?;
    Ok(Ejected::Reverted {
        revert,
        repair,
        with,
    })
}
