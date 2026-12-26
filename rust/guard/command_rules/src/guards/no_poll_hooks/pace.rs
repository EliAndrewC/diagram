// The pace of a main-session wait. An agent that has gone idle sits unnoticed until the session's next check, so on the two permitted
// paths - a wait escaped by `POLL_OK` and the file-watching wait - a loop whose longest `sleep` is over `POLL_CHECK_S`, or cannot be
// read, is refused, and the refusal names the same loop at that pace. Only the main session is held to it: a payload with an
// `agent_id` is a subagent's. `SLOW_POLL_OK` escapes.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{leak, re, Ctx};
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::state::field;
use l7r_base::wait::LOOP_KW;
use l7r_hooks::protocol::Answer;
use l7r_os::log::fire;
use l7r_text::shape::{quoted_spans, strip_heredocs, strip_quotes};

// A `sleep` after a separator or any blank, and its words, redirections left out: numbers (`8m`, `60.5`, `1m 30s`) or a variable (`$N`,
// `${N}`, `"$N"`) worked out where the command sets it; any other word - a variable set nowhere in the command, an arithmetic, a
// substitution, `infinity` - is a length that cannot be read, judged as endless.
static SLEEP_ARGS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?:^|[;&|(\s])\\?(?:(?:command|env|busybox)\s+)?(?:/(?:usr/)?bin/)?sleep((?:[ \t]+(?![0-9]*[<>])(?:"[^"]*"|'[^']*'|[^\s;&|)<>"'])+(?=[\s;&|)]|$))+)"#,
    )
});
// A variable set to a sleep's number, after a separator or any blank (`N=480`, `export N=8m`, `N="480"`, `N=480 cmd`).
static NUMBER_SET: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"(?:^|[;&|(\s])([A-Za-z_][A-Za-z0-9_]*)=(["']?)([0-9.]+[smhd]?)\2(?=[\s;&|)]|$)"#)
});
// `"$N"` unquoted, so the sanitized form keeps the variable a sleep is given.
static QUOTED_VAR: LazyLock<Regex> = LazyLock::new(|| re(r#""(\$\{?[A-Za-z_][A-Za-z0-9_]*\}?)""#));
// A shell and its flags before the string it runs from its `-c`, through the string's opening quote; `shell_strings` reads the string.
static SHELL_AT: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"(?:^|[\s/;&|(])(?:ba|da|z|k)?sh\s+(?:-[A-Za-z-]*\s+)*-[A-Za-z]*c\s+["']"#)
});
static DO_DONE: LazyLock<Regex> = LazyLock::new(|| re(r"(?:^|[;\n&])\s*(do|done)(?=[\s;&|)]|$)"));

// How slowly the main session's wait may check, at most (s): a guess. Waits that slept 300 to 1,500 s between checks of an agent's
// output left an idle agent unnoticed for minutes.
// PROCESS: `NO_POLLING`
// PROCESS: `NO_POLLING.slow_waits`
pub(super) const POLL_CHECK_S: u64 = 60;

// A main-session wait loop slower than its check refused, or let through by `SLOW_POLL_OK` and its reason; None where the wait may
// go on: a subagent's, one at `POLL_CHECK_S` or quicker, or one with no `sleep` in its loop.
// PROCESS: `NO_POLLING.slow_waits`
pub(super) fn slow_poll(cx: &Ctx) -> Option<Vec<Answer>> {
    if !field(&cx.event.input, "agent_id").is_empty() {
        return None;
    }
    let longest = longest_wait_sleep(cx).filter(|&s| s > knob())?;
    match escape_or_refuse(&cx.cmd, "SLOW_POLL_OK") {
        Escape::Refused(text) => {
            cx.log("blocked", "SLOW_POLL_OK-no-reason");
            Some(vec![Answer::Refuse(text)])
        }
        Escape::Escaped(why) => {
            fire(
                "no-poll",
                "escaped",
                &why,
                "slow-poll-ok",
                &cx.event.input,
                cx.session,
            );
            None
        }
        Escape::None => {
            cx.log("blocked", "slow-poll");
            Some(vec![Answer::Refuse(slow_refusal(
                longest,
                &at_the_check(&cx.cmd),
            ))])
        }
    }
}

// `POLL_CHECK_S` as the float a sleep's length is read in.
fn knob() -> f64 {
    f64::from(u32::try_from(POLL_CHECK_S).unwrap_or(u32::MAX))
}

// The numbers the command sets its variables to, each name's largest (a sleep given `$N` is read as the longest it can be).
pub(super) type Set = std::collections::HashMap<String, f64>;

// One of a `sleep`'s numbers in seconds (`8m` 480, `60.5`), or None where it is no number.
fn amount(a: &str) -> Option<f64> {
    let (n, unit) = match a.as_bytes().last() {
        Some(b's') => (&a[..a.len() - 1], 1.0),
        Some(b'm') => (&a[..a.len() - 1], 60.0),
        Some(b'h') => (&a[..a.len() - 1], 3600.0),
        Some(b'd') => (&a[..a.len() - 1], 86_400.0),
        _ => (a, 1.0),
    };
    n.parse::<f64>().ok().map(|v| v * unit)
}

// The seconds a `sleep`'s numbers add up to (`1m 30s` 90), a variable read from `set`, or None where one cannot be read.
pub(super) fn sleep_seconds(args: &str, set: &Set) -> Option<f64> {
    args.split_whitespace()
        .map(|a| {
            let a = a.trim_matches(['"', '\'']);
            a.strip_prefix('$').map_or_else(
                || amount(a),
                |name| set.get(name.trim_matches(['{', '}'])).copied(),
            )
        })
        .sum()
}

