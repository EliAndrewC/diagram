// PROCESS: LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.mention_passes
//
// `claims-file-hooks`: THE RESEARCH CLAIMS SHEET IS CLAIMED AND ASKED THROUGH `make research-claim` AND `make research-claims`, NEVER OPENED
// BY HAND, since a file that can grow large is edited by a tool wherever a process asks for the edit. A read, an edit, or a Bash command
// that opens the file is refused, whatever program it runs; one that only names it is not (`touch`). There is no
// escape, and none is needed: the tool reads every old line and releases any claim.

use fancy_regex::Regex;

use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};

// The guard.
pub const GUARD: Guard = Guard {
    name: "claims-file-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Read|Edit|Write|NotebookEdit",
    decide,
};

mod touch;

const SHEET: &str = "RESEARCH-CLAIMS";

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The tool that would touch the sheet, or None.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused
pub(crate) fn hit(event: &Event) -> Option<String> {
    let tool = event.tool();
    let input = event.input.get("tool_input")?;
    if ["Read", "Edit", "Write", "MultiEdit", "NotebookEdit"].contains(&tool) {
        let touches = field(input, "file_path").contains(SHEET)
            || field(input, "notebook_path").contains(SHEET);
        return touches.then(|| tool.to_owned());
    }
    let cmd = field(input, "command");
    (tool == "Bash" && touch::touches(cmd)).then(|| "Bash".to_owned())
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    if !event.input.to_string().contains(SHEET) {
        return Vec::new();
    }
    let Some(tool) = hit(event) else {
        return Vec::new();
    };
    log::fire(
        "claims-file",
        "blocked",
        &tool,
        "hand-edit-of-claims-sheet",
        &event.input,
        session,
    );
    vec![Answer::Refuse(format!(
        "\n\u{1b}[1mBLOCKED: the research claims sheet is not opened by hand ({tool}).\u{1b}[0m\n\n\
Ask and claim through the tool - it prints only the claims on your questions, and records under a lock:\n  \
make research-claims Q=\"0060 0246\"                        who holds these questions now\n  \
make research-claim Q=\"0060 0246\" FEATURE=<n>             claim them (refused if another session holds one)\n  \
make research-claim Q=\"0060 0246\" FEATURE=<n> STATUS=done  release them when the work is done\n  \
make research-claim Q=0060 FEATURE=<n> RELEASE=<owner> WHY=\"<why it is stale>\"   free a stale claim\n  \
make research-claims-move TO=<dir> THEN=\"<switch>\"    move the sheet, under its lock\n"
    ))]
}

#[cfg(test)]
mod tests;
