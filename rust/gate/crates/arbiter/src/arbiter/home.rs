//! A trigger's feature, resolved once for its ask, its bundle and its ruling, and the owed files its ruling clears (feature 451 T179).
//!
//! WHY: `make arbiter-bundle` and `make arbiter-ruled` took `round:spec-fidelity|plan:specs/449-rust-codebase#T377@3` - the feature's
//! path where its directory name is the form - whose feature then read as none named, so the ruling was filed in the active feature's
//! log (451's) and its plan accept cleared 18 of 451's owed blocks (observed 2026-11-23, 449 T377's builder); and a ruled trigger's
//! entry, filed with feature "" in the mirror's `arbiter-owed.json`, stayed there after its ruling cleared only the clone's file,
//! refusing every check dispatch that read it for days (observed 2026-11-23, T177's builder). So a trigger that names a feature
//! resolves to that feature's directory or is refused, naming the form; one naming none is filed where its owed row says it was owed,
//! else in the active feature, else refused; and its ruling takes it out of the clone's owed file and the mirror's.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_shared::checks;
use l7r_shared::checks::arbiter as core;
use l7r_shared::env::Rooted;
use l7r_shared::layout::Layout;
use serde_json::{Map, Value};

use super::re;

static FEATURE_NAME: LazyLock<Regex> = LazyLock::new(|| re(r"^\d{3}-[a-z0-9][a-z0-9-]*$"));
static TASK_FORM: LazyLock<Regex> = LazyLock::new(|| re(r"^T\d+[a-z]?$"));

const PLAN_ROUND: &str = "round:spec-fidelity|plan:";
const SPEC_ROUND: &str = "round:spec-fidelity|";
const PLAN_FORM: &str = "a plan review's round is `round:spec-fidelity|plan:<NNN-slug>#<Tnn>@<n>` - the feature's directory name under specs/ (`449-rust-codebase`, never `specs/449-rust-codebase`) and one of its tasks, as the review-round guard's refusal names it whole";
const SPEC_FORM: &str = "a spec review's round is `round:spec-fidelity|<NNN-slug>#<pass>@<n>` - the feature's directory name under specs/, as the review-round guard's refusal names it whole";
const ASK_FORM: &str = "an ask about one feature opens with its number, `ask:<NNN>-<slug>` (`ask:449-T377-third-round`), or words then its number and a task (`ask:lane-463-T043`, `ask:spec-463-T028`, `ask:glyph-occasions-emit-449-T351`), or names none and is the active feature's";

