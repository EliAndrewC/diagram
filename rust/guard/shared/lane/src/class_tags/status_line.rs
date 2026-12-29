// PROCESS: BUILDER_SCHEDULING_POLICY.status_line_bug_next
// A BUG OF THE STATUS LINE: a `[bugfix]` box whose line names a file of the status line, in its title or its `touches`, or whose title says
// so in its opening clause. It ranks right after the showstoppers, is filed as critical, and is worked while only designated work is.
//
// WHY THE LINE IS READ: a tag of its own would be one field more to fill in, and a bug filed without it would wait as any other does.
//
// THE FILES are those that serve the status line alone. What it shares with other readers (the lane's log, the pool's record) is left
// out, since most bugs there never reach it; one that does says so in its title.
//
// THE TITLE is read up to its first `: `, where a title says what is wrong. Past it stand the details, in which a bug of another thing
// names the status line as where it was seen. Of the 12 bugs that named it or its files on 2026-12-29, 7 had it in the opening
// clause and 2 named a file: all 9 its own. The other 3 were of other things.

use karo_records::features::line_tags;

// The files of the status line, and the folder of its modules.
const FILES: [&str; 5] = [
    ".settings/status-line.jinja",
    "scripts/statusline-segment",
    "rust/gate/crates/lane/src/segment.rs",
    "rust/gate/crates/lane/src/segment/",
    "rust/guard/shared/queue/src/builder_queue/policy/count.rs",
];

// Its name, as titles write it.
const NAMES: [&str; 3] = ["status line", "status-line", "statusline"];

// Does the task's line `title` name the status line as what it is about, whatever its class?
#[must_use]
pub fn about(title: &str) -> bool {
    let words = line_tags::words(title).to_lowercase();
    let opening = words.split(": ").next().unwrap_or_default();
    FILES.iter().any(|f| title.contains(f)) || NAMES.iter().any(|n| opening.contains(n))
}

// Is a task a bug of the status line? `title` is the line after the id.
#[must_use]
pub fn bug(title: &str) -> bool {
    super::bugfix(title) && about(title)
}

#[cfg(test)]
mod tests;
