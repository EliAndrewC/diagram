// `karo-gate measure hook-output` (`make hook-output`): how many blocks of hook output reached a session in a window, and their bytes. The
// blocks are the `karo-hook` notes a `UserPromptSubmit` added and the holds a `Stop` raised. Every such block is read by the session, and
// a hold costs it a turn, so a change to a reminder is judged by these figures before and after.
//
// THE METHOD. Main-session records (no sidechain) with `--from <= timestamp < --to` are read. A PROMPT is an `karo-hook`
// `UserPromptSubmit` `hook_success` attachment; a NOTE is the first match of `--note` in its text (`stdout`, else `content`). A HOLD is
// the first match of `--hold` in an `karo-hook Stop]` error of a `stop_hook_summary`; it is ALONE when that error says nothing else, and
// then it alone cost the extra turn. A block's bytes are its UTF-8 bytes plus one closing newline, as the session reads it. Each block is
// also counted by its FORM: its text up to the first ` - `, `:` or newline, digits read as `N`. The patterns default to the owed
// reminders'.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::Path;

use fancy_regex::Regex;
use karo_check_rounds::checks::arbiter::epoch_iso;
use karo_gate_core::record::args::{parse, Spec};
use serde_json::{json, Value};

use super::reply;
use crate::Reply;

const USAGE: &str = "usage: karo-gate measure hook-output --transcript <session.jsonl> --from ISO --to ISO [--note REGEX] [--hold REGEX] [--list] [--json]\n";

// The owed note in both its wordings, `OWED, OPEN - ` in older transcripts and `OWED, DUE - ` or `owed: N open, none due` in newer ones,
// so that windows on both sides of the change are counted alike.
pub const NOTE: &str = r"(OWED, OPEN - [^\n]*\n(?:  [^\n]*(?:\n|$))*|OWED, DUE - [^\n]*\n(?:  [^\n]*(?:\n|$))*|owed: \d+ open, none due - `make owed`)";
// The owed Stop hold, likewise: `OWED, STILL OPEN:` in older transcripts and `OWED, DUE:` in newer ones.
pub const HOLD: &str = r"(OWED, (?:STILL OPEN|DUE):\n(?:  [^\n]*\n)*Do each[^\n]*\nOne [^\n]*`make owed` lists them\.)";

// One kind of block's tally: how many, their bytes, and both by form.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Tally {
    pub count: usize,
    pub bytes: usize,
    pub forms: BTreeMap<String, (usize, usize)>,
}

impl Tally {
    fn add(&mut self, text: &str) -> usize {
        let n = bytes(text);
        self.count += 1;
        self.bytes += n;
        let f = self.forms.entry(form(text)).or_default();
        f.0 += 1;
        f.1 += n;
        n
    }

    fn json(&self) -> Value {
        json!({"count": self.count, "bytes": self.bytes,
               "forms": self.forms.iter().map(|(k, (c, b))| (k.clone(), json!({"count": c, "bytes": b}))).collect::<serde_json::Map<_, _>>()})
    }
}

// A window's figures.
#[derive(Default, Debug)]
pub struct Figures {
    pub prompts: usize,
    pub stop_summaries: usize,
    pub notes: Tally,
    pub holds: Tally,
    pub alone: usize,
    // One line per block found, for `--list`.
    pub listed: Vec<String>,
}

// A block's bytes as the session reads it: its UTF-8 bytes with one closing newline.
#[must_use]
pub fn bytes(text: &str) -> usize {
    text.len() + usize::from(!text.ends_with('\n'))
}

// A block's form: its text up to the first ` - `, `:` or newline, digits read as `N`.
#[must_use]
pub fn form(text: &str) -> String {
    let end = [text.find(" - "), text.find(':'), text.find('\n')]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(text.len());
    text[..end]
        .chars()
        .map(|c| if c.is_ascii_digit() { 'N' } else { c })
        .collect()
}

// The first capture (else the whole match) of `pattern` in `text`.
fn first<'t>(pattern: &Regex, text: &'t str) -> Option<&'t str> {
    let c = pattern.captures(text).ok().flatten()?;
    c.get(1).or_else(|| c.get(0)).map(|m| m.as_str())
}

// The record's `"timestamp"` value read off the raw line, so that a record outside the window is never parsed.
fn stamp(line: &str) -> Option<&str> {
    let key = "\"timestamp\":\"";
    let at = line.find(key)? + key.len();
    let rest = &line[at..];
    Some(&rest[..rest.find('"')?])
}

