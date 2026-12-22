// A TASK BUILT IN FULL UNDER ANOTHER TASK'S HAND-IN (468 T161): `make builder-done ALSO=<Tnn ...>`. WHY: 470 T122's builder
// (7e34483491, handed in 2026-12-05 ~04:12Z) reopened and built 470 T115 in full, but the hand-in took only the held task, so
// T115's box stood open with nothing naming it handed in, and `make builder-next` and the pool-idle Stop offered it on every turn
// until T122 landed - a `SCHED_OK` each time. ALSO names each such task:
//
// 1. in the commit's message, a `Built here: T<n> - <what>` line ([`into_msg`]) - 451 T307's form, the one the ranking already
//    reads off a hand-in's message (`l7r_queue::builder_queue::policy::on_main::inside`), so a hand-in on `staging`, `develop` or
//    `origin/main` passes the task over as handed in, owed its landing or its tick;
// 2. a done ref of its own on the hand-in's commit and the `done` line's `also` list (`Found::kept`), so the ranking's done refs
//    (`Reads::refs`) pass it over before its carry too, at a hand-in base off `staging`; and the lane's hand-in line names it.
//
// Its box is ticked by the hand-in, in the one commit, as the held tasks' are (486 T05, the land crate's `hand_in/own_tick.rs`).
//
// A TASK THE PLAN SECTION NAMES IS ONE TOO (494 T79): at review-tier `builder` the builder writes `Built here: T<n> - <what>` in its own
// section and no `ALSO=`, so the hand-in adds each such task here itself ([`Found::builds`], asked by `hand_in/section_built.rs`).

use l7r_queue::builder_queue::policy::on_main;

use super::Found;

// What the `Built here:` line says was built.
pub const BUILT: &str = "built in full by this hand-in (make builder-done ALSO=)";

// `msg` with a `Built here: <task> - ` [`BUILT`] line for each task of `also` (words split on commas and spaces) that `msg` does
// not already name so, put after the subject and before the body (the Decisions list stays the body's own).
//
// # Errors
// A word of `also` that is no task id (`T` and digits, a late note's one lowercase letter after them allowed), or no other
// feature's (`481:T22`).
pub fn into_msg(msg: &str, also: &str) -> Result<String, String> {
    let named = written(msg);
    let mut lines = Vec::new();
    for word in crate::builder_tree::task_list(also) {
        // 477 T161: a late note's lettered box (`T07a`) is a task id too, and (review f373 of lane-300) another feature's task
        // `481:T22`, written so, as a fix-up spanning features names it - each read by the queue's one reading, the whole word
        let id = on_main::task_at(&word).map(|(f, t)| on_main::written(f.as_deref(), &t));
        if id.as_deref() != Some(word.as_str()) {
            return Err(format!("builder-done: refused - ALSO names {word:?}, no task id: ALSO=\"T<n> [<feature>:T<n> ...]\", each a task this hand-in built in full\n"));
        }
        let line = format!("Built here: {word} - {BUILT}");
        if !named.contains(&word) && !lines.contains(&line) {
            lines.push(line);
        }
    }
    if lines.is_empty() {
        return Ok(msg.to_owned());
    }
    let msg = msg.trim();
    let (subject, body) = msg.split_once('\n').unwrap_or((msg, ""));
    Ok(format!("{subject}\n\n{}", above(&lines, body)))
}

// `lines` put before `body`, a blank line between where it holds any.
fn above(lines: &[String], body: &str) -> String {
    let (lines, body) = (lines.join("\n"), body.trim());
    if body.is_empty() {
        lines
    } else {
        format!("{lines}\n\n{body}")
    }
}

impl Found {
    // Each of `named` - a task and the task whose plan section says it was built there, both as a message writes them - built by this
    // hand-in as `ALSO=` says: its `Built here:` line in the commit's message, its done ref, its place on the `done` line. One the
    // message or the hold names already is left as it is. The line says no word of the section's own, which a reader of the message
    // could take for the hand-in's (`filed as T<n>`, `hand_in/completes.rs`).
    pub fn builds(&mut self, named: &[(String, String)]) {
        self.built(named, &|host| format!("as {host}'s plan section says"));
    }

    // [`Found::builds`] of each conversion and the close-out task of this hand-in that closes it (500 T62).
    pub fn closes(&mut self, named: &[(String, String)]) {
        self.built(named, &|host| format!("its close-out is {host}"));
    }

    fn built(&mut self, named: &[(String, String)], why: &dyn Fn(&str) -> String) {
        let mut lines = Vec::new();
        for (task, host) in named {
            let said = self.also.contains(task) || self.held.contains(task);
            if !said {
                lines.push(format!("Built here: {task} - {}", why(host)));
                self.also.push(task.clone());
            }
        }
        if !lines.is_empty() {
            self.body = above(&lines, &self.body);
        }
    }
}

// The tasks `message` names built here ([`on_main::built_here`]), each as it is written (`T22`, `481:T22`).
fn written(message: &str) -> Vec<String> {
    on_main::built_here(message)
        .into_iter()
        .map(|(f, t)| on_main::written(f.as_deref(), &t))
        .collect()
}

// The tasks `body` names built here ([`written`]), less `held` and each named once, in the body's order.
pub fn of(body: &str, held: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in written(body) {
        if !held.contains(&t) && !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

#[cfg(test)]
mod tests;
