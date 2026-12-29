// What a plan review's blocks cite, and where each id's text is found: the ids named as this feature's, as another feature's or task's, and
// as another source's.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use karo_records::features::lookup::is_home;
use karo_text::names::{key_for, key_of, STANDALONE};
use serde_json::{Map, Value};

use super::super::sections::{leading_tasks, re, task_sections};
use super::section::{is_task, own_tasks, section_ids_out};
use super::{
    all_requirements, expand_ranges, paragraphs, plans_of, read, specs_of, DECISION, IDS, NAMED,
    QUALIFIED,
};

// The names whose possessive is the reviewed feature's own: "the spec's", "plan.md's", "the GM's", "the amendment's", "this feature's" and
// "every page's" name the feature's own documents, where "house style's" and "the claims gate's" name another's. `feature` is own after any
// word ("this feature's", "the reviewed feature's"), since another feature is named by its number. A name misread as another's costs a NOT
// FOUND line, never a wrong text.
const OWN_NAMES: [&str; 19] = [
    "spec",
    "spec.md",
    "plan",
    "plan.md",
    "plan-done.md",
    "tasks.md",
    "request",
    "request.md",
    "research.md",
    "gm",
    "amendment",
    "reopening",
    "review",
    "session",
    "task",
    "section",
    "block",
    "page",
    "feature",
];

// A decision a task section writes for itself, indented or not, its `T<n>-` label optional (`  - **D3. The sampler names itself.**`,
// `- **T306-D2, ...**`): what a block defines, and what another task's section is read for.
pub(super) static SECTION_DECISION: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?m)^[ \t]*(?:#{2,4} |- \*\*|\*\*|- (?=D\d+[a-z]? - ))(?:[ST]\d+[a-z]?-)?(D\d+[a-z]?)(?: - |\*\*|\.|,| |$)",
    )
});
// A task's labeled decision, `T259-D1`, `451 T259-D1` or `F451.T259-D1`: the feature group 1, the task group 2, the decision group 3.
static LABEL: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?<![-\w])(?:F?(\d{3})(?:\s+|\.))?([ST]\d+[a-z]?)-(D\d+[a-z]?)\b"));
// The task a qualified run names before it, `451 T274's D3`.
static RUN_TASK: LazyLock<Regex> = LazyLock::new(|| re(r"\b([ST]\d+[a-z]?)'s\s"));

// The line a cited id stands on when it is not found where it is named.
fn not_found(rid: &str, why: &str) -> String {
    format!("- **{rid}**: NOT FOUND - {why}; the bundle has only the blocks' own words of it.\n")
}

// `rid`'s text in a feature's directory: a decision from its plans, else its spec (an older feature may keep its decisions in `spec.md`); a
// requirement from its spec, else its plans. The spec is `spec.md` and its parts.
fn lookup(dir: &Path, rid: &str) -> Option<String> {
    let (plans, specs) = ([plans_of(dir)], specs_of(dir));
    let text = |map: &Map<String, Value>| map.get(rid).and_then(Value::as_str).map(str::to_owned);
    if rid.starts_with('D') {
        plans
            .iter()
            .chain(&specs)
            .find_map(|t| text(&paragraphs(t, &DECISION)))
    } else {
        text(&all_requirements(&specs)).or_else(|| text(&all_requirements(&plans)))
    }
}

