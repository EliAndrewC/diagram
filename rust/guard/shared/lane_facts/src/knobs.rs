// The knobs of the three branches (`staging`, `develop`, `main`), one record read in one place. Each knob is an axis of
// `docs/settings/switches.json`, `{"state", "why", "who", "utc"}` as the research switch's is, set by
// `make tiers SET=<knob>=<value> REASON="<why>"` and read here from the coordinator's tree's file ([`clone_of`]). It is never
// read from a tree's own checkout, since a builder's tree stands at an older commit, and never from the environment, since a
// variable on one `make` line reaches one process: the hand-in would move to another base while the Stop rule, `make lane-wait`
// and the handout kept the old one. It is below the lane's crate because guards that name nothing else of the lane read it; it spawns no
// git, since the Stop hook would pay for that every turn.
//
// A missing file or entry reads the knob's default. A file missing from a tree of this project is no unset record, since that
// tree tracks it: a layout may have moved it past the build reading it (`l7r_base::settings`), so it is refused. A file or an
// entry that does not parse, and a value the knob does not take, are refused with the knob's values, and each caller says what it
// does with a refusal: the hand-in stops, while the handout and the Stop rule keep their stricter reading.
//
// The list of the knobs is a settings file beside the record ([`list`]). A new knob is a row of that file, and its name stands where
// it is read, as the text handed to [`value`]: a constant here would compile every crate built on this one.
//
// Only the readings the crates below the lane ask for are here; the other knobs' and the set are the lane's (`l7r_lane::tiers`).

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Map, Value};

use crate::switches::FILE;
use l7r_text::builder_pool::Base;

pub mod list;
pub use list::{Knob, Knobs, Takes};

// Where a hand-in applies the work: `l7r_text::builder_pool::Base`.
pub const HAND_IN_BASE: &str = "hand-in-base";

// Where a task's review is asked: [`ReviewTier`].
//
// PROCESS: BUILDER_PRE_REVIEW.set_to_builder
pub const REVIEW_TIER: &str = "review-tier";

// Whether the session keeps a builder warm across tasks or dispatches a fresh one a task: [`Reuse`].
pub const BUILDER_REUSE: &str = "builder-reuse";

// How many archive searches hold the embedder's model at once, machine-wide ([`embed_places_at`]). One, since each holds over a
// gigabyte of memory.
//
// PROCESS: MEMORY_BOUGHT_WITH_TIME.search_model_one
pub const EMBED_PLACES: &str = "embed-places";

// The seconds a foreground Bash call of the coordinating session holds its turn before Claude Code moves it to the background:
// [`foreground_s`].
pub const COORDINATOR_FOREGROUND_S: &str = "coordinator-foreground-s";

// The cap where the record names none, or does not read: the GM's "like, five seconds probably" (2026-12-21), a GUESS to tune by
// guess and check.
//
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn
pub const FOREGROUND_S: u64 = 5;

// The seconds a foreground Bash call of the coordinating session may hold its turn ([`COORDINATOR_FOREGROUND_S`]) in the clone whose
// git common directory is `common`, None for no cap (0); a record that does not read is the default.
#[must_use]
pub fn foreground_s(common: &Path) -> Option<u64> {
    let set = value(&clone_of(common), COORDINATOR_FOREGROUND_S);
    let s = set
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(FOREGROUND_S);
    Some(s).filter(|s| *s > 0)
}

// The archive searches at once ([`EMBED_PLACES`]) in the repository holding `at`; its default where `at` is in no git tree or the
// record does not read.
#[must_use]
pub fn embed_places_at(at: &Path) -> usize {
    common_of(at).map_or(1, |common| count(&common, EMBED_PLACES, 1))
}

// The most jobs one builder's brief holds: [`jobs_max_at`].
pub const BRIEF_JOBS: &str = "brief-jobs";
// The context, in tokens, past which a builder's next tool call is refused: [`context_cap_at`].
pub const BUILDER_CONTEXT_CAP: &str = "builder-context-cap";

// The most jobs one brief holds ([`BRIEF_JOBS`]) in the repository holding `at`; its default where `at` is in no git tree or the
// record does not read.
#[must_use]
pub fn jobs_max_at(at: &Path) -> usize {
    let most = crate::builder_brief::JOBS_MAX;
    common_of(at).map_or(most, |common| count(&common, BRIEF_JOBS, most))
}

