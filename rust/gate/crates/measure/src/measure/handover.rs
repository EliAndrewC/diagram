//! `make coordinator-handover` (feature 470 T59): THE STATE A FRESH COORDINATING SESSION RESTARTS FROM. The session's context grew past
//! 400k-590k tokens, re-read on every call (2026-12-02: cache reads 87-93% of its input-equivalent cost; the reviewer notes' fiftieth
//! entry), so past the knob `handover-at` (`l7r_shared::tiers::handover_at`, a GUESS of 200k) the pool-idle Stop rule holds the
//! session until this has written, under `<git common dir>/l7r-handover/<utc>.md`:
//!
//! - the open owed items (`make owed`) and what waits on the GM (`make gm-review`);
//! - the builders in flight (`make task-progress`), each held pool tree's task with its brief's file (the newest brief in the
//!   session's scratchpad whose marker line names that task), and the pool (`make builder-trees`);
//! - the landing lane's batches and repairs (`make lane`), the queues (`make queue`) and the knobs (`make tiers`);
//! - the GM's own messages to the session since its last handover (`l7r_shared::transcript::gm_messages`), his standing directions
//!   as he gave them - the fresh session reads his words, never a summary of them - after the previous handover's own (its log
//!   line's `gm`, any session's), so a direction outlives a `/clear` (review f200), then - where that line is another
//!   session's - that session's transcript from its handover on (the line's `transcript`, 470 T89: words given between a handover and
//!   `/clear`), newest last under the same bounds; where a session's own last handover is followed by another session's, its own
//!   transcript is read from that line's `utc` on, the words before it already in that line's `gm` (review f209).
//!
//! Each section is the make target's own output, read whole by the fresh session as the old one read it: one reading of each state,
//! never a second. A section is cut at [`SECTION_LINES`] lines (a GUESS), the GM's messages at the last [`GM_MESSAGES`] of them.
//! The session is found from the Stop rule's note (`l7r_shared::handover::seen`; `--transcript` and `--session` over it). Each
//! handover is a line of `log.jsonl` - its time, session, context and threshold - which the Stop rule reads to pass, and where the
//! cost per closed task before and after is cut.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_shared::handover;
use serde_json::json;

use super::reply;
use crate::Reply;

/// The sections: a heading and the make target that prints it.
pub const SECTIONS: [(&str, &str); 7] = [
    ("Owed items", "owed"),
    ("Waiting on the GM", "gm-review"),
    ("Builders in flight", "task-progress"),
    ("The pool", "builder-trees"),
    ("The landing lane: batches and repairs", "lane"),
    ("The queues", "queue"),
    ("The knobs", "tiers"),
];

/// A section's lines at most (a GUESS: the largest of these on 2026-12-02 was under it).
pub const SECTION_LINES: usize = 150;

/// The GM's last messages kept (a GUESS).
pub const GM_MESSAGES: usize = 30;

/// One message's characters at most.
const MESSAGE_CHARS: usize = 2000;

/// What the command reads, each with its default.
struct Ask {
    root: PathBuf,
    transcript: Option<String>,
    session: Option<String>,
    make: String,
    tmp: PathBuf,
}

fn ask_of(args: &[String]) -> Result<Ask, String> {
    let mut ask = Ask {
        root: PathBuf::new(),
        transcript: None,
        session: None,
        make: "make".to_owned(),
        tmp: PathBuf::from("/tmp"),
    };
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it
            .next()
            .ok_or_else(|| format!("{flag} wants a value"))?
            .clone();
        match flag.as_str() {
            "--root" => ask.root = PathBuf::from(value),
            "--transcript" => ask.transcript = Some(value),
            "--session" => ask.session = Some(value),
            "--make" => ask.make = value,
            "--tmp" => ask.tmp = PathBuf::from(value),
            other => return Err(format!("no flag {other}")),
        }
    }
    if ask.root.as_os_str().is_empty() {
        return Err("--root is required".to_owned());
    }
    Ok(ask)
}

/// `l7r-gate measure handover --root <clone> [--transcript <path>] [--session <id>] [--make <program>] [--tmp <dir>]`.
#[must_use]
pub fn cli(args: &[String], now: u64) -> Reply {
    match ask_of(args) {
        Ok(ask) => write(&ask, now),
        Err(why) => reply(String::new(), format!("l7r-gate measure handover: {why}\nusage: l7r-gate measure handover --root <clone> [--transcript <path>] [--session <id>] [--make <program>] [--tmp <dir>]\n"), 2),
    }
}

