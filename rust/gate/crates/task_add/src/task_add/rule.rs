// WHICH PROCESS RULE A TASK SERVES, CHANGES OR ADDS, asked as it is filed (`RULE=`, the field `rule` of its file; its form:
// `l7r_gate_plan::plan::rule`). A change to our process that names its rule can be read beside the attempts before it
// (`make rule-history`), and three tasks on one rule in a week did not ask why the one before was not enough.
//
// A rule on no card is refused, and so is a tooling task that names none and does not say why; a program's filing, which has nobody to ask, is
// written `unsettled`, with a kind or without; its builder settles that one at the start, and is asked for no other (529 T12). Map work
// is asked nothing, and may name one.
//
// The SECTION= file's own header may give the field in place of `RULE=`, and is held to the same.

use std::path::Path;

use l7r_gate_core::change_kind;
use l7r_gate_plan::plan::rule::{read, unknown, FORM, UNSETTLED};

use super::{one_line, speed_up};
use crate::tick::Env;

// The environment's name of `RULE=`.
const VAR: &str = "TASK_RULE";

// What the filing of `line` says of its rule, the field's value, "" for none to write; `drafted` is the field in the SECTION= file's header, and `need` is whether `make task-add` itself files.
//
// # Errors
// Why it is refused: words that name no rule, a rule on no card, both `RULE=` and the header's, or tooling work with neither.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_named_at_filing, PROCESS_CHANGE_NAMES_ITS_RULE.rule_on_a_card, PROCESS_CHANGE_NAMES_ITS_RULE.unnamed_refused
pub(super) fn asked(
    root: &Path,
    line: &str,
    drafted: Option<&str>,
    (env, need): (Env, bool),
) -> Result<String, String> {
    let given = env(VAR).unwrap_or_default();
    let given = one_line(given.trim()).into_owned();
    if !given.is_empty() && drafted.is_some() {
        return Err(
            "RULE= given, and the SECTION= file's header has its own `rule`: give one".to_owned(),
        );
    }
    let value = drafted.unwrap_or(&given);
    if !value.is_empty() {
        let said = read(value).map_err(|why| format!("RULE=: {why}"))?;
        if let Some(why) = unknown(root, &said) {
            return Err(format!("RULE=: {why}"));
        }
        return Ok(given);
    }
    let tag = change_kind::of(line).and_then(Result::ok);
    if tag.as_ref().is_some_and(|t| t.domain != "tooling") {
        return Ok(String::new());
    }
    if !need || speed_up::by_program(env) {
        return Ok(UNSETTLED.to_owned());
    }
    // a session is refused a line with no kind elsewhere; one that passes is no known tooling work
    if tag.is_none() {
        return Ok(String::new());
    }
    Err(format!("a tooling task names the process rule it bears on, or why none does. RULE= takes {FORM}. The files it will change cite their rules on `PROCESS:` lines; make rule-history RULE=<IDENT>.<rule> prints what was tried before; a new rule's place: docs/process/placement-checklist.md"))
}
