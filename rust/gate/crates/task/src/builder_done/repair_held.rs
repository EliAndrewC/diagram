// A REPAIR'S ID ASKED OF A TREE HELD AS ITS TASK (477 T653, the round arbiter's ask:r576-cannot-tick): `make builder-done T=<r>
// F=main` where no pool tree is held as the repair. `make builder-next` briefs an ejected task's repair as `make builder-brief
// T=<task> F=<feature> REPAIR=<r>`, which holds the tree as the task, so the repair's hand-in is the task's from that tree (the
// tick takes it, `tick::Ask::repair`); r576's builder, refused there before that fix, tried `T=r576 F=main` and was told only "holds
// no pool tree". The refusal now names the tree and the commands that land the repair from it.

use l7r_shared::builder_pool::Tree;
use l7r_shared::builder_queue::repairs;

use super::pool_log::briefs;
use crate::builder_tree::{self, feature_key, Pool};

// What the "holds no pool tree" refusal adds where `tasks` is one open repair of the lane: the tree held as its tasks and the
// commands to run there, or the handout that gives one; "" for anything else.
pub(super) fn said(p: &Pool, trees: &[Tree], tasks: &[String]) -> String {
    let [id] = tasks else {
        return String::new();
    };
    let Some(r) = repairs::open(&p.common).into_iter().find(|r| &r.id == id) else {
        return String::new();
    };
    let key = feature_key(&r.key);
    let task = r.tasks.join(",");
    let brief = format!(
        "make builder-brief T={task} F={key} KIND={} REPAIR={id}",
        r.kind
    );
    let done = format!("make builder-done T={task} F={key}");
    let Some(held) = trees
        .iter()
        .find(|t| builder_tree::holds(t, &r.tasks, &key))
    else {
        return format!(" - {id} is {key} {task}'s repair and no tree holds it: make builder-next hands one out ({brief}), carry in the work a stopped hand-in kept at refs/l7r/hand-in/{}, then {done} from it", r.tasks.first().map_or_else(String::new, |t| l7r_shared::lane_log::ref_name(&key, t)));
    };
    let briefed = briefs(p, &held.tree, &held.holder())
        .iter()
        .filter_map(|e| e["repair"].as_str().map(str::to_owned))
        .next_back();
    let tree = held.tree.display();
    let holder = held.holder();
    if briefed.as_deref() == Some(id.as_str()) {
        format!(" - {tree} is held as {holder}, its last brief naming REPAIR={id}: {done} there is {id}'s hand-in")
    } else {
        format!(
            " - {tree} is held as {holder}: brief it with REPAIR={id} ({brief}), then {done} there"
        )
    }
}
