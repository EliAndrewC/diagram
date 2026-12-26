// A task ticked in the text of its `tasks.md`, and its research boxes read. Lines and whitespace are split as Python splits them
// (`str.splitlines`, `str.isspace`).

use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_task_base::re;
use l7r_lane_facts::research_boxes::{self, NONE_OWED};
use l7r_lane_facts::switches::DEFERRED_ANSWER;
use l7r_records::features::splitlines;
use l7r_text::py_text::{is_space, repr, strip, SPACE_CLASS};

// Why a tick cannot be made: `Value` is a refusal, exit 2 where `make tick` reports it; `Exit` is `--boxes` with no box to tick, exit 1.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    Value(String),
    Exit(String),
}

static PHYSICAL: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"^[{SPACE_CLASS}]+research:[{SPACE_CLASS}]*physical\b"
    ))
});

// `str.splitlines(keepends=True)`: each line with its own boundary, `\r\n` one boundary.
pub(crate) fn lines_kept(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(|c: char| {
        matches!(
            c,
            '\n' | '\r' | '\x0b' | '\x0c' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    }) {
        let skip = if rest[at..].starts_with("\r\n") {
            2
        } else {
            rest[at..].chars().next().map_or(1, char::len_utf8)
        };
        out.push(&rest[..at + skip]);
        rest = &rest[at + skip..];
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

// `str.lstrip()`.
pub(crate) fn lstrip(text: &str) -> &str {
    text.trim_start_matches(is_space)
}

// A research-box line is any indented checkbox, one or several boxes to a line. It is matched by its shape and never by its text, because
// the set of boxes changes, and a match on an old text would find nothing to tick. A task line itself starts at the margin.
pub(crate) fn is_boxes_line(line: &str) -> bool {
    line.chars().next().is_some_and(is_space) && lstrip(line).starts_with("- [")
}

// A box line carrying the deferred answer: its boxes are answered, not ticked, since a tick would say that a research pass ran.
pub(crate) fn is_answered(line: &str) -> bool {
    is_boxes_line(line) && line.contains(DEFERRED_ANSWER)
}

fn tick_boxes(line: &str) -> String {
    if is_boxes_line(line) {
        research_boxes::ticked(line)
    } else {
        line.to_owned()
    }
}

// The task's line as `^- \[<mark>\] <task>\b` matches it, `marks` the characters the box may hold.
#[must_use]
pub fn task_line(marks: &str, task: &str) -> Regex {
    re(&format!(r"^- \[{marks}\] {}\b", fancy_regex::escape(task)))
}

fn matches(pattern: &Regex, line: &str) -> bool {
    pattern.is_match(line).unwrap_or(false)
}

// The new file text and the ticked task line, or why not. The note replaces the task's `verify:` text whole, but not the research boxes
// below it, which are the task's own lines.
//
// # Errors
// The refusal, as [`Refused`].
pub fn tick(text: &str, task: &str, note: &str, boxes: bool) -> Result<(String, String), Refused> {
    let note = strip(note);
    if note.is_empty() {
        return Err(Refused::Value(
            "the verify note is empty - say what was verified (NOTE=...)".to_owned(),
        ));
    }
    let lines = lines_kept(text);
    let (open, done) = (task_line(" ", task), task_line("x", task));
    let Some(start) = lines.iter().position(|l| matches(&open, l)) else {
        if lines.iter().any(|l| matches(&done, l)) {
            return Err(Refused::Value(format!("{task} is already ticked")));
        }
        return Err(Refused::Value(format!("no open task {task} in tasks.md")));
    };
    let end = (start + 1..lines.len())
        // ...or a heading of any level: a `###` heading and the prose under it are no part of the task above them
        .find(|&i| lines[i].starts_with("- [") || lines[i].starts_with('#'))
        .unwrap_or(lines.len());
    let mut block: Vec<String> = lines[start..end].iter().map(|l| (*l).to_owned()).collect();
    block[0] = format!("- [x]{}", &block[0]["- [ ]".len()..]);
    // the blank lines that separate this task from a section heading are not part of it
    let mut trail: Vec<String> = Vec::new();
    while block.len() > 1 && strip(&block[block.len() - 1]).is_empty() {
        trail.insert(0, block.pop().unwrap_or_default());
    }
    match block.iter().position(|l| lstrip(l).starts_with("verify:")) {
        None => {
            // a task written without a verify line gets one, after its last line
            let last = block.len() - 1;
            if !block[last].ends_with('\n') {
                block[last].push('\n');
            }
            block.push(format!("      verify: DONE. {note}\n"));
        }
        Some(at) => {
            let line = &block[at];
            let indent = line[..line.len() - lstrip(line).len()].to_owned();
            let kept: Vec<String> = block[at + 1..]
                .iter()
                .filter(|l| is_boxes_line(l))
                .cloned()
                .collect();
            block.truncate(at + 1);
            block.extend(kept);
            block[at] = format!("{indent}verify: DONE. {note}\n");
        }
    }
    block.extend(trail);
    if boxes {
        let ticked: Vec<String> = block.iter().map(|l| tick_boxes(l)).collect();
        // asked to tick the boxes and finding none to tick, it refuses rather than report the task ticked
        if ticked == block
            && !block
                .iter()
                .any(|l| is_boxes_line(l) && research_boxes::holds_answer(l))
        {
            return Err(Refused::Exit(format!(
                "--boxes: no research-box line found in {} - is this a `research: physical` task?",
                repr(strip(&block[0]))
            )));
        }
        block = ticked;
    }
    let first = block[0].trim_end_matches('\n').to_owned();
    let new = [
        lines[..start].concat(),
        block.concat(),
        lines[end..].concat(),
    ]
    .concat();
    Ok((new, first))
}

// PROCESS: RESEARCH_WAITS_ON_SWITCH.boxes_answered
// Why `task` may not be ticked: a `research: physical` task with a research box unticked, unless this tick ticks them (`--boxes`). Without
// this only the gate's research-box test sees it, after the push, on the next landing.
//
// A box answered `deferred: UNRESEARCHED` on its line is no refusal while the research switch is `deferred` (`research_deferred`,
// `l7r_lane_facts::switches`). While it is `open` the answer is refused, `--boxes` or not, since `--boxes` does not tick an answered box and the
// standing rule (`checks`' `documents/research_boxes.rs`) accepts it whatever the switch says.
//
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.box_none_owed
// A check's box answered `none owed: <why>` (`l7r_lane_facts::research_boxes`) is no refusal, whatever the switch says.
#[must_use]
pub fn boxes_refusal(text: &str, task: &str, boxes: bool, research_deferred: bool) -> String {
    let lines = splitlines(text);
    let any = task_line("[ xX]", task);
    let Some(at) = lines.iter().position(|l| matches(&any, l)) else {
        return String::new();
    };
    let rest = &lines[at + 1..];
    let k = rest
        .iter()
        .position(|l| l.starts_with("- [") || l.starts_with('#'))
        .unwrap_or(lines.len());
    let block: Vec<&str> = std::iter::once(lines[at])
        .chain(rest.iter().take(k).copied())
        .collect();
    if !block.iter().any(|l| matches(&PHYSICAL, l)) {
        return String::new();
    }
    let open = |l: &&str| is_boxes_line(l) && l.contains("- [ ]");
    if block[1..].iter().any(|l| open(l) && is_answered(l)) && !research_deferred {
        return format!("{task} answers a research box `{DEFERRED_ANSWER}`, but the research switch is open - run the research pass and tick the box (BOXES=1), or, if the GM defers research, make research-deferred REASON=\"<the GM's words>\" first (make switches shows it)");
    }
    if boxes
        || !block[1..]
            .iter()
            .any(|l| is_boxes_line(l) && research_boxes::unanswered(l))
    {
        return String::new();
    }
    let answer = if research_deferred {
        format!("; the research switch is deferred, so a box may instead be answered `{DEFERRED_ANSWER}` on its line, the decision drawn UNRESEARCHED onto make research-backlog")
    } else {
        String::new()
    };
    format!("{task} is a `research: physical` task with a research box unticked - verify each, then tick with BOXES=1 (make tick F=<n> T={task} BOXES=1 NOTE=..., or make land ... BOXES=1); a check of the record that had nothing to read is answered on its own box, `- [ ] <check> confirmed  {NONE_OWED} <why>`{answer}")
}

#[cfg(test)]
mod tests;
