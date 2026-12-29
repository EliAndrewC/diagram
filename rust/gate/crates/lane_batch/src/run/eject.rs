// A batch's ejections: a red's changes filed as repair entries before their `eject` lines (`file_groups`, which the halving's `red`
// and `inferred` ejections call too), the tripwire's hold ([`trip`]), a green set whose push failed twice ([`integrate`]), a red
// that names no unit ([`unnamed`]), and a change whose carry stopped, in conflict or not ([`conflicted`]).

use std::path::Path;

use karo_lane::repair_type::{INTEGRATE, ON_TOP};
use serde_json::{json, Value};

use super::{all_hand_ins, short, spec_of, stopped, HandIn, Lane, Redden, ATTEMPTS};
use crate::ask::ask_in;
use crate::log;
use crate::repairs;
use crate::tripwire::{self, Trip};

// A green set whose push failed twice: the changes of `todo` filed as one repair entry of kind `integrate` a feature ([`whole`]),
// with `why` `push`, `units` the landing's push line and `attempt` the second attempt's file, which holds the push's output.
// Returns the batch's one `owed` line, which the caller writes after the `landed` line. The runner is not stopped: the fresh
// builder's hand-in supersedes the set, and the lane goes on with the next batch.
pub fn integrate(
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

// The `why` of a carried batch's repair of a red that names no unit (`Fin::Whole` in `red.rs`).
pub const WHY_UNNAMED: &str = karo_queue::builder_queue::repairs::staged::WHY_UNNAMED;

// A red that names no unit: cargo could not load the workspace, or a preflight failed. No change is named, and a halving cannot
// find a fault that no change holds alone, so the set is never halved. The changes of `todo` are filed as one repair entry of kind
// `integrate` a feature ([`whole`]), with `why` [`WHY_UNNAMED`], no units and `attempt` the red attempt's file. Returns the batch's
// one `owed` line, which the caller writes after the `landed` line. The runner is not stopped: the fresh builder's hand-in
// supersedes the set.
pub fn unnamed(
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

// The whole of `todo` filed as one repair entry of kind `integrate` a feature, since a set may hold several features' changes and
// an entry names one feature, whose queue its builder is handed from. An entry's `tasks` are the tasks of that feature's changes.
// Each entry is filed before its `eject` lines (`repairs`' doc). Returns what each filed: `<feature> <tasks> filed as repair <r>`.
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
        let r = repairs::file(l.common, &karo_gate_core::record::repo::utc_now(), &entry)?;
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

// The repair a ruling asks for: each hold of a stopped batch whose ruling the clone now records is
// filed as one repair entry (`why` `arbiter`, its units the ruling, `attempt` the trigger), then an `eject` line for each held
// change naming it (`of_batch`, `crate::tripwire`'s doc) and one `owed` line. True where one was filed. A kill between the entry
// and its lines files it again under the same id (`repairs::file`). The clone is the coordinator's tree
// ([`Lane::coordinator_tree`]), never the common directory's parent, which may be the main checkout.
//
// A held change that nothing reverted still stands on `staging` ([`stands`]). Its entry is of kind `integrate`, whose builder works on
// top of it (`Repair::ruled_on_top`): one of kind `fix` would have the change applied a second time, which stops in conflict where
// later work moved its lines.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead
pub fn file_ruled(l: &Lane) -> Result<bool, String> {
    let mut filed = false;
    let lane = log::read(l.common);
    for h in crate::tripwire::awaiting(&lane) {
        let dir = karo_gate_core::spec_dir::dir(&l.coordinator_tree(), &h.spec);
        let rulings = karo_check_rounds::checks::arbiter::rulings_of(&dir);
        let Some(ruling) = rulings.get(&h.trigger) else {
            continue;
        };
        let units = crate::tripwire::units(ruling);
        let entry = repairs::Entry {
            feature: h.spec.clone(),
            tasks: h.tasks.clone(),
            kind: if stands(&lane, &h) { INTEGRATE } else { "fix" }.to_owned(),
            ejected: h.changes.clone(),
            batch: h.batch.clone(),
            why: "arbiter".to_owned(),
            units: units.clone(),
            attempt: h.trigger.clone(),
        };
        let r = repairs::file(l.common, &karo_gate_core::record::repo::utc_now(), &entry)?;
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

// Whether the hold `h` left its change standing on `staging`: its batch's `eject` line of the change has the mark [`ON_TOP`].
fn stands(lane: &[Value], h: &tripwire::Held) -> bool {
    lane.iter().any(|x| {
        x["event"] == "eject"
            && x["batch"] == h.batch.as_str()
            && x[ON_TOP] == true
            && h.changes.iter().any(|c| x["change"] == c.as_str())
    })
}

// A placed red's ejection: the `attribute` line, then each placed change as a repair entry of its own (`why` `red`, with its
// units), filed and held as [`file_groups`] says. Returns the ejected commits. A red the record cannot place is halved, never
// ejected here.
pub fn eject(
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

// Each of `groups` filed as a repair entry of its own before its `eject` lines (`repairs`' doc), with one `owed` line an entry
// naming it and the attempt file; `red` is the attempt the ejection rests on. A group with a task that this ejection pins a second
// time or later (`crate::tripwire`) files no repair: once the other groups are filed, [`trip`] holds it for the round arbiter and
// stops the runner. Returns the ejected commits.
pub fn file_groups(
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
    // each group's trips, read before any line of this ejection is written: the pins that count are other batches'
    let (history, entries, hand_ins) = (
        log::read(l.common),
        repairs::read(l.common),
        all_hand_ins(l.common),
    );
    let trips: Vec<Vec<Trip>> = groups
        .iter()
        .map(|(hs, _, why)| {
            // a first-pass refusal is no pin, so it trips nothing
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
        // the entry names its own change's feature, which in a set of several need not be the one the attempt was filed under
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
        let r = repairs::file(l.common, &karo_gate_core::record::repo::utc_now(), &entry)?;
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

// The `why` of a change that a first-pass row names: routed to its builder with the whole row, which holds the command that answers
// it. It is not in [`tripwire::PINS`], so it pins nothing and trips nothing.
pub const REFUSAL: &str = "refusal";

// An ejection's group: its changes, its units and its `why`.
pub type Group<'a> = (Vec<&'a HandIn>, Vec<String>, &'static str);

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

// A change whose carry stopped, filed as one repair entry of kind `integrate`: `why` `conflict` with the `conflict`ing files as its
// units, or, where no path conflicted, `why` `carry` with the carry's own stop lines (a carry that stopped on the lane's own tree
// never comes here). `attempt` is the carry's output, kept as `attempts/<batch>-carry-<sha>.log`. Then its `eject` line (neither
// `why` pins: `tripwire::PINS`) and one `owed` line. The runner is not stopped: the fresh builder's hand-in supersedes the change,
// and the batch goes on.
pub fn conflicted(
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
    let r = repairs::file(l.common, &karo_gate_core::record::repo::utc_now(), &entry)?;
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

// The tripwire fired (`crate::tripwire`'s doc): each held change gets an `eject` line with no repair and the trigger it waits on,
// the round arbiter is asked with the attempt files (`make arbiter-ask` in the lane's tree), a `stop` line is written, and the
// runner is stopped through [`stopped`], which writes the one `owed` line.
//
// A batch whose held changes are of several features asks and writes a `stop` line once for each, and the runner stops once: the
// ruling is recorded in the held task's own feature, where the next step reads it and files the repair
// (`file_ruled`), so an ask under the attempt's filing feature would be answered where nothing looks.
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
