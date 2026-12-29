// PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit, BUILDER_SCHEDULING_POLICY.ruled_priority_given_unasked
// THE RANK IS ASKED AT FILING. The scheduling policy (`karo_queue::builder_queue::policy`) ranks a task by the class marks of its line, so
// a speed-up or an urgent fix filed without its mark waits as plain work until someone notices. So `make task-add` asks for the mark
// where the kind says the task is one of these, and refuses, nothing written, where the filing does not answer:
//
// - KIND=speed/... says whether it is `[blocking]` (BLOCKING=1) or not (BLOCKING=0). It is performance work by its kind, so its box is
//   tagged `[perf]`, and the benefit step after this one asks for its `BENEFIT=`.
// - A fix, KIND=local/..., says whether it is `[blocking]` (BLOCKING=1), `[perf]` (PERF=1) or neither
//   (BLOCKING=0). A `[bugfix]` box is not asked: its severity says it (`severity.rs`).
//
// Any filing that gives PERF=1 is tagged `[perf]` too ([`tagged`]).
//
// Not asked: a filing that is not `make task-add`'s own (`need` false, as the tier review's carry is); a note under another box
// (`FOLD_INTO=`); a close-out's fix round (`CLOSE_OUT=`); a box already marked `[blocking]` or `[detection]`; a fix that is `[perf]`.

use karo_gate_core::change_kind::of;
use karo_queue::builder_queue::perf::performance;
use karo_queue::builder_queue::policy::{blocking, bugfix, detection};
use karo_text::py_text::strip;

use crate::tick::Env;
use crate::{reply, Reply};

// The tag a speed filing is written with.
const PERF: &str = "[perf]";

// `title` with the class mark its kind implies, or the refusal; `perf` where PERF=1 was given.
pub(super) fn asked(title: &str, perf: bool, env: Env, need: bool) -> Result<String, Reply> {
    let given = |name: &str| strip(&env(name).unwrap_or_default()).to_owned();
    let elsewhere = ["TASK_FOLD_INTO", "TASK_CLOSE_OUT"]
        .iter()
        .any(|name| !given(name).is_empty());
    let answered =
        [blocking, detection, bugfix].iter().any(|is| is(title)) || given("TASK_BLOCKING") == "0";
    let perf = perf || performance("", title, "");
    let kind = of(title).and_then(Result::ok).map(|t| t.kind.word);
    let speed = kind == Some("speed");
    let fix = kind == Some("local");
    if !need || elsewhere || !(speed || fix) {
        return Ok(title.to_owned());
    }
    if !answered && (speed || !perf) {
        return Err(reply(String::new(), "task-add: refused, nothing written - a speed or fix filing says where the scheduling policy ranks it (501 T23, the GM 2026-12-21): BLOCKING=1 where it stops or cripples the pipeline for all work (main or develop frozen, dispatch stopped, builders lost), ranked ahead of even the GM's named first; else BLOCKING=0, and a fix that lasts as throughput PERF=1 with BENEFIT=\"<n> min/day, <source>\" (a speed filing is [perf] by its kind)\n".to_owned(), 2));
    }
    Ok(stand_in(title))
}

// `title` tagged as performance work where its kind is speed: what the steps after this one read, whether or not it said its rank.
pub(super) fn stand_in(title: &str) -> String {
    let kind = of(title).and_then(Result::ok).map(|t| t.kind.word);
    if kind == Some("speed") {
        tagged(title)
    } else {
        title.to_owned()
    }
}

// `title` with the tag that marks it performance work; one that has it stays as it is. The tag is the one mark that a filing leaves.
pub(super) fn tagged(title: &str) -> String {
    if performance("", title, "") {
        title.to_owned()
    } else {
        format!("{PERF} {title}")
    }
}
