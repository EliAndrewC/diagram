//! THE PROCEDURE TAG (485 T02, plan D1; `l7r_shared::procedure`): `PROCEDURE=<name>` (`TASK_PROCEDURE`) written on the line as
//! `[procedure: <name>]` after its leading tags, its kind tag among them - the procedure the task's builder runs in place of the
//! default (`make builder-brief`, 485 T03). A name with a procedure file is accepted, as is one of US3's kinds with none yet (its task
//! runs the default); a name with neither, or one given beside a title carrying its own tag, refused with nothing written. A title's
//! own tag is held to the same names.

use l7r_shared::procedure::{find, of, tagged, OPEN};
use l7r_shared::py_text::strip;

use crate::tick::Env;
use crate::{reply, Reply};

/// `title` with its procedure tag, the names read under the tree `root`.
pub(super) fn written(title: &str, root: &std::path::Path, env: Env) -> Result<String, Reply> {
    let refuse = |why: String| {
        Err(reply(
            String::new(),
            format!("task-add: refused, nothing written - {why}\n"),
            2,
        ))
    };
    let given = env("TASK_PROCEDURE")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    if given.is_empty() {
        return match of(title).map(|t| t.and_then(|name| find(root, &name))) {
            Some(Err(why)) => refuse(format!("the title's procedure tag: {why}")),
            _ => Ok(title.to_owned()),
        };
    }
    if title.contains(OPEN) {
        return refuse(format!(
            "PROCEDURE= given, and the title carries its own {OPEN}...]: give one"
        ));
    }
    match find(root, &given) {
        Ok(_) => Ok(tagged(title, &given)),
        Err(why) => refuse(format!("PROCEDURE=: {why}")),
    }
}
