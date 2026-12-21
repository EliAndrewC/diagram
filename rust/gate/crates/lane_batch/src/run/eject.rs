// A batch's EJECTIONS (feature 461 T15, T18, T19, T24; split out of `run.rs` at the 1,000-line bar): a red's changes filed as
// repair entries before their `eject` lines (`file_groups`, which the halving's `red` and `inferred` ejections call too), the
// tripwire's hold ([`trip`]), a green set whose push failed twice ([`integrate`]), a red that names no unit ([`unnamed`], 499 T48), and a change whose carry stopped in conflict
// ([`conflicted`], 461 T25).

use std::path::Path;

use serde_json::json;

use super::{all_hand_ins, short, spec_of, stopped, HandIn, Lane, Redden, ATTEMPTS};
use crate::ask::ask_in;
use crate::log;
use crate::repairs;
use crate::tripwire::{self, Trip};

// A GREEN SET WHOSE PUSH FAILED TWICE (461 T19, D7's table): every change of `todo` filed as ONE repair entry of kind `integrate`
// A FEATURE ([`whole`]), `why` `push` - `units` the landing's push line, `attempt` the second attempt's file, the push's output; the
// batch's one `owed` line, returned for the `landed` line to be followed by. Never `stopped`: the fresh builder's hand-in supersedes
// the set (D7), and the lane goes on with the next batch.
pub(super) fn integrate(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    push: &str,
    attempt: &str,
) -> Result<String, String> {
    let filed = whole(l, (id, tree), todo, ("push", &[push.to_owned()], attempt))?;
    Ok(format!(
        "lane: batch {id} green but its push failed twice - {} (integrate, push: {push}) - make builder-next hands it to a fresh builder: {attempt}",
        filed.join(", ")
    ))
}

// The `why` of a carried batch's repair of a red that names no unit (499 T48, `red.rs`'s `Fin::Whole`).
pub(super) const WHY_UNNAMED: &str = l7r_queue::builder_queue::repairs::staged::WHY_UNNAMED;

// A RED THAT NAMES NO UNIT (499 T48, `red.rs`'s doc; 499 T34 the snapshot batch's): cargo's workspace load or a preflight failed, so
// no change is named and a halving cannot find a fault no change holds alone - every change of `todo` filed as ONE repair entry of
// kind `integrate` a feature ([`whole`]), `why` [`WHY_UNNAMED`], no units, `attempt` the red attempt's file, never halved; the batch's
// one `owed` line, returned for the `landed` line to be followed by. Never `stopped`: the fresh builder's hand-in supersedes the set.
pub(super) fn unnamed(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    red: &Redden,
) -> Result<String, String> {
    let filed = whole(l, (id, tree), todo, (WHY_UNNAMED, &[], &red.attempt))?;
    Ok(format!(
        "lane: batch {id} red at attempt {} in no unit, so on no change: not halved (499 T48) - {} (integrate, {WHY_UNNAMED}) - make builder-next hands it to a fresh builder: {}",
        red.n,
        filed.join(", "),
        red.attempt
    ))
}

// The whole of `todo` filed as ONE repair entry of kind `integrate` A FEATURE (461 T101: a set may hold several features' changes, and
// an entry names one feature, whose queue its builder is handed from) - `tasks` that feature's changes', with `why`, `units` and
// `attempt` - each before its `eject` lines (`repairs`' doc); what each filed, `<feature> <tasks> filed as repair <r>`.
fn whole(
    l: &Lane,
    (id, tree): (&str, &Path),
    todo: &[&HandIn],
    (why, units, attempt): (&str, &[String], &str),
) -> Result<Vec<String>, String> {
    let mut filed: Vec<String> = Vec::new();
    for feature in super::features(todo) {
        let own: Vec<&&HandIn> = todo.iter().filter(|h| h.feature == feature).collect();
        let tasks: Vec<String> = own.iter().flat_map(|h| h.tasks.clone()).collect();
        let entry = repairs::Entry {
            feature: spec_of(tree, id, &feature)?,
            tasks: tasks.clone(),
            kind: "integrate".to_owned(),
            ejected: own.iter().map(|h| h.commit.clone()).collect(),
            batch: id.to_owned(),
            why: why.to_owned(),
            units: units.to_vec(),
            attempt: attempt.to_owned(),
        };
        let r = repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
        for h in own {
            l.append(
                "eject",
                &json!({"batch": id, "change": h.commit, "repair": r, "why": why}),
            )?;
        }
        filed.push(format!("{feature} {} filed as repair {r}", tasks.join(" ")));
    }
    Ok(filed)
}

