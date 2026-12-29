// WHICH TASKS A LIGHT BUILDER TAKES, one whose tree compiles nothing: a task whose line says its change compiles nothing - the kind
// tag `docs` (`karo_os::change_kind`), the process-decision conversion's `[procedure: ...]` tag (`karo_records::procedure`) or a
// measurement ([`line`]) - and nothing else read from the prose, so a line with none of them is a Rust builder's. A bundle is light
// where every one of its tasks is.
//
// A TASK TURNED BACK STAYS BACK: a hand-in from a light tree that holds more than documents and comments is refused, and a
// [`BACK`] line of the pool's log names its tasks; from then they are a Rust builder's, whatever their tags say.
//
// ONE READER, asked by the handout (`make builder-tree`), the walk of the ranked work and the hand-in, so a task is never offered to
// one set and handed a tree of the other.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use serde_json::Value;

use karo_records::procedure::close_out::NAME as CLOSE_OUT;
use karo_text::builder_pool::{Tree, LIGHT_NAME};
use karo_text::layout::Layout;

use super::staging_start::{task_lines, STAGING};

// The pool log's event for a light task turned back to the Rust builders: its `feature` and `tasks`.
pub const BACK: &str = "light-back";
// The procedure whose tasks change documents and the comments citing them.
pub const CONVERSION: &str = "process-decision-conversion";
// The kind tag's word for documents and records.
const DOCS: &str = "docs";
// The kind tag of the research record's work.
pub const RESEARCH: &str = "docs/map";

// Whether a task's `line` says its change compiles nothing: its kind tag `docs`, the conversion's procedure tag, or a measurement
// (read as the policy's class reads one and briefed KIND=measurement, `karo_lane_facts::builder_brief::measurement`), whatever its kind tag,
// which names the kind of its follow-up's change: a measurement runs develop's tools on records, and one that needs a build hands
// back and is turned back ([`BACK`]).
#[must_use]
pub fn line(line: &str) -> bool {
    let docs = matches!(karo_os::change_kind::of(line), Some(Ok(t)) if t.kind.word == DOCS);
    docs || karo_records::procedure::of(line) == Some(Ok(CONVERSION.to_owned()))
        || karo_lane_facts::builder_brief::measurement(line).is_some()
}

// The light builders' count recorded in a test's clone, beside whatever its record holds.
#[cfg(test)]
pub(crate) fn record(common: &Path, count: usize) {
    let clone = karo_lane_facts::knobs::clone_of(common);
    let read = std::fs::read_to_string(clone.join(karo_text::settings_file::SWITCHES));
    let entry = serde_json::json!({ "state": count.to_string() });
    let name = karo_lane::tiers::BUILDERS_LIGHT;
    let all = karo_text::settings_file::with(&read.unwrap_or_default(), name, entry.as_object());
    karo_os::testkit::knobs::write(&clone, &all.unwrap());
}

// The tasks read, each feature's text once: a walk asks of many picks.
pub struct Lights {
    clone: PathBuf,
    common: PathBuf,
    texts: RefCell<BTreeMap<String, HashMap<String, String>>>,
    back: OnceCell<Vec<Value>>,
    // The light builders at once (`karo_lane::tiers::lights`): at 0 no task is light.
    pub count: usize,
}

impl Lights {
    // The reader of the coordinator's tree `clone`, its pool's log under `common`.
    #[must_use]
    pub fn new(clone: &Path, common: &Path) -> Self {
        Self::at(clone, common, karo_lane::tiers::lights(common))
    }

    // [`Lights::new`] at a light count of `count`, as a caller carries it.
    #[must_use]
    pub fn at(clone: &Path, common: &Path, count: usize) -> Self {
        Self {
            count,
            clone: clone.to_path_buf(),
            common: common.to_path_buf(),
            texts: RefCell::default(),
            back: OnceCell::new(),
        }
    }

    // Whether `tasks` of feature `key` are a light builder's, every one of them; none is, and nothing is read, while the light count is 0.
    #[must_use]
    pub fn takes(&self, key: &str, tasks: &[String]) -> bool {
        self.count > 0
            && !tasks.is_empty()
            && tasks.iter().all(|t| {
                // a repair spanning features names another's task `<feature>:<task>`
                let (key, t) = karo_text::names::own(key, t);
                self.tagged(key, t) && !self.back(key, t)
            })
    }

    // Whether the handout's `pick` is a light builder's: a light task's repair is light as its task is.
    #[must_use]
    pub fn pick(&self, pick: &crate::handout::Pick) -> bool {
        self.takes(&pick.key, &pick.tasks)
    }

