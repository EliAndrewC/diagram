// WHAT A LOOP WAITS ON: the files whose dead writer means that it never ends (`Procs::stale_waiters`). A file is one only where it stands
// in a loop's condition, or in the body of a loop whose condition is always true, which is where its `break` is. A file named beside
// the loop, or read in the body of a loop that a process or a clock ends, may be finished long since. Asked of every path in the
// command, the notice was said 15 times on 2026-12-24, and wrong wherever its loop was found: a log read once the loop's process had
// ended, a list the loop reads, a task's own output, and the kernel's `memory.stat`, which no process writes.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{expanded, WATCHED_PATH};

// A loop: its condition, then its body to the next `done`.
static WAIT: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"(?s)\b(?:until|while)\b(.*?)[;\n]\s*do\b(.*?)(?:[;\n]\s*done\b|\z)")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// Whether the condition `head` never ends its loop: `true`, `:` or a `sleep`.
fn always(head: &str) -> bool {
    let head = head.trim();
    ["true", ":"].contains(&head) || head.starts_with("sleep ")
}

// The files the loops of the command line `cmd` wait on, its simple assignments expanded, each once and in order; none of the kernel's.
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported`
pub(super) fn files(cmd: &str) -> Vec<String> {
    let text = expanded(cmd);
    let mut out: Vec<String> = Vec::new();
    for c in WAIT.captures_iter(&text).map_while(Result::ok) {
        let read = if always(&c[1]) { &c[2] } else { &c[1] };
        for m in WATCHED_PATH.find_iter(read).map_while(Result::ok) {
            let path = m.as_str();
            let kernel = path.starts_with("/proc/") || path.starts_with("/sys/");
            if !kernel && !out.iter().any(|o| o == path) {
                out.push(path.to_owned());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