// THE RULING'S REPAIR (461 T18, D7's table): each hold of a stopped batch whose ruling the clone's `specs/<spec>/arbiter.jsonl`
// now records filed as ONE repair entry (`why` `arbiter`, its units the ruling, `attempt` the trigger), then an `eject` line of each
// held change naming it (`of_batch`, `crate::tripwire`'s doc) and one `owed` line; true where one was filed. A kill between the entry
// and its lines files it again under the same id (`repairs::file`). The clone is the coordinator's tree ([`Lane::coordinator_tree`], 463
// T050), never the common directory's parent, which in the develop branch layout is the main checkout.
pub(super) fn file_ruled(l: &Lane) -> Result<bool, String> {
    let mut filed = false;
    for h in crate::tripwire::awaiting(&log::read(l.common)) {
        let dir = l7r_gate_core::spec_dir::dir(&l.coordinator_tree(), &h.spec);
        let rulings = l7r_check_rounds::checks::arbiter::rulings_of(&dir);
        let Some(ruling) = rulings.get(&h.trigger) else {
            continue;
        };
        let units = crate::tripwire::units(ruling);
        let entry = repairs::Entry {
            feature: h.spec.clone(),
            tasks: h.tasks.clone(),
            kind: "fix".to_owned(),
            ejected: h.changes.clone(),
            batch: h.batch.clone(),
            why: "arbiter".to_owned(),
            units: units.clone(),
            attempt: h.trigger.clone(),
        };
        let r = repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
        for c in &h.changes {
            l.append(
                "eject",
                &json!({"of_batch": h.batch, "change": c, "repair": r, "why": "arbiter"}),
            )?;
        }
        let feature = h.spec.split('-').next().unwrap_or_default();
        let line = format!(
            "lane: the round arbiter ruled {} {} - {feature} {} of batch {} filed as repair {r} (arbiter: {}) - make builder-next hands it to a fresh builder",
            h.trigger,
            ruling["ruling"].as_str().unwrap_or_default(),
            h.tasks.join(" "),
            h.batch,
            units.join(", ")
        );
        l.append("owed", &json!({"batch": h.batch, "line": line}))?;
        filed = true;
    }
    Ok(filed)
}

// A PLACED RED'S EJECTION (D6 step 2, D7): the `attribute` line, then each placed change as a repair entry of its own (`why` `red`,
// its units) - each entry filed before its `eject` lines (`repairs`' doc), then one `owed` line an entry, naming it and the attempt
// file. The ejected commits, returned. A group a task of which this ejection pins a SECOND time (461 T18, `crate::tripwire`) files no
// repair: once every other group is filed, [`trip`] holds it for the round arbiter and stops the runner. A red the record cannot
// place is halved, never ejected here (461 T24).
pub(super) fn eject(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    red: &Redden,
    placed: &[(usize, Vec<String>)],
) -> Result<Vec<String>, String> {
    let groups: Vec<Group> = placed
        .iter()
        .map(|(i, units)| (vec![todo[*i]], units.clone(), "red"))
        .collect();
    let candidates: Vec<&str> = groups
        .iter()
        .flat_map(|(hs, _, _)| hs.iter().map(|h| h.commit.as_str()))
        .collect();
    l.append(
        "attribute",
        &json!({"batch": id, "candidates": candidates, "how": "record"}),
    )?;
    file_groups(l, id, tree, red, &groups)
}

// Each of `groups` filed as a repair entry of its own before its `eject` lines, one `owed` line an entry, its red read in `red`
// (the attempt it rests on); a group a task of which this ejection pins a SECOND time (461 T18) is held by [`trip`] once the others
// are filed. The ejected commits, returned.
pub(super) fn file_groups(
    l: &Lane,
    id: &str,
    tree: &Path,
    red: &Redden,
    groups: &[Group],
) -> Result<Vec<String>, String> {
    let asker = |spec: &str, subject: &str, why: &str, files: &str| {
        ask_in(tree, spec, subject, why, files, &red.attempt)
    };
    filed(l, id, (tree, red), groups, &asker)
}

// The round arbiter's ask of a hold: the spec, the subject, the why and the attempt files, to what its `make` answered.
type Asker<'a> = dyn Fn(&str, &str, &str, &str) -> String + 'a;

