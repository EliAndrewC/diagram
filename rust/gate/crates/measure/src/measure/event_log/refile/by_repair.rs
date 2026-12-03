//! The re-file's BY THE LANE'S REPAIR rule (feature 471 T23): a line of a lane repair's work moved to the log of the feature its
//! entry in `l7r-lane/repairs.jsonl` (the git common directory's; the lane's `repairs.rs` its one writer) names.
//!
//! WHY. Neither the writer nor the rules before read a repair entry: a repair builder's brief names its entry and a bare task
//! (`Repair r56: T605's sha256 reds`), which names no feature, so the writer filed its lines by feature.json's fallback under
//! whichever feature the clone last started, its task the bare id; and a hand-in of a repair books its own `Phase` lines to the
//! entry's id. Run DRY on 2026-12-02 over the mirror's 53 logs, 1,181 lines were left unplaced, among them 464's T605 128, T203 126,
//! T241 49, T621 34 and 474's T069 132 (the briefs of r56, r73, r74 and r111) and ~110 booked to repair ids (r87, r93, r104, r106,
//! r107, r123, r145, r170) (method: `make events-refile DRY=1`, each left task's lines joined to their agent's meta description).
//!
//! THE RULE. A line's repair is its own task where that is an id `r<n>`, else the entry its dispatch's brief names (`Repair r<n>`,
//! any case). Where the entry is filed and its feature has a spec directory here, the line belongs to that feature: its task stays
//! where it is one of the entry's tasks, else becomes the entry's first, else - an entry naming no task, as the taking of main files
//! (`land/take_main.rs`) - stays as written. A line already in its entry's feature's log stays (idempotent), and a line carrying its
//! own `T=` of its log's feature is left to the rules after, as the pool's hold leaves it. It holds whenever the line was written: the
//! writer files by no repair.
//!
//! THE TAKING OF MAIN'S OWNER (471 T25). The taking of main files its entry with no feature (`why` `main`), so 53 lines booked to
//! r104, r106, r145 and r170 were left (DRY on the mirror's logs, 2026-12-03); they go to [`OWNER`], 464 T03, the task that built the
//! staged setting's integrate repairs `why` `main` and their handout, as the tools refresh's lines go to 464 T62 (`by_tools.rs`). Any
//! other entry naming no feature places nothing, its lines left and counted. A fix-up's brief names its repair too (`Fix-up r154 for
//! lane-104`), read as `Repair r<n>` is. A line booked to a repair's id already in its entry's feature's log is home ([`home`]): kept
//! as written and not counted left.

use std::collections::HashMap;
use std::path::Path;

use fancy_regex::Regex;
use serde_json::{Map, Value};

use super::{first, text_m, Facts};
use crate::measure::task_time::held;

/// One repair entry: its feature's spec directory name (empty where it names none), its tasks as filed and its `why`.
pub(super) type Entry = (String, Vec<String>, String);

/// The owner of the taking of main's repairs (471 T25): 464 T03, the staged setting's integrate repairs `why` `main`.
pub(super) const OWNER: (&str, &str) = ("464", "T03");
/// The `why` of the taking of main's entries (`land/take_main.rs`).
const MAIN: &str = "main";

/// The entries of the git common directory over `root` (its `.git` where none is found), by id; none where no file is.
pub(super) fn entries(root: &Path) -> HashMap<String, Entry> {
    let common = l7r_shared::layout::common_dir(root).unwrap_or_else(|| root.join(".git"));
    let file = common
        .join(l7r_shared::lane_wake::DIR)
        .join(l7r_shared::builder_queue::repairs::FILE);
    l7r_shared::lane_log::lines_of(&file)
        .into_iter()
        .map(|e| {
            let field = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
            let tasks = e
                .get("tasks")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            (field("repair"), (field("feature"), tasks, field("why")))
        })
        .collect()
}

/// The pattern of a repair's id, whole.
pub(super) fn id_pattern() -> Regex {
    super::re(r"^r\d+$")
}

/// The pattern of a brief naming its repair (`Repair r56: ...`, `Fix-up r154 for lane-104`).
pub(super) fn brief_pattern() -> Regex {
    super::re(r"(?i)\b(?:repair|fix-up) (r\d+)\b")
}

/// Entry `id`'s feature and tasks, the taking of main's its [`OWNER`] where this clone has it; None for no entry or no feature.
fn owned(facts: &mut Facts, id: &str) -> Option<(String, Vec<String>)> {
    let (to, tasks, why) = facts.repairs.get(id)?.clone();
    if !to.is_empty() {
        return Some((to, tasks));
    }
    let owner = facts.named(OWNER.0).filter(|_| why == MAIN)?;
    facts
        .has(&owner, OWNER.1)
        .then(|| (owner, vec![OWNER.1.to_owned()]))
}

/// Is `task` a repair's id whose entry's feature (or owner) is `feature`: a line booked to it in that log is home.
pub(super) fn home(facts: &mut Facts, feature: &str, task: &str) -> bool {
    facts.repair_id.is_match(task).unwrap_or(false)
        && owned(facts, task).is_some_and(|(to, _)| to == feature)
}

/// Where the lane's repair places line `e` of `feature`'s log: None to leave it to the rules after (no repair named, its entry not
/// filed or naming no feature with a spec directory here, or the line already home), else its feature and its task.
pub(super) fn place(
    facts: &mut Facts,
    feature: &str,
    e: &Map<String, Value>,
) -> Option<(String, String)> {
    let task = text_m(e, "task");
    let id = if facts.repair_id.is_match(&task).unwrap_or(false) {
        task.clone()
    } else {
        let brief = facts.brief(e);
        first(&facts.repair_named, &brief)?
    };
    let (to, tasks) = owned(facts, &id)?;
    if to == feature || !facts.specs.contains(&to) {
        return None;
    }
    let tasks: Vec<&str> = tasks.iter().map(|t| held::plain(t, &to)).collect();
    let task = if tasks.contains(&task.as_str()) || tasks.is_empty() {
        task
    } else {
        tasks[0].to_owned()
    };
    Some((to, task))
}