// `task`'s own section in the feature's directory `dir`, or in the standalone tasks' home: from plan.md, then plan-done.md and its archive,
// then the task's own file, open or closed. An archived section is read from the parts the archive's index names for `task`: the tick moves
// every ticked task's section, so a cited task is mostly an archived one, and a feature's whole archive can be megabytes.
fn section_of(dir: &Path, task: &str) -> Option<String> {
    use karo_records::features::{archive, task_view};
    // `task_sections` gives a task with no heading of its own the first heading that mentions it: in plan.md that is another task's
    // section while the task's own stands archived, so a section counts only where its heading leads with the task (as show.rs's)
    let own = |text: &str| {
        task_sections(text).remove(task).filter(|s| {
            leading_tasks(
                s.lines()
                    .next()
                    .unwrap_or("")
                    .trim_start_matches('#')
                    .trim(),
            )
            .contains(&task)
        })
    };
    own(&read(&dir.join("plan.md")))
        .or_else(|| {
            own(&archive::task_text(
                &archive::files(dir),
                archive::PLAN_DONE,
                task,
            ))
        })
        .or_else(|| {
            let files = super::super::once::files(dir);
            let section = task_view::section(task_view::holding(&files, task)?);
            (!section.is_empty()).then_some(section)
        })
}

// Why `section_of` found nothing for `task` of the feature named `name`.
fn no_section(name: &str, task: &str) -> String {
    if is_home(name) {
        return format!("no standalone task {task} has a section in a file of its own; a feature's task is cited with its number, `451 T9`");
    }
    format!("feature {name} has no {task} section in its plan.md or plan-done.md, nor in a file of its own")
}

// `task`'s section in the feature named `name`, as a line for the reviewer says it: a standalone task's by its id alone.
fn section_name(name: &str, task: &str) -> String {
    if is_home(name) {
        format!("{task}'s section")
    } else {
        format!("{task}'s section in feature {name}")
    }
}

// `rid` as `task`'s section in a feature's directory writes it, or the line saying where it is not: never the feature's plan-level decision
// of that name. An id the section only names, or the task's own file outside it, as a ruling names a review's finding, is
// given by the lines that name it, under a line saying so.
fn in_task(dir: &Path, task: &str, rid: &str) -> String {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let Some(section) = section_of(dir, task) else {
        return not_found(rid, &no_section(&name, task));
    };
    if let Some(text) = paragraphs(&section, &SECTION_DECISION)
        .get(rid)
        .and_then(Value::as_str)
    {
        return text.to_owned();
    }
    // the rulings that close a task's file are no part of its section
    let whole =
        karo_records::features::task_view::file_of(dir, task).map_or(section, |(p, _)| read(&p));
    let naming: Vec<&str> = whole
        .lines()
        .filter(|l| ids_in(l).iter().any(|i| i == rid))
        .collect();
    if naming.is_empty() {
        let place = section_name(&name, task);
        return not_found(rid, &format!("{place} holds no {rid}"));
    }
    format!(
        "- **{rid}**: {task}'s section writes no decision of that id; its lines that name it:\n\n{}\n",
        naming.join("\n")
    )
}

// What a line for the reviewer calls `whose`, `451`, `451 T274` or `standalone S12`: a standalone task by its id, since it has no feature.
fn whose_name(whose: &str) -> String {
    match whose.split_once(' ') {
        Some((STANDALONE, task)) => task.to_owned(),
        _ => format!("feature {whose}"),
    }
}

// Feature `no`'s one directory in the tree `spec_dir` stands in, in either specs layout, or why there is none.
fn dir_of(spec_dir: &Path, no: &str) -> Result<PathBuf, String> {
    let root = karo_records::features::lookup::place_of(spec_dir).0;
    let at = karo_records::features::lookup::At::Tree(&root);
    match karo_records::features::lookup::feature(at, no) {
        Ok(f) => Ok(root.join(f.path)),
        Err(why) => Err(why.to_string()),
    }
}

