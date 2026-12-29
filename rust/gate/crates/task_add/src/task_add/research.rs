// WHAT RESEARCH A TASK'S OWN WORK DOES (`TASK_RESEARCH`, `make task-add RESEARCH=`), written as the task's `research:` field. The project
// whose task it is says which words the field takes, what a filing that gives none is told, and with which boxes the task is filed: the
// program `filed` of its list (`karo_gate_task_base::project`) is told `{"words", "asked"}` and answers `{"field", "boxes"}`, or the
// refusal. A project that lists none has the words kept as they are given, and no field where there are none. A close-out's fix round, a
// note under another task and a tool's own filing are asked nothing: theirs search nothing.
//
// PROCESS: RESEARCH_WAITS_ON_SWITCH.asked_at_filing

use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_task_base::project::told;
use karo_text::py_text::strip;
use serde_json::json;

use super::own_file::refusal;
use crate::raised;
use crate::tick::Env;

// The word that the flag of an older make line stands for.
const FLAGGED: &str = "physical";

// A filing's `research:` field, "" for none, and the box lines its text opens with.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Filed {
    pub(super) field: String,
    pub(super) boxes: String,
}

// What a filing in the project of `root` gets: of `RESEARCH=`'s words, [`FLAGGED`] with them where its flag is given (`physical`). It is
// `asked` for words where the filing is (`need`) and its text's header does not give the field (`own`).
pub(super) fn asked(
    root: &Path,
    (env, need): (Env, bool),
    (own, physical): (bool, bool),
) -> Result<Filed, Reply> {
    let var = |name: &str| strip(&env(name).unwrap_or_default()).to_owned();
    let mut words = var("TASK_RESEARCH");
    if physical && !words.contains(FLAGGED) {
        words = format!("{words} {FLAGGED}").trim_start().to_owned();
    }
    let none = |v: &&str| var(v).is_empty();
    let asked = need
        && !own
        && ["TASK_CLOSE_OUT", "TASK_FOLD_INTO"]
            .iter()
            .all(|v| none(&v));
    let input = json!({"words": words, "asked": asked});
    let broken = |why: &str| raised("task-add", String::new(), "", why);
    match told(root, "filed", &input).map_err(|why| broken(&why))? {
        None => Ok(Filed {
            field: words,
            boxes: String::new(),
        }),
        Some(Err(why)) => Err(refusal(why.trim_end())),
        Some(Ok(said)) => match (said["field"].as_str(), said["boxes"].as_str()) {
            (Some(field), Some(boxes)) => Ok(Filed {
                field: field.to_owned(),
                boxes: boxes.to_owned(),
            }),
            _ => Err(broken(&format!("the project's `filed` answered {said}"))),
        },
    }
}
