// What a task's hand-in built with it, ticked after it. The hand-ins of a task, the host, may have carried others under `make builder-done
// ALSO=` (`karo_gate_plan::plan::carried`, the pool log's `done` lines); `make tick` of the host ticks each still open after it, as built
// inside it. A procedure task's hand-in leaves its own box open for its close-out, and what it built with it waits for that tick (the land
// crate's `hand_in/own_tick.rs`'s `waiting`). They go after the host because a task built inside another is refused until its host is
// ticked. Where the host is a procedure task, their tick also asks the host's close-out row, which by then stands.
//
// A conversion's close-out task is ticked the same way, where the conversion is ticked by a close-out run elsewhere: its record is the
// conversion's, so nothing is left for a builder to do.
// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in

use super::refusal::Ask;
use crate::Reply;
use std::fmt::Write as _;

// `said`, the host's own tick as `ask` asked it (passed through untouched where it refused), with each open task its
// hand-ins carried ticked after it under its note: their words appended, the first refusal ending it with its words and exit 2.
pub(super) fn after(ask: &Ask, said: Reply) -> Reply {
    let (root, dir, host, note) = (ask.root, ask.dir, ask.task, ask.note);
    if said.code != 0 {
        return said;
    }
    let mut out = said;
    let with = karo_gate_plan::plan::carried(dir, host).into_iter();
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or_default();
    let own = karo_records::procedure::close_out::open_task(root, number, host);
    let closing = own.as_ref().and_then(|(home, own)| {
        let at = super::spec_dir(root, home)?; // the conversion's feature, or a successor's
        Some((at, own.clone(), true))
    });
    for (dir, task, closes) in with.map(|t| (dir.to_owned(), t, false)).chain(closing) {
        let text = karo_records::features::tasks::all_text(&dir).unwrap_or_default();
        if karo_records::features::tasks::archived(&text, &task) {
            continue;
        }
        let why = if closes {
            format!("{host} closed out, ticked after it: {note}")
        } else {
            format!("built in full by {host}'s hand-in (make builder-done ALSO=), ticked after it: {note}")
        };
        let mut own = Ask::with_env(root, &dir, &task, &why, ask.env);
        own.lookups = ask.lookups;
        let got = super::tick(&own, false, false);
        out.stdout.push_str(&got.stdout);
        out.stderr.push_str(&got.stderr);
        if got.code != 0 {
            let _ = writeln!(
                out.stderr,
                "tick: {host} stands ticked; {task}, built by its hand-in, was refused - answer it, then make tick T={task}"
            );
            out.code = got.code;
            return out;
        }
    }
    out
}
