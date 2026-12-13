//! A HAND TICK OF A TASK THE LANE OWES ITS TICK IS REFUSED (477 T450): a task whose last hand-in is on `origin/main`, its box open -
//! what `make builder-next` lists "owed its tick" (`l7r_shared::builder_queue::policy::on_main`, [`At::Main`]) - is ticked by the
//! lane's next step on main (the lane crate's `runner/run/owed_tick.rs`, 477 T24). A `make tick` of it beside that ticks it twice.
//! Once the lane has said it could not make the tick - its `owed` line `why` `owed-tick` naming the task, which names this very
//! `make tick` - the hand tick goes. Asked of `make tick` alone (`tick::cli`): a landing's tick and `builder-done ALREADY_BUILT=`'s
//! call [`super::tick`] in process and never pass here.
//!
//! WHY: 477 T402's hand-in 3462fa3343 was on origin/main; the session ticked it on `staging` at 16:28 on 2026-12-12 (38589fb764) and
//! the lane ticked it on main at 16:43 (2c16efbc98) - two ticks, two archive entries.

use std::path::Path;

use l7r_shared::builder_queue::policy::on_main::{self, At};

/// The `why` of the lane's `owed` line for a tick it could not make (the lane crate's `owed_tick::OWED`).
const LANE_OWED: &str = "owed-tick";

/// The refusal of a hand tick of `task` of feature `feature` (its directory `dir`) in the tree at `root`, where the lane owes it its
/// tick and has not said it cannot make it; `None` where the hand tick goes.
pub(super) fn refused(root: &Path, dir: &Path, feature: &str, task: &str) -> Option<String> {
    let common = crate::common_text(root).ok().filter(|c| !c.is_empty())?;
    let common = Path::new(&common);
    let key = crate::builder_tree::feature_key(feature);
    // only this task's box is read: the hand-ins of no other task can be owed here
    let open = crate::open_tasks::read(dir)
        .unwrap_or_default()
        .lines()
        .any(|l| l.starts_with(&format!("- [ ] {task} ")) || l == format!("- [ ] {task}"));
    let open_of = |k: &str| {
        (open && k == key)
            .then(|| vec![task.to_owned()])
            .unwrap_or_default()
    };
    let owed = on_main::read(root, common, &open_of)
        .into_iter()
        .find(|o| o.at == At::Main && o.task == task)?;
    let name = owed.name();
    let lane = l7r_shared::lane_log::lines_of(
        &common
            .join(l7r_shared::lane_wake::DIR)
            .join(l7r_shared::lane_wake::FILE),
    );
    let said = lane
        .iter()
        .any(|l| l["event"] == "owed" && l["why"] == LANE_OWED && l["task"] == name.as_str());
    (!said).then(|| {
        format!(
            "tick: refused - {name} is owed its tick by the lane ({}): the lane's next step ticks it on main, and a hand tick beside \
             it ticks it twice (477 T402, T450) - leave it to the lane; where the lane cannot make it, its owed line says so and \
             names this make tick, which then goes",
            owed.why()
        )
    })
}