// Each (feature, id) another feature's requirement or decision, from that feature's one directory, under a line naming it; one not found
// there, or a feature with no one directory, is named as not found, never dropped without a word.
fn foreign(spec_dir: &Path, others: &[(String, String)]) -> Vec<String> {
    let mut out = Vec::new();
    for (whose, rid) in others {
        // `451 T274`: that task's section of feature 451.
        let (no, task) = whose
            .split_once(' ')
            .map_or((whose.as_str(), None), |(n, t)| (n, Some(t)));
        let moved = task.and_then(|t| moved_to(spec_dir, no, t));
        let (no, task) = moved
            .as_ref()
            .map_or((no, task), |(f, t)| (f.as_str(), Some(t.as_str())));
        let text = match (dir_of(spec_dir, no), task) {
            (Err(why), _) => not_found(rid, &why),
            (Ok(hit), Some(t)) => in_task(&hit, t, rid),
            (Ok(hit), None) => lookup(&hit, rid).unwrap_or_else(|| {
                let name = hit.file_name().unwrap_or_default().to_string_lossy();
                not_found(
                    rid,
                    &format!(
                        "feature {name} holds no {rid} in its spec.md or that file's parts, plan.md or plan-done.md"
                    ),
                )
            }),
        };
        out.push(format!("<!-- {} -->\n{text}", whose_name(whose)));
    }
    out
}

// What one block names: its ids named as another feature's `(feature, id)` (by its number before them or in a clause after them), as
// another source's `(its name, id)`, the ids it names as this feature's in so many words, and its text with every other feature's and
// source's ids taken out (its ranges written out).
pub(super) struct Named {
    others: Vec<(String, String)>,
    sources: Vec<(String, String)>,
    own: BTreeSet<String>,
    pub(super) bare: String,
}

pub(super) fn ids_in(text: &str) -> Vec<String> {
    IDS.captures_iter(text)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect()
}

// A clause after a run of ids that names another source ("in 451's sections", "of feature 999"). The run's last part is then that source's,
// not the number's before the run: in "449 T233's FR-023 and FR-024, and D5 and D11 in 451's sections", D5 is not 449's. A clause naming a
// feature by its number, group 1, makes that part that feature's; one naming a source by another name leaves it bare.
static ANOTHER: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^\s+(?:in|of|from)\s+(?:(?:[Ff]eature\s+|F)?(\d{3})\b|(?:the\s+)?[A-Za-z][\w.-]*'s)")
});

// The feature a clause after a run of ids names by its number ("of feature 134", "in 451's sections"), if it names one.
fn clause_feature(after: &str) -> Option<&str> {
    ANOTHER
        .captures(after)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str())
}

impl Named {
    // The ids in `text` read as feature `no`'s: this feature's kept in the text, to be carried; another's taken out of it. A decision a
    // `task` names is that task's section's, whichever feature's, so it is taken out as another's under `<no> <task>`, a standalone
    // task's under `standalone <task>` whatever feature is reviewed.
    fn claim(&mut self, no: &str, own_no: &str, task: Option<&str>, text: &str) -> String {
        let (tasked, ids): (Vec<String>, Vec<String>) = ids_in(text)
            .into_iter()
            .partition(|i| task.is_some() && i.starts_with('D'));
        if let Some(t) = task.filter(|_| !tasked.is_empty()) {
            let key = key_for(no, t);
            self.others
                .extend(tasked.into_iter().map(|i| (format!("{key} {t}"), i)));
            return self.claim(no, own_no, None, &ids.join(", "));
        }
        if no == own_no {
            self.own.extend(ids);
            text.to_owned()
        } else {
            self.others
                .extend(ids.into_iter().map(|i| (no.to_owned(), i)));
            String::new()
        }
    }
}

// (the part of a run of ids its number names, the rest, left to be read as written): the whole run, unless the text after it opens a
// clause naming another source - then the run stops at its last comma, or before its last id when it has no comma.
fn own_run<'a>(run: &'a str, after: &str) -> (&'a str, &'a str) {
    if !ANOTHER.is_match(after).unwrap_or(false) {
        return (run, "");
    }
    let cut = run.rfind(',').or_else(|| {
        IDS.find_iter(run)
            .map_while(Result::ok)
            .last()
            .map(|m| m.start())
            .filter(|&s| s > 0)
    });
    cut.map_or((run, ""), |at| (&run[..at], &run[at..]))
}

