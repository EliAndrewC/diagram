// PROCESS: COORDINATOR_HANDOVER_NOTE.handover_by_hand
//
// `make coordinator-handover`: THE COORDINATING SESSION'S STATE, WRITTEN BY HAND. A compaction's summary can lose a state or the GM's
// words, so the session or the GM runs this when a record that outlives the summary is wanted. It writes, under `<git common
// dir>/karo-handover/<utc>.md`:
//
// - the open owed items (`make owed`) and what waits on the GM (`make gm-review`);
// - the builders in flight (`make task-progress`) and the pool (`make builder-trees`);
// - the landing lane's batches and repairs (`make lane`), the queues (`make queue`) and the knobs (`make tiers`);
// - each held pool tree's task with its brief's file, the newest brief in the session's scratchpad whose marker line names that task;
// - the GM's own messages (`karo_os::transcript::gm_messages`), newest last: his standing directions as he gave them, since a reader
//   needs his words and not a summary of them.
//
// Each state's section is the make target's own output, so there is one reading of each state and never a second. A section is cut at
// [`SECTION_LINES`] lines, the GM's messages at the last [`GM_MESSAGES`].
//
// WHICH MESSAGES. Each handover is a line of `log.jsonl`: its time, session, context, file, transcript and the GM's messages it kept
// (`gm`). The next one takes, in order:
// - the `gm` of the last line, whichever session wrote it, so that a direction outlives a change of session;
// - where that line is another session's, the words that session's transcript holds from the line's time on, which no handover has yet;
// - the session's own transcript, from its own last handover on, or from the start where it has none. Where another session's handover
//   followed its own, and its own line names its transcript, that one has carried its words up to then, so the reading starts at that
//   later time.
//
// The session and its transcript are found from the note the coordinating session's Stop hook leaves (`karo_lane::handover::seen`);
// `--transcript` and `--session` override it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_lane::handover;
use serde_json::json;

use super::reply;
use crate::Reply;

// The sections: a heading and the make target that prints it.
pub const SECTIONS: [(&str, &str); 7] = [
    ("Owed items", "owed"),
    ("Waiting on the GM", "gm-review"),
    ("Builders in flight", "task-progress"),
    ("The pool", "builder-trees"),
    ("The landing lane: batches and repairs", "lane"),
    ("The queues", "queue"),
    ("The knobs", "tiers"),
];

// PROCESS: COORDINATOR_HANDOVER_NOTE.states_from_targets
// A section's lines at most: a guess, above the longest section seen when it was set.
pub const SECTION_LINES: usize = 150;

// The GM's last messages kept: a guess.
// PROCESS: COORDINATOR_HANDOVER_NOTE.gm_words_carried
pub const GM_MESSAGES: usize = 30;

// One message's characters at most: a guess.
// PROCESS: COORDINATOR_HANDOVER_NOTE.gm_words_carried
const MESSAGE_CHARS: usize = 2000;

// What the command reads, each with its default.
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

// `karo-gate measure handover --root <clone> [--transcript <path>] [--session <id>] [--make <program>] [--tmp <dir>]`.
#[must_use]
pub fn cli(args: &[String], now: u64) -> Reply {
    match ask_of(args) {
        Ok(ask) => write(&ask, now),
        Err(why) => reply(String::new(), format!("karo-gate measure handover: {why}\nusage: karo-gate measure handover --root <clone> [--transcript <path>] [--session <id>] [--make <program>] [--tmp <dir>]\n"), 2),
    }
}

// The handover written and logged for `ask` at `now`.
fn write(ask: &Ask, now: u64) -> Reply {
    // (eager: every test's clone has its git directory, so a closure here is a line no test reaches)
    let common = karo_text::layout::common_dir(&ask.root).unwrap_or(ask.root.join(".git"));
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
    let tokens = karo_lane_facts::context::context(Path::new(&transcript)).unwrap_or(0);
    let utc = karo_os::iso::utc(now);
    let log = handover::log(&common);
    let own = log
        .iter()
        .rposition(|l| l["session"].as_str() == Some(session.as_str()));
    let since = own
        .and_then(|i| log[i]["utc"].as_str().map(str::to_owned))
        .unwrap_or_default();
    // where the line after the session's own last handover is another session's, that one read this transcript up to its own `utc` and
    // passed the words on in its `gm`, so the session's own read starts there and no word comes twice. This holds only where the
    // session's own line names this transcript, as `carried` reads it; a line without one was not read by the handover after it
    let from = own
        .filter(|&i| log[i]["transcript"].as_str() == Some(transcript.as_str()))
        .and_then(|i| log.get(i + 1))
        .and_then(|l| l["utc"].as_str().map(str::to_owned))
        .unwrap_or_else(|| since.clone());
    let mut doc = format!(
        "# Coordinator handover, {utc}\n\nThe coordinating session {session} wrote this at {}k tokens of context. Read it whole where a \
compaction's summary lost a state or the GM's words - each section below is its make target's output as it stood, run the target again for the state now.\n",
        tokens / 1000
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
                &json!({"utc": utc, "session": session, "tokens": tokens, "file": file, "gm": gm, "transcript": transcript}),
            )
        });
    if let Err(e) = wrote {
        return reply(
            String::new(),
            format!(
                "karo-gate measure handover: {} not written: {e}\n",
                file.display()
            ),
            1,
        );
    }
    reply(
        format!(
            "handover written: {}\nRead it after a compaction that lost a state or the GM's words.\n",
            file.display()
        ),
        String::new(),
        0,
    )
}

// The GM's messages the previous handover carries forward, so that his standing directions reach past one generation. The last log line
// is any session's, since a session after `/clear` has a new id. They are its line's `gm`, oldest first, then, where that line is another
// session's, the words of its transcript from the line's `utc` on: what he said between that handover and `/clear`, which no handover
// holds. A line that names no `transcript` adds none.
// PROCESS: COORDINATOR_HANDOVER_NOTE.gm_words_carried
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

// The GM's messages in the transcript at `path` from `since` (ISO UTC; all where empty) on; `None` where it cannot be read.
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
    Some(karo_os::transcript::gm_messages(&kept))
}

fn since_words(since: &str) -> String {
    if since.is_empty() {
        String::new()
    } else {
        format!(" since its last handover ({since})")
    }
}

// The make target `target`'s output in the root, cut at [`SECTION_LINES`]; the failure to run it said in its place.
// PROCESS: COORDINATOR_HANDOVER_NOTE.states_from_targets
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

// Each held pool tree's task and the newest brief in the session's scratchpad whose marker line names it.
fn briefs(common: &Path, tmp: &Path, session: &str) -> String {
    let held: Vec<_> = karo_text::builder_pool::read(common)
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

// The session's brief files, `<tmp>/claude-*/*/<session>/scratchpad/briefs/*.txt`, newest first, each with its first line.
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

// The GM's messages to keep: `carried` (the previous handover's, oldest first) then the transcript's since `since` (ISO UTC; all
// where empty), the last [`GM_MESSAGES`] of them, each cut at [`MESSAGE_CHARS`] - the section's text, and the kept messages for the
// log line the next handover carries.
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
