// A close-out holds its pool tree from its take to its record: `karo-gate builder-tree close-out <feature> <task>` (`make procedure-hold`,
// which `make procedure-take` asks before its take) records a hold of the pool tree it runs in, in [`FILE`] under the registry's turn;
// `close-out-free <feature> <task>` (`make procedure-free`, the close-out workflow's last step, after its filing) drops it. Each writes
// a line of the pool's log. `close-out-free ... since=<UTC>` is a refused take's: it drops the hold only where it was made at that time
// or later, so a take asked again in a close-out under way leaves the hold its uncommitted work stands under. While the hold stands, whoever the registry says holds the tree:
// - a handout passes the tree over, and says so: free in the registry, it is still no free tree;
// - a release leaves the tree where it stands, never parked at another commit: the close-out's commits and edits stay;
// - the shed never drops it (`shed.rs`).
// Without it a tree that reads free is handed out under its close-out, whose uncommitted record goes to a keep ref.
//
// It is kept beside the registry, not as one of its holds. The task a close-out closes may land while the close-out runs, and a landing
// frees the trees its tasks hold, so a hold by that task, or the one the tree already has, can end before the record. And a word added
// to a hold's tasks would move its base ref, its task branch and the holder its hand-in reads. A tree free in the registry stays free
// there, so a filing made in it (`make task-add CLOSE_OUT=`) goes onto `staging` as any released tree's does (task_add's
// `released.rs`). A tool's tree, or one no pool entry names, is never handed out, so nothing is held there.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_text::builder_pool;
use serde_json::{json, Value};

use super::{lock, note, reply, Env, Pool};

// The close-outs' holds, in the git common directory beside the registry: `{"holds": [{"tree", "feature", "task", "since"}]}`.
// PROCESS: BUILDER_TREES_FROM_POOL.close_out_holds_tree
pub const FILE: &str = "close-out-holds.json";

// The word a refused take's free opens its time with.
pub(super) const SINCE: &str = "since=";

// One close-out's hold: its tree, the feature and task it closes, since when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hold {
    pub tree: PathBuf,
    pub feature: String,
    pub task: String,
    pub since: String,
}

impl Hold {
    // Who holds it, as a reader names it: `<feature> <task>'s close-out`.
    #[must_use]
    pub fn holder(&self) -> String {
        format!("{} {}'s close-out", self.feature, self.task)
    }
}

// `path` resolved, so a hold and a tree compare whatever links stand between them.
fn resolved(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

// The holds recorded under `common`; none where the file is missing or cannot be read.
#[must_use]
pub fn holds(common: &Path) -> Vec<Hold> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let word = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    value["holds"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|h| Hold {
                    tree: PathBuf::from(word(&h["tree"])),
                    feature: word(&h["feature"]),
                    task: word(&h["task"]),
                    since: word(&h["since"]),
                })
                .collect()
        })
        .unwrap_or_default()
}

// The holds written whole, through a file beside it: what went wrong as a line, empty when nothing did.
fn put(common: &Path, list: &[Hold]) -> String {
    let rows: Vec<Value> = list
        .iter()
        .map(|h| json!({"tree": h.tree, "feature": h.feature, "task": h.task, "since": h.since}))
        .collect();
    let (path, tmp) = (common.join(FILE), common.join(format!("{FILE}.tmp")));
    match std::fs::write(&tmp, format!("{:#}\n", json!({ "holds": rows })))
        .and_then(|()| std::fs::rename(&tmp, &path))
    {
        Ok(()) => String::new(),
        Err(e) => format!(
            "builder-tree: the close-outs' holds were not written: {}: {e}\n",
            path.display()
        ),
    }
}

#[must_use]
pub fn holding(common: &Path, tree: &Path) -> Option<Hold> {
    let at = resolved(tree);
    holds(common).into_iter().find(|h| resolved(&h.tree) == at)
}

// `karo-gate builder-tree close-out <feature> <task>`: the pool tree the command runs in (`p.top`) held for `task`'s close-out.
// PROCESS: BUILDER_TREES_FROM_POOL.close_out_holds_tree
pub(super) fn hold(p: &Pool, feature: &str, task: &str, env: &Env) -> Reply {
    let _turn = lock(&p.common, env.lock_tries);
    let here = resolved(&p.top);
    let entry = builder_pool::read_all(&p.common)
        .into_iter()
        .find(|t| resolved(&t.tree) == here);
    let Some(t) = entry.filter(|t| !t.reserved()) else {
        let said = format!("builder-tree: {} is no builder's pool tree, never handed out - no hold for {feature} {task}'s close-out, none needed\n", p.top.display());
        return reply(said, String::new(), 0);
    };
    // the tree is held by the task whose work is this close-out: that hold is enough, and its hand-in drops it
    let own = karo_queue::builder_queue::policy::closing::own_task(&p.top, feature, task);
    if own.is_some_and(|(home, own)| t.feature == home && t.tasks.contains(&own)) {
        let said = format!(
            "builder-tree: {} is held for {feature} {task}'s close-out task already\n",
            t.tree.display()
        );
        return reply(said, String::new(), 0);
    }
    let mut list = holds(&p.common);
    // a second close-out's ask of a tree one holds is refused: its work would mix with the first's
    if let Some(h) = list.iter().find(|h| resolved(&h.tree) == here) {
        let said = format!(
            "builder-tree: {} is held by {} already, since {}\n",
            t.tree.display(),
            h.holder(),
            h.since
        );
        let code = i32::from(h.feature != feature || h.task != task);
        return reply(said, String::new(), code);
    }
    let h = Hold {
        tree: t.tree.clone(),
        feature: feature.to_owned(),
        task: task.to_owned(),
        since: env.now.clone(),
    };
    list.push(h.clone());
    let failed = put(&p.common, &list);
    if !failed.is_empty() {
        return reply(String::new(), failed, 1);
    }
    note(p, env, "close-out", &t.tree, &format!("{feature} {task}"));
    let said = format!("builder-tree: {} is held by {} till its record, whoever holds it in the pool ({}): no handout takes it, no release moves it; the close-out's last step frees it (make procedure-free F={feature} T={task})\n", t.tree.display(), h.holder(), t.holder());
    reply(said, String::new(), 0)
}

// `karo-gate builder-tree close-out-free <feature> <task>`: `task`'s close-out hold dropped, wherever it stands; with `since`,
// only one made then or later.
pub(super) fn free(p: &Pool, feature: &str, task: &str, since: Option<&str>, env: &Env) -> Reply {
    let _turn = lock(&p.common, env.lock_tries);
    let (gone, kept): (Vec<Hold>, Vec<Hold>) = holds(&p.common).into_iter().partition(|h| {
        h.feature == feature && h.task == task && since.is_none_or(|at| h.since.as_str() >= at)
    });
    if gone.is_empty() {
        // a refused take's: it made no hold, and one that stood before it is no fault to tell
        if since.is_some() {
            return reply(String::new(), String::new(), 0);
        }
        let said = format!("builder-tree: no tree is held for {feature} {task}'s close-out\n");
        return reply(said, String::new(), 0);
    }
    let failed = put(&p.common, &kept);
    if !failed.is_empty() {
        return reply(String::new(), failed, 1);
    }
    let mut said = String::new();
    for h in &gone {
        note(
            p,
            env,
            "close-out-free",
            &h.tree,
            &format!("{feature} {task}"),
        );
        let _ = writeln!(said, "builder-tree: {} is no longer held by {} (since {}); the pool's own hold of it, if any, stands", h.tree.display(), h.holder(), h.since);
    }
    reply(said, String::new(), 0)
}
