// THE KIND TAG (477 T343, `l7r_gate_core::change_kind`): `KIND=<kind>/<domain>` (`TASK_KIND`) written on the line as `[kind:
// <kind>/<domain>]` after its leading tags, the mark `make pre-review-figures` counts a change's follow-ups by. Asked of every
// filing by `make task-add` (the GM 2026-12-10: "every task carries a kind tag set at filing"), refused with the form where it is
// missing; a note under another box (`FOLD_INTO=`) has no line of its own and is asked none, nor is the tier review's carry
// (`cli_wrote`), whose finding names the change it came from and rolls up to that change's kind. A form naming no kind, or one
// given beside a title carrying its own tag, refused with nothing written.

use l7r_gate_core::change_kind::{of, parse, tagged, FORM, OPEN};
use l7r_shared::py_text::strip;

use crate::tick::Env;
use crate::{reply, Reply};

// `title` with its kind tag: `need` where the filing must carry one (`make task-add`'s own entry).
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
        return match of(title) {
            Some(Err(why)) => refuse(format!("the title's kind tag: {why}")),
            None if need && !folded => refuse(format!("a task carries the kind of change it makes, which make pre-review-figures counts the follow-ups it shakes out by (477 T343, the GM 2026-12-10): give {FORM}")),
            _ => Ok(title.to_owned()),
        };
    }
    if title.contains(OPEN) {
        return refuse(format!(
            "KIND= given, and the title carries its own {OPEN}...]: give one"
        ));
    }
    match parse(&given) {
        Ok(tag) => Ok(tagged(title, &tag)),
        Err(why) => refuse(format!("KIND={why}")),
    }
}
