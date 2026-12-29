// Whether a waiting task could have started at a moment, and what kept it where it could not: a wait on another task, its files in a
// builder's tree, or a hold. Only a hold in the GM's own words, or one of a kind of work they put off, excuses it. A hold of the
// session's own does not, or holding a task would make the figure good.
//
// The pool's holds are kept as they stand and not as they stood, so one lifted since is not seen: its task counts as free.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_lane::pool_hold::{category, Held};
use karo_queue::builder_queue::policy::held::{named_in, Crates};
use karo_queue::builder_queue::{overlap, Entry};
use karo_records::features::{lookup, open_work, task_view, waits};

use super::past::name_of;

// The GM's words given with their day: `the GM, 2026-12-25`, `the GM 2026-11-21: stop before homesteads`. Their name alone is none: the
// session writes that a thing waits for their word.
static THEIRS: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"\b[Tt]he GM,? (?:on )?\d{4}-\d\d-\d\d")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// What kept a waiting task from starting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kept {
    Waits,
    Files,
    PutOff,
}

impl Kept {
    pub fn said(self) -> &'static str {
        match self {
            Self::Waits => "it waited on another task",
            Self::Files => "a builder held its files",
            Self::PutOff => "the GM had put it off",
        }
    }
}

// The open tasks and the trees at one moment.
pub struct Moment<'a> {
    pub at: f64,
    pub open: &'a BTreeSet<&'a str>,
    // the paths of the tasks in builders' trees
    pub held: &'a Entry,
}

// Whether the line `line` of the task `name` waits on something still open at `m`.
fn waits(name: &str, line: &str, m: &Moment) -> bool {
    let title = line.lines().next().unwrap_or_default();
    let key = name.split(' ').next().unwrap_or_default();
    let is_open = |test: &dyn Fn(&str, &str) -> bool| {
        m.open
            .iter()
            .filter_map(|o| o.split_once(' '))
            .any(|(k, id)| test(k, id))
    };
    #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
    let till = waits::until(title).is_some_and(|t| t as f64 > m.at);
    let own =
        waits::landing(title).is_some_and(|(_, names)| is_open(&|k, id| k == key && names(id)));
    let outside = task_view::waits_outside(title).iter().any(|word| {
        if lookup::is_feature_id(word) {
            is_open(&|k, _| word.strip_prefix('F') == Some(k))
        } else {
            m.open.contains(name_of(word).as_str())
        }
    });
    till || own || outside
}

// Whether the task's own `research:` field says that its work searches the web, which no builder is given to do.
fn searches(line: &str) -> bool {
    let field = format!("{}:", open_work::RESEARCH);
    line.lines()
        .filter_map(|l| l.trim().strip_prefix(&field))
        .any(|said| said.split(',').any(|w| w.trim() == open_work::SOURCES))
}

// Whether `hold` covers the task `name`.
fn covers(hold: &Held, name: &str) -> bool {
    let (key, id) = name.split_once(' ').unwrap_or_default();
    match &hold.covers {
        Some(c) => c.tasks.iter().any(|t| same(t, name)),
        None => hold.name == key || same(&hold.name, name) || (hold.name == id && !id.is_empty()),
    }
}

// Whether `written`, `502 T08`, names the task `name`, `502 T8`.
fn same(written: &str, name: &str) -> bool {
    written
        .split_once(' ')
        .is_some_and(|(key, id)| super::past::name(key, id) == name)
}

// The holds that stand, and the crates by which a line's paths are told.
pub struct Ground {
    pub holds: Vec<Held>,
    pub crates: Crates,
    // the paths of each line asked before: the same few tasks are asked at every start
    pub named: RefCell<BTreeMap<String, Vec<String>>>,
}

impl Ground {
    // The paths that `lines` name together.
    pub fn paths<'l>(&self, lines: impl Iterator<Item = &'l String>) -> Entry {
        let mut named = self.named.borrow_mut();
        let mut paths = Vec::new();
        for line in lines {
            let of = || named_in(line, &self.crates);
            paths.extend(named.entry(line.clone()).or_insert_with(of).clone());
        }
        Entry {
            paths,
            ..Entry::default()
        }
    }

    // The holds that cover `name` at `at`: whether one excuses it, and whether one of the session's own stands.
    fn hold(&self, name: &str, at: f64) -> (bool, bool) {
        let mut standing = self
            .holds
            .iter()
            .filter(|h| covers(h, name) && karo_os::iso::epoch(&h.utc) <= at)
            .map(|h| {
                let kind = [category::RESEARCH, category::MAP].contains(&h.name.as_str());
                kind || THEIRS.is_match(&h.reason).unwrap_or(false)
            })
            .collect::<Vec<bool>>();
        standing.sort_unstable();
        (
            standing.last() == Some(&true),
            standing.first() == Some(&false),
        )
    }

    // Whether a hold of the session's own, and none of the GM's, stands on `name` at `at`.
    pub fn session_holds(&self, name: &str, at: f64) -> bool {
        self.hold(name, at) == (false, true)
    }

    // What kept the task `name` from starting at `m`; none where it stood free. `urgent` work is never kept back by its files.
    pub fn kept(
        &self,
        name: &str,
        lines: &BTreeMap<String, String>,
        m: &Moment,
        urgent: bool,
    ) -> Option<Kept> {
        let line = lines.get(name)?;
        if searches(line) || self.hold(name, m.at).0 {
            return Some(Kept::PutOff);
        }
        if waits(name, line, m) {
            return Some(Kept::Waits);
        }
        let own = self.paths(std::iter::once(line));
        (!urgent && overlap(&own, m.held).is_some()).then_some(Kept::Files)
    }
}

#[cfg(test)]
mod tests;