fn is(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

/// The coordinator's tree, where every ruling but a plan review's is recorded ([`home_of`], 468 T59) (468 T50): as the layout resolver names it (today the clone, which holds the
/// common directory), whatever tree the ask or the ruling ran in. WHY: the lane asks in its own tree (`make arbiter-ask` in the
/// lane's check tree) and the bundle sent the arbiter there, so `ask:lane-463-T069`'s ruling went into that tree's untracked
/// `specs/463-*/arbiter.jsonl`, wiped at its next reset, while the lane's repair step reads the coordinator's alone
/// (`lane::runner::run::eject::file_ruled`). `root` itself where it has no `.git` of its own (the resolver would walk up to
/// whatever repository stands above it) or is the coordinator's tree.
/// The rule is `core::home_root`, which the rulings' readers ask too (tier review lane-84 f133).
pub(super) fn home_root(root: &Path) -> PathBuf {
    core::home_root(root)
}

/// Whether a ruling on `trigger` is a plan review's verdict - a plan round's cap, or an ask with `REVIEW=plan` (`review`, the ask's
/// own or its owed row's) - whose accept writes the plan's verdict (`plan-review.json`).
fn plan_review(trigger: &str, review: &str) -> bool {
    trigger.starts_with(PLAN_ROUND) || (trigger.starts_with("ask:") && review == "plan")
}

/// The tree a ruling on `trigger` is recorded in (468 T59): a plan review's in the tree that asked it, every other in the
/// coordinator's ([`home_root`]). WHY: a plan review judges the plan section of the tree it was asked in, and its accept is the
/// verdict that tree's commit carries to the tick - at review-tier `builder` a builder asks its own (`make arbiter-ask REVIEW=plan`,
/// a plan round's cap), and T50's coordinator-wide home wrote that accept into the coordinator's plan instead. The lane asks no
/// plan review, so its rulings stay the coordinator's.
pub(super) fn home_of(root: &Path, trigger: &str, review: &str) -> PathBuf {
    if plan_review(trigger, review) {
        root.to_path_buf()
    } else {
        home_root(root)
    }
}

/// `d`, a feature directory under `root`, moved to the same directory of `home` (a [`home_of`]) where that tree has it.
pub(super) fn at_home(root: &Path, home: &Path, d: PathBuf) -> PathBuf {
    d.strip_prefix(root)
        .ok()
        .map(|rel| home.join(rel))
        .filter(|h| h.is_dir())
        .unwrap_or(d)
}

/// The feature directory `name` under `specs` of `home`, else of `root`, where `name` is one's directory name and it is there.
fn feature(root: &Path, home: &Path, name: &str) -> Option<PathBuf> {
    if !is(&FEATURE_NAME, name) {
        return None;
    }
    [home.to_path_buf(), root.to_path_buf()]
        .into_iter()
        .map(|r| r.join("specs").join(name))
        .find(|d| d.is_dir())
}

pub(super) fn name_of(d: &Path) -> String {
    d.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

/// The feature directory a trigger's own words name, checked: `Ok(None)` where they name none, `Err` naming the form where they name
/// one that is not there, or a task that is not that feature's. An ask with REVIEW=plan names only tasks of its feature: its accept
/// clears their blocks.
///
/// # Errors
///
/// The trigger names a feature or a task that does not resolve.
pub(super) fn named(root: &Rooted, trigger: &str, review: &str) -> Result<Option<PathBuf>, String> {
    let home = home_of(root, trigger, review);
    if let Some(rest) = trigger.strip_prefix(PLAN_ROUND) {
        let unit = rest.rsplit_once('@').map_or(rest, |(u, _)| u);
        let (name, task) = unit.split_once('#').unwrap_or((unit, ""));
        let d = feature(root, &home, name)
            .ok_or_else(|| format!("{trigger} names no feature: {PLAN_FORM}"))?;
        if !is(&TASK_FORM, task) || !crate::plan::feature_task(&d, task) {
            return Err(format!("{trigger} names no task of {name}: {PLAN_FORM}"));
        }
        return Ok(Some(d));
    }
    if let Some(rest) = trigger.strip_prefix(SPEC_ROUND) {
        let name = rest.split(['#', '@']).next().unwrap_or("");
        return feature(root, &home, name)
            .map(Some)
            .ok_or_else(|| format!("{trigger} names no feature: {SPEC_FORM}"));
    }
    let Some(subject) = trigger.strip_prefix("ask:") else {
        return Ok(None);
    };
    let d = match core::ask_number(trigger) {
        Some(n) => {
            let prefix = format!("{n}-");
            let mut dirs = core::spec_dirs(&home, &prefix);
            if dirs.is_empty() {
                dirs = core::spec_dirs(root, &prefix);
            }
            if dirs.len() != 1 {
                return Err(format!(
                    "{trigger} names feature {n}, which {} directories under specs/ hold: {ASK_FORM}",
                    dirs.len()
                ));
            }
            Some(dirs[0].clone())
        }
        None => None,
    };
    if review == "plan" {
        let fd = d.clone().or_else(|| {
            core::feature_dir_in(root, "", root.reader()).map(|a| at_home(root, &home, a))
        });
        // read as the accept reads them, in either case ("t377" is T377)
        let stray: Vec<String> = crate::plan::task_ids(subject)
            .into_iter()
            .filter(|t| {
                !fd.as_deref()
                    .is_some_and(|h| crate::plan::feature_task(h, t))
            })
            .collect();
        if !stray.is_empty() {
            let of = fd
                .as_deref()
                .map_or_else(|| "no feature".to_owned(), name_of);
            return Err(format!("{trigger} names {}, no task of {of}: an ask with REVIEW=plan names only its feature's tasks, whose plan blocks its accept clears - {ASK_FORM}", stray.join(", ")));
        }
    }
    Ok(d)
}

/// The feature a ruling on `trigger` is filed in, resolved once: the one its words name ([`named`]), else the one its owed row names
/// (its `feature`, else a red gate's `home`, the landing that tripped it, 461 T84), else the active one; `Err` where none resolves or its words name one that does not.
///
/// # Errors
///
/// No feature resolves, or the trigger names one that is not there.
pub(super) fn resolve(root: &Rooted, trigger: &str) -> Result<PathBuf, String> {
    let row = core::owed(root)
        .get(trigger)
        .cloned()
        .unwrap_or(Value::Null);
    let field = |k: &str| row.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    let review = field("review");
    let home = home_of(root, trigger, &review);
    if let Some(d) = named(root, trigger, &review)? {
        return Ok(d);
    }
    // the feature its owed row says it was owed in, else the landing a red gate's row names (`home`, 461 T84: `feature` there would
    // scope which feature's gates it holds)
    for owed_in in [field("feature"), field("home")] {
        if owed_in.contains('/') {
            continue;
        }
        let found = [home.clone(), root.to_path_buf()]
            .into_iter()
            .map(|r| r.join("specs").join(&owed_in))
            .find(|d| !owed_in.is_empty() && d.is_dir());
        if let Some(d) = found {
            return Ok(d);
        }
    }
    // the active feature, as the tree it ran in names it, in the home tree where that tree has it
    core::feature_dir_in(root, trigger, root.reader()).map(|d| at_home(root, &home, d)).ok_or_else(|| {
        format!("no active feature (.specify/feature.json), and neither {trigger} nor its owed row names one, to record the ruling in")
    })
}

/// `{trigger: its ruling}` of feature `d`'s `arbiter.jsonl`, read as `core::rulings_in` reads the active feature's.
pub(super) fn ruled_in(d: &Path) -> Map<String, Value> {
    let text = std::fs::read_to_string(d.join("arbiter.jsonl")).unwrap_or_default();
    let mut out = Map::new();
    for line in checks::reply::py_lines(&text) {
        if let Ok(row) = serde_json::from_str::<Value>(line) {
            if let Some(t) = row.get("trigger").map(core::py_text) {
                out.insert(t, row);
            }
        }
    }
    out
}

/// The main checkout (the mirror) of the tree at `root`, asked of the layout resolver (463 T041): today the clone's path cut at
/// `/.clones/`, in the develop branch layout `/diagram` (whose common directory is the tree's own, so [`pop_everywhere`] pops once).
/// None where `root` has no `.git` of its own: the resolver would walk up to whatever repository stands above it.
pub(super) fn mirror_of(root: &Path) -> Option<PathBuf> {
    if !root.join(".git").exists() {
        return None;
    }
    Layout::of(root).map(|l| l.main_checkout())
}

/// The trigger taken out of every owed file that holds it: the clone's, and the mirror's where its entry there is this feature's or no
/// feature's (an id such as `cascade@1` repeats across features, so another feature's entry stays). The mirror's is touched only where
/// it exists.
///
/// # Errors
///
/// A lock or an owed file that cannot be had.
pub(super) fn pop_everywhere(root: &Path, trigger: &str, feature: &str) -> Result<(), String> {
    let own = checks::common_dir(root);
    core::pop_owed(&own, trigger)?;
    let apart = |t: &PathBuf| {
        checks::resolved(t) != checks::resolved(&own) && t.join(checks::OWED).is_file()
    };
    let Some(theirs) = mirror_of(root)
        .map(|m| checks::common_dir(&m))
        .filter(apart)
    else {
        return Ok(());
    };
    checks::with_owed(&theirs, &mut |state| {
        let ours = state.get(trigger).is_some_and(|v| {
            let f = v.get("feature").and_then(Value::as_str).unwrap_or("");
            f.is_empty() || f == feature
        });
        ours && state
            .as_object_mut()
            .and_then(|m| m.shift_remove(trigger))
            .is_some()
    })
}
