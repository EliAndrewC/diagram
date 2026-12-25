// A trigger's feature, resolved once for its ask, its bundle and its ruling, and the owed file its ruling clears.
//
// A trigger that names a feature resolves to that feature's directory or is refused, the refusal naming the form. Read as naming
// none, a misspelled one (the feature's path in place of its directory name) would be ruled in the active feature's log, and its
// accept would clear that feature's plan blocks. One naming none is filed where its owed row says it was owed, else in the active
// feature, else refused. Its ruling takes it out of the repository's one owed file; left there, it would go on refusing every check
// dispatch that reads the file.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::env::Rooted;
use l7r_check_rounds::checks;
use l7r_check_rounds::checks::arbiter as core;
use serde_json::{Map, Value};

use super::re;

static FEATURE_NAME: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:\d{3}|standalone)-[a-z0-9][a-z0-9-]*$"));
static TASK_FORM: LazyLock<Regex> = LazyLock::new(|| re(r"^[ST]\d+[a-z]?$"));

const PLAN_ROUND: &str = "round:spec-fidelity|plan:";
const SPEC_ROUND: &str = "round:spec-fidelity|";
const PLAN_FORM: &str = "a plan review's round is `round:spec-fidelity|plan:<NNN-slug>#<Tnn>@<n>` - the feature's directory name under specs/ (`449-rust-codebase`, never `F449`) and one of its tasks, as the review-round guard's refusal names it whole";
const SPEC_FORM: &str = "a spec review's round is `round:spec-fidelity|<NNN-slug>#<pass>@<n>` - the feature's directory name under specs/, as the review-round guard's refusal names it whole";
const ASK_FORM: &str = "an ask about one feature opens with its number, `ask:<NNN>-<slug>` (`ask:449-T377-third-round`), or words then its number and a task (`ask:lane-463-T043`, `ask:spec-463-T028`, `ask:glyph-occasions-emit-449-T351`); a lane batch's own (`ask:lane-254-closing`) is the lane's feature's, and one naming none the active feature's";

fn is(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// The coordinator's tree, where every ruling but a plan review's is recorded ([`home_of`]), whatever tree the ask or the ruling ran
// in. The lane asks in a tree of its own, which is wiped at its next reset, and its repair step reads the coordinator's rulings alone
// (`lane::runner::run::eject::file_ruled`). The rule is `core::home_root`, which the rulings' readers ask too.
pub(super) fn home_root(root: &Path) -> PathBuf {
    core::home_root(root)
}

// Whether a ruling on `trigger` is a plan review's verdict - a plan round's cap, or an ask with `REVIEW=plan` (`review`, the ask's
// own or its owed row's) - whose accept writes the plan's verdict (`plan-review.json`).
fn plan_review(trigger: &str, review: &str) -> bool {
    trigger.starts_with(PLAN_ROUND) || (trigger.starts_with("ask:") && review == "plan")
}

// The tree a ruling on `trigger` is recorded in: a plan review's in `root`, which the callers that bundle and rule have already moved
// to the builder's tree that holds the task, where one does ([`judged`]); every other in the coordinator's ([`home_root`]). A plan
// review judges the plan section of one tree, and its accept is the verdict that tree's commit carries to the tick.
pub(super) fn home_of(root: &Path, trigger: &str, review: &str) -> PathBuf {
    if plan_review(trigger, review) {
        root.to_path_buf()
    } else {
        home_root(root)
    }
}

// `root`, or the builder's tree that holds the task `trigger`'s plan review judges ([`core::plan_tree`]), with `root`'s environment.
// The bundle and the ruling read and write that tree whatever tree they ran in.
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
// one that is not there, or a task that is not that feature's. An ask with REVIEW=plan names only tasks of its feature, because its
// accept clears their blocks.
pub(super) fn named(root: &Rooted, trigger: &str, review: &str) -> Result<Option<PathBuf>, String> {
    named_given(root, trigger, review, owed_in(root, trigger).as_deref())
}

// [`named`] with the feature an ask was given (`given`, from `make arbiter-ask F=`; its owed row's once filed), which stands before
// the active one as the feature whose tasks a REVIEW=plan ask names.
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
// (its `feature`, else a red gate's `home`, the landing that tripped it), else the active one; `Err` where none resolves or its words
// name one that is not there.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruled_in_named_feature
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

// The feature `trigger`'s owed row says it was owed in, else the landing a red gate's row names, in the home tree where that tree has
// it. A red gate's is in `home` and not in `feature`, which would limit the gates it holds to one feature's.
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

// The feature directory `make arbiter-ask F=` names, by its directory name or its number, under `specs/` of `home`, else of `root`;
// refused where not exactly one has it.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruled_in_named_feature
pub(super) fn given(root: &Path, home: &Path, f: &str) -> Result<PathBuf, String> {
    // every tool names the standalone tasks' home by its key, `standalone`: read as its directory's name
    let key = f == l7r_base::names::STANDALONE;
    let whole = l7r_gate_core::spec_dir::dir(home, f);
    let name = if key { name_of(&whole) } else { f.to_owned() };
    if let Some(d) = feature(root, home, &name) {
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

// The trigger, ruled in feature directory `d`, taken out of the owed file of `root`'s git common directory, which the main checkout
// and every tree under it share, so that one pop clears it everywhere. It is noted first in that directory's record of rulings, so
// that no tree that lacks `d`'s ruling writes it owed again.
pub(super) fn pop_ruled(root: &Path, d: &Path, trigger: &str) -> Result<(), String> {
    core::pop_ruled(&checks::common_dir(root), &name_of(d), trigger)
}