// [`file_groups`], the round arbiter asked by `asker`.
fn filed(
    l: &Lane,
    id: &str,
    (tree, red): (&Path, &Redden),
    groups: &[Group],
    asker: &Asker,
) -> Result<Vec<String>, String> {
    let candidates: Vec<&str> = groups
        .iter()
        .flat_map(|(hs, _, _)| hs.iter().map(|h| h.commit.as_str()))
        .collect();
    // each group's trips, read before any line of this ejection is written (the pins are other batches')
    let (history, entries, hand_ins) = (
        log::read(l.common),
        repairs::read(l.common),
        all_hand_ins(l.common),
    );
    let trips: Vec<Vec<Trip>> = groups
        .iter()
        .map(|(hs, _, why)| {
            // a refusal pins nothing (461 T109): it trips nothing
            hs.iter()
                .filter(|_| tripwire::PINS.contains(why))
                .flat_map(|h| {
                    tripwire::trips(&history, &entries, &hand_ins, &h.feature, &h.tasks, id)
                })
                .collect()
        })
        .collect();
    let mut held: Vec<(&Group, &[Trip])> = Vec::new();
    for (group, trip) in groups.iter().zip(&trips) {
        if !trip.is_empty() {
            held.push((group, trip));
            continue;
        }
        let (hs, units, why) = group;
        let tasks: Vec<String> = hs.iter().flat_map(|h| h.tasks.clone()).collect();
        // the entry names ITS change's feature, not the attempt's filing one (461 T101: a batch holds several)
        let own = hs.first().map_or("", |h| h.feature.as_str());
        let entry = repairs::Entry {
            feature: spec_of(tree, id, own)?,
            tasks: tasks.clone(),
            kind: "fix".to_owned(),
            ejected: hs.iter().map(|h| h.commit.clone()).collect(),
            batch: id.to_owned(),
            why: (*why).to_owned(),
            units: units.clone(),
            attempt: red.attempt.clone(),
        };
        let r = repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
        for h in hs {
            l.append(
                "eject",
                &json!({"batch": id, "change": h.commit, "repair": r, "why": why}),
            )?;
        }
        let feature = hs.first().map_or("", |h| h.feature.as_str());
        let line = format!(
            "lane: batch {id} {} at attempt {} - {feature} {} ejected as repair {r} ({}) - make builder-next hands it to a fresh builder: {}",
            if *why == REFUSAL { "refused" } else { "red" },
            red.n,
            tasks.join(" "),
            said(group),
            red.attempt
        );
        l.append("owed", &json!({"batch": id, "line": line}))?;
    }
    if held.is_empty() {
        return Ok(candidates.into_iter().map(str::to_owned).collect());
    }
    trip(l, id, (tree, red), &held, asker)
}

// The `why` of a change a first-pass row names (461 T109): routed to its builder with the row, whole, for its command; not in
// [`tripwire::PINS`], so it pins nothing and trips nothing.
pub(super) const REFUSAL: &str = "refusal";

// An ejection's group: its changes, its units and its `why`.
pub(super) type Group<'a> = (Vec<&'a HandIn>, Vec<String>, &'static str);

// A group's `<why>: <units>`, or that the record names none.
fn said(group: &Group) -> String {
    let (_, units, why) = group;
    let named = if units.is_empty() {
        "the record names none".to_owned()
    } else {
        units.join(", ")
    };
    format!("{why}: {named}")
}

// A CARRY'S REPAIR (461 T25, D7's table; data-model.md, "A repair entry"): the change `h` as ONE repair entry of kind
// `integrate` - `why` `conflict`, `units` the `conflict`ing files, or, where its carry stopped with no conflicting path but not on
// the lane's own tree (Decision 4), `why` `carry`, `units` the carry's own stop lines - `attempt` the carry's own output kept as
// `attempts/<batch>-carry-<sha>.log`; then its `eject` line (neither `why` pins: `tripwire::PINS`) and one `owed` line. Never
// `stopped`: the fresh builder's hand-in supersedes the change, and the batch goes on.
pub(super) fn conflicted(
    l: &Lane,
    id: &str,
    tree: &Path,
    h: &HandIn,
    conflict: &[String],
    output: &str,
) -> Result<(), String> {
    let spec = spec_of(tree, id, &h.feature)?;
    let dir = l.common.join(log::DIR).join(ATTEMPTS);
    let kept = dir.join(format!("{id}-carry-{}.log", short(&h.commit)));
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(&kept, output);
    let attempt = kept.to_string_lossy().into_owned();
    let (why, units) = if conflict.is_empty() {
        ("carry", stop_lines(output))
    } else {
        ("conflict", conflict.to_vec())
    };
    let entry = repairs::Entry {
        feature: spec,
        tasks: h.tasks.clone(),
        kind: "integrate".to_owned(),
        ejected: vec![h.commit.clone()],
        batch: id.to_owned(),
        why: why.to_owned(),
        units: units.clone(),
        attempt: attempt.clone(),
    };
    let r = repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
    l.append(
        "eject",
        &json!({"batch": id, "change": h.commit, "repair": r, "why": why}),
    )?;
    let line = format!(
        "lane: batch {id}'s carry of {} stopped{} - {} {} ejected as repair {r} (integrate, {why}: {}) - make builder-next hands it to a fresh builder; the rest of the batch goes on: {attempt}",
        short(&h.commit),
        if conflict.is_empty() { "" } else { " in conflict" },
        h.feature,
        h.tasks.join(" "),
        units.join(", ")
    );
    l.append("owed", &json!({"batch": id, "line": line}))
}

