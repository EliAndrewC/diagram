// PROCESS: TASK_IS_ITS_OWN_FILE.severity_said, BUILDER_SCHEDULING_POLICY.status_line_bug_next, BUILDER_SCHEDULING_POLICY.perf_by_benefit
// A BUG'S TASK SAYS HOW BAD IT IS, in the value of `BUGFIX=` and so with no field more to fill in (the words: `karo_lane::class_tags::severity`).
// What brought the bug in, named there, is written as `REGRESSES=` writes it, by which a bug is counted against its landing. A showstopper
// is `[blocking]` with nothing else said, and no other bug is asked `BLOCKING=`.
//
// A bug of the status line (`karo_lane::class_tags::status_line`) is filed as critical, whatever lesser word was given, and the filer is told.
//
// Not asked: a filing that is not `make task-add`'s own (`need` false), a note under another task and a close-out's fix round. A word given
// there is held to the same form.

use karo_gate_core::regresses;
use karo_lane::class_tags::severity::{read, Severity, FIELD, PLACE};
use karo_lane::class_tags::status_line;
use karo_queue::builder_queue::policy::{blocking, bugfix, BLOCKING_TAG, BUGFIX_TAG};
use karo_text::py_text::strip;

use super::asks::Asks;
use super::own_file::refusal;
use crate::tick::Env;

// `title` with what `BUGFIX=` says written on it, and what the filer is told of it; a refusal is kept in `asks`.
pub(super) fn written(title: &str, asks: &mut Asks) -> (String, String) {
    let (env, need) = asks.who();
    let given = |name: &str| strip(&env(name).unwrap_or_default()).to_owned();
    let said = given("TASK_BUGFIX");
    let elsewhere = ["TASK_FOLD_INTO", "TASK_CLOSE_OUT"]
        .iter()
        .any(|name| !given(name).is_empty());
    if !bugfix(title) || (said.is_empty() && (!need || elsewhere)) {
        return (title.to_owned(), String::new());
    }
    if read(&said).is_err() {
        asks.part("BUGFIX", PLACE.to_owned());
    }
    let marked = marked(title, &said, env).map_err(|why| refusal(&why));
    asks.or(marked, &[], || (title.to_owned(), String::new()))
}

fn marked(title: &str, given: &str, env: Env) -> Result<(String, String), String> {
    let mut said = read(given)?;
    let files = env("TASK_FILES").unwrap_or_default();
    let line = [title, &files]
        .iter()
        .any(|words| status_line::about(words));
    let raised = line && ![Severity::Showstopper, Severity::Critical].contains(&said.severity);
    let mut note = String::new();
    if raised {
        note = format!("task-add: a bug of the status line is filed as critical, not {}: it ranks right after the showstoppers (BUILDER_SCHEDULING_POLICY.status_line_bug_next)\n", said.value);
        let day = said.value.split_whitespace().nth(1);
        said.value = day.map_or_else(|| "critical".to_owned(), |day| format!("critical {day}"));
    }
    // the first place that holds the tag is among the leading ones, since `title` is a bugfix by them
    let tags = format!("{BUGFIX_TAG} [{FIELD}: {}]", said.value);
    let mut out = title.replacen(BUGFIX_TAG, &tags, 1);
    if let Some(cause) = said.cause {
        if title.contains(regresses::OPEN) {
            return Err(
                "BUGFIX= names what brought the bug in, and so does the title: give one".to_owned(),
            );
        }
        let cause =
            regresses::parse(&cause).map_err(|why| format!("BUGFIX=, after `by`: {why}"))?;
        out = regresses::tagged(&out, &cause);
    }
    if said.severity == Severity::Showstopper && !blocking(&out) {
        if env("TASK_BLOCKING").is_some_and(|b| strip(&b) == "0") {
            return Err("BUGFIX=showstopper says that everyone is stopped, and BLOCKING=0 that nobody is: leave BLOCKING= out, or give another severity".to_owned());
        }
        out = format!("{BLOCKING_TAG} {out}");
    }
    Ok((out, note))
}
