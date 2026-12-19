// A CLOSE-OUT'S FIX ROUND, BRIEFED BY THE CLOSE-OUT ITSELF (485 T129; 485 T121 item b, from 485 T66's close-out): the saved
// close-out workflow (`.claude/workflows/close-out.js`) files a fix round in the coordinator's tree and briefs it there, and each of
// T66's three rounds (T106, T111, T118) was refused - on the scheduling policy's pick (a filed tooling task ranks below it), on the
// builder count (`builder_tree/count.rs`, the runner's own briefs alone outside it) and as the run list's (a follow-up joins the
// list's end, its brief the runner's) - so each cost a main-session resume. `CLOSE_OUT=<the procedure task>` names the brief a
// close-out's: one task, `KIND=fix`, no repair, its line naming a round of that task (`<ident> <step> of T<n>: ...`, the
// workflow's title) and that task's line carrying a `[procedure: <name>]` tag. Such a brief passes the departure test and the
// count, as the lane's runner's own brief passes the count (468 T219): the close-out waits on its builder inside one turn, so a
// round queued behind the pick or the pool is a round never run. It still meets every other refusal (the memory line, a tree a
// live builder holds, the run list's builder at work, 477 T484).
//
// ONE BUILDER PER TASK: its brief line of the pool's log carries [`FIELD`], and while the tree it took is held for the task any
// other brief of it is refused - the runner's ordinary brief of a run-list follow-up among them, which no session-scoped check
// (`alive.rs`) sees. The close-out's own brief again (a restart) passes. A DECISION: no escape, as `run_held.rs` has none - the
// close-out's report, or its stop, frees the tree.
//
// A ROUND FILED IN A SUCCESSOR (494 T62): where the procedure task's feature is at the task cap or Closed, the close-out files its round
// in the successor and names the procedure task with its feature, `CLOSE_OUT=<feature>:T<n>`, the line reading `of <feature> T<n>:`.
// PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused

use std::fmt::Write as _;
use std::path::Path;

use l7r_base::builder_pool;

use super::{spec_of, task_line};
use crate::builder_tree::Env;

// The field of a `brief` line of the pool's log naming the procedure task whose close-out briefed it.
pub(super) const FIELD: &str = "close_out";

// What the brief of `bundle` of feature `key`, kind `kind`, asked as `close` (`CLOSE_OUT=`, empty for none) and as a repair or not
// (`repair`), is, `all` the tasks of `key`, another feature's read in `clone` (`staged`: at `staging`): `Ok(true)` a close-out's round (its note pushed onto `notes`), `Ok(false)` an ordinary brief, else the refusal -
// a malformed close-out, or any brief of a task a close-out's tree holds that is not that close-out's.
pub(super) fn asked(
    (close, kind, repair): (&str, &str, bool),
    key: &str,
    bundle: &[String],
    (all, common): (&str, &Path),
    (clone, staged): (&Path, bool),
    notes: &mut String,
) -> Result<bool, String> {
    if let Some((tree, by)) = holder(common, key, bundle).filter(|(_, by)| by != close) {
        let by = if by.contains(':') {
            by.replace(':', " ")
        } else {
            format!("{key} {by}")
        };
        return Err(format!("builder-brief: refused - {key} {} is held for {by}'s close-out fix round in {}: a second brief would start a second builder in its tree. Its close-out's report, or its stop, frees it\n", bundle.join(","), tree.display()));
    }
    if close.is_empty() {
        return Ok(false);
    }
    let no = |why: String| {
        Err(format!(
            "builder-brief: refused - CLOSE_OUT={close}: {why}\n"
        ))
    };
    let (true, [task]) = (kind == "fix" && !repair, bundle) else {
        return no("a close-out's fix round is one task briefed KIND=fix, no REPAIR=".to_owned());
    };
    let (home, id) = close.split_once(':').unwrap_or((key, close));
    let other = if home == key {
        String::new()
    } else {
        spec_of(clone, home, false, staged)?.1
    };
    let (named, text) = if home == key {
        (id.to_owned(), all)
    } else {
        (format!("{home} {id}"), other.as_str())
    };
    let Some(closed) = task_line(text, id) else {
        return no(format!("{home} has no task {id}"));
    };
    if !matches!(l7r_records::procedure::of(&closed), Some(Ok(_))) {
        return no(format!("{home} {id} runs no procedure (its line carries no [procedure: <name>] tag), so it has no close-out; a close-out's fix round names the procedure task it closes"));
    }
    let round = format!(" of {named}: ");
    if !task_line(all, task).is_some_and(|l| l.contains(&round)) {
        return no(format!("{key} {task}'s line names no fix round of {named} (the close-out files its round titled `<ident> <step> of {named}: ...`)"));
    }
    let _ = writeln!(notes, "builder-brief: {key} {task} is {named}'s close-out fix round (CLOSE_OUT={close}): briefed past the scheduling policy's pick and the builder count, its tree held for the close-out");
    Ok(true)
}

// The environment a brief takes its tree under: a close-out's round passes the count (`builder_tree`'s `over_cap`, `count.rs`).
pub(super) fn env(env: &Env, closing: bool) -> Env {
    Env {
        close_out: closing,
        ..env.clone()
    }
}

// The pool tree held for any of `bundle` of feature `key` under `common` whose last brief was a close-out's, with the procedure task
// it named; none where none is.
fn holder(common: &Path, key: &str, bundle: &[String]) -> Option<(std::path::PathBuf, String)> {
    let pool = builder_pool::read(common);
    let t = pool
        .iter()
        .find(|t| !t.free() && t.feature == key && bundle.iter().any(|x| t.tasks.contains(x)))?;
    let log = std::fs::read_to_string(common.join(l7r_base::names::POOL_LOG)).unwrap_or_default();
    let last = log
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|l| l["event"] == "brief" && l["tree"] == t.tree.to_string_lossy().as_ref())
        .next_back()?;
    let by = last[FIELD].as_str().filter(|s| !s.is_empty())?;
    Some((t.tree.clone(), by.to_owned()))
}
