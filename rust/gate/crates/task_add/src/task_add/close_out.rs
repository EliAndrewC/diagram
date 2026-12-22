// A CLOSE-OUT'S FIX ROUND HELD FROM THE RUN LIST (490 T62): `make task-add CLOSE_OUT=T<n>` (`TASK_CLOSE_OUT`), given by the saved
// close-out workflow (`.claude/workflows/close-out.js`), holds the round as it is filed, whatever stands - a run list, the pause,
// none - in `make pool-hold`'s hold, and the close-out's own brief lifts it as it takes the tree (`crate::pool_hold::go`). WHY: the
// session's own tooling filing joins the run list to be worked at once (477 T464), so the lane's runner briefed 490 T02's round
// (490 T61, 2026-12-18) before the close-out's next command did; its brief was refused `being briefed by the lane's runner` and the
// close-out stopped at step 1. A task the list never named is no pick of the runner's, so there is nothing to race.

//
// AND A CONVERSION'S CLOSE-OUT FILED BY ITS OWN HAND-IN ([`filed`], 500 T62): a docs task of the conversion's feature, or
// of its successor at the cap (`l7r_records::procedure::close_out`), found where it stands and filed where none does.

use std::path::Path;

use l7r_lane::pool_hold;
use l7r_records::procedure::close_out;

use super::{cap, id, lock, strip, Env};

// The round `tid` of feature `number` held at `utc` under the git common directory `common` for the close-out `env` names: its
// line; none where it names none, an ordinary filing.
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
    pool_hold::set(common, std::slice::from_ref(&name), &why, utc)?;
    Ok(Some(format!("task-add: {name} is held from the run list for {close}'s close-out, whose brief takes it - make builder-brief T={tid} F={number} KIND=fix CLOSE_OUT={close}\n")))
}

// The open close-out task of `task` of the feature of `d` (its directory in the tree `root`, `number` its number), the conversion of
// `ident`: the one filed already, else one filed now, holding no section, and joined to the run list as `task`'s follow-up. Its
// feature, its id and what to say of a filing. A feature at its task cap files it in a successor its spec names, as `make task-add`
// sends any task (489 D2, D3): the last one with room.
//
// # Errors
// A filing lock, a `tasks.md` or the hold file, where one cannot be had or written; the cap's own refusal, where no successor stands
// with room.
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
    let Some(full) = cap::refusal(d) else {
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

// [`filed`]'s one filing, into the feature `home` at `d`, its lock held.
fn put(
    (root, d): (&Path, &Path),
    home: &str,
    (number, task, ident): (&str, &str, &str),
    utc: &str,
) -> Result<((String, String), String), String> {
    let at = d.join("tasks.md");
    let text = std::fs::read_to_string(&at).map_err(|e| format!("{}: {e}", at.display()))?;
    let own = id::next_id(d)?;
    id::reserve(d, &own)?;
    let title = close_out::title(number, task, ident);
    let boxed = l7r_gate_task_base::insert::add_box(&text, &own, &title, false).applied(&text);
    std::fs::write(&at, boxed).map_err(|e| format!("{}: {e}", at.display()))?;
    let mut said = format!("hand-in: {home} {own} filed, the close-out of {number} {task}\n");
    if let Some(common) = l7r_base::layout::common_dir(root) {
        let parent = [format!("{number} {task}")];
        let kind = (&parent[..], Some("docs"), Some("tooling"));
        let joined = pool_hold::hold_filed_as(&common, &format!("{home} {own}"), utc, kind)?;
        said.push_str(&joined.unwrap_or_default());
    }
    Ok(((home.to_owned(), own), said))
}