// What `body` names; `owners` the labeled task sections it stands in (`labeled_owners`), where a bare decision is the section's own.
pub(super) fn named(body: &str, own_no: &str, owners: &[String]) -> Named {
    let mut n = Named {
        others: Vec::new(),
        sources: Vec::new(),
        own: BTreeSet::new(),
        bare: String::new(),
    };
    // Another task's labeled decision is that task's section's, as `T259's D1` is; the block's own task's label is the block's. Read here,
    // since `expand_ranges` drops every label, and the citation would be lost with it.
    let own = own_tasks(body);
    for c in LABEL.captures_iter(body).map_while(Result::ok) {
        let no = key_for(c.get(1).map_or(own_no, |m| m.as_str()), &c[2]);
        if no == own_no && own.contains(&c[2]) {
            continue;
        }
        let pair = (format!("{no} {}", &c[2]), c[3].to_owned());
        if !n.others.contains(&pair) {
            n.others.push(pair);
        }
    }
    let expanded = expand_ranges(body);
    let expanded = if owners.is_empty() {
        expanded
    } else {
        section_ids_out(&expanded)
    };
    let numbered = QUALIFIED.replace_all(&expanded, |c: &Captures<'_>| {
        let after = &expanded[c.get(0).map_or(0, |g| g.end())..];
        let clause = clause_feature(after);
        if let Some(run) = c.get(3) {
            return n.claim(clause.unwrap_or(own_no), own_no, None, run.as_str());
        }
        // The number's part of the run is its; the part a clause naming a feature takes is that feature's. A clause naming the run's own
        // number cuts nothing, so a task the run names keeps all of it ("451 T274's D3, D13 and D5 from 451's plan-done.md").
        let (run, left) = if clause == Some(&c[1]) {
            (&c[2], "")
        } else {
            own_run(&c[2], after)
        };
        let left = clause.map_or_else(|| left.to_owned(), |no| n.claim(no, own_no, None, left));
        let (whole, run_at) = (
            c.get(0).map_or(0, |g| g.start()),
            c.get(2).map_or(0, |g| g.start()),
        );
        let task = RUN_TASK
            .captures(&expanded[whole..run_at])
            .ok()
            .flatten()
            .and_then(|t| t.get(1))
            .map(|t| t.as_str().to_owned());
        n.claim(&c[1], own_no, task.as_deref(), run) + &left
    });
    n.bare = NAMED
        .replace_all(&numbered, |c: &Captures<'_>| {
            let before = c.get(1).map_or("", |g| g.as_str());
            let word = c[2].to_lowercase();
            if is_task(&word) {
                // A task's decision is its section's in this feature's plans, its requirement the spec's.
                return n.claim(own_no, own_no, Some(&c[2]), &c[3]);
            }
            let is_own = OWN_NAMES.contains(&word.as_str()) || IDS.is_match(&c[2]).unwrap_or(false);
            let ids = ids_in(&c[3]);
            if is_own {
                n.own.extend(ids);
                return c[0].to_owned();
            }
            let article =
                ["the", "this", "a", "an", "our"].contains(&before.to_lowercase().as_str());
            let name = if before.is_empty() || article {
                c[2].to_owned()
            } else {
                format!("{before} {}", &c[2])
            };
            n.sources.extend(ids.into_iter().map(|i| (name.clone(), i)));
            String::new()
        })
        .into_owned();
    n
}

