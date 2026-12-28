// The short reading of one fix by a small model: whether it mended a bug, and which of the commits blame names brought it.

use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

use l7r_lane_facts::knobs::{clone_of, value};
use l7r_os::tool;
use serde_json::Value;

use super::blame::{stood_before, Line};
use super::fixes::{Commit, Task};

const SYSTEM: &str = include_str!("reader.txt");
// The setting of the model that reads, and its default.
const KNOB: &str = "bug-reader-model";
// no setting: the default of the setting above, which `make tiers SET=` moves
const MODEL: &str = "haiku";

// The longest a read is waited for.
// PROCESS: GUESS
const LIMIT: Duration = Duration::from_secs(90);
// How much a read is given: of the fix's change in characters, of a commit's lines in lines, of a line in characters.
// PROCESS: GUESS
const CHANGE: usize = 14_000;
// PROCESS: GUESS
const LINES: usize = 12;
// PROCESS: GUESS
const WIDE: usize = 180;

// A model's reply to a prompt; None where the read failed.
pub type Reader<'a> = &'a (dyn Fn(&str) -> Option<String> + Sync);

// What the reader said of a fix, `brought` by the places of the commits it was shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub bug: bool,
    pub brought: Vec<usize>,
    pub sure: String,
    pub why: String,
}

// The model that reads in the clone holding `root` ([`KNOB`]); the default where the record does not read.
#[must_use]
pub fn model(root: &Path) -> String {
    let common = l7r_text::layout::common_dir(root);
    let set = common.and_then(|c| value(&clone_of(&c), KNOB).ok());
    set.unwrap_or_else(|| MODEL.to_owned())
}

// One read by `model`, with no tool, setting, hook or server of the account's.
// Its unchanging text is the whole system prompt and nothing of the account's is loaded, so the lane's flags would drop nothing more:
// with `--disable-slash-commands` a read wrote the same tokens (S1635).
#[must_use]
pub fn small(model: &str, prompt: &str) -> Option<String> {
    asked("claude", model, prompt)
}

fn asked(program: &str, model: &str, prompt: &str) -> Option<String> {
    let args = [
        "-p",
        prompt,
        "--model",
        model,
        "--tools",
        "",
        "--setting-sources",
        "",
        "--settings",
        r#"{"disableAllHooks":true}"#,
        "--no-session-persistence",
        "--strict-mcp-config",
        "--output-format",
        "json",
        "--system-prompt",
        SYSTEM,
    ];
    let said = tool::ask_within(&std::env::temp_dir(), program, &args, LIMIT);
    let reply: Value = serde_json::from_str(&said.out).ok()?;
    Some(reply["result"].as_str()?.to_owned())
}

// The letter of the commit at `place`.
fn letter(place: usize) -> char {
    ('A'..='Z').nth(place).unwrap_or('Z')
}

fn listed(out: &mut String, head: &str, lines: &[&str]) {
    let _ = writeln!(out, "{head}");
    for line in lines.iter().take(LINES) {
        let line: String = line.chars().take(WIDE).collect();
        let _ = writeln!(out, "    {line}");
    }
    if lines.len() > LINES {
        let _ = writeln!(out, "    ... {} more", lines.len() - LINES);
    }
}

// The prompt of `task`: its title, what it says was wrong, its change and the commits `by`.
pub fn prompt(root: &Path, task: &Task, change: &str, by: &[(&Commit, &[Line])]) -> String {
    let mut out = format!("THE TASK: {}\n", task.title);
    if task.tagged {
        out.push_str("It was filed as the mend of a bug.\n");
    }
    if !task.wrong.is_empty() {
        let _ = writeln!(out, "WHAT IT SAYS WAS WRONG: {}", task.wrong);
    }
    let shown: String = change.chars().take(CHANGE).collect();
    let cut = if shown.len() < change.len() {
        "\n(cut here)"
    } else {
        ""
    };
    let _ = writeln!(out, "\nTHE CHANGE:\n{shown}{cut}\n\nTHE EARLIER COMMITS:");
    if by.is_empty() {
        out.push_str("none: the change took no line away\n");
    }
    for (place, (commit, lines)) in by.iter().enumerate() {
        let _ = writeln!(out, "\n{}. {}", letter(place), commit.subject);
        let own: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
        listed(&mut out, "  its lines that the change took away:", &own);
        let before = stood_before(root, &commit.sha, lines);
        let before: Vec<&str> = before.iter().map(String::as_str).collect();
        if before.is_empty() {
            out.push_str("  before it nothing stood there\n");
        } else {
            listed(&mut out, "  what stood there before it:", &before);
        }
    }
    out
}

// What a `reply` of a read that was shown `n` commits says, None where it is not in the form asked for. A bug with no commit named is one
// the reader cannot tell of, whatever it says of how sure it is.
pub fn said(reply: &str, n: usize) -> Option<Said> {
    let (from, to) = (reply.find('{')?, reply.rfind('}')?);
    let v: Value = serde_json::from_str(reply.get(from..=to)?).ok()?;
    let sure = v["sure"].as_str()?;
    if !["sure", "likely", super::CANNOT].contains(&sure) {
        return None;
    }
    let letters = v["brought"].as_array()?.iter().filter_map(Value::as_str);
    let places = letters.filter_map(|l| (0..n).find(|p| l.trim() == letter(*p).to_string()));
    let mut brought: Vec<usize> = places.collect();
    if sure == super::CANNOT {
        brought.clear();
    }
    let sure = if brought.is_empty() {
        super::CANNOT
    } else {
        sure
    };
    Some(Said {
        bug: v["bug"].as_bool()?,
        sure: sure.to_owned(),
        brought,
        why: v["why"].as_str().unwrap_or_default().to_owned(),
    })
}
