// A filing put off through `make owe`: a filing - `make task-add`, `make file-staged`, `make tick` - waits on no check, gate or
// landing under way, since it goes onto `staging` beside them, so an owe whose WHAT or NOTE names one is refused with the command
// to run now.
//
// It is known by its command: a filing said in words alone (`file it`) is not read, since most such words in the owed list name a
// step that truly waits. A name that is the subject of something else (`make task-add's id`) is none. A tick whose WHEN= is a
// condition (`landed:`) is let through: it is of work that has not landed, the one filing that has an event to wait for. One
// whose WHEN= says a landing in words passes this rule too, and `make owe` then refuses it with the condition to write. The
// escape is `FILING_WAITS_OK="<reason>"` on the make call, two words or more, recorded.

use karo_text::regex::Lazy;

use super::{landing, record};
use crate::guards::escalation_hooks::re;
use karo_base::escape::enough;

const TOKEN: &str = "FILING_WAITS_OK";
const TICK: &str = "tick";

// A filing's make call: its options, its target, then the variables that follow, quoted or bare.
static FILING: Lazy = Lazy::new(
    |t| t.contains("make"),
    || {
        re(concat!(
            r"\bmake(?:\s+-C\s+\S+|\s+-\S+)*\s+(task-add|file-staged|tick)\b(?!['\u{2019}-])",
            r#"((?:\s+[A-Z][A-Z_]*=(?:"[^"]*"|'[^']*'|[^\s;,()"']+))*)"#
        ))
    },
);

// Each filing `text` names: its target, and its command as it would be run in the session's tree.
fn filings(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for c in FILING.captures_iter(text).map_while(Result::ok) {
        let group = |i: usize| c.get(i).map_or("", |m| m.as_str());
        let found = (
            group(1).to_owned(),
            format!("make {}{}", group(1), group(2)),
        );
        if !out.contains(&found) {
            out.push(found);
        }
    }
    out
}

// The refusal of an owe of `text` at `when`, its escape's reason `why`; none where it puts no filing off or is escaped.
// PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
pub(super) fn refused(text: &str, when: &str, why: &str) -> Option<String> {
    let mut found = filings(text);
    if karo_lane_facts::wait_cond::parse(when).is_some() || landing::worded(when).is_some() {
        found.retain(|(target, _)| target != TICK);
    }
    if found.is_empty() {
        return None;
    }
    if enough(why) {
        // ESCAPE RECORDED HERE: FILING_WAITS_OK
        record("owed", "escaped", why, TOKEN);
        return None;
    }
    record("owed", "blocked", text, "filing-put-off");
    let run: Vec<String> = found.iter().map(|(_, c)| format!("  {c}")).collect();
    let tick = if found.iter().any(|(target, _)| target == TICK) {
        "\nA tick of work not landed yet: WHEN=\"landed:<F> T<n>\"."
    } else {
        ""
    };
    Some(format!(
        "make owe: a filing waits on nothing, a running check, gate or landing included. Run it now:\n{}\nthen owe what is left, if anything.{tick}\nIt truly waits? The same make owe with {TOKEN}=\"<on what: 2+ words, 8+ characters>\".",
        run.join("\n")
    ))
}

#[cfg(test)]
mod tests;