/// The handover written and logged for `ask` at `now`.
fn write(ask: &Ask, now: u64) -> Reply {
    // (eager: every test's clone has its git directory, so a closure here is a line no test reaches)
    let common = l7r_shared::layout::common_dir(&ask.root).unwrap_or(ask.root.join(".git"));
    let seen = handover::seen(&common);
    let session = ask
        .session
        .clone()
        .or_else(|| seen.as_ref().map(|s| s.session.clone()))
        .unwrap_or_default();
    let transcript = ask
        .transcript
        .clone()
        .or_else(|| seen.as_ref().map(|s| s.transcript.clone()))
        .unwrap_or_default();
    let tokens = l7r_shared::context::context(Path::new(&transcript)).unwrap_or(0);
    let at = l7r_shared::tiers::handover_at(&common);
    let utc = handover::utc(now);
    let log = handover::log(&common);
    let own = log
        .iter()
        .rposition(|l| l["session"].as_str() == Some(session.as_str()));
    let since = own
        .and_then(|i| log[i]["utc"].as_str().map(str::to_owned))
        .unwrap_or_default();
    // review f209: the line after the session's own last handover is another session's, which read this transcript up to its
    // own `utc` (470 T89) and passed those words on in its `gm` - so the session's own read starts there, never twice (A, B, A);
    // review f210: only where the session's own line names this transcript, as `carried` reads it - a line from before T89 has none
    let from = own
        .filter(|&i| log[i]["transcript"].as_str() == Some(transcript.as_str()))
        .and_then(|i| log.get(i + 1))
        .and_then(|l| l["utc"].as_str().map(str::to_owned))
        .unwrap_or_else(|| since.clone());
    let mut doc = format!(
        "# Coordinator handover, {utc}\n\nThe coordinating session {session} handed over at {}k tokens of context (handover-at {}k). You are its fresh session: \
read this file whole, then coordinate from it - each section below is its make target's output as it stood, run the target again for the state now.\n",
        tokens / 1000,
        at / 1000
    );
    for (heading, target) in SECTIONS {
        let _ = write!(
            doc,
            "\n## {heading} (make {target})\n\n```\n{}```\n",
            section(ask, target)
        );
    }
    let _ = write!(
        doc,
        "\n## Briefs of the builders in flight\n\n{}",
        briefs(&common, &ask.tmp, &session)
    );
    let carried = carried(&common, &session);
    let (words, gm) = gm_words(&transcript, &from, &carried);
    let _ = write!(
        doc,
        "\n## The GM's messages to the session{}\n\n{words}",
        since_words(&since)
    );
    let file = handover::dir(&common).join(format!("{}.md", utc.replace([':', '-'], "")));
    let wrote = std::fs::create_dir_all(handover::dir(&common))
        .and_then(|()| std::fs::write(&file, &doc))
        .and_then(|()| {
            handover::logged(
                &common,
                &json!({"utc": utc, "session": session, "tokens": tokens, "at": at, "file": file, "gm": gm, "transcript": transcript}),
            )
        });
    if let Err(e) = wrote {
        return reply(
            String::new(),
            format!(
                "l7r-gate measure handover: {} not written: {e}\n",
                file.display()
            ),
            1,
        );
    }
    reply(
        format!(
            "handover written: {}\nNow end the turn asking the GM to /clear: the fresh session's start is handed this file (470 T87). Where it is not, paste:\n  Read {} whole - the coordinator handover - and resume coordinating from it.\n",
            file.display(),
            file.display()
        ),
        String::new(),
        0,
    )
}

/// The GM's messages the previous handover carries forward (review f200: his standing directions reach past one generation; the
/// last log line is any session's, since a fresh session after `/clear` has a new id): its line's `gm`, oldest first, then - where
/// that line is another session's - its transcript from the line's `utc` on (470 T89, review f202: the words given to it after its
/// handover was written and before `/clear`, which no handover held). A line with no `transcript` (one written before T89) adds none.
fn carried(common: &Path, session: &str) -> Vec<String> {
    let Some(last) = handover::log(common).pop() else {
        return Vec::new();
    };
    let mut out: Vec<String> = last["gm"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m.as_str().map(str::to_owned))
        .collect();
    if last["session"].as_str() != Some(session) {
        if let Some(path) = last["transcript"].as_str() {
            out.extend(transcript_gm(path, last["utc"].as_str().unwrap_or("")).unwrap_or_default());
        }
    }
    out
}

/// The GM's messages in the transcript at `path` from `since` (ISO UTC; all where empty) on; `None` where it cannot be read.
fn transcript_gm(path: &str, since: &str) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(path).ok()?;
    let kept = text
        .lines()
        .filter(|l| {
            since.is_empty()
                || serde_json::from_str::<serde_json::Value>(l)
                    .ok()
                    .and_then(|v| v["timestamp"].as_str().map(|t| t >= since))
                    .unwrap_or(true)
        })
        .fold(String::new(), |mut s, l| {
            let _ = writeln!(s, "{l}");
            s
        });
    Some(l7r_shared::transcript::gm_messages(&kept))
}

