//! THE HANDOUT PAUSE (463 T117, plan D7): `make layout-pause` stops the pool handing out a new tree so the held trees drain to free,
//! which the cutover (`make layout-move STEP=cutover`, 463 T118) needs - every tree of the old registry but the reserved ones free.
//! While the marker `layout-pause` stands in the git common directory, a take for tasks holding no tree is refused, naming the
//! cutover and the unpause; a tree the tasks already hold is handed back (its builder finishing its task is the drain itself, as
//! the process slots' refusal hands one back, `pids.rs`). `make layout-unpause` removes the marker, saying the minutes no tree was
//! handed out - the drain's cost D7 records - and both are lines on the pool's log. D7's "or the cutover's end" is step 8's unit V2,
//! job (2), "handouts unpaused", which runs `make layout-unpause` (463 tasks.md, T117's line): no command ends it on its own.
//! A marker whose time reads as none still refuses: a pause is ended by its unpause alone.

use std::path::Path;

use l7r_shared::checks::arbiter::epoch;
use serde_json::json;

use super::{log_in, refused, Env, Pool};
use crate::{reply, Reply};

/// The marker's name under the git common directory: its text the time the pause began.
pub(crate) const MARKER: &str = "layout-pause";

/// The time the pause standing in `common` began (empty where it reads as none), or `None` with no pause.
fn since(common: &Path) -> Option<String> {
    std::fs::read_to_string(common.join(MARKER))
        .ok()
        .map(|t| t.trim().to_owned())
}

fn shown(since: &str) -> &str {
    if since.is_empty() {
        "an unread time"
    } else {
        since
    }
}

/// A take's refusal while handouts are paused; none otherwise.
pub(super) fn refusal(common: &Path) -> Option<Reply> {
    let since = since(common)?;
    Some(refused(format!(
        "builder-tree: refused - no tree handed out: handouts are paused for the develop branch layout's cutover since {} (make layout-pause, 463 D7: the cutover waits for every pool tree to be free); a tree a task already holds is still handed back. It ends at make layout-unpause, which the cutover's end runs (step 8)\n",
        shown(&since)
    )))
}

/// `pause`: the marker written at `env.now`; one standing kept with its start.
pub(super) fn pause(p: &Pool, env: &Env) -> Reply {
    if let Some(was) = since(&p.common) {
        return reply(
            String::new(),
            format!(
                "builder-tree: handouts already paused since {} - make layout-unpause ends it\n",
                shown(&was)
            ),
            0,
        );
    }
    if let Err(e) = std::fs::write(p.common.join(MARKER), format!("{}\n", env.now)) {
        return refused(format!(
            "builder-tree: the pause was not written ({e}) - handouts go on; run make layout-pause again\n"
        ));
    }
    log_in(
        &p.common,
        &json!({"utc": env.now, "event": "pause", "detail": "463 D7", "builders": env.builders}),
    );
    reply(
        String::new(),
        format!(
            "builder-tree: handouts paused for the develop branch layout's cutover since {} (463 D7): make builder-tree refuses a new tree until make layout-unpause\n",
            env.now
        ),
        0,
    )
}

/// `unpause`: the marker removed, the minutes it stood said and logged; with none, said, exit 0.
pub(super) fn unpause(p: &Pool, env: &Env) -> Reply {
    let Some(was) = since(&p.common) else {
        return reply(
            String::new(),
            "builder-tree: handouts are not paused - nothing to end\n".to_owned(),
            0,
        );
    };
    if let Err(e) = std::fs::remove_file(p.common.join(MARKER)) {
        return refused(format!(
            "builder-tree: the pause was not ended ({e}) - remove {} by hand\n",
            p.common.join(MARKER).display()
        ));
    }
    let (start, stop) = (epoch(&was), epoch(&env.now));
    let minutes = (start > 0.0 && stop >= start).then(|| ((stop - start) / 60.0).floor());
    let detail = minutes.map_or_else(|| "unknown".to_owned(), |m| format!("{m} minutes"));
    log_in(
        &p.common,
        &json!({"utc": env.now, "event": "unpause", "since": was, "detail": detail, "builders": env.builders}),
    );
    let said = minutes.map_or_else(
        || "its minutes unknown".to_owned(),
        |m| format!("{m} minutes with no new tree handed out"),
    );
    reply(
        String::new(),
        format!(
            "builder-tree: handouts unpaused - paused since {}, {said} (463 D7's drain)\n",
            shown(&was)
        ),
        0,
    )
}
