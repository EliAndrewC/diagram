// The guard log: one JSON file a firing, `<UTC to the microsecond>-<pid>.json` in `GUARD_LOG_DIR` (else `~/.claude/guard-log`),
// with the fields that `make audit` and `make guard-log` read. A write that fails is silent, since an entry must never cost the
// guard its answer.
//
// The guards and the shell write through this one module: the shell's `guard_log` (`scripts/hooks/lib/guardlog.sh`) reaches
// [`write_entry`] by `karo-gate log guard`, so an entry is the same text whoever writes it. That text is what Python's
// `json.dumps(indent=2)` gives, every non-ASCII character escaped, so that one log's entries are all of one form. One kind of
// entry is written elsewhere: `scripts/hooks/lib/failed-open-log.sh` records that no guard ran, where there is no binary to write
// it.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Map, Value};

use karo_text::pyjson::{dumps, truthy};

// One firing: the guard, its event (`blocked`, `escaped`, `rewrote`, ...), the detail (cut at 200 characters), the rule (never
// empty: [`NO_RULE`]), the guard's own decision inputs, the hook input and the session's name and id.
pub struct Entry<'a> {
    pub guard: &'a str,
    pub event: &'a str,
    pub detail: &'a str,
    pub rule: &'a str,
    pub context: Option<Value>,
    pub input: &'a Value,
    pub session_name: &'a str,
}

// The rule of an entry whose caller gave none. It names the gap: under the event's name, as it was once written, such an entry read as
// one whose rule and event share a name, and nobody saw that a branch gave no rule.
pub const NO_RULE: &str = "no-rule";

// PROCESS: GUARD_FIRINGS_LOGGED.rule_named
// The rule as an entry holds it. A test whose guard gives none fails here; a program keeps the entry, under [`NO_RULE`], since the log
// must never cost a guard its answer.
fn rule_of<'a>(e: &Entry<'a>) -> &'a str {
    if !e.rule.is_empty() {
        return e.rule;
    }
    assert!(karo_text::env::real(), "{} {}: no rule", e.guard, e.event);
    NO_RULE
}

// PROCESS: GUARD_FIRINGS_LOGGED.log_on_host
// PROCESS: GUARD_FIRINGS_LOGGED.suites_log_apart
// The log's directory: `GUARD_LOG_DIR`, else `~/.claude/guard-log`. A test reads its thread's own variable first (`env::opt`), so that a
// test that reads back its records has a log to itself, and then its process's shared log, made here by the first that asks (`quiet`).
// No test has to ask for that log: the gate's tests of the lane, which reach a guard through three crates, never did, and left over
// 1,000 refusals of fixtures a day in the live log, where they counted as real ones (S142).
#[must_use]
pub fn dir() -> PathBuf {
    dir_from(
        karo_text::env::opt("GUARD_LOG_DIR").or_else(|| {
            quiet();
            std::env::var("GUARD_LOG_DIR").ok()
        }),
        &std::env::var("HOME").unwrap_or_default(),
    )
}

// The log's directory from the environment's `GUARD_LOG_DIR` and `HOME`. An empty `GUARD_LOG_DIR` counts as unset, as in the
// shell's `${GUARD_LOG_DIR:-$HOME/.claude/guard-log}`, or an entry would land in the working directory.
fn dir_from(seam: Option<String>, home: &str) -> PathBuf {
    match seam.filter(|d| !d.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => PathBuf::from(format!("{home}/.claude/guard-log")),
    }
}

// The civil date and time of `secs` past the epoch, UTC: (year, month, day, hour, minute, second).
#[must_use]
pub fn civil(secs: u64) -> (i64, u32, u32, u64, u64, u64) {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rem = secs % 86_400;
    // days to a civil date (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let d = u32::try_from(day_of_year - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let m = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    let y = year_of_era + era * 400 + i64::from(m <= 2);
    (y, m, d, rem / 3600, rem % 3600 / 60, rem % 60)
}

// Write `e` into `dir` at `now`; the path written, or None where the write failed.
#[must_use]
pub fn write_at(dir: &Path, e: &Entry, now: SystemTime) -> Option<PathBuf> {
    write_entry(dir, e, "", now)
}

