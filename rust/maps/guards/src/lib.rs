// PROCESS: MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said
//
// The map project's guards on Claude Code's tool calls: the program `l7r-maps-guards`, which `.settings/project/guards.toml` lists and
// `l7r-guard`'s `listed-hooks` starts with the hook's input (`rust/guard/shared/hooks/src/guards/listed_hooks.rs`). It answers by the hook
// protocol, as `l7r-guard` does itself.

pub mod guards;

use std::io::Read;

use l7r_hooks::guards::listed_hooks::ON_PASS;
use l7r_hooks::protocol::{judged, Event, Guard, Reply};
use serde_json::{json, Value};

// The program's name, its `[[bin]]`.
pub const NAME: &str = "l7r-maps-guards";

// The exit for words this program does not know: no answer to a hook, which would take 2 for a refusal.
// PROCESS: NONE - sysexits' own code for a wrong command line.
const USAGE: i32 = 64;

// The guards, in the order `l7r-guard` asks them in.
#[must_use]
pub fn all() -> Vec<Guard> {
    vec![
        guards::pair_hooks::GUARD,
        guards::engine_freeze_hooks::GUARD,
        guards::budget_change_hooks::GUARD,
        guards::archive_first_hooks::GUARD,
        guards::claims_file_hooks::GUARD,
        guards::download_copy_hooks::GUARD,
        guards::phase_source_hooks::GUARD,
        guards::new_file_hooks::GUARD,
        guards::blocked_fetch_hooks::GUARD,
        guards::record_edit_hooks::GUARD,
        guards::check_bundle_hooks::GUARD,
        guards::research_switch_hooks::GUARD,
    ]
}

// The command line `judge`, a hook's input on `stdin`; its usage for any other, by which the build that is kept is known to start.
pub fn answer(args: &[String], stdin: &mut dyn Read) -> Reply {
    if args != ["judge"] {
        let usage = format!("usage: {NAME} judge < <a hook's input>\n");
        return reply(USAGE, String::new(), usage);
    }
    let mut text = String::new();
    let read = stdin.read_to_string(&mut text).map_err(|e| e.to_string());
    let input = read.and_then(|_| serde_json::from_str(&text).map_err(|e| e.to_string()));
    match input {
        Ok(input) => judge(input, &all()),
        Err(why) => reply(1, String::new(), format!("{NAME}: the input: {why}")),
    }
}

// The answer of `guards` to the hook's `input`. What one of them would write once the call has passed is handed back as `onPass`, since
// guards that this program does not know may still refuse the call; it comes in again as the input of [`ON_PASS`], and is written then.
fn judge(input: Value, guards: &[Guard]) -> Reply {
    let name = input["hook_event_name"].as_str().unwrap_or_default();
    if name == ON_PASS {
        for with in input["with"].as_array().into_iter().flatten() {
            // the one of these guards that keeps anything for later
            guards::check_bundle_hooks::passed(with);
        }
        return reply(0, String::new(), String::new());
    }
    let mut event = Event {
        name: name.to_owned(),
        input,
    };
    let (mut said, kept) = judged(&mut event, guards);
    if !kept.is_empty() {
        let text = std::mem::take(&mut said.stdout);
        let mut out = match serde_json::from_str(&text) {
            Ok(Value::Object(out)) => Value::Object(out),
            _ if text.is_empty() => json!({}),
            // a printed text, shown beside it
            _ => json!({"systemMessage": text}),
        };
        out["onPass"] = kept.into_iter().map(|k| k.with).collect();
        said.stdout = out.to_string();
    }
    said
}

fn reply(code: i32, stdout: String, stderr: String) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod tests;