// The builders' context cap ([`BUILDER_CONTEXT_CAP`]) in the repository holding `at`, read as [`jobs_max_at`] reads.
#[must_use]
pub fn context_cap_at(at: &Path) -> u64 {
    let cap = crate::context::CAP_TOKENS;
    let set = common_of(at).and_then(|common| value(&clone_of(&common), BUILDER_CONTEXT_CAP).ok());
    set.and_then(|v| v.parse().ok()).unwrap_or(cap)
}

// The minutes from which a task's documentation part is filed as a task of its own: [`docs_apart_at`].
pub const DOCS_APART_MIN: &str = "docs-apart-min";

// The minutes ([`DOCS_APART_MIN`]) in the repository holding `at`, read as [`jobs_max_at`] reads. Ten is a GUESS at "tens of minutes".
#[must_use]
pub fn docs_apart_at(at: &Path) -> usize {
    common_of(at).map_or(10, |common| count(&common, DOCS_APART_MIN, 10))
}

// The code lines from which a change owes its plan review, 0 for every change: the tick's
// `wording/small.rs` refuses on it.
pub const SMALL_CHANGE_LINES: &str = "small-change-lines";

// The number the knob `name` records, `unread` where the record does not read.
#[must_use]
pub fn number(common: &Path, name: &str, unread: f64) -> f64 {
    let state = value(&clone_of(common), name).ok();
    state.and_then(|v| v.parse().ok()).unwrap_or(unread)
}

// The count the knob `name` records, `unread` where the record does not read.
pub fn count(common: &Path, name: &str, unread: usize) -> usize {
    let state = value(&clone_of(common), name).ok();
    state.and_then(|v| v.parse().ok()).unwrap_or(unread)
}

// The knob `name` of the tree `clone`'s list, else the refusal listing every knob.
//
// # Errors
// [`Knobs::of`]'s and [`Knobs::knob`]'s.
pub fn knob(clone: &Path, name: &str) -> Result<Knob, String> {
    Knobs::of(clone)?.knob(name)
}

// The tree whose `docs/settings/switches.json` is the record that every tree of the repository whose git common directory is
// `common` reads: the layout resolver's switch home. It is the coordinator's tree as the registry names it, and the common
// directory's parent only where it names none.
#[must_use]
pub fn clone_of(common: &Path) -> PathBuf {
    l7r_text::layout::Layout::from_common(common).switch_home()
}

thread_local! {
    // The record's last text and its entries ([`l7r_text::kept_text`]).
    static RECORD: list::Last = const { RefCell::new(None) };
}

// The record's file parsed: an empty object where there is none, but refused where `clone` is a tree of this project, which
// tracks the record ([`l7r_base::settings::missing`]): a record that was moved would otherwise be read as one never set.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset
pub fn record(clone: &Path) -> Result<Arc<Map<String, Value>>, String> {
    if let Some(why) = l7r_base::settings::missing(clone, FILE) {
        return Err(why);
    }
    let path = clone.join(FILE);
    let Ok(body) = std::fs::read_to_string(&path) else {
        return Ok(Arc::default());
    };
    let entries = RECORD.with(|last| l7r_text::kept_text::kept(last, body, list::rows));
    entries.ok_or_else(|| {
        format!(
            "{} is MALFORMED (no JSON object): mend it, or set a switch again (make switches)",
            path.display()
        )
    })
}

// The knob `name`'s value in the clone `clone`'s record: its entry's `state`, the default where the file or the entry is
// missing.
//
// # Errors
// A name that is no knob; a file or an entry that does not parse; a value the knob does not take - each with the values.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.read_from_the_record
pub fn value(clone: &Path, name: &str) -> Result<String, String> {
    let knob = knob(clone, name)?;
    let all = record(clone)?;
    let Some(entry) = all.get(name) else {
        return Ok(knob.default);
    };
    let file = clone.join(FILE);
    let Some(state) = entry["state"].as_str() else {
        return Err(format!(
            "the {name} entry of {} is MALFORMED (no state): {name} takes {} - {}",
            file.display(),
            knob.values(),
            knob.setting()
        ));
    };
    match knob.takes(state) {
        Ok(()) => Ok(state.to_owned()),
        Err(why) => Err(format!("{why} ({}) - {}", file.display(), knob.setting())),
    }
}

