// A red check's whole output, handed to the builder after the call that met it, where the call printed only a part.

use std::collections::HashSet;

use serde_json::Value;

// The most bytes of output one call is handed. The harness keeps only a preview of a context past 10,000 characters, and the lines
// around the output need some of them; the longest of the 189 reds the trees held on 2026-12-29 was 8,934 bytes, the middle one 1,145.
// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.red_output_given_whole
const MOST: usize = 9_000;

// One red a call was answered with, from the stand-in's line of five words.
pub(super) struct Red {
    // kept from an earlier call: asked again on the same code, so only to read it
    pub(super) again: bool,
    goals: String,
    exit: String,
    file: String,
}

// The reds among the stand-in's lines.
pub(super) fn of(lines: &str) -> Vec<Red> {
    let words = lines.lines().map(|l| l.split('\t').collect::<Vec<_>>());
    words
        .filter(|w| w.len() == 5)
        .map(|w| Red {
            again: w[0] == "read",
            goals: w[1].to_owned(),
            exit: w[2].to_owned(),
            file: w[4].to_owned(),
        })
        .collect()
}

// All that the call itself gave the builder: its two streams, or the error of a call that failed.
pub(super) fn printed(input: &Value) -> String {
    let given = [
        "/tool_response/stdout",
        "/tool_response/stderr",
        "/tool_response",
        "/error",
    ];
    let texts = given.iter().filter_map(|at| input.pointer(at)?.as_str());
    texts.collect::<Vec<_>>().join("\n")
}

// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.red_output_given_whole
// The output of each red of which `printed` lacks a line, and a line saying what this is; none where the builder has it all.
pub(super) fn handed(reds: &[Red], printed: &str) -> Option<String> {
    let had: HashSet<&str> = printed.lines().map(str::trim).collect();
    let room = MOST / reds.len().max(1);
    let mut told = Vec::new();
    for red in reds {
        let bytes = std::fs::read(&red.file).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes);
        let whole = |l: &str| l.trim().is_empty() || had.contains(l.trim());
        if text.lines().all(whole) {
            continue;
        }
        told.push(format!(
            "last-run: `make {}` was red (exit {}) and your call showed only part of its output, so here is all of it; do not ask again to \
             read more:\n{}",
            red.goals,
            red.exit,
            fitted(text.trim_end(), room, &red.file)
        ));
    }
    (!told.is_empty()).then(|| told.join("\n\n"))
}

// `text` whole where it is within `room` bytes, else its first and its last lines, half the room each, with the command between them that
// prints the rest: a `tail` hides the top and a `head` the bottom.
fn fitted(text: &str, room: usize, file: &str) -> String {
    if text.len() <= room {
        return text.to_owned();
    }
    let lines: Vec<&str> = text.lines().collect();
    let within = |lines: &mut dyn Iterator<Item = &&str>| {
        let mut left = room / 2;
        let fits = |l: &&&str| {
            let more = left.checked_sub(l.len() + 1);
            left = more.unwrap_or(0);
            more.is_some()
        };
        lines.take_while(fits).count()
    };
    let top = within(&mut lines.iter());
    let end = lines.len() - within(&mut lines.iter().rev());
    format!(
        "{}\n... {} lines left out: `sed -n '{},{end}p' {file}`\n{}",
        lines[..top].join("\n"),
        end - top,
        top + 1,
        lines[end..].join("\n")
    )
}

#[cfg(test)]
mod tests;
