// The guard files that a script, or a write whose files the command does not name, left changed (`karo_hooks::after_script`): one with
// no reason in the command and no permit is told, and so is a Makefile left with a recipe comment that would run what it names.

use std::path::Path;

use fancy_regex::Regex;
use serde_json::Value;

use super::{
    budget, hazard_text, held, permit_reason, project_makefile, re, real_path, recipe_hazards,
    shown, TOKEN,
};
use karo_base::escape::{enough, reasons_used};
use karo_base::make::invoked;
use karo_base::state::field;
use karo_hooks::after_script::{trees, unread, Look};
use karo_hooks::protocol::{Answer, Event};
use karo_os::log;
use karo_os::session::Session;
use karo_paths::guard_files::places;
use karo_text::makefile::top_of;
use karo_text::regex::Lazy;

// A Makefile, or a piece of the root one, that a redirect or a file tool writes by name: `unread` passes it, since its file is named, but what
// its recipe comments would run is read from the file alone.
static WRITES_A_MAKEFILE: Lazy = Lazy::new(names_a_makefile, || -> Regex {
    re(r"(?:>|(?:^|[\s;&|(])(?:tee|cp|mv|install)\s)[^;|&\n<>]*(?:Makefile|\.mk)")
});

fn names_a_makefile(cmd: &str) -> bool {
    cmd.contains("Makefile") || cmd.contains(".mk")
}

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

// PROCESS: RECIPE_COMMENT_NEVER_RUNS.shell_write_read
// The recipe comments that a command would write into a Makefile it names, as far as its own words show them, a program's `\t`, `\n` and
// `\"` read as what they stand for: refused before it runs, since the same command may go on to run the recipe.
fn hazards_said(cmd: &str) -> Vec<String> {
    if !names_a_makefile(cmd) || !cmd.contains(": ") {
        return Vec::new();
    }
    let spelled = recipe_hazards(cmd);
    if !spelled.is_empty() {
        return shown(spelled);
    }
    let read = cmd.replace("\\t", "\t").replace("\\n", "\n");
    shown(recipe_hazards(&read.replace("\\\"", "\"")))
}

// PROCESS: RECIPE_COMMENT_NEVER_RUNS.shell_write_read
// What is told of each Makefile among `files` that a recipe comment of would run something, whatever reason or permit there is.
fn hazards(files: &[String]) -> Vec<String> {
    let told = |f: &String| {
        let found = shown(recipe_hazards(&std::fs::read_to_string(f).ok()?));
        let did = "This command has put";
        (!found.is_empty()).then(|| hazard_text(did, f, &found))
    };
    files
        .iter()
        .filter(|f| top_of(f).is_some())
        .filter_map(told)
        .collect()
}

fn comment_fired(detail: &str, event: &Event, session: &Session) {
    let rule = "recipe-comment-substitution";
    log::fire("guard-file", "blocked", detail, rule, &event.input, session);
}

// PROCESS: GUARD_EDIT_STATES_REASON.script_judged_after
// A Bash call: before it runs, the mark of one that starts a script or writes files it does not name; after it, the guard files changed
// since.
pub(super) fn judge(event: &Event, session: &Session, at: f64) -> Vec<Answer> {
    let null = Value::Null;
    let cmd = field(event.input.get("tool_input").unwrap_or(&null), "command");
    if event.name == "PreToolUse" {
        if !unread(cmd) && !WRITES_A_MAKEFILE.is_match(cmd) {
            return Vec::new();
        }
        let found = hazards_said(cmd);
        if !found.is_empty() {
            let shown: String = cmd.chars().take(200).collect();
            comment_fired(&shown, event, session);
            let did = "BLOCKED: this command puts";
            return vec![Answer::Refuse(hazard_text(did, "a Makefile", &found))];
        }
        return look().before(event, &trees(cmd, Path::new(field(&event.input, "cwd"))));
    }
    let was = look().after(event);
    let written: Vec<String> = was.iter().flat_map(|w| w.files.iter().cloned()).collect();
    let ran = hazards(&written);
    if !ran.is_empty() {
        comment_fired(&written.join(" "), event, session);
    }
    let mut told: Vec<Answer> = ran.into_iter().map(Answer::Refuse).collect();
    let reasons = reasons_used(cmd, TOKEN);
    let reasoned = reasons.iter().any(|why| enough(why));
    // the switches and the budgets have make targets of their own, which write them for a reason those targets ask
    let made = !invoked(cmd).is_empty();
    let files: Vec<String> = written
        .into_iter()
        .filter(|f| held(f))
        .filter(|f| !(reasoned && !project_makefile(&real_path(f))))
        .filter(|f| !(made && (budget(f) || karo_text::settings_dir::is_file(f, "switches.toml"))))
        .filter(|f| permit_reason(f, at).is_empty())
        .collect();
    if files.is_empty() {
        return told;
    }
    let trees: Vec<&str> = was
        .iter()
        .map(|w| w.tree.as_str())
        .filter(|t| files.iter().any(|f| Path::new(f).starts_with(t)))
        .collect();
    let detail = files.join(" ");
    log::fire(
        "guard-file",
        "blocked",
        &detail,
        "script-write",
        &event.input,
        session,
    );
    told.push(Answer::Refuse(text(&trees, &files)));
    told
}

#[cfg(test)]
mod tests;