// Every window figure of a transcript's lines.
pub fn tally(lines: impl BufRead, window: (f64, f64), note: &Regex, hold: &Regex) -> Figures {
    let mut out = Figures::default();
    for line in lines.lines().map_while(Result::ok) {
        let at = stamp(&line).map_or(0.0, epoch_iso);
        if at < window.0 || at >= window.1 {
            continue;
        }
        let Ok(r) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if r["isSidechain"].as_bool() == Some(true) {
            continue;
        }
        let ts = r["timestamp"].as_str().unwrap_or_default();
        let a = &r["attachment"];
        // a prompt whose hook also showed the GM a line has its text as added context, which names no command
        let ours = a["type"] == "hook_additional_context"
            || a["type"] == "hook_success"
                && a["command"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("karo-hook");
        if ours && a["hookEvent"] == "UserPromptSubmit" {
            out.prompts += 1;
            let text = a["stdout"]
                .as_str()
                .or_else(|| a["content"].as_str())
                .or_else(|| a["content"][0].as_str())
                .unwrap_or_default();
            if let Some(t) = first(note, text) {
                let n = out.notes.add(t);
                out.listed.push(format!("note {ts} {n} {}", head(t)));
            }
        }
        if r["type"] == "system" && r["subtype"] == "stop_hook_summary" {
            out.stop_summaries += 1;
            for err in r["hookErrors"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if !err.contains("karo-hook Stop]") {
                    continue;
                }
                let Some(t) = first(hold, err) else { continue };
                let n = out.holds.add(t);
                let rest = err.split_once("]: ").map_or("", |x| x.1).replace(t, "");
                let rest = rest.trim();
                out.alone += usize::from(rest.is_empty());
                let with = if rest.is_empty() {
                    "alone".to_owned()
                } else {
                    format!("with: {}", head(rest))
                };
                out.listed.push(format!("hold {ts} {n} {with}"));
            }
        }
    }
    out
}

// A block's first 70 characters on one line.
fn head(text: &str) -> String {
    text.chars().take(70).collect::<String>().replace('\n', " ")
}

// The report: the window, then each kind with its forms.
#[must_use]
pub fn report(f: &Figures, from: &str, to: &str) -> String {
    let mut s = format!(
        "window {from} .. {to} (main session)\nprompts {} (karo-hook UserPromptSubmit outputs), Stop summaries {}\n",
        f.prompts, f.stop_summaries
    );
    for (name, t, extra) in [
        ("notes", &f.notes, String::new()),
        ("holds", &f.holds, format!(" ({} alone)", f.alone)),
    ] {
        let _ = writeln!(s, "{name} {}{extra}, {} bytes", t.count, t.bytes);
        for (k, (c, b)) in &t.forms {
            let _ = writeln!(s, "  {k}: {c}, {b} bytes");
        }
    }
    s
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}karo-gate measure hook-output: error: {why}\n"),
        2,
    )
}

// `karo-gate measure hook-output ...`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let p = match parse(
        args,
        &[
            Spec::value("--transcript"),
            Spec::value("--from"),
            Spec::value("--to"),
            Spec::value("--note"),
            Spec::value("--hold"),
            Spec::flag("--list"),
            Spec::flag("--json"),
        ],
    ) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let (from, to) = (p.text("--from", ""), p.text("--to", ""));
    let window = (epoch_iso(from), epoch_iso(to));
    if window.0 <= 0.0 || window.1 <= window.0 {
        return usage("--from and --to take ISO UTC stamps, --from the earlier");
    }
    let (note, hold) = match (
        karo_text::regex::build(p.text("--note", NOTE)),
        karo_text::regex::build(p.text("--hold", HOLD)),
    ) {
        (Ok(n), Ok(h)) => (n, h),
        (Err(e), _) | (_, Err(e)) => return usage(&format!("a pattern that is no regex: {e}")),
    };
    if !p.has("--transcript") {
        return usage("--transcript <the session's transcript> is required");
    }
    let path = Path::new(p.text("--transcript", ""));
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) => return usage(&format!("{}: {e}", path.display())),
    };
    let f = tally(BufReader::new(file), window, &note, &hold);
    let mut out = String::new();
    if p.on("--list") {
        for l in &f.listed {
            let _ = writeln!(out, "{l}");
        }
    }
    if p.on("--json") {
        let row = json!({"window": [from, to], "prompts": f.prompts, "stop_summaries": f.stop_summaries,
                         "notes": f.notes.json(), "holds": f.holds.json(), "alone": f.alone});
        let _ = writeln!(out, "{row}");
    } else {
        out.push_str(&report(&f, from, to));
    }
    reply(out, String::new(), 0)
}

#[cfg(test)]
mod tests;
