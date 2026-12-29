// `make past-cases`: WHETHER THE CHANGES THAT ADD OR CHANGE A RULE SAY HOW MANY PAST CASES THEY WOULD HAVE CAUGHT, by the task files `develop`
// holds. Counted are the closed tasks of such a rule, not withdrawn, that closed after the first promotion of `develop` that held the
// question, since no tool asked it before. UNANSWERED are those with neither counts nor `none on record`; REASKED the percent refused for it
// twice or more, by the lines that `make decide` and the hand-in keep (`past_cases.rs` of the plan crate); COUNTED those that give counts.
//
// A task closes once: a feature's move to `specs/closed/` adds its files again under another path, so the earliest addition of a file of
// its name is taken. One built inside another task answers there.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::scatter;
use karo_gate_plan::plan::questions::past_cases::{said_of, Past, LOG};
use karo_gate_plan::plan::questions::{changes_a_rule, CHANGE};
use karo_gate_plan::plan::rule;
use karo_records::features::change_block::TITLES;
use karo_records::features::lookup::{features, At, Which};
use karo_records::features::task_file::{listed, Listed};
use karo_records::features::task_view::WITHDRAWN;
use karo_text::names::STANDALONE;

use super::finished::said;
use super::looks::take::{promoted, rows, utc};
use crate::checks::{git_text, Outcome};

// When `develop` first held the question, by its promotions; none where it does not yet.
fn asked_since(root: &Path, common: &Path) -> Option<f64> {
    let tips = promoted(common);
    let title = TITLES[TITLES.len() - 1];
    let holds =
        |tip: &str| git_text(root, &["show", &format!("{tip}:{}", CHANGE.page())]).contains(title);
    let first = tips.partition_point(|(_, tip)| !holds(tip));
    tips.get(first).map(|(at, _)| *at)
}

// When each closed task's file was first added on `develop`, by its name.
fn closings(root: &Path, develop: &str) -> BTreeMap<String, f64> {
    let args = [
        "log",
        "--format=@%ct",
        "--name-only",
        "--no-renames",
        "--diff-filter=A",
        develop,
        "--",
        concat!(":(glob)specs", "/closed/standalone-tasks/*.md"),
        concat!(":(glob)specs", "/**/tasks/closed/*.md"),
    ];
    let (mut out, mut at) = (BTreeMap::new(), 0.0);
    // newest first, so the last word on a name is its earliest addition
    for line in git_text(root, &args).lines() {
        if let Some(when) = line.strip_prefix('@') {
            at = when.parse().unwrap_or(0.0);
        } else if let Some(name) = line.rsplit('/').next() {
            out.insert(name.to_owned(), at);
        }
    }
    out
}

// `file`'s task as a history entry names it.
fn named(file: &Listed) -> String {
    let id = file.id();
    let feature = id.strip_prefix('F').and_then(|r| r.split_once('.'));
    said(feature.map_or(STANDALONE, |(f, _)| f), id)
}

// What `file`'s task says of past cases, in its own file or in that of another of `all` it was built inside.
fn answer(file: &Listed, all: &[Listed]) -> Option<Past> {
    let own = file.id().rsplit('.').next().unwrap_or_default();
    let read = |f: &Listed, whose| said_of(&f.task.as_ref().ok()?.text, whose);
    let home = |f: &Listed| f.id().split_once('.').map(|(h, _)| h.to_owned());
    read(file, None).or_else(|| {
        let mut hosts = all.iter().filter(|f| home(f) == home(file));
        hosts.find_map(|f| read(f, Some(own)))
    })
}

// The report on `develop` as `root` sees it, its figures alone with `count`.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted
#[must_use]
pub fn report(root: &Path, count: bool) -> Outcome {
    let common = karo_text::layout::common_dir(root).unwrap_or_else(|| root.join(".git"));
    let develop = karo_os::work_base::of(root);
    let Some(since) = asked_since(root, &common) else {
        return Outcome::out(
            "UNANSWERED 0 REASKED 0 COUNTED 0: develop does not hold the question yet\n".to_owned(),
        );
    };
    let homes = features(At::Rev(root, develop), Which::All).unwrap_or_default();
    let homes = std::iter::once(None).chain(homes.iter().map(Some));
    let all: Vec<Listed> = homes
        .flat_map(|h| listed(At::Rev(root, develop), h).unwrap_or_default())
        .collect();
    let closed = closings(root, develop);
    let after = |f: &&Listed| {
        let at = closed.get(&format!("{}.md", f.id()));
        !f.open && at.is_some_and(|t| *t >= since)
    };
    let ours = |f: &&Listed| {
        f.task.as_ref().is_ok_and(|t| {
            t.other(WITHDRAWN).is_none() && t.other(rule::FIELD).is_some_and(changes_a_rule)
        })
    };
    let refusals = std::fs::read_to_string(common.join(LOG)).unwrap_or_default();
    let refusals: Vec<_> = rows(&refusals).collect();
    let (mut counted, mut unanswered, mut twice, mut n) = (0, 0, 0, 0);
    let mut md = String::new();
    for file in all.iter().filter(after).filter(ours) {
        let task = named(file);
        let own = refusals.iter().filter(|r| r["task"] == task.as_str());
        let refused = own.count();
        n += 1;
        twice += usize::from(refused > 1);
        let says = match answer(file, &all) {
            Some(Past::Counted(share)) => {
                counted += 1;
                share
            }
            Some(Past::NoneOnRecord) => "none on record".to_owned(),
            _ => {
                unanswered += 1;
                "UNANSWERED".to_owned()
            }
        };
        let _ = writeln!(md, "  {task}: {says}; refused for it {refused} time(s)");
    }
    let percent = (100 * twice + n / 2) / n.max(1);
    let rest = if count { "" } else { &md };
    Outcome::out(format!(
        "UNANSWERED {unanswered} REASKED {percent}{} COUNTED {counted}, of {n} landed since {}\n{rest}",
        scatter::behind(scatter::share(twice, n)),
        utc(since)
    ))
}

#[cfg(test)]
mod tests;
