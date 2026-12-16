// PROCESS: BUILDER_SCHEDULING_POLICY
// THE BUNDLE A HANDOUT NAMES (461 T225; the GM 2026-11-30: "if we find lint errors and then also a runner bug, then I'd expect
// those to all be fixed in the same task regardless"): where the policy's pick is a SMALL unlisted task, up to two more small
// unlisted tasks of its feature that SHARE a touch point with it join it, best ranked first, so one builder's spin-up - its brief,
// tree, pre-warm, a check run of 1-5 minutes and the session's turns - is paid once (on 2026-11-30, 464 T91, T93, T96 and T100
// were four builders for small lane and guard fixes). The bundle is at most [`crate::builder_brief::JOBS_MAX`] tasks, one job each.
//
// A TASK'S TOUCH POINTS are read from its box line alone ([`touches`]): each repository path it names - a crate by its directory
// above `src` or `tests`, a script or a suite by its file, any other path by itself - each `make <target>` the Makefile knows, and
// the GM's words it quotes (40 characters or more: the ask it was filed from, a GUESS knob). SMALL means the line names no new
// mechanism ([`crate::builder_brief::mechanism`], two builders from the start), at most one repository file and at most one make
// target, or is a doc restatement or an audit entry by its words. A line naming no path is small: its title is all there is to
// read, and it shares only what it quotes.
//
// WHY UNLISTED WORK ONLY: a queue entry's crates and files are its author's, who writes a bundle as one line (`T<a>,T<b>`); and a
// done line names only its lead's entry, so a bundled neighbor entry would read READY again after its hand-in. WHY THE LEAD'S
// POINTS ONLY, never a chain: each member is related to the work the policy picked, not to another member.
// GUARD_EDIT_OK: feature 461 T225 - a new operation, the handout's bundle of small related unlisted tasks

use std::collections::BTreeSet;

use super::{Ranked, Source};

// The shortest GM quotation that names the ask a task was filed from: a GUESS knob, set so `'yes please'` names none.
pub const ASK_MIN: usize = 40;
// How much of a quotation keys its ask: two lines quoting one passage agree on its opening even where an apostrophe cut one short.
const ASK_KEY: usize = 60;
// The repository's top directories, which a path named in a line starts with.
const TOPS: [&str; 11] = [
    "rust/",
    "scripts/",
    "tests/",
    "dev/",
    "docs/",
    "specs/",
    "l7r/",
    "pool/",
    "research/",
    ".claude/",
    ".specify/",
];

fn trim(word: &str) -> &str {
    let edge = |c: char| {
        matches!(
            c,
            '(' | ')' | '`' | '\'' | '"' | ',' | ';' | ':' | '.' | '[' | ']'
        )
    };
    word.trim_matches(edge)
}

// A repository path's touch point: `crate <dir>`, `suite <file>`, `script <file>` or `file <path>`.
fn point(path: &str) -> String {
    // GUARD_EDIT_OK: feature 461 T225 - the top directory read without indexing (clippy)
    let parts: Vec<&str> = path.split('/').collect();
    let top = path.split('/').next().unwrap_or_default();
    if top == "rust" {
        if let Some(i) = parts.iter().position(|p| *p == "src" || *p == "tests") {
            return format!("crate {}", parts.get(..i).unwrap_or_default().join("/"));
        }
    }
    let kind = match top {
        "tests" => "suite",
        "scripts" => "script",
        _ => "file",
    };
    format!("{kind} {path}")
}

// The GM's quotations in `line`, each as its ask's key.
fn asks(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (i, _) in line.match_indices("the GM ") {
        let rest = &line[i + 7..];
        let Some(colon) = rest.find(": ").filter(|c| *c <= 20) else {
            continue;
        };
        let rest = &rest[colon + 2..];
        let Some(open) = rest.chars().next() else {
            continue;
        };
        let close = match open {
            '\'' | '"' => open,
            '\u{201c}' => '\u{201d}',
            _ => continue,
        };
        let body = &rest[open.len_utf8()..];
        let text = body.split(close).next().unwrap_or_default().trim();
        if text.chars().count() >= ASK_MIN {
            let key: String = text.chars().take(ASK_KEY).collect();
            out.push(format!("ask {}", key.trim_end()));
        }
    }
    out
}

