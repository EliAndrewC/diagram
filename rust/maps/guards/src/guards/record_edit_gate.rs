// The record-edit guard's prefilter: whether a call can concern the guard at all, answered without starting a process. While no
// plan review holds text, only Bash commands naming `apply-edits` or running `make done` concern it, and only edits of a record page, a
// pop-up or the glossary. While one does, every Bash command and an edit of a `plan.md` concern it too. `record_edit_hooks` judges those.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use karo_base::state::field;
use karo_check_rounds::checks;
use karo_hooks::protocol::Event;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The files a running check may freeze (`checks::rounds::subject_of_path` names their subject) and the gate's `record edit-route` re-aims.
static RECORD_FILE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:^|/)research/.*\.html$|interactive/assets/modals/.*\.md$|interactive/assets/glossary\.json$",
    )
});

// While a plan review holds text, the file an Edit could change it through.
static PLAN_FILE: LazyLock<Regex> = LazyLock::new(|| {
    re(&[
        r"(?:^|/)",
        karo_records::features::spec_dir::PATTERN,
        r"[^/]+/plan\.md$",
    ]
    .concat())
});

fn found(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// Whether a plan review holds text now: `plan_holds` non-empty (a snapshot's copy of the key is escaped, so it does not match); with no
// repository there is no state, so no hold. The file is streamed to its key, not read whole, because this runs on every Bash call.
fn holding(from: &Path) -> bool {
    checks::state_path(&from.to_string_lossy())
        .is_some_and(|p| checks::scan::holds(&checks::store::holds_path(&p)))
}

// `pretool-bash` or `pretool`, or None for a call that cannot concern the guard.
pub(crate) fn mode_for(event: &Event, from: &Path) -> Option<&'static str> {
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    if event.tool() == "Bash" {
        let cmd = field(input, "command");
        return (holding(from)
            || cmd.contains("apply-edits")
            // the gate as `checks::handle` reads it, through the one make detector: the arbiter's holds refuse it
            || (cmd.contains("done") && karo_base::make::invoked(cmd).iter().any(|t| t == "done")))
        .then_some("pretool-bash");
    }
    let file = field(input, "file_path");
    (found(&RECORD_FILE, file) || (found(&PLAN_FILE, file) && holding(from))).then_some("pretool")
}

#[cfg(test)]
mod tests;
