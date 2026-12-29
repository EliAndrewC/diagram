// PROCESS: `POOL_TREES_KEPT_BUSY.designated_for_a_goal`
// THE OPEN TASKS THAT SERVE A GOAL (`make designate GOAL="token savings"`), found by reading every open task and not by whoever designates
// them: ten were named from titles on 2026-12-28 and ten more that served the same goal were missed. Each comes with whether a builder
// could start it now, as the ranking says.
//
// A TASK SERVES THE GOAL where a word of its type, its title or its token line (a header field that opens with `token`, or its
// `benefit`) begins with one of the goal's. One word is enough: a task too many is left out with a word, and one missed is never seen.

use std::collections::BTreeMap;
use std::path::Path;

use karo_lane::pool_hold::designated::Goal;
use karo_records::features::lookup::{self, At, Which};
use karo_records::features::{spec_dir, task_file, task_view, tasks::OPEN};
use karo_text::names::{key_of, STAGING, STANDALONE};

use super::designated::{Set, LAST, OFF};
use super::{run, Ranking};
use crate::builder_queue::facts;

// The words of a goal that find nothing by themselves.
const SMALL: [&str; 12] = [
    "and", "are", "for", "from", "into", "less", "more", "our", "that", "the", "this", "with",
];

// An open task that serves the goal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Serving {
    // `530 T09`.
    pub name: String,
    pub title: String,
    // Why no builder could start it now; none where one could.
    pub waits: Option<String>,
}

impl Serving {
    // As a reader is told it: its name, whether it can start, and the head of its title.
    #[must_use]
    pub fn said(&self) -> String {
        let starts = self
            .waits
            .as_ref()
            .map_or_else(|| "can start".to_owned(), |w| format!("cannot start: {w}"));
        format!("{} ({starts}) - {}", self.name, self.head())
    }

    // As a reader is told it where no ranking was asked: its name and the head of its title.
    #[must_use]
    pub fn named(&self) -> String {
        format!("{} - {}", self.name, self.head())
    }

    fn head(&self) -> String {
        self.title.chars().take(100).collect()
    }
}