// THE TOUCH POINTS OF A SMALL TASK, read from its box line `line` (`- [ ] T<n> ...`) with `known` the Makefile's targets; none
// where the task is not small (the module's doc).
#[must_use]
pub fn touches(line: &str, known: &BTreeSet<String>) -> Option<BTreeSet<String>> {
    if crate::builder_brief::mechanism(line, known).is_some() {
        return None;
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let paths: BTreeSet<&str> = words
        .iter()
        .map(|w| trim(w))
        .filter(|w| TOPS.iter().any(|t| w.starts_with(t) && w.len() > t.len()))
        .collect();
    let targets: BTreeSet<&str> = words
        .windows(2)
        .filter(|w| trim(w[0]) == "make")
        .map(|w| trim(w[1]))
        .filter(|t| known.contains(*t))
        .collect();
    let lower = line.to_lowercase();
    let doc = ["restate", "audit entry"].iter().any(|w| lower.contains(w));
    if !doc && (paths.len() > 1 || targets.len() > 1) {
        return None;
    }
    let mut out: BTreeSet<String> = paths.into_iter().map(point).collect();
    out.extend(targets.into_iter().map(|t| format!("make {t}")));
    out.extend(asks(line));
    Some(out)
}

// THE NEIGHBORS `pick` GATHERS from `work` (a ranking, best first, the pick among it): the small unlisted tasks of its feature,
// one task each, sharing a touch point with it, in rank order, up to the brief's jobs less the pick's own; each with the point
// shared. None where the pick is no small unlisted task.
#[must_use]
pub fn neighbors<'a>(pick: &Ranked, work: &[&'a Ranked]) -> Vec<(&'a Ranked, String)> {
    let lone = |r: &Ranked| matches!(r.work.source, Source::Unlisted(_)) && r.work.tasks.len() == 1;
    let Some(mine) = pick.work.touches.as_ref().filter(|_| lone(pick)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for r in work {
        if out.len() + 1 >= crate::builder_brief::JOBS_MAX {
            break;
        }
        if r.work.key != pick.work.key || r.work.tasks == pick.work.tasks || !lone(r) {
            continue;
        }
        let shared = r
            .work
            .touches
            .as_ref()
            .and_then(|t| t.intersection(mine).next());
        if let Some(p) = shared {
            out.push((*r, p.clone()));
        }
    }
    out
}

// `pick` with `members` joined to it: one piece of work, its tasks the lead's first, briefed as one bundle (`T=<a>,<b>` and
// `JOBS=` the count); its classes and benefit the members' too, and its why naming each member with the point it shares.
#[must_use]
pub fn joined(pick: &Ranked, members: &[(&Ranked, String)]) -> Ranked {
    let mut out = pick.clone();
    for (m, _) in members {
        out.work.tasks.extend(m.work.tasks.iter().cloned());
        out.work.perf |= m.work.perf;
        out.work.bugfix |= m.work.bugfix;
        out.work.benefit = out.work.benefit.clone().max(m.work.benefit.clone());
    }
    out.work.command = format!(
        "make builder-brief T={} F={} KIND=fix JOBS={}",
        out.work.tasks.join(","),
        out.work.key,
        out.work.tasks.len()
    );
    let with: Vec<String> = members
        .iter()
        .map(|(m, p)| format!("{} (its {p})", m.work.tasks.join(",")))
        .collect();
    let said = format!("; bundled with {}", with.join(", "));
    out.why.push_str(&said);
    out.short.push_str(&said);
    out
}