// PROCESS: GUARD_FIRINGS_LOGGED.audit_fields
// PROCESS: GUARD_FIRINGS_LOGGED.rule_named
// Write `e` into `dir` at `now`. `sid` is the session that the caller's environment names, used where the input names none
// (`unknown` and `nosession` name none either; "" for a guard). The hook input is not trusted to have its shape: it is read as an
// object only when it is one, `tool_input` likewise, an empty or missing field is "", and a value that is not text is written as
// it is. The session's name, where the caller gives none, is its id.
#[must_use]
pub fn write_entry(dir: &Path, e: &Entry, sid: &str, now: SystemTime) -> Option<PathBuf> {
    let since = now.duration_since(UNIX_EPOCH).ok()?;
    let (year, month, day, hour, min, sec) = civil(since.as_secs());
    let empty = Value::Object(Map::new());
    let payload = if e.input.is_object() { e.input } else { &empty };
    let given = |v: Option<&Value>| v.filter(|v| truthy(v)).cloned();
    let field = |k: &str| given(payload.get(k)).unwrap_or_else(|| json!(""));
    let ti = payload
        .get("tool_input")
        .filter(|v| v.is_object())
        .unwrap_or(&empty);
    let command = given(ti.get("command"))
        .or_else(|| given(ti.get("file_path")))
        .unwrap_or_else(|| json!(""));
    let session = given(payload.get("session_id"))
        .or_else(|| (!matches!(sid, "" | "unknown" | "nosession")).then(|| json!(sid)))
        .unwrap_or_else(|| json!("unknown"));
    let name = if e.session_name.is_empty() {
        session.clone()
    } else {
        json!(e.session_name)
    };
    let entry = json!({
        "utc": format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z"), "guard": e.guard, "event": e.event,
        "rule": rule_of(e), "session": session, "session_name": name, "cwd": field("cwd"),
        "tool": field("tool_name"), "transcript": field("transcript_path"), "detail": e.detail.chars().take(200).collect::<String>(),
        "command": command, "context": e.context.clone().unwrap_or(Value::Null),
    });
    place(dir, &python_surrogates(&dumps(&entry, Some(2), true)), now)
}

// The first stand-in of [`surrogate_escaped`]: the byte `0x80` is `U+10FF80`, `0xff` is `U+10FFFF`.
const STAND_IN: u32 = 0x0010_FF00;

// Bytes as Python decodes an argument with `surrogateescape`: each byte that UTF-8 cannot take becomes one character, here the
// stand-in `U+10FF00` plus the byte, which [`write_entry`] writes as Python's `\udcXX`. Such bytes do come: a gate's detail is
// the first 400 bytes of its output, which can cut a character in two.
#[must_use]
pub fn surrogate_escaped(raw: &[u8]) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while !rest.is_empty() {
        match std::str::from_utf8(rest) {
            Ok(text) => {
                out += text;
                break;
            }
            Err(e) => {
                let (good, bad) = rest.split_at(e.valid_up_to());
                out += std::str::from_utf8(good).unwrap_or_default();
                let n = e.error_len().unwrap_or(bad.len());
                out.extend(
                    bad[..n]
                        .iter()
                        .filter_map(|b| char::from_u32(STAND_IN + u32::from(*b))),
                );
                rest = &bad[n..];
            }
        }
    }
    out
}

// JSON text with each stand-in's escape (`\udbff\udfXX`, the pair written for `U+10FFXX`) turned into the lone surrogate `\udcXX`
// that Python's `json.dumps` writes for a `surrogateescape` byte. It walks the escapes in order, so an escaped backslash followed
// by the same letters is left alone.
fn python_surrogates(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        out += &rest[..at];
        let tail = &rest[at..];
        let byte = tail
            .strip_prefix("\\udbff\\udf")
            .and_then(|h| h.get(..2))
            .filter(|h| h.as_bytes()[0] >= b'8');
        if let Some(hex) = byte {
            out += "\\udc";
            out += hex;
            rest = &tail[12..];
        } else {
            let step = tail.chars().take(2).map(char::len_utf8).sum::<usize>();
            out += &tail[..step];
            rest = &tail[step..];
        }
    }
    out + rest
}

// How many later microseconds an entry tries when another entry holds its name, before it is dropped. A GUESS: one process's
// writers meet in one microsecond by the handful, never the thousand.
const PLACE_TRIES: u32 = 1000;

