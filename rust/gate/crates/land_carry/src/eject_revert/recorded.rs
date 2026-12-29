// Records an ejection once its revert has moved the branch: the lane's log, the repair or the arbiter's hold, and the changes
// reverted beside it carried back.

use std::path::Path;

use karo_lane::lane_log::write;
use serde_json::json;

use super::super::branches;
use super::untick::Untick;
use super::{back_to, carried_back, ticked_at, Ejected, Ejection};

// Writes the revert `revert` of `e`'s change to the lane's log, with its `revert` line, its `eject` line and its repair or arbiter
// hold. `withs` are the changes reverted beside it, each carried back onto the branch's tip, and `undone` is what the untick did. The
// tree is left detached at the branch's tip.
//
// # Errors
//
// In one line: a log or repairs' file that cannot be written, or a change of `withs` whose carry back is refused.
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
    // every task the tip held ticked, unticked by the revert or not: the repair must stay open against a tick main may still hold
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
    // a change whose carry back stops is laid back by this same repair, after the failing one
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
