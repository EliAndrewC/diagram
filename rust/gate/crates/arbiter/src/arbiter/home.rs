// A trigger's feature, resolved once for its ask, its bundle and its ruling, and the owed files its ruling clears (feature 451 T179).
//
// WHY: `make arbiter-bundle` and `make arbiter-ruled` took `round:spec-fidelity|plan:specs/449-rust-codebase#T377@3` - the feature's
// path where its directory name is the form - whose feature then read as none named, so the ruling was filed in the active feature's
// log (451's) and its plan accept cleared 18 of 451's owed blocks (observed 2026-11-23, 449 T377's builder); and a ruled trigger's
// entry, filed with feature "" in the mirror's `arbiter-owed.json`, stayed there after its ruling cleared only the clone's file,
// refusing every check dispatch that read it for days (observed 2026-11-23, T177's builder). So a trigger that names a feature
// resolves to that feature's directory or is refused, naming the form; one naming none is filed where its owed row says it was owed,
// else in the active feature, else refused; and its ruling takes it out of the repository's one owed file, which the old shape
// kept twice, the clone's and the mirror's (one since step 11, 476 T26).

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::env::Rooted;
use l7r_check_rounds::checks;
use l7r_check_rounds::checks::arbiter as core;
use serde_json::{Map, Value};

use super::re;

static FEATURE_NAME: LazyLock<Regex> = LazyLock::new(|| re(r"^\d{3}-[a-z0-9][a-z0-9-]*$"));
static TASK_FORM: LazyLock<Regex> = LazyLock::new(|| re(r"^T\d+[a-z]?$"));

const PLAN_ROUND: &str = "round:spec-fidelity|plan:";
const SPEC_ROUND: &str = "round:spec-fidelity|";
const PLAN_FORM: &str = "a plan review's round is `round:spec-fidelity|plan:<NNN-slug>#<Tnn>@<n>` - the feature's directory name under specs/ (`449-rust-codebase`, never `specs/449-rust-codebase`) and one of its tasks, as the review-round guard's refusal names it whole";
const SPEC_FORM: &str = "a spec review's round is `round:spec-fidelity|<NNN-slug>#<pass>@<n>` - the feature's directory name under specs/, as the review-round guard's refusal names it whole";
const ASK_FORM: &str = "an ask about one feature opens with its number, `ask:<NNN>-<slug>` (`ask:449-T377-third-round`), or words then its number and a task (`ask:lane-463-T043`, `ask:spec-463-T028`, `ask:glyph-occasions-emit-449-T351`); a lane batch's own (`ask:lane-254-closing`) is the lane's feature's, and one naming none the active feature's";