// PROCESS: GUARD_FIRINGS_LOGGED.one_file_each
// One entry's text put into `dir` at `now`, as `<UTC to the microsecond>-<pid>.json`; the path, or None where a step failed. This
// is the one Rust writer of the file's name and its placing, which the gate's `escape take` shares.
//
// It never replaces another entry. Two threads of one process can write in the same microsecond, and a rename onto the name they
// share would lose one of the two. So the temporary is the writer's own (a process-wide count), the link refuses a name that is
// taken, and the entry then takes the next free microsecond.
#[must_use]
pub fn place(dir: &Path, text: &str, now: SystemTime) -> Option<PathBuf> {
    static WRITES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let since = now.duration_since(UNIX_EPOCH).ok()?;
    let pid = std::process::id();
    std::fs::create_dir_all(dir).ok()?;
    let n = WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dir.join(format!(".{pid}-{n}.json.tmp"));
    std::fs::write(&tmp, text).ok()?;
    let placed = (0..PLACE_TRIES).find_map(|step| {
        let at = since + std::time::Duration::from_micros(u64::from(step));
        let (year, month, day, hour, min, sec) = civil(at.as_secs());
        let path = dir.join(format!(
            "{year:04}{month:02}{day:02}T{hour:02}{min:02}{sec:02}{:06}-{pid}.json",
            at.subsec_micros()
        ));
        match std::fs::hard_link(&tmp, &path) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
            linked => Some(linked.ok().map(|()| path)),
        }
    });
    let _ = std::fs::remove_file(&tmp);
    placed.flatten()
}

// Write `e` into the log now.
#[must_use]
pub fn write(e: &Entry) -> Option<PathBuf> {
    write_at(&dir(), e, SystemTime::now())
}

// PROCESS: GUARD_FIRINGS_LOGGED.act_logged
// PROCESS: GUARD_FIRINGS_LOGGED.failure_swallowed
// Record a firing of `guard` on this hook input, with the session's name ([`crate::session::Session::name`]).
pub fn fire(
    guard: &str,
    event: &str,
    detail: &str,
    rule: &str,
    input: &Value,
    session: &crate::session::Session,
) {
    let _ = write(&Entry {
        guard,
        event,
        detail,
        rule,
        context: None,
        input,
        session_name: &session.name(),
    });
}

// PROCESS: GUARD_FIRINGS_LOGGED.suites_log_apart
// The tests' guard log: one directory for the whole test process, set once, by [`dir`] or by a test that starts a program before
// anything logs. Were each module to set its own, it would race another's read of the variable. Nothing in a program, which logs where
// its environment says (`env::real`).
pub fn quiet() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    if karo_text::env::real() {
        return;
    }
    // the process's shared directory (`beside_binary`): nothing set once for a whole process is ever dropped, so nothing would
    // remove it; it therefore lives in the run's own temp directory, which `make rust-test` removes whole when the run ends
    ONCE.call_once(|| {
        // A child run of this binary, which a hang pin starts (`passes_in_time`), inherits its parent's log while the parent's
        // tests still read it, and emptying it would delete their records. So a log that is a test process's own under this run's
        // temp directory is kept. Any other inherited value, a session's real log among them, is replaced.
        let inherited =
            std::env::var_os("GUARD_LOG_DIR").is_some_and(|d| a_test_log(Path::new(&d)));
        if !inherited {
            std::env::set_var(
                "GUARD_LOG_DIR",
                crate::tempdir::beside_binary("guard-tests-log"),
            );
        }
    });
}

// Whether `d` is a test process's guard log under this run's temp directory, still there: `beside_binary("guard-tests-log")` of
// any process (`karo-guard-tests-log-p<pid>-0`), which a hang pin's child inherits from its parent.
fn a_test_log(d: &Path) -> bool {
    let shared = std::env::temp_dir().join(crate::tempdir::SHARED);
    let named = d.file_name().is_some_and(|n| {
        n.to_string_lossy()
            .strip_prefix("karo-guard-tests-log-p")
            .and_then(|r| r.strip_suffix("-0"))
            .is_some_and(|pid| pid.parse::<u32>().is_ok())
    });
    d.parent() == Some(shared.as_path()) && named && d.is_dir()
}

#[cfg(test)]
mod tests;
