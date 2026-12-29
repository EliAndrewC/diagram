// A CLOSE-OUT'S FIX ROUND IS HELD FROM THE RUN LIST. The saved close-out workflow (`.claude/workflows/close-out.js`) files the round with
// `CLOSE_OUT=T<n>` (`TASK_CLOSE_OUT`) and briefs it with its next command. A session's own filing would join the run list and be worked
// at once, so the lane's runner could brief the round first and the close-out would stop at its own brief. So the round is put in `make
// pool-hold`'s hold as it is filed, and the close-out's brief lifts the hold as it takes the tree. A close-out that ended before its
// brief lifts none, so the hold ends by itself after [`HELD_S`].
//
// A CONVERSION'S HAND-IN FILES ITS OWN CLOSE-OUT ([`filed`]): a docs task of the conversion's feature, or of its successor where that
// one is at its cap or Closed; a standalone conversion's is a standalone task, which no cap holds. One that stands already is used, so a second hand-in files no second.

use std::path::Path;

use karo_lane::pool_hold;
use karo_records::features::lookup::is_home_dir;
use karo_records::features::task_view;
use karo_records::procedure::close_out;

use super::{cap, id, lock, strip, Env};

// GUESS: how long a fix round waits for its close-out's brief, its next command, before the ranking offers it: a day.
// PROCESS: GUESS
const HELD_S: u64 = 86_400;

// The fix round `tid` of feature `number` held for the close-out `env` names, and the line that says so; `None` for a filing that names
// no close-out. `common` is the git common directory, `utc` the time the hold is recorded at.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub(super) fn held(
    common: &Path,
    (number, tid): (&str, &str),
    utc: &str,
    env: Env,
) -> Result<Option<String>, String> {
    let given = env("TASK_CLOSE_OUT").unwrap_or_default();
    let close = strip(&given);
    if close.is_empty() {
        return Ok(None);
    }
    let name = format!("{number} {tid}");
    let why = format!("{close}'s close-out fix round, briefed by the close-out itself");
    let until = karo_records::features::waits::time(utc).map(|t| t + HELD_S);
    // PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
    pool_hold::set_until(common, std::slice::from_ref(&name), (&why, utc), until)?;
    Ok(Some(format!("task-add: {name} is held from the run list for {close}'s close-out, whose brief takes it - make builder-brief T={tid} F={number} KIND=fix CLOSE_OUT={close}\n")))
}

// The open close-out task of `task`, the conversion of `ident`, in feature `number` at `d` of the tree `root`: the one filed already,
// else one filed now as a file of its own, with no text, and joined to the run list as `task`'s follow-up. It gives the task's feature, its id and
// what to say of a filing. Where the feature is at its cap or Closed the last of its successors with room takes the task.
//
// # Errors
// A filing lock, the task's file or the hold file, where one cannot be had or written; the cap's own refusal, where no successor stands
// with room.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task
pub fn filed(
    (root, d): (&Path, &Path),
    (number, task, ident): (&str, &str, &str),
    utc: &str,
    env: Env,
) -> Result<((String, String), String), String> {
    let _held = lock(root, d, env).map_err(|r| r.stderr)?;
    if let Some(own) = close_out::open_task(root, number, task) {
        return Ok((own, String::new()));
    }
    // the standalone tasks have no cap
    let full = if is_home_dir(d) {
        None
    } else {
        cap::refusal(d)
    };
    let Some(full) = full else {
        return put((root, d), number, (number, task, ident), utc);
    };
    for (home, at) in close_out::homes(root, number).into_iter().skip(1).rev() {
        let _there = lock(root, &at, env).map_err(|r| r.stderr)?;
        if cap::refusal(&at).is_none() {
            return put((root, &at), &home, (number, task, ident), utc);
        }
    }
    Err(format!(
        "the close-out of {number} {task} has nowhere to be filed - {}",
        full.stderr
    ))
}

// [`filed`]'s one filing, into the feature `home` at `d`, its lock held by the caller.
fn put(
    (root, d): (&Path, &Path),
    home: &str,
    (number, task, ident): (&str, &str, &str),
    utc: &str,
) -> Result<((String, String), String), String> {
    let own = if is_home_dir(d) {
        id::next_standalone(root, d)
    } else {
        id::next_id(d)?
    };
    id::reserve(d, &own)?;
    task_view::open_new(d, &own, &close_out::title(number, task, ident), "Rule text")?;
    let mut said = format!("hand-in: {home} {own} filed, the close-out of {number} {task}\n");
    if let Some(common) = karo_text::layout::common_dir(root) {
        let parent = [format!("{number} {task}")];
        let kind = (&parent[..], Some("docs"), Some("tooling"));
        let joined = pool_hold::hold_filed_as(&common, &format!("{home} {own}"), utc, kind)?;
        said.push_str(&joined.unwrap_or_default());
    }
    Ok(((home.to_owned(), own), said))
}
