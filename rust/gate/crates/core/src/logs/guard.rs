// The shell's door to the guard log: `karo-gate log guard <guard> <event> <detail> <sid> [rule] [context]`, the hook input on
// stdin, is what `scripts/hooks/lib/guardlog.sh`'s `guard_log` runs - over the guard's one writer
// (`karo_os::log::write_entry`) and its one resolver of the session (`karo_os::session`), since the shell cannot reach the
// guard's functions but by a command.
//
// WHY THE GATE'S BINARY, NOT THE GUARD'S: every caller but `scripts/hooks/karo-guard.sh` is a gate, `sync-with-main.sh` or
// `make`'s `LOGESCAPE`, which has just run `karo-gate.sh escape reason-ok`, so the binary is there and current; and the suites'
// fixture trees stand `karo-gate.sh` in as a link to the real one, where a guard binary is found by its tree's own build
// directory under `HOME`, which a suite moves. `karo-guard.sh` calls it at hook time, where develop's guard crashed or no guard
// binary has been built, so `guard_log` sets `KARO_GATE_STALE_OK` and `KARO_GATE_NO_BUILD`, and a hook never waits on a build.

use std::ffi::OsString;
use std::io::Read;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::time::SystemTime;

use karo_os::log::{surrogate_escaped, write_entry, Entry, NO_RULE};
use karo_os::session::Session;
use karo_text::pyjson::{loads, plain};
use serde_json::{json, Value};

use crate::Reply;

const USAGE: &str = "usage: karo-gate log guard <guard> <event> <detail> <sid> [rule] [context] (the hook input on stdin)\n";

// PROCESS: GUARD_FIRINGS_LOGGED.act_logged
// One entry into `dir`: exit 0 when it is written, 1 when it is not, 2 for a usage error. Each argument is read from its bytes
// as Python's `surrogateescape` reads them; an input that does not parse as JSON is `{}`; the context is its JSON, else the
// text itself, else none.
pub fn cli(args: &[OsString], stdin: &mut dyn Read, dir: &Path) -> Reply {
    let text: Vec<String> = args
        .iter()
        .map(|a| surrogate_escaped(a.as_bytes()))
        .collect();
    let [guard, event, detail, sid, rest @ ..] = text.as_slice() else {
        return Reply {
            stdout: String::new(),
            stderr: USAGE.to_owned(),
            code: 2,
        };
    };
    if rest.len() > 2 {
        return Reply {
            stdout: String::new(),
            stderr: USAGE.to_owned(),
            code: 2,
        };
    }
    let rule = rest
        .first()
        .filter(|r| !r.is_empty())
        .map_or(NO_RULE, String::as_str);
    let context = rest
        .get(1)
        .filter(|c| !c.is_empty())
        .map(|c| loads(c).unwrap_or_else(|_| Value::String(c.clone())));
    let mut raw = Vec::new();
    let _ = stdin.read_to_end(&mut raw);
    // read as Python's `json` reads (`pyjson::loads`: an integer past 64 bits keeps its digits, `NaN` and `Infinity` are numbers)
    let text = std::str::from_utf8(&raw).ok();
    let input: Value = text
        .and_then(|t| loads(t).ok())
        .unwrap_or_else(|| json!({}));
    // input that is not UTF-8 is logged as `{}`, but still names its session: the name is read from the bytes with
    // `surrogateescape`, a field counted only where it is a string
    let naming = match text {
        Some(_) => plain(&input),
        None => loads(&surrogate_escaped(&raw)).map_or_else(|_| json!({}), |v| plain(&v)),
    };
    let name = Session::from_input(&naming).name();
    let entry = Entry {
        guard,
        event,
        detail,
        rule,
        context,
        input: &input,
        session_name: &name,
    };
    let code = i32::from(write_entry(dir, &entry, sid, SystemTime::now()).is_none());
    Reply {
        stdout: String::new(),
        stderr: String::new(),
        code,
    }
}

#[cfg(test)]
mod tests;