fn since_words(since: &str) -> String {
    if since.is_empty() {
        String::new()
    } else {
        format!(" since its last handover ({since})")
    }
}

/// The make target `target`'s output in the root, cut at [`SECTION_LINES`]; the failure to run it said in its place.
fn section(ask: &Ask, target: &str) -> String {
    let out = std::process::Command::new(&ask.make)
        .args(["--no-print-directory", "-C"])
        .arg(&ask.root)
        .arg(target)
        // every queue of this repository, never the one feature the session's environment names
        .env_remove("SPECIFY_FEATURE")
        .output();
    let text = match out {
        Ok(o) => format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
        Err(e) => format!("({} {target} did not run: {e})\n", ask.make),
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut kept = lines
        .iter()
        .take(SECTION_LINES)
        .fold(String::new(), |mut s, l| {
            let _ = writeln!(s, "{l}");
            s
        });
    if lines.len() > SECTION_LINES {
        let _ = writeln!(
            kept,
            "({} more lines: make {target})",
            lines.len() - SECTION_LINES
        );
    }
    kept
}

/// Each held pool tree's task and the newest brief in the session's scratchpad whose marker line names it.
fn briefs(common: &Path, tmp: &Path, session: &str) -> String {
    let held: Vec<_> = l7r_shared::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free())
        .collect();
    if held.is_empty() {
        return "none: no pool tree is held.\n".to_owned();
    }
    let all = brief_files(tmp, session);
    held.iter().fold(String::new(), |mut out, t| {
        let named = format!("BUILDER-BRIEF {} {} ", t.feature, t.tasks.join(","));
        let file = all
            .iter()
            .find(|(_, first)| first.starts_with(&named))
            .map_or_else(
                || "no brief file found in the session's scratchpad".to_owned(),
                |(p, _)| p.display().to_string(),
            );
        let _ = writeln!(
            out,
            "- {} {} on {}, since {}: {file}",
            t.feature,
            t.tasks.join(","),
            t.tree.display(),
            t.since
        );
        out
    })
}

/// The session's brief files, `<tmp>/claude-*/*/<session>/scratchpad/briefs/*.txt`, newest first, each with its first line.
fn brief_files(tmp: &Path, session: &str) -> Vec<(PathBuf, String)> {
    let dirs = |p: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(p)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect()
    };
    let mut found: Vec<(std::time::SystemTime, PathBuf, String)> = Vec::new();
    let users = dirs(tmp).into_iter().filter(|p| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("claude-"))
    });
    for project in users.flat_map(|u| dirs(&u)) {
        for file in dirs(&project.join(session).join("scratchpad/briefs")) {
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            let first = text.lines().next().unwrap_or("").to_owned() + " ";
            let when = std::fs::metadata(&file)
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            found.push((when, file, first));
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, p, f)| (p, f)).collect()
}

/// The GM's messages to keep: `carried` (the previous handover's, oldest first) then the transcript's since `since` (ISO UTC; all
/// where empty), the last [`GM_MESSAGES`] of them, each cut at [`MESSAGE_CHARS`] - the section's text, and the kept messages for the
/// log line the next handover carries.
fn gm_words(transcript: &str, since: &str, carried: &[String]) -> (String, Vec<String>) {
    let own = transcript_gm(transcript, since);
    let all: Vec<String> = carried
        .iter()
        .cloned()
        .chain(own.clone().unwrap_or_default())
        .map(|m| {
            let cut: String = m.chars().take(MESSAGE_CHARS).collect();
            if cut.len() < m.len() {
                cut + " (cut)"
            } else {
                cut
            }
        })
        .collect();
    let skip = all.len().saturating_sub(GM_MESSAGES);
    let kept = all[skip..].to_vec();
    let mut out = if own.is_none() {
        "none read: no transcript of the session was noted (its Stop writes it; --transcript names one).\n".to_owned()
    } else {
        String::new()
    };
    if kept.is_empty() {
        if out.is_empty() {
            out.push_str("none.\n");
        }
        return (out, kept);
    }
    if !out.is_empty() {
        out.push('\n');
    }
    if skip > 0 {
        let _ = writeln!(out, "({skip} earlier messages left out)\n");
    }
    let from_before = carried.len().saturating_sub(skip);
    if from_before > 0 {
        let _ = writeln!(
            out,
            "(the first {from_before} carried from the previous handover)\n"
        );
    }
    for m in &kept {
        let _ = writeln!(out, "- {m}");
    }
    (out, kept)
}

#[cfg(test)]
mod tests;
