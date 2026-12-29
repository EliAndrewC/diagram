// PROCESS: BUILDER_STEP_WEIGHED.row_judged
// Every step a builder pays for stands in `rust/gate/crates/checks/builder-steps.json` with what it catches, what it costs and who approved it,
// because a step added to every builder is paid for many times a day while the fault that prompted it was seen once.
//
// It is asked where `staging` is promoted to `develop` (`make builder-steps`, which the correctness tier runs after its own checks) and
// nowhere in a builder: a check of what builders pay must not be one more thing they pay for.
//
// What it finds stops promotion in one case alone: a step the GM had taken out. All else, a step its figures or its reader refused too, is a line [`FILED`] of a
// green run, of which the correctness tier files a task (`lane_tier`'s `snapshot/ruled.rs`).
//
// One thing is told sooner: a change that takes a page builders read past its row, or adds a step or an ask of the brief that no row
// covers, or has a refused row ask more, hears so from `check md-size`, which runs in its tree already ([`told`]). It is a note: no red, no verdict waited for.
//
// - `ran.rs`: the steps the tree's own recipe, hand-in, brief and builder files hold.
// - `list.rs`: the list read, and what is wrong with it.
// - `readers.rs`: who is reading a row, by the lane's log.
// - `should.rs`: what a step should take, stated on its row.
// - `worth.rs`: whether a step pays for itself, by its row's figures.
// - `cost.rs`: what each step took in a day, against what its row states.

use std::fmt::Write as _;
use std::path::Path;

use super::Outcome;

pub(super) mod cost;
mod list;
mod ran;
pub mod readers;
mod should;
mod worth;

pub(super) const USAGE_LOG_TOOL: &str = "check-builder-steps";
const USAGE: &str = "usage: karo-gate check builder-steps ROOT [--daily | --cost YYYY-MM-DD|told | --judge STEP adopt|refuse BY]\n";
// The list, under the root.
const LIST: &str = "rust/gate/crates/checks/builder-steps.json";
// What opens the line of a fault that is filed and stops nobody; its JSON record follows, `step` and `what`.
const FILED: &str = "check-builder-steps: TO FILE ";

// `karo-gate check builder-steps ...`.
pub(super) fn cli(args: &[String]) -> Outcome {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let now = karo_gate_core::record::repo::utc_now();
    let answer = match words.as_slice() {
        [root] => checked(Path::new(root)),
        [root, "--daily"] => return daily(Path::new(root), &now),
        [root, "--cost", "told"] => cost::common(Path::new(root)).map(|c| cost::lately(&c)),
        [root, "--cost", day] => costed(Path::new(root), day),
        [root, "--judge", step, verdict @ ("adopt" | "refuse"), by] => list::judge(
            Path::new(root),
            step,
            verdict,
            by,
            now.get(..10).unwrap_or(&now),
        ),
        _ => return Outcome::usage(USAGE),
    };
    match answer {
        Ok(said) => Outcome::out(said),
        Err(why) => Outcome::refuse(why),
    }
}

// What the change since `since` itself asks of every builder past the list, in its pages, its steps and its brief: a note, for `check
// md-size` to say.
// PROCESS: BUILDER_STEP_WEIGHED.own_page_told
pub(super) fn told(root: &Path, since: &str, changed: &[(String, Option<String>)]) -> String {
    let anew =
        ran::added(root, since).and_then(|new| Ok(list::told_anew(&list::read(root)?, &new)));
    // what cannot be read is promotion's to say
    pages_told(root, since, changed)
        + &anew.ok().flatten().unwrap_or_default()
        + &refused_told(root, since)
}

// The rows that the change since `since` has ask more than they did, and that a reader refused or their own figures do.
// PROCESS: BUILDER_STEP_WEIGHED.own_page_told
fn refused_told(root: &Path, since: &str) -> String {
    let before = karo_gate_core::record::repo::git_show(root, since, LIST);
    let Some(before) = before.and_then(|t| list::parsed(&t)) else {
        return String::new();
    };
    let rows = list::read(root).unwrap_or_default();
    let read = |f: &str| std::fs::read_to_string(root.join(f)).ok();
    list::told_refused(&rows, &before, &read).concat()
}

// What `changed`, each document a change touches with the path a move took it from, asks of every builder past its row, a line a page.
// Nothing where no page builders read is among them, or the list cannot be read: promotion says that.
// PROCESS: BUILDER_STEP_WEIGHED.own_page_told
fn pages_told(root: &Path, since: &str, changed: &[(String, Option<String>)]) -> String {
    let pages: Vec<_> = changed.iter().filter(|(f, _)| ran::is_read(f)).collect();
    if pages.is_empty() {
        return String::new();
    }
    let rows = list::read(root).unwrap_or_default();
    let said = pages.into_iter().filter_map(|(page, from)| {
        let now = std::fs::read_to_string(root.join(page)).ok()?;
        let old = from.as_ref().unwrap_or(page);
        // a document moved in from where no builder read it is new to them, whole
        let stood =
            ran::is_read(old).then(|| karo_gate_core::record::repo::git_show(root, since, old));
        let was = stood.flatten().unwrap_or_default();
        list::told_of(&rows, page, &ran::page(&was), &ran::page(&now))
    });
    said.collect()
}

// The check: green with what it noticed and what is to be filed, or with that every problem that stops promotion.
fn checked(root: &Path) -> Result<String, String> {
    let rows = list::read(root)?;
    let ran = ran::steps(root)?;
    let moves = || cost::common(root).map_or_else(|_| Vec::new(), |c| readers::moves(&c));
    let found = list::problems(root, &rows, &ran, &moves);
    let noted = found.noted.iter();
    let noted = noted.map(|n| format!("check-builder-steps: note - {n}\n"));
    let filed = found.filed.iter();
    let filed = filed.map(|(step, what)| {
        let record = serde_json::json!({"step": step, "what": what});
        format!("{FILED}{record}\n")
    });
    let noted: String = noted.chain(filed).collect();
    let found = found.holds;
    if found.is_empty() {
        let mut said = format!(
            "check-builder-steps: {} steps listed, none that stops promotion\n",
            rows.len()
        ) + &noted;
        for step in list::idle(&rows, &ran) {
            let _ = writeln!(said, "check-builder-steps: note - {step:?} is listed and no longer runs; take its row out with the next change here");
        }
        return Ok(said);
    }
    let mut said = noted;
    for f in &found {
        let _ = writeln!(said, "check-builder-steps: {f}");
    }
    let _ = writeln!(said, "check-builder-steps: {} problem(s) with {LIST} that stop promotion. First ask whether the step need be a builder's at all: docs/process/builder-step-checklist.md", found.len());
    Err(said)
}

// The check, then the day's costs told to the coordinating session. A cost that cannot be read turns no promotion red.
fn daily(root: &Path, now: &str) -> Outcome {
    let told = list::read(root).and_then(|rows| cost::tell(root, &rows, now));
    let told = told.unwrap_or_else(|why| {
        format!("check-builder-steps: the day's costs were not read: {why}\n")
    });
    match checked(root) {
        Ok(said) => Outcome::out(said + &told),
        Err(why) => Outcome::refuse(why + &told),
    }
}

// One day's costs, a row a step.
fn costed(root: &Path, day: &str) -> Result<String, String> {
    let rows = list::read(root)?;
    let common = cost::common(root)?;
    let took = cost::day(&common, day, &list::commands(&rows));
    Ok(cost::table(&rows, &took) + &cost::busy(&common, day) + "\n")
}

#[cfg(test)]
mod tests;
