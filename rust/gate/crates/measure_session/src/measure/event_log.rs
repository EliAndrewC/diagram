// The event log's command line. The line, its append and the reading of a transcript are the guard's (`event_log_hooks` and its `read`),
// so the hooks, the report and the arbiter's bundle all read and write a line in one way.
//
// ```text
// karo-gate measure event-log hook                        read one hook payload on stdin, append its line
// karo-gate measure event-log from-transcript <jsonl>     print the transcript's events as lines
// karo-gate measure event-log refile --root <tree> ...    move the lines filed under a wrong feature (`refile.rs`)
// karo-gate measure event-log phase --root <tree> ...     write the Phase lines a recipe timed (`phase.rs`)
// ```

use std::fmt::Write as _;
use std::io::Read;
use std::path::Path;

use karo_event_log::guards::event_log_hooks::read::{from_transcript, read_jsonl};
use karo_event_log::guards::event_log_hooks::record_in;
use karo_text::env::Reader;
use serde_json::Value;

use super::reply;
use crate::Reply;

const USAGE: &str = "    karo-gate measure event-log hook                        read one hook payload on stdin, append its line\n    karo-gate measure event-log from-transcript <jsonl>     print the transcript's events as lines\n    karo-gate measure event-log refile --root <tree>        re-file each line under the feature of the task it carries\n    karo-gate measure event-log phase --root <tree> --src <tool> <step>:<t0>:<t1>:<code>[:<name>[:<log>]]...   write a timed step's Phase line\n\n";

// The command line. `hook` never refuses and never prints, since a hook on every tool call must not be able to stop one.
#[must_use]
pub fn cli(args: &[String], stdin: &mut dyn Read) -> Reply {
    cli_in(args, stdin, &karo_text::env::opt)
}

// [`cli`] reading the environment `env`: a test passes its own, so that its hook line never reaches the `KARO_EVENTS_DIR` a session
// exports.
pub fn cli_in(args: &[String], stdin: &mut dyn Read, env: &Reader) -> Reply {
    match (args.first().map(String::as_str), args.get(1)) {
        (Some("hook"), _) => {
            let mut text = String::new();
            if stdin.read_to_string(&mut text).is_ok() {
                let text = if text.is_empty() { "{}" } else { text.as_str() };
                if let Ok(payload) = serde_json::from_str::<Value>(text) {
                    record_in(&payload, env);
                }
            }
            reply(String::new(), String::new(), 0)
        }
        (Some("refile"), _) => refile::cli_in(&args[1..], env),
        (Some("phase"), _) => phase::cli(&args[1..], env),
        (Some("from-transcript"), Some(path)) => match read_jsonl(Path::new(path))
            .map_err(|e| format!("OSError: {path}: {e}"))
            .and_then(|rows| from_transcript(&rows))
        {
            Ok(events) => {
                let mut out = String::new();
                for e in events {
                    let _ = writeln!(out, "{}", Value::Object(e));
                }
                reply(out, String::new(), 0)
            }
            Err(why) => reply(
                String::new(),
                format!("Traceback (most recent call last):\n  karo-gate measure event-log from-transcript\n{why}\n"),
                1,
            ),
        },
        _ => reply(String::new(), USAGE.to_owned(), 2),
    }
}

pub mod phase;
pub mod refile;

#[cfg(test)]
mod tests;