// The words of `text`, in lower case.
fn split(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

// The words of `goal` a task is found by, a plural's `s` off; none where it has only small ones.
#[must_use]
pub fn words(goal: &str) -> Vec<String> {
    let all = split(goal).into_iter();
    all.filter(|w| w.len() > 2 && !SMALL.contains(&w.as_str()))
        .map(|w| match w.strip_suffix('s') {
            Some(one) if one.len() > 2 => one.to_owned(),
            _ => w,
        })
        .collect()
}

// Whether a word of `text` begins with one of `words`.
fn hit(words: &[String], text: &str) -> bool {
    split(text)
        .iter()
        .any(|t| words.iter().any(|w| t.starts_with(w)))
}

// The open tasks of `clone` that serve `goal`, those a builder could start first, by the ranking `r`; read where the ranking reads them.
#[must_use]
pub fn serving(clone: &Path, r: &Ranking, goal: &str) -> Vec<Serving> {
    startable(found(clone, goal), r)
}

// `all` with whether each could start by the ranking `r`, those that could first.
#[must_use]
pub fn startable(mut all: Vec<Serving>, r: &Ranking) -> Vec<Serving> {
    let waits = waiting(r);
    for s in &mut all {
        s.waits = match waits.get(&s.name) {
            Some(why) => why.clone(),
            None => Some(
                "the ranking names it nowhere: handed in, or its feature not open to builders"
                    .to_owned(),
            ),
        };
    }
    all.sort_by_key(|s| s.waits.is_some());
    all
}

// The open tasks of `clone` that serve `goal`, with no ranking asked whether they could start: a ranking takes seconds, and who needs the
// names alone waits for none.
#[must_use]
pub fn found(clone: &Path, goal: &str) -> Vec<Serving> {
    let words = words(goal);
    let mut out = Vec::new();
    let staged = karo_os::work_base::tiered(clone);
    let at = if staged {
        At::Rev(clone, STAGING)
    } else {
        At::Tree(clone)
    };
    let open = lookup::features(at, Which::Open).unwrap_or_default();
    let mut dirs: Vec<_> = open.iter().map(|f| clone.join(&f.path)).collect();
    dirs.push(spec_dir::dir(clone, STANDALONE));
    // each kind of file in one git call
    let keyed: Vec<String> = dirs.iter().map(|d| spec_dir::name(d)).collect();
    let names: Vec<&str> = keyed.iter().map(String::as_str).collect();
    let files = if staged {
        task_view::of_names(clone, STAGING, &names)
    } else {
        dirs.iter().map(|d| task_view::of_dir(d)).collect()
    };
    let texts = facts::spec_texts(&dirs, OPEN);
    for ((dir, text), files) in names.iter().zip(texts).zip(files) {
        let key = key_of(dir);
        let mut own: BTreeMap<String, task_file::TaskFile> = files
            .into_iter()
            .filter_map(|l| Some((id_of(l.id()), l.task.ok()?)))
            .collect();
        for (id, line) in super::boxes_by(&|n| {
            if n == OPEN {
                text.clone()
            } else {
                String::new()
            }
        })
        .0
        {
            // a task's own file says which of its words are the title; a line in a list is read whole
            let (title, more) = own
                .remove(&id)
                .map_or_else(|| (line, String::new()), |t| (t.title.clone(), lines(&t)));
            if !hit(&words, &title) && !hit(&words, &more) {
                continue;
            }
            out.push(Serving {
                name: format!("{key} {id}"),
                title,
                waits: None,
            });
        }
    }
    out
}

// The task's id as its line has it, its file named `F498.T06` or `S123`.
fn id_of(file: &str) -> String {
    file.rsplit('.').next().unwrap_or(file).to_owned()
}

// What a task's file says of what it serves beside its title: its type and its token lines.
fn lines(t: &task_file::TaskFile) -> String {
    let own = t.others.iter();
    let own = own.filter(|(k, _)| k.starts_with("token") || k == "benefit");
    let own = own.map(|(k, v)| format!("{k} {v}"));
    t.work_type
        .iter()
        .cloned()
        .chain(own)
        .collect::<Vec<_>>()
        .join(" ")
}

// Each open task the ranking `r` speaks of, with why no builder could start it now; none for one that could, which only the designation or
// the run list keeps back.
fn waiting(r: &Ranking) -> BTreeMap<String, Option<String>> {
    let mut out = BTreeMap::new();
    let mut put = |names: &str, why: Option<String>| {
        let (key, ids) = names.split_once(' ').unwrap_or((names, ""));
        for id in ids.split(',') {
            out.insert(format!("{key} {id}"), why.clone());
        }
    };
    for w in &r.work {
        put(&w.work.name(), None);
    }
    for p in &r.passed {
        let free = [OFF, LAST, run::OFF].contains(&p.why.as_str());
        put(&p.name, (!free).then(|| p.why.clone()));
    }
    for u in &r.oversized {
        put(&u.name, Some(format!("too large for a brief, {}", u.why)));
    }
    for o in &r.owed {
        put(&o.name(), Some("handed in".to_owned()));
    }
    for t in &r.held {
        for x in &t.tasks {
            let (key, id) = karo_text::names::own(&t.feature, x);
            put(&format!("{key} {id}"), Some("a tree holds it".to_owned()));
        }
    }
    out
}

// Those of `all` neither in the set `set` nor left out with a reason.
#[must_use]
pub fn open_to(all: Vec<Serving>, set: &Set, goal: &Goal) -> Vec<Serving> {
    all.into_iter()
        .filter(|s| !set.takes(&s.name, &[]) && !goal.left.contains_key(&s.name))
        .collect()
}
