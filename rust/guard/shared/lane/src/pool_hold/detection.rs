// A GAP FOUND BY HAND IS WORKED AT ONCE (477 T626; the GM 2026-12-16, 477 request.md 'a gap found by hand': "And then that task
// gets, like, immediately worked, or at least immediately added to the queue of tasks that we are actively working now?"): a task
// `make task-add DETECTION=1` files - its box tagged `[detection]`, by the session or by a builder - is held by no filing hold
// ([`detected`] in place of [`super::hold_filed_as`]): not the pause's, not `make pool-hold FILINGS=on`'s, not the run list's end.
// Under a run list it joins the list at once, after the names `make prioritize` put at its head and before every other; with
// none the scheduling policy ranks it first after an owed repair (`builder_queue::policy`'s detection class). Its filing time is
// recorded in [`FILE`] in the git common directory, which `make lane` reads for each open detection task's age ([`filed`]).
// WHY: on 2026-12-16 477 T597, T606, T611, T613, T614, T617 and T625 were each put first by hand, several held as filed or ranked
// behind the stall they detect.
// GUARD_EDIT_OK: feature 477 T626 - adding an operation, a [detection] filing held by no filing hold, its time recorded

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

// The detection filings' record, in the git common directory: `{"<feature> T<n>": "<utc filed>", ...}`.
pub const FILE: &str = "pool-detection.json";

// Each detection task filed under `common` with the time it was filed, by name (`477 T626`); none where the record is absent or
// does not parse.
#[must_use]
pub fn filed(common: &Path) -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(o)) => o
            .into_iter()
            .filter_map(|(k, v)| Some((k, v.as_str()?.to_owned())))
            .collect(),
        _ => BTreeMap::new(),
    }
}

// PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
// The detection task `name` (`477 T626`) of the kind `kind` (its tag's word, none for no tag), filed at `utc`: its time recorded
// (a name filed before keeps its first), and under a run list it joins the list after its prioritized head and the detection tasks filed before it - its kind and that
// kind's follow depth recorded, `run-follow-depth`'s for no kind (490 T66) - never held. Its line for the filing's reply.
//
// # Errors
// The record's or the hold file's path and the write's error, where it cannot be written.
pub fn detected(
    common: &Path,
    name: &str,
    utc: &str,
    kind: Option<&str>,
) -> Result<String, String> {
    let mut all = filed(common);
    all.entry(name.to_owned()).or_insert_with(|| utc.to_owned());
    let p = common.join(FILE);
    let scratch = common.join(format!("{FILE}.{}.tmp", std::process::id()));
    std::fs::write(&scratch, serde_json::json!(all).to_string() + "\n")
        .and_then(|()| std::fs::rename(&scratch, &p))
        .map_err(|e| format!("{}: {e}", p.display()))?;
    let paused = super::paused(common).map_or(String::new(), |z| {
        format!(
            " - the pool is paused ({}): it is offered first once make pool-resume lifts it",
            z.reason
        )
    });
    let Some(mut r) = super::run::read(common) else {
        return Ok(format!(
            "detection: {name} is held by no filing hold - the scheduling policy ranks it first after an owed repair and make prioritize's names (477 T626){paused}\n"
        ));
    };
    let at = if let Some(at) = r.place(name) {
        at
    } else {
        let at = r
            .tasks
            .iter()
            .take_while(|t| r.priority.contains(t) || (all.contains_key(*t) && *t != name))
            .count();
        r.tasks.insert(at, name.to_owned());
        let k = kind.and_then(|w| l7r_base::change_kind::KINDS.iter().find(|k| k.word == w));
        // 490 T66: no kind takes run-follow-depth (the decision's default 2), as `make pool-run` gives a listed task of none
        let depth = match k {
            Some(k) => k.follow_depth,
            None => crate::tiers::whole(common, crate::tiers::RUN_FOLLOW_DEPTH)?,
        };
        r.depth.insert(name.to_owned(), depth);
        if let Some(k) = k {
            r.kind.insert(name.to_owned(), k.word.to_owned());
        }
        super::write_run(common, Some(&r))?;
        at
    };
    Ok(format!(
        "detection: {name} is held by no filing hold - it joins the run list at place {}, after make prioritize's names (477 T626), make pool-run lists it{paused}\n",
        at + 1
    ))
}

#[cfg(test)]
mod tests;
