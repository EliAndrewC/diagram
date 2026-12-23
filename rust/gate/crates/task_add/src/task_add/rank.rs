// PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit
// THE RANK ASKED AT FILING (501 T23; the GM 2026-12-21, 501 request.md 'the default order of the builders' work': after his named
// first, "catastrophic bug fixes that are just kind of blocking our ability to do anything", ahead even of it, then "things that we
// expect to have a significant permanent positive effect on our throughput"): a filing's class marks are what the scheduling policy
// ranks it by (`l7r_queue::builder_queue::policy`), so `make task-add` asks them where the kind says the box is one of these.
//
// - KIND=speed/... (the same outcome, faster) answers whether it is `[blocking]` (BLOCKING=1) or not (BLOCKING=0), and is performance
//   work by its kind: its box is tagged `[perf]`, and the benefit step after this one asks its `BENEFIT=`. WHY: 501 T09, T15 and T16
//   were filed speed/ with no `[perf]` and ranked as plain work until the session tagged them by hand at 16:45Z, and T15 and T16 were
//   the faults the GM ranked ahead of his named first (the plan review, 2026-12-21: a speed filing's blocking is never silent).
// - a fix - KIND=local/... ("a local fix") or a `[bugfix]` box (BUGFIX=1) - answers whether it is `[blocking]` (BLOCKING=1), `[perf]`
//   (PERF=1, its BENEFIT= asked next) or neither (BLOCKING=0).
// Either is refused with nothing written where it says none.
//
// Asked nothing: a filing past `make task-add`'s own entry (the lane's carry, `need` false), a note under another box (`FOLD_INTO=`), a
// close-out's fix round (`CLOSE_OUT=`), a box already marked `[blocking]` or `[detection]`; a fix marked `[perf]` or PERF=1.

use l7r_base::py_text::strip;
use l7r_gate_core::change_kind::of;
use l7r_queue::builder_queue::perf::performance;
use l7r_queue::builder_queue::policy::{blocking, bugfix, detection};

use crate::tick::Env;
use crate::{reply, Reply};

// The tag a speed filing is written with.
const PERF: &str = "[perf]";

// `title` with the class mark its kind implies, or the refusal of a speed or fix filing that answers no rank; `perf` where PERF=1 was
// given, `need` where `make task-add` itself files.
pub(super) fn asked(title: &str, perf: bool, env: Env, need: bool) -> Result<String, Reply> {
    let given = |name: &str| strip(&env(name).unwrap_or_default()).to_owned();
    let elsewhere = ["TASK_FOLD_INTO", "TASK_CLOSE_OUT"]
        .iter()
        .any(|name| !given(name).is_empty());
    let answered = blocking(title) || detection(title) || given("TASK_BLOCKING") == "0";
    let perf = perf || performance("", title, "");
    let kind = of(title).and_then(Result::ok).map(|t| t.kind.word);
    let speed = kind == Some("speed");
    let fix = kind == Some("local") || bugfix(title);
    if !need || elsewhere || !(speed || fix) {
        return Ok(title.to_owned());
    }
    if !answered && (speed || !perf) {
        return Err(reply(String::new(), "task-add: refused, nothing written - a speed or fix filing says where the scheduling policy ranks it (501 T23, the GM 2026-12-21): BLOCKING=1 where it stops or cripples the pipeline for all work (main or develop frozen, dispatch stopped, builders lost), ranked ahead of even the GM's named first; else BLOCKING=0, and a fix that lasts as throughput PERF=1 with BENEFIT=\"<n> min/day, <source>\" (a speed filing is [perf] by its kind)\n".to_owned(), 2));
    }
    Ok(if speed && !perf {
        format!("{PERF} {title}")
    } else {
        title.to_owned()
    })
}