    // Whether any of `tasks` of feature `key` converts a process decision or closes a conversion out, read at any light count: the
    // hand-in turns none of them back.
    #[must_use]
    pub fn converts(&self, key: &str, tasks: &[String]) -> bool {
        tasks.iter().any(|t| {
            let (key, t) = karo_text::names::own(key, t);
            self.line_of(key, t)
                .and_then(|l| karo_records::procedure::of(&l))
                .is_some_and(|p| p.is_ok_and(|n| n == CONVERSION || n == CLOSE_OUT))
        })
    }

    // Whether every one of `tasks` of feature `key` is research, its kind tag [`RESEARCH`], read at any light count.
    #[must_use]
    pub fn research(&self, key: &str, tasks: &[String]) -> bool {
        let tagged = |l: String| matches!(karo_os::change_kind::of(&l), Some(Ok(t)) if t.written() == RESEARCH);
        !tasks.is_empty()
            && tasks.iter().all(|t| {
                let (key, t) = karo_text::names::own(key, t);
                self.line_of(key, t).is_some_and(tagged)
            })
    }

    // GUARD_EDIT_OK: feature 511 T23 - adding an operation, work no builder does read where the runner walks the ranking
    // Whether every one of `tasks` of feature `key` only ticks others, read at any light count: the session's `make tick`, no builder's.
    #[must_use]
    pub fn ticks(&self, key: &str, tasks: &[String]) -> bool {
        let tick = |l: String| karo_lane_facts::builder_brief::tick_only(&l);
        tasks.iter().all(|t| self.line_of(key, t).is_some_and(tick))
    }

    fn tagged(&self, key: &str, task: &str) -> bool {
        self.line_of(key, task).is_some_and(|l| line(&l))
    }

    // The line of `task` of feature `key`, its box first; none where it has none.
    pub(super) fn line_of(&self, key: &str, task: &str) -> Option<String> {
        let mut texts = self.texts.borrow_mut();
        let lines = texts
            .entry(key.to_owned())
            .or_insert_with(|| task_lines(&text(&self.clone, key)));
        lines.get(task).cloned()
    }

    // Whether `task` of feature `key`, or the task it was before a move, was turned back.
    fn back(&self, key: &str, task: &str) -> bool {
        let lines = self.back.get_or_init(|| {
            karo_lane::lane_log::kept::pool_lines(&self.common, &["\"light-back\""])
        });
        // either may be named as it was before a move
        let now = |f: &str, t: &str| karo_records::features::moved::resolve(&self.clone, f, t);
        let ours = now(key, task);
        lines.iter().filter(|l| l["event"] == BACK).any(|l| {
            let feature = l["feature"].as_str().unwrap_or_default();
            let mut named = l["tasks"].as_array().into_iter().flatten();
            named.any(|t| now(feature, t.as_str().unwrap_or_default()) == ours)
        })
    }
}

// The tasks of feature `key` as `staging` holds them, where a filing lands first, else as the coordinator's tree `clone` does.
#[must_use]
pub fn text(clone: &Path, key: &str) -> String {
    let staged = karo_records::features::tasks::all_text_at(clone, STAGING, key);
    if !staged.is_empty() {
        return staged;
    }
    karo_records::features::spec_dir::matching(clone, key)
        .first()
        .and_then(|d| karo_records::features::tasks::all_text(d).ok())
        .unwrap_or_default()
}

// The light trees of `trees` at work: held, and not held idle, as the Rust count leaves such a tree out.
#[must_use]
pub fn held<'a>(common: &Path, proc: &Path, trees: &'a [Tree]) -> Vec<&'a Tree> {
    let held: Vec<&Tree> = trees.iter().filter(|t| t.light() && !t.free()).collect();
    if held.is_empty() {
        return held;
    }
    let idle = crate::handout::idle::held_idle_in(common, proc, trees);
    held.into_iter()
        .filter(|t| !idle.iter().any(|(i, _)| i.tree == t.tree))
        .collect()
}

// Where the next light tree is made: the first `light<N>` of `layout` neither in `trees` nor on disk.
#[must_use]
pub fn fresh(layout: &Layout, trees: &[Tree]) -> PathBuf {
    (1..10_000)
        .map(|n| layout.role_tree(&format!("{LIGHT_NAME}{n}")))
        .find(|p| !p.exists() && !trees.iter().any(|t| t.tree == *p))
        .unwrap_or_default()
}

// The tree the next light builder would take while fewer than `lights` are at work: a free light tree on disk, else the one that
// would be made ([`fresh`]); none at the light count. The set starts with no tree, so an empty pool is room, as no Rust set's is.
#[must_use]
pub fn room(common: &Path, trees: &[Tree], lights: usize) -> Option<PathBuf> {
    if held(common, Path::new(crate::handout::idle::PROC), trees).len() >= lights {
        return None;
    }
    let free = trees
        .iter()
        .find(|t| t.light() && t.free() && t.tree.is_dir());
    Some(free.map_or_else(
        || fresh(&Layout::from_common(common), trees),
        |t| t.tree.clone(),
    ))
}

#[cfg(test)]
mod tests;