fn is(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// The coordinator's tree, where every ruling but a plan review's is recorded ([`home_of`], 468 T59) (468 T50): as the layout resolver names it (the registry's `coordinator`
// tree under the main checkout), whatever tree the ask or the ruling ran in. WHY: the lane asks in its own tree (`make arbiter-ask` in the
// lane's check tree) and the bundle sent the arbiter there, so `ask:lane-463-T069`'s ruling went into that tree's untracked
// `specs/463-*/arbiter.jsonl`, wiped at its next reset, while the lane's repair step reads the coordinator's alone
// (`lane::runner::run::eject::file_ruled`). `root` itself where it has no `.git` of its own (the resolver would walk up to
// whatever repository stands above it) or is the coordinator's tree.
// The rule is `core::home_root`, which the rulings' readers ask too (tier review lane-84 f133).
pub(super) fn home_root(root: &Path) -> PathBuf {
    core::home_root(root)
}

// Whether a ruling on `trigger` is a plan review's verdict - a plan round's cap, or an ask with `REVIEW=plan` (`review`, the ask's
// own or its owed row's) - whose accept writes the plan's verdict (`plan-review.json`).
fn plan_review(trigger: &str, review: &str) -> bool {
    trigger.starts_with(PLAN_ROUND) || (trigger.starts_with("ask:") && review == "plan")
}

// The tree a ruling on `trigger` is recorded in (468 T59): a plan review's in the tree that asked it, every other in the
// coordinator's ([`home_root`]). WHY: a plan review judges the plan section of the tree it was asked in, and its accept is the
// verdict that tree's commit carries to the tick - at review-tier `builder` a builder asks its own (`make arbiter-ask REVIEW=plan`,
// a plan round's cap), and T50's coordinator-wide home wrote that accept into the coordinator's plan instead. The lane asks no
// plan review, so its rulings stay the coordinator's.
pub(super) fn home_of(root: &Path, trigger: &str, review: &str) -> PathBuf {
    if plan_review(trigger, review) {
        root.to_path_buf()
    } else {
        home_root(root)
    }
}

// `root`, or the builder's tree that holds the task `trigger`'s plan review judges ([`core::plan_tree`], 494 T63), which the bundle and
// the ruling read and write whatever tree they ran in, with `root`'s environment.
pub(super) fn judged(root: &Rooted, trigger: &str) -> Rooted {
    let row = core::owed(root)
        .get(trigger)
        .cloned()
        .unwrap_or(Value::Null);
    core::plan_tree(root, trigger, &row).map_or_else(|| root.clone(), |t| root.at(t))
}

// `d`, a feature directory under `root`, moved to the same directory of `home` (a [`home_of`]) where that tree has it.
pub(super) fn at_home(root: &Path, home: &Path, d: PathBuf) -> PathBuf {
    d.strip_prefix(root)
        .ok()
        .map(|rel| home.join(rel))
        .filter(|h| h.is_dir())
        .unwrap_or(d)
}

// The feature directory `name` under `specs` of `home`, else of `root`, where `name` is one's directory name and it is there.
fn feature(root: &Path, home: &Path, name: &str) -> Option<PathBuf> {
    if !is(&FEATURE_NAME, name) {
        return None;
    }
    [home.to_path_buf(), root.to_path_buf()]
        .into_iter()
        .map(|r| l7r_gate_core::spec_dir::dir(&r, name))
        .find(|d| d.is_dir())
}

pub(super) fn name_of(d: &Path) -> String {
    d.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

// The feature directory a trigger's own words name, checked: `Ok(None)` where they name none, `Err` naming the form where they name
// one that is not there, or a task that is not that feature's. An ask with REVIEW=plan names only tasks of its feature: its accept
// clears their blocks.
//
// # Errors
//
// The trigger names a feature or a task that does not resolve.
pub(super) fn named(root: &Rooted, trigger: &str, review: &str) -> Result<Option<PathBuf>, String> {
    named_given(root, trigger, review, owed_in(root, trigger).as_deref())
}

// [`named`] with the feature an ask was given (`given`: `make arbiter-ask F=`, 477 T379) - its owed row's once filed - standing
// before the active one as the feature whose tasks a REVIEW=plan ask names.
//
// # Errors
//
// As [`named`].
pub(super) fn named_given(
    root: &Rooted,
    trigger: &str,
    review: &str,
    given: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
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
        let fd = d
            .clone()
            .or_else(|| given.map(Path::to_path_buf))
            .or_else(|| {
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

// The feature a ruling on `trigger` is filed in, resolved once: the one its words name ([`named`]), else the one its owed row names
// (its `feature`, else a red gate's `home`, the landing that tripped it, 461 T84), else the active one; `Err` where none resolves or its words name one that does not.
//
// # Errors
//
// No feature resolves, or the trigger names one that is not there.
pub(super) fn resolve(root: &Rooted, trigger: &str) -> Result<PathBuf, String> {
    let review = owed_review(root, trigger);
    let home = home_of(root, trigger, &review);
    let owed = owed_in(root, trigger);
    if let Some(d) = named_given(root, trigger, &review, owed.as_deref())? {
        return Ok(d);
    }
    if let Some(d) = owed {
        return Ok(d);
    }
    // the active feature, as the tree it ran in names it, in the home tree where that tree has it
    core::feature_dir_in(root, trigger, root.reader()).map(|d| at_home(root, &home, d)).ok_or_else(|| {
        format!("no active feature (.tooling/feature.json), and neither {trigger} nor its owed row names one, to record the ruling in")
    })
}

// The `review` of `trigger`'s owed row, "" where it has none.
fn owed_review(root: &Path, trigger: &str) -> String {
    core::owed(root)
        .get(trigger)
        .and_then(|r| r.get("review"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

// The feature `trigger`'s owed row says it was owed in, else the landing a red gate's row names (`home`, 461 T84: `feature` there
// would scope which feature's gates it holds), in the home tree where that tree has it.
fn owed_in(root: &Path, trigger: &str) -> Option<PathBuf> {
    let row = core::owed(root)
        .get(trigger)
        .cloned()
        .unwrap_or(Value::Null);
    let field = |k: &str| row.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    let home = home_of(root, trigger, &field("review"));
    [field("feature"), field("home")]
        .into_iter()
        .filter(|f| !f.is_empty() && !f.contains('/'))
        .find_map(|f| {
            [home.clone(), root.to_path_buf()]
                .into_iter()
                .map(|r| l7r_gate_core::spec_dir::dir(&r, &f))
                .find(|d| d.is_dir())
        })
}

// The feature directory `make arbiter-ask F=` names (477 T379): its directory name or its number, under `specs/` of `home`, else
// of `root`.
//
// # Errors
//
// No one directory has it.
pub(super) fn given(root: &Path, home: &Path, f: &str) -> Result<PathBuf, String> {
    if let Some(d) = feature(root, home, f) {
        return Ok(d);
    }
    let prefix = format!("{f}-");
    let mut dirs = core::spec_dirs(home, &prefix);
    if dirs.is_empty() {
        dirs = core::spec_dirs(root, &prefix);
    }
    match dirs.as_slice() {
        [one] if !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()) => Ok(one.clone()),
        _ => Err(format!("--feature {f} names no feature under specs/ - F= is the number or directory name of the feature the ask is filed and ruled under")),
    }
}

// `{trigger: its ruling}` of feature `d`'s `arbiter.jsonl`, read as `core::rulings_in` reads the active feature's.
pub(super) fn ruled_in(d: &Path) -> Map<String, Value> {
    let text = std::fs::read_to_string(d.join("arbiter.jsonl")).unwrap_or_default();
    let mut out = Map::new();
    for line in l7r_base::py_text::py_lines(&text) {
        if let Ok(row) = serde_json::from_str::<Value>(line) {
            if let Some(t) = row.get("trigger").map(l7r_base::pyjson::py_text) {
                out.insert(t, row);
            }
        }
    }
    out
}

// The trigger, ruled in feature directory `d`, taken out of the owed file of `root`'s git common directory (476 T26): in the develop
// branch layout the main checkout and every tree under it share that one directory (463 T041), so one pop clears it everywhere; and
// noted first in that directory's record of rulings (477 T321), so no tree that lacks `d`'s ruling writes it owed again.
//
// # Errors
//
// A lock or a file that cannot be had.
pub(super) fn pop_ruled(root: &Path, d: &Path, trigger: &str) -> Result<(), String> {
    core::pop_ruled(&checks::common_dir(root), &name_of(d), trigger)
}