// The hand-in's base, for every tree of the clone whose git common directory is `common`: the one reading that the hand-in, its
// runner start, the handout, `make lane-wait` and the Stop rule share.
//
// # Errors
// [`value`]'s.
pub fn hand_in_base(common: &Path) -> Result<Base, String> {
    let state = value(&clone_of(common), HAND_IN_BASE)?;
    l7r_text::builder_pool::hand_in_base(Some(&state))
}

// Where a task's review is asked ([`REVIEW_TIER`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewTier {
    // `builder`: each builder writes its plan section, runs `make decide` and has its plan review CLEAR before it hands in.
    Builder,
    // `staged-to-develop`: nothing of the review is a builder's; the correctness tier asks it of each snapshot before it moves
    // `develop` (`rust/gate/crates/lane_tier/src/snapshot/review.rs`).
    StagedToDevelop,
    // `develop-to-main`, the default: nothing of the review is a builder's; it is batched at the landing tier's run.
    DevelopToMain,
}

impl ReviewTier {
    // Is the review the builder's own: a plan section, `make decide` and the plan review owed of each task.
    #[must_use]
    pub fn at_builder(self) -> bool {
        self == Self::Builder
    }

    // The knob's word for the tier.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Builder => "builder",
            Self::StagedToDevelop => "staged-to-develop",
            Self::DevelopToMain => "develop-to-main",
        }
    }
}

// The review tier, read as [`hand_in_base`] is.
//
// # Errors
// [`value`]'s.
pub fn review_tier(common: &Path) -> Result<ReviewTier, String> {
    Ok(match value(&clone_of(common), REVIEW_TIER)?.as_str() {
        "builder" => ReviewTier::Builder,
        "staged-to-develop" => ReviewTier::StagedToDevelop,
        _ => ReviewTier::DevelopToMain,
    })
}

// The git common directory of the tree holding `path`, found from the files alone by the layout resolver's
// [`common_dir`](l7r_text::layout::common_dir), so that a reader on a gate's or a hook's path spawns no git.
#[must_use]
pub fn common_of(path: &Path) -> Option<PathBuf> {
    l7r_text::layout::common_dir(path)
}

// The review tier of the tree holding `path`, as every command and guard that asks it reads it. No git directory reads the
// default, as a missing entry does; a record that does not read is [`ReviewTier::Builder`], the stricter reading, in which each
// builder is asked its review.
#[must_use]
pub fn review_tier_at(path: &Path) -> ReviewTier {
    match common_of(path) {
        Some(common) => review_tier(&common).unwrap_or(ReviewTier::Builder),
        None => ReviewTier::DevelopToMain,
    }
}

// A builder kept warm or fresh ([`BUILDER_REUSE`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reuse {
    // `fresh`, the default: a builder ends at its report, the next task a new agent.
    Fresh,
    // `warm`: the session may send the next task's brief to a builder that has reported, by `SendMessage`.
    Warm,
}

impl Reuse {
    // The knob's word for it, as the brief's line of the pool's log records it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Warm => "warm",
        }
    }
}

// The builder reuse, read as [`hand_in_base`] is.
//
// # Errors
// [`value`]'s.
pub fn builder_reuse(common: &Path) -> Result<Reuse, String> {
    Ok(match value(&clone_of(common), BUILDER_REUSE)?.as_str() {
        "warm" => Reuse::Warm,
        _ => Reuse::Fresh,
    })
}

// The builder reuse of the clone holding `path`, any tree of it: no git directory, or a record that does not read, is
// [`Reuse::Fresh`], so that no failed reading keeps a builder warm.
#[must_use]
pub fn builder_reuse_at(path: &Path) -> Reuse {
    common_of(path)
        .and_then(|common| builder_reuse(&common).ok())
        .unwrap_or(Reuse::Fresh)
}

// A repository of the develop branch layout with a switch record, for the tests of every reader of a knob.
#[cfg(any(test, feature = "test-env"))]
pub mod testkit;

#[cfg(test)]
mod tests;