// The text of each requirement and decision the blocks cite, and the ids cited bare (another feature's are taken from that feature). An id
// named with another feature's number or name, or in a clause naming another feature ("FR-010 of feature 134"), is never carried from this
// one. A bare mention of an id the blocks also name as another's carries this feature's text under a line saying it may mean either: such a
// mention has been seen to mean the one and the other, so nothing is withheld and nothing arrives unmarked.
pub(super) fn cited_text(
    spec_dir: &Path,
    feature: &str,
    under: &[(String, String)],
    owners: &[(Vec<String>, BTreeSet<String>)],
    items: &Map<String, Value>,
    decisions: &Map<String, Value>,
) -> (Vec<String>, Vec<String>) {
    let own_no = key_of(feature);
    // What a line for the reviewer calls it: its number, or the standalone tasks' home by its name, which has none.
    let shown = if feature.starts_with(|c: char| c.is_ascii_digit()) {
        own_no.as_str()
    } else {
        feature
    };
    let mut others: Vec<(String, String)> = Vec::new();
    let mut sources: Vec<(String, String)> = Vec::new();
    let mut said_own: BTreeSet<String> = BTreeSet::new();
    let mut cited: Vec<String> = Vec::new();
    let mut defined: BTreeSet<String> = BTreeSet::new();
    for ((_, body), (owned, own_defined)) in under.iter().zip(owners) {
        let n = named(body, &own_no, owned);
        for pair in n.others {
            if !others.contains(&pair) {
                others.push(pair);
            }
        }
        for pair in n.sources {
            if !sources.contains(&pair) {
                sources.push(pair);
            }
        }
        said_own.extend(n.own);
        for id in ids_in(&n.bare) {
            if !cited.contains(&id) && !own_defined.contains(&id) {
                cited.push(id);
            }
        }
        defined.extend(
            SECTION_DECISION
                .captures_iter(body)
                .map_while(Result::ok)
                .map(|c| c[1].to_owned()),
        );
    }
    let elsewhere = |id: &str| -> Vec<String> {
        let numbered = others
            .iter()
            .filter(|(_, i)| i == id)
            .map(|(no, _)| format!("{}'s", whose_name(no)));
        let by_name = sources
            .iter()
            .filter(|(_, i)| i == id)
            .map(|(name, _)| format!("{name}'s"));
        numbered.chain(by_name).collect()
    };
    let text_at =
        |map: &Map<String, Value>, id: &str| map.get(id).and_then(Value::as_str).map(str::to_owned);
    let mut parts: Vec<String> = cited
        .iter()
        .filter(|i| !defined.contains(*i))
        .map(|i| {
            // A bare id found nowhere is named so, never dropped without a word.
            let Some(text) = text_at(items, i)
                .filter(|t| !t.is_empty())
                .or_else(|| text_at(decisions, i))
            else {
                return not_found(i, &format!("feature {shown}'s spec.md and its parts, plan.md and plan-done.md hold no {i}"));
            };
            let named = elsewhere(i);
            if named.is_empty() || said_own.contains(i) {
                return text;
            }
            format!("<!-- feature {shown}'s {i}, cited bare; the blocks also name {} {i}, so a bare {i} may mean either -->\n{text}", named.join(" and "))
        })
        .collect();
    parts.extend(foreign(spec_dir, &others));
    // A task's numbered decision and a spec file's entry, which have no FR, SC or D id.
    let bodies: Vec<&str> = under.iter().map(|(_, b)| b.as_str()).collect();
    parts.extend(forms::carried(spec_dir, &own_no, &bodies));
    parts.extend(sources.iter().map(|(name, rid)| {
        format!(
            "<!-- {name} -->\n{}",
            not_found(rid, &format!("named as {name}'s, not feature {shown}'s, with no feature number to find it by, so nothing is carried and never this feature's {rid}"))
        )
    }));
    (parts, cited)
}

mod forms;

#[cfg(test)]
mod tests;

// Where task `task` of feature `no` stands now by the task map of the repository holding `spec_dir`: a plan citing a moved task by its old
// reference reads the section where it was carried; `None` where it never moved.
pub(super) fn moved_to(spec_dir: &Path, no: &str, task: &str) -> Option<(String, String)> {
    let root = karo_records::features::lookup::place_of(spec_dir).0;
    karo_records::features::moved::moved_to(&root, no, task)
}
