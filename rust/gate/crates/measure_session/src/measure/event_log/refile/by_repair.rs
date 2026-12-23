// The re-file's BY THE LANE'S REPAIR rule: a line of a lane repair's work moved to the log of the feature the repair's entry names. The
// entries are `l7r-lane/repairs.jsonl` in the git common directory, written by the lane alone.
//
// WHY. The writer reads no repair entry. A repair builder's brief names its entry and a bare task (`Repair r56: T605's sha256 reds`) but
// no feature, so the writer filed its lines under whichever feature the clone last started; and a repair's hand-in books its own `Phase`
// lines to the entry's id. So the rule holds whenever the line was written.
//
// THE RULE. A line's repair is its own task where that is an id `r<n>`, else the entry its dispatch's brief names (`Repair r<n>`, `Fix-up
// r<n>`, in capitals or not). Where the entry is filed and its feature has a spec directory here, the line belongs to that feature. It
// keeps its task where that is one of the entry's tasks or the entry names none, and else takes the entry's first. This rule leaves a
// line already in that feature's log to the rules after, and one booked there to the repair's id is not counted as left ([`home`]). The
// rule is not asked about a line that carries its own `T=` of its log's feature.
//
// THE TAKING OF MAIN. When the lane takes `main` in and it does not merge cleanly, the entry it files names no feature (its `why` is
// `main`). Those lines go to [`OWNER`], the task that built these repairs, so that their time is booked somewhere. Any other entry that
// names no feature places nothing, and its lines are left and counted.

use std::collections::HashMap;
use std::path::Path;

use fancy_regex::Regex;
use serde_json::{Map, Value};

use super::{first, text_m, Facts};
use crate::measure::task_time::held;

// One repair entry: its feature's spec directory name (empty where it names none), its tasks as filed and its `why`.
pub(super) type Entry = (String, Vec<String>, String);

// The feature and task that the lines of the taking of main's repairs go to.
pub(super) const OWNER: (&str, &str) = ("464", "T03");
// The `why` of the taking of main's entries (`rust/gate/crates/land_carry/src/take_main.rs`).
const MAIN: &str = "main";

// The entries of the git common directory over `root` (its `.git` where none is found), by id; none where no file is.
pub(super) fn entries(root: &Path) -> HashMap<String, Entry> {
    let common = l7r_base::layout::common_dir(root).unwrap_or_else(|| root.join(".git"));
    let file = common
        .join(l7r_base::names::LANE_DIR)
        .join(l7r_queue::builder_queue::repairs::FILE);
    l7r_lane::lane_log::lines_of(&file)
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

// The pattern of a repair's id, whole.
pub(super) fn id_pattern() -> Regex {
    super::re(r"^r\d+$")
}

// The pattern of a brief naming its repair (`Repair r56: ...`, `Fix-up r154 for lane-104`).
pub(super) fn brief_pattern() -> Regex {
    super::re(r"(?i)\b(?:repair|fix-up) (r\d+)\b")
}

// Entry `id`'s feature and tasks, the taking of main's its [`OWNER`] where this clone has it; None for no entry or no feature.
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

// Is `task` a repair's id whose entry's feature (or owner) is `feature`: a line booked to it in that log is home.
pub(super) fn home(facts: &mut Facts, feature: &str, task: &str) -> bool {
    facts.repair_id.is_match(task).unwrap_or(false)
        && owned(facts, task).is_some_and(|(to, _)| to == feature)
}

// Where the lane's repair places line `e` of `feature`'s log: None to leave it to the rules after (no repair named, its entry not
// filed or naming no feature with a spec directory here, or the line already home), else its feature and its task.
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