// The carry's own stop lines in its `output` (its `carry:` and `land:` lines; none where it said none).
fn stop_lines(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|x| x.starts_with("carry:") || x.starts_with("land:"))
        .map(str::to_owned)
        .collect()
}

// THE TRIPWIRE FIRED (461 T18, D6 step 4; `crate::tripwire`'s doc): each held change's `eject` line with no repair and the trigger
// it waits on, `make arbiter-ask` in the lane's tree with the two attempt files (its output beside the attempt's, `.arbiter.log`),
// the batch's `stop` line, and the runner stopped through [`stopped`] - its one `owed` line. A HOLD A FEATURE (461 T101): the ask
// and its `stop` line are the held task's own feature's, never the attempt's filing one - the ruling is recorded in that feature's
// `arbiter.jsonl`, where the next step reads it (`file_ruled`) and its repair entry is filed - so a batch whose held changes are of
// several features asks once for each, and stops once.
fn trip(
    l: &Lane,
    id: &str,
    (tree, red): (&Path, &Redden),
    held: &[(&Group, &[Trip])],
    asker: &Asker,
) -> Result<Vec<String>, String> {
    let of = |g: &Group| g.0.first().map_or("", |h| h.feature.as_str()).to_owned();
    let mut features: Vec<String> = Vec::new();
    for (g, _) in held {
        if !features.contains(&of(g)) {
            features.push(of(g));
        }
    }
    let mut lines: Vec<String> = Vec::new();
    for feature in features {
        let own: Vec<(&Group, &[Trip])> = held
            .iter()
            .filter(|(g, _)| of(g) == feature)
            .copied()
            .collect();
        let spec = spec_of(tree, id, &feature)?;
        lines.push(ask(l, id, red, &own, &spec, asker)?);
    }
    stopped(l, id, lines.join(" | "))
}

// One feature's hold of [`trip`]: its `eject` lines, its ask under `spec`, its `stop` line; the line the runner stops with.
fn ask(
    l: &Lane,
    id: &str,
    red: &Redden,
    held: &[(&Group, &[Trip])],
    spec: &str,
    asker: &Asker,
) -> Result<String, String> {
    let trips: Vec<Trip> = held.iter().flat_map(|(_, t)| t.iter().cloned()).collect();
    let changes: Vec<&HandIn> = held.iter().flat_map(|(g, _)| g.0.iter().copied()).collect();
    let feature = changes.first().map_or("", |h| h.feature.as_str());
    let subject = tripwire::subject(feature, &trips);
    let trigger = format!("ask:{subject}");
    for ((hs, _, why), _) in held {
        for h in hs {
            l.append(
                "eject",
                &json!({"batch": id, "change": h.commit, "repair": null, "why": why, "arbiter": trigger, "attempt": red.attempt}),
            )?;
        }
    }
    let files = tripwire::files(&trips, &red.attempt).join(" ");
    let tasks: Vec<String> = changes.iter().flat_map(|h| h.tasks.clone()).collect();
    let reds: Vec<String> = held.iter().map(|(g, _)| said(g)).collect();
    let mut before: Vec<&str> = trips.iter().map(|t| t.before.batch.as_str()).collect();
    before.dedup();
    let pin = trips.iter().map(|t| t.n).max().unwrap_or(2);
    let why = format!(
        "{feature} {} was ejected red by the landing lane again (pin {pin}): batch {}, then batch {id} at attempt {} ({}). The lane filed no second repair. Rule: continue (the work its repair then does), accept, or a process fault.",
        tasks.join(" "),
        before.join(", "),
        red.n,
        reds.join("; ")
    );
    let asked = asker(spec, &subject, &why, &files);
    let shas: Vec<&str> = changes.iter().map(|h| h.commit.as_str()).collect();
    l.append(
        "stop",
        &json!({"batch": id, "why": "arbiter", "trigger": trigger, "spec": spec, "tasks": tasks, "held": shas, "attempts": files}),
    )?;
    Ok(format!(
        "lane: batch {id} stopped at attempt {} - {feature} {} red again ({}; pinned before in batch {}), no repair filed: the round arbiter is owed {trigger} - {asked}; once make arbiter-ruled records its ruling, make lane-start files its repair (why arbiter)",
        red.n,
        tasks.join(" "),
        reds.join("; "),
        before.join(", ")
    ))
}

#[cfg(test)]
mod tests;
