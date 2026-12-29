// How a batch ended on stopping findings files them ([`super`]'s doc, steps 3 and 4), as [`crate::run::seam`]'s loop of the
// reader's [`Desc`], the decider [`next`] and the actor [`super::act`]: the one repair filed, its line written, its builder owed
// where the runner dispatches, and the batch's end line. Whether that end still holds `develop`'s next snapshot is decided here too
// ([`last`], [`holds`]).

use karo_gate_land_base::branches::short;
use karo_gate_reviews::reviews::tier_review::Class;
use serde_json::Value;

use super::super::red::{APART, STARTED};
use super::super::MODE;
use crate::run::seam::Action;

// A stopping finding: its id and class, the commit it is on and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct Finding {
    pub id: String,
    pub class: Class,
    pub on: String,
    pub text: String,
}

// THE DESCRIPTION the reader reads before the step.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub id: String,
    // the snapshot it froze
    pub d: String,
    pub found: Vec<Finding>,
    // the ref the stopped carry kept the fix-up at and its commit ([`super`]'s doc, step 2)
    pub kept: Option<(String, String)>,
    // the repair that stopped carry was filed as
    pub apart: Option<String>,
    // the runner starts the repair's builder (`lane-dispatch=runner`)
    pub dispatches: bool,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // the one entry of these units
    File(Vec<String>),
    // the [`EVENT`] line of this repair
    Line(String),
    // this repair's builder owed, the line said with it
    Owe { repair: String, line: String },
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Outcome {
    Filed(String),
    Line(String),
    // its builder started or not
    Owed { repair: String, started: bool },
}

// THE DECIDER: the next call after `outs`, or the batch's end line.
pub(in crate::run) fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, String> {
    match outs.last() {
        None => Action::Do(Do::File(units(d))),
        Some(Outcome::Filed(repair)) => Action::Do(Do::Line(repair.clone())),
        Some(Outcome::Line(repair)) if d.dispatches => Action::Do(Do::Owe {
            repair: repair.clone(),
            line: said(d, repair, ""),
        }),
        Some(Outcome::Line(repair)) => Action::End(said(d, repair, "")),
        Some(Outcome::Owed { repair, started }) => {
            let how = if *started { STARTED } else { APART };
            Action::End(said(d, repair, &format!(", {how}")))
        }
    }
}

// The repair's units: the findings, then the stopped carry's where one was kept.
fn units(d: &Desc) -> Vec<String> {
    let found = d.found.iter();
    let units = found.map(|f| format!("review {} {}", f.id, f.class.word()));
    units.chain(carried(d)).collect()
}

// The repair's unit for the fix-up the stopped carry kept: taken first by its builder, or, where the stopped carry was filed as a
// repair of its own, named as that repair's, so that it is never picked twice.
fn carried(d: &Desc) -> Option<String> {
    let (kept, carry) = d.kept.as_ref()?;
    Some(match &d.apart {
        Some(r) => format!("carry {kept}: filed apart as repair {r}, whose hand-in carries it"),
        None => format!("carry {kept}: take it first, git cherry-pick -n {carry}"),
    })
}

// The batch's end line, filed as `repair`, `how` its builder stands.
fn said(d: &Desc, repair: &str, how: &str) -> String {
    let text = |f: &Finding| {
        let (class, on) = (f.class.word(), short(&f.on));
        format!("review {} ({class}, on {on}): {}", f.id, f.text)
    };
    let all: Vec<String> = d.found.iter().map(text).chain(carried(d)).collect();
    format!("lane: batch {} (develop's snapshot {}) has stopping tier review finding(s) open on a commit no ejection takes out, its one fix-up spent - {} - ended, nothing landed, nothing ejected (468 T157, the runner's own end in place of the round arbiter's): filed as integrate repair {repair}{how}; no snapshot batch forms until its commit is on develop", d.id, short(&d.d), all.join("; "))
}

// The repair of the last such end of the `lane`'s log (its line's `event`: [`EVENT`], or `red::WHOLE` for a red that names no unit)
// that no snapshot batch has formed since: the one that may hold the next.
pub(in crate::run) fn last<'a>(lane: &'a [Value], event: &str) -> Option<&'a str> {
    let at = lane.iter().rposition(|x| x["event"] == event)?;
    let formed = |x: &Value| x["event"] == "batch" && x["mode"] == MODE;
    (!lane[at..].iter().any(formed)).then(|| lane[at]["repair"].as_str().unwrap_or_default())
}

// Whether that repair holds `develop`'s next snapshot (step 4): answered by a commit (`answered`: whether `develop` holds it), until
// `develop` does; else while it is open - closed with no done line (`make repair-moot`) it holds nothing.
pub(in crate::run) fn holds(answered: Option<bool>, open: &dyn Fn() -> bool) -> bool {
    answered.map_or_else(open, |held| !held)
}

#[cfg(test)]
mod tests;
