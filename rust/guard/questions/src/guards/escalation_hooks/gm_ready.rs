// A task held for the GM whose waits have landed is named to him, once: nothing else tells him that a task has become his. The
// session's Stop reads the tasks ready for him (`karo_queue::builder_queue::readings::ready_for_gm`: an open GM question their one
// hold left, their own `(waits: ...)` landed) and refuses the turn once for each one not yet told, naming it, its question and
// the command that records his answer. A task the final message names (`495 T43`) is told by it. That it was told is kept in the
// escalation state until the task leaves the list - `make gm-answered` or its question's hold cleared - so it is said once, not
// at every Stop.
//
// THE COORDINATOR'S TREE IS READ, wherever the shell stands: a shell in the main checkout stands at the last promotion, on 2026-12-24 at a `main` days behind, where a question
// he has answered is open still. On 2026-12-24 the Stop said 495 T43 to him 16 times, two days after he had signed it off, and each Stop
// from the other tree cleared the mark that it had been said.

use std::path::Path;

use super::{get, read_state, refuse_stop, write_fields};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_queue::builder_queue::readings::{ready_for_gm, Ready};
use karo_text::layout::{Layout, Shape};

// The escalation state's field: the ready tasks already told, one `<feature> <id> <question>` a line.
const TOLD: &str = "gm_ready_told";

fn key(r: &Ready) -> String {
    format!("{} {} {}", r.feature, r.id, r.question)
}

// Does `said` name `<feature> <id>` as written (`495 T43`), not a longer id (`495 T430`)?
fn named(said: &str, r: &Ready) -> bool {
    let id = format!("{} {}", r.feature, r.id);
    said.match_indices(&id).any(|(at, _)| {
        let before = said[..at].chars().next_back();
        let after = said[at + id.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_alphanumeric())
            && !after.is_some_and(|c| c.is_ascii_alphanumeric())
    })
}

// One ready task as the refusal lists it.
fn line(r: &Ready) -> String {
    format!(
        "  {} {} ({}): {}\n    his answer recorded: make gm-answered ID={} WORDS=\"<his words>\" WHERE={}",
        r.feature, r.id, r.question, r.words, r.question, task(r)
    )
}

// The task as `WHERE=` takes it: `S1530`, or `F495.T43`.
fn task(r: &Ready) -> String {
    if r.id.starts_with('S') {
        return r.id.clone();
    }
    format!("F{}.{}", r.feature, r.id)
}

// The Stop's reading: refused once, naming the ready tasks neither told before nor named by the final message. A list that cannot be
// read says nothing (the queue's own reads name it).
// PROCESS: GM_REVIEW_AFTER_LANDING.ready_task_named
pub(super) fn stop(event: &Event, session: &Session, clone: &Path) -> Vec<Answer> {
    let tree = Layout::of(clone)
        .filter(|l| l.shape() == Shape::Layout)
        .map_or_else(|| clone.to_path_buf(), |l| l.coordinator());
    let ready = ready_for_gm(&tree).unwrap_or_default();
    let state = read_state(clone);
    let told = get(&state, TOLD);
    let told: Vec<&str> = told.lines().collect();
    let said = field(&event.input, "last_assistant_message");
    let untold: Vec<String> = ready
        .iter()
        .filter(|r| !told.contains(&key(r).as_str()) && !named(said, r))
        .map(line)
        .collect();
    let now: Vec<String> = ready.iter().map(key).collect();
    if now.join("\n") != told.join("\n") {
        write_fields(clone, &[(TOLD, now.join("\n"))]);
    }
    if untold.is_empty() {
        return Vec::new();
    }
    refuse_stop(event, session, "gm-ready", format!("READY FOR THE GM: these tasks' waits have landed and only his answer holds them:\n{}\nTell him in your final message that each is his now, by its id.", untold.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::{named, Ready};

    // A ready task is named by its feature and id whole: not inside a longer id, before or after.
    // Asserts GM_REVIEW_AFTER_LANDING.ready_task_named.
    #[test]
    fn a_ready_task_is_named_by_its_whole_id() {
        let r = Ready {
            feature: "495".to_owned(),
            id: "T43".to_owned(),
            question: "495#0".to_owned(),
            words: "which road?".to_owned(),
        };
        assert!(named("495 T43 is ready", &r));
        assert!(named("your review (495 T43) waits", &r));
        assert!(!named("1495 T43 is ready", &r));
        assert!(!named("the task 495 T430", &r));
    }
}
