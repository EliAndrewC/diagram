// THE KIND TAG: `KIND=<kind>/<domain>` (`TASK_KIND`), written on the line as `[kind: <kind>/<domain>]` after its leading tags. `make
// pre-review-figures` counts by it the follow-ups that each kind of change shakes out, and a line without it could not be counted, so
// `make task-add` asks it of every filing. Two are not asked: a note under another box (`FOLD_INTO=`), which has no line of its own, and
// the tier review's carry (`cli_wrote`), whose finding names the change it came from and counts under that change's kind.
// A message that prints a filing's line names `KIND=<kind>/<domain>` in it, a note's line excepted.

use karo_gate_core::change_kind::{of, parse, tagged, FORM, OPEN};
use karo_os::change_kind::carried;
use karo_text::py_text::strip;

use crate::tick::Env;
use crate::{reply, Reply};

// `title` with its kind tag, or the refusal, nothing written; `need` where the filing must carry one.
// PROCESS: BUILDER_PRE_REVIEW.kind_tagged
pub(super) fn written(title: &str, env: Env, need: bool) -> Result<String, Reply> {
    let refuse = |why: String| {
        Err(reply(
            String::new(),
            format!("task-add: refused, nothing written - {why}\n"),
            2,
        ))
    };
    let given = env("TASK_KIND")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    if given.is_empty() {
        let folded = env("TASK_FOLD_INTO").is_some_and(|w| !strip(&w).is_empty());
        return match of(title).filter(|_| carried(title)) {
            Some(Err(why)) => refuse(format!("the title's kind tag: {why}")),
            None if need && !folded => refuse(format!("a task carries the kind of change it makes, which make pre-review-figures counts the follow-ups it shakes out by (477 T343, the GM 2026-12-10): give {FORM}")),
            _ => Ok(title.to_owned()),
        };
    }
    if carried(title) {
        return refuse(format!(
            "KIND= given, and the title carries its own {OPEN}...]: give one"
        ));
    }
    match parse(&given) {
        Ok(tag) => Ok(tagged(title, &tag)),
        Err(why) => refuse(format!("KIND={why}")),
    }
}

// `title` as a `local` task's where its kind is not given, the kind that is asked the most, so that what a kind is asked is told with it.
pub(super) fn stand_in(title: &str) -> String {
    match parse("local/tooling") {
        Ok(tag) if !carried(title) => tagged(title, &tag),
        _ => title.to_owned(),
    }
}
