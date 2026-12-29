// PROCESS: MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said
//
// The map project's guards on Claude Code's tool calls: the program `karo-maps-guards`, which `.settings/project/guards.toml` lists and
// `karo-guard`'s `listed-hooks` starts with the hook's input (`rust/guard/shared/hooks/src/guards/listed_hooks.rs`). It answers by the hook
// protocol, as `karo-guard` does itself.

pub mod guards;
mod worst;

use std::io::Read;
use std::path::Path;

use karo_hooks::guards::listed_hooks::{CALLED_IN, ON_PASS, WORST};
use karo_hooks::protocol::{judged, Event, Guard, Reply, ONLY};
use serde_json::{json, Value};

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-maps-guards";

// The exit for words this program does not know: no answer to a hook, which would take 2 for a refusal.
// PROCESS: NONE - sysexits' own code for a wrong command line.
const USAGE: i32 = 64;

// The guards, in the order they are asked in: `pair_hooks` first, and `check_bundle_hooks` after `record_edit_hooks`.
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

// The command line `judge`, a hook's input on `stdin`, or `dropped drop`, which `make dispatch-dropped` runs; the usage for any other, by
// which the build that is kept is known to start. `stand` moves the process to the directory that the hook was called in.
pub fn answer(args: &[String], stdin: &mut dyn Read, stand: &dyn Fn(&str)) -> Reply {
    if args.first().is_some_and(|a| a == "dropped") {
        return guards::pair_hooks::dropped::cli(&args[1..]);
    }
    if args != ["judge"] {
        let usage = format!("usage: {NAME} judge < <a hook's input> | dropped drop\n");
        return reply(USAGE, String::new(), usage);
    }
    let mut text = String::new();
    let read = stdin.read_to_string(&mut text).map_err(|e| e.to_string());
    let input = read.and_then(|_| serde_json::from_str::<Value>(&text).map_err(|e| e.to_string()));
    let input = match input {
        Ok(input) => input,
        Err(why) => return reply(1, String::new(), format!("{NAME}: the input: {why}")),
    };
    if let Some(at) = input[CALLED_IN].as_str() {
        stand(at);
    }
    match asked(input) {
        Ok((input, guards)) => judge(input, &guards),
        Err(name) => reply(
            USAGE,
            String::new(),
            format!("{NAME}: no guard named {name}"),
        ),
    }
}

// The guards that `input` asks: all, or the one a suite names ([`ONLY`]), whatever tool the call is of. Its name is the error where this
// program has none of it.
fn asked(mut input: Value) -> Result<(Value, Vec<Guard>), String> {
    let only = input.as_object_mut().and_then(|i| i.remove(ONLY));
    let Some(only) = only else {
        return Ok((input, all()));
    };
    let one = all().into_iter().find(|g| only == g.name);
    let one = one.ok_or_else(|| only.to_string())?;
    Ok((
        input,
        vec![Guard {
            matcher: "*",
            ..one
        }],
    ))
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
    if name == WORST {
        let root = Path::new(input["root"].as_str().unwrap_or_default());
        return reply(
            0,
            json!({"messages": worst::worst(root)}).to_string(),
            String::new(),
        );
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

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