// What `text` sets its variables to, where it sets one to a sleep's number.
fn numbers_set(text: &str) -> Set {
    let mut set = Set::new();
    for c in NUMBER_SET.captures_iter(text).map_while(Result::ok) {
        let (Some(name), Some(v)) = (c.get(1), c.get(3).and_then(|m| amount(m.as_str()))) else {
            continue;
        };
        let at = set.entry(name.as_str().to_owned()).or_insert(v);
        *at = at.max(v);
    }
    set
}

// The longest `sleep` inside a loop of the command, or of a string a shell runs from its `-c`, which the ceiling reaches too; a variable
// is worked out where the command sets it. None where no loop sleeps.
pub(super) fn longest_wait_sleep(cx: &Ctx) -> Option<f64> {
    let body = strip_heredocs(&cx.cmd);
    let set = numbers_set(&body);
    let body = leak::as_sleeps(&QUOTED_VAR.replace_all(&body, "$1"));
    let inner: Vec<f64> = shell_strings(&body)
        .into_iter()
        .filter_map(|(at, end)| longest_loop_sleep(&strip_quotes(&body[at + 1..end]), &set))
        .collect();
    longest_loop_sleep(&strip_quotes(&body), &set)
        .into_iter()
        .chain(inner)
        .reduce(f64::max)
}

// Each string a shell runs from its `-c` in `body`, as the bytes of its opening and its closing quote, in order. The string is the first
// span shape's `quoted_spans` finds on the line from its opening quote, where that span opens there; where none does, the search goes on
// from the character after the match's start. This is a scan rather than the pattern it equals, `SHELL_AT` then
// `((?:\\.|(?!\1).)*)\1`: the pattern can take a backslash alone or with the character after it, so a quote that nothing on its line
// closes, with n backslashes after it, costs 2^n readings, and forty of them held the guard past 10 s. A test in `tests.rs` holds the
// two equal on every text of up to 3 pieces.
pub(super) fn shell_strings(body: &str) -> Vec<(usize, usize)> {
    let (mut found, mut from) = (Vec::new(), 0);
    while let Ok(Some(m)) = SHELL_AT.find_from_pos(body, from) {
        let at = m.end() - 1;
        let line = body[at..].find('\n').map_or(body.len(), |n| at + n);
        if let Some(&(0, end)) = quoted_spans(&body[at..line]).first() {
            found.push((at, at + end));
            from = at + end + 1;
        } else {
            from = m.start() + body[m.start()..].chars().next().map_or(1, char::len_utf8);
        }
    }
    found
}

// The longest `sleep` inside a loop of `scan`, a sanitized command - in its head or its body, a nested loop's counted - or None.
pub(super) fn longest_loop_sleep(scan: &str, set: &Set) -> Option<f64> {
    let loops: Vec<(usize, usize)> = LOOP_KW
        .find_iter(scan)
        .map_while(Result::ok)
        .map(|m| (m.start(), loop_end(scan, m.end())))
        .collect();
    SLEEP_ARGS
        .captures_iter(scan)
        .map_while(Result::ok)
        .filter(|c| {
            c.get(0)
                .is_some_and(|m| loops.iter().any(|&(a, b)| a <= m.start() && m.start() < b))
        })
        .map(|c| sleep_seconds(c.get(1).map_or("", |m| m.as_str()), set).unwrap_or(f64::INFINITY))
        .reduce(f64::max)
}

// The end of the `done` that closes the loop whose keyword ends at `at`, or the text's end.
fn loop_end(text: &str, at: usize) -> usize {
    let mut depth = 0;
    let words = DO_DONE
        .captures_iter(&text[at..])
        .map_while(Result::ok)
        .filter_map(|c| c.get(1));
    for word in words {
        if word.as_str() == "do" {
            depth += 1;
        } else {
            depth -= 1;
            if depth <= 0 {
                return at + word.end();
            }
        }
    }
    text.len()
}

// `cmd` with every `sleep` that is over `POLL_CHECK_S`, or whose length cannot be read, set to it: the form the slow-poll refusal names.
pub(super) fn at_the_check(cmd: &str) -> String {
    let set = numbers_set(&strip_heredocs(cmd));
    let cmd = &leak::as_sleeps(cmd);
    let found: Vec<(std::ops::Range<usize>, Option<f64>)> = SLEEP_ARGS
        .captures_iter(cmd)
        .map_while(Result::ok)
        .filter_map(|c| {
            let args = c.get(1)?;
            Some((args.range(), sleep_seconds(args.as_str(), &set)))
        })
        .collect();
    let mut out = cmd.to_owned();
    for (range, secs) in found.into_iter().rev() {
        if secs.is_none_or(|s| s > knob()) {
            out.replace_range(range, &format!(" {POLL_CHECK_S}"));
        }
    }
    out
}

fn slow_refusal(longest: f64, form: &str) -> String {
    let pace = if longest.is_finite() {
        format!("sleeps up to {longest} s between its checks")
    } else {
        "sleeps for a length the guard cannot read (a variable the command does not set, an arithmetic, a substitution)"
            .to_owned()
    };
    // A loop of one sleep waits for an event, and loses nothing by a shorter one. A second sleep may time how long a file stays
    // unchanged, which the shorter form would cut.
    let quiet = if form.matches("sleep ").count() > 1 {
        ". It ends sooner than yours: where a sleep timed how long\nsomething must stay unchanged, first add a count of unchanged checks up to that time"
    } else {
        ""
    };
    format!(
        "BLOCKED (no-poll): this main-session wait {pace}.\n\nDo this instead: the same loop with every sleep at {POLL_CHECK_S} s or less{quiet}:\n\n  {form}\n\nEscape: SLOW_POLL_OK=\"<reason: 2+ words, 8+ characters>\" in the command.\n"
    )
}
