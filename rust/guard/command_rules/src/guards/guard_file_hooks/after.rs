// The guard files that a script, or a write whose files the command does not name, left changed (`l7r_hooks::after_script`): one with
// no reason in the command and no permit is told.

use std::path::Path;

use serde_json::Value;

use super::{budget, held, permit_reason, project_makefile, real_path, TOKEN};
use l7r_base::escape::{enough, reasons_used};
use l7r_base::make::invoked;
use l7r_base::state::field;
use l7r_hooks::after_script::{trees, unread, Look};
use l7r_hooks::protocol::{Answer, Event};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_paths::guard_files::places;

fn look() -> Look<'static> {
    Look {
        name: "guard-file",
        places: places(),
        token: Some(TOKEN),
    }
}

// PROCESS: NONE - how much a message shows, no process decision lies behind it.
// How many files a message names: a GUESS, enough for any edit seen.
const SHOWN: usize = 5;

// The message: past `SHOWN` files the rest are counted, with the command that lists them, unless their own lines are the shorter.
fn text(trees: &[&str], files: &[String]) -> String {
    let lines =
        |files: &[String]| -> Vec<String> { files.iter().map(|f| format!("  {f}")).collect() };
    let (first, rest) = files.split_at(files.len().min(SHOWN));
    let places = places().join(" ");
    let mut pointer = vec![format!("  and {} more, among those of:", rest.len())];
    pointer.extend(
        trees
            .iter()
            .map(|t| format!("    git -C {t} status --short -uall -- {places}")),
    );
    let left = lines(rest);
    let shorter = left.join("\n").len() <= pointer.join("\n").len();
    let named = [lines(first), if shorter { left } else { pointer }].concat();
    format!(
        "GUARD FILES were changed by this command, with no reason given:\n\n{}\n\nFor each, put it back or state the reason now:  make guard-edit FILE=<the file> WHY=\"<reason: 2+ words, 8+ characters>\"\n\nNext time run that first, or end the command with  # GUARD_EDIT_OK: <reason>  (not for the Makefile or scripts/make/).",
        named.join("\n")
    )
}

// PROCESS: GUARD_EDIT_STATES_REASON.script_judged_after
// A Bash call: before it runs, the mark of one that starts a script or writes files it does not name; after it, the guard files changed
// since.
pub(super) fn judge(event: &Event, session: &Session, at: f64) -> Vec<Answer> {
    let null = Value::Null;
    let cmd = field(event.input.get("tool_input").unwrap_or(&null), "command");
    if event.name == "PreToolUse" {
        if !unread(cmd) {
            return Vec::new();
        }
        return look().before(event, &trees(cmd, Path::new(field(&event.input, "cwd"))));
    }
    let was = look().after(event);
    let reasons = reasons_used(cmd, TOKEN);
    let reasoned = reasons.iter().any(|why| enough(why));
    // the switches and the budgets have make targets of their own, which write them for a reason those targets ask
    let made = !invoked(cmd).is_empty();
    let files: Vec<String> = was
        .iter()
        .flat_map(|w| w.files.iter().cloned())
        .filter(|f| held(f))
        .filter(|f| !(reasoned && !project_makefile(&real_path(f))))
        .filter(|f| !(made && (budget(f) || l7r_text::settings_dir::is_file(f, "switches.toml"))))
        .filter(|f| permit_reason(f, at).is_empty())
        .collect();
    if files.is_empty() {
        return Vec::new();
    }
    let trees: Vec<&str> = was
        .iter()
        .map(|w| w.tree.as_str())
        .filter(|t| files.iter().any(|f| Path::new(f).starts_with(t)))
        .collect();
    let shown = files.join(" ");
    log::fire(
        "guard-file",
        "blocked",
        &shown,
        "script-write",
        &event.input,
        session,
    );
    vec![Answer::Refuse(text(&trees, &files))]
}

#[cfg(test)]
mod tests;
