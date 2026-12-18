// A KEPT LINE CARRIES ITS TIME, AND A STAND SAYS IT (477 T91): each line of a kept file (`rust-checks/<check>-<crate>`, the binaries
// that passed, a coverage run's binaries) is a key and the second, past the epoch, it was kept - `<key> <secs>` - and a crate whose
// key stands says when: `<check> unchanged on <crate> - its last green result stands (kept 2026-12-06T12:48:34Z, 3 min ago)`.
//
// WHY: 477 T86's builder read a stand on its own `make builder-checks` run 1 green (12:48:29-34Z, its test lines cut off by
// `tail -8` under a file-scale red, the log then overwritten by run 2) as stale and filed T87, which found no stale key
// (`/diagram/.git/l7r-reports/477-T87.md`); the line named no time a reader could set beside their own runs. The kept file's mtime,
// the task line's first thought, would not do: a later green of another key (an edit tried and taken back) moves it past the
// standing key's own, and a stand on a passed binary writes the file as it stands. A line kept before T91 has no time: its key still
// stands, and the stand says its time is not recorded.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

// The lines a kept file holds, the last eight (a GUESS knob since 449 T93: an edit tried and taken back finds its earlier green).
// PROCESS: GUESS
const KEEP: usize = 8;

// Now, in seconds past the epoch.
pub(super) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

// A kept line's key, its time left off.
pub(super) fn key_of(line: &str) -> &str {
    line.split_once(' ').map_or(line, |(key, _)| key)
}

// When a kept line was kept, where it says.
pub(super) fn time_of(line: &str) -> Option<u64> {
    line.split_once(' ')?.1.parse().ok()
}

// The line of `lines` keeping `key`, where one does.
pub(super) fn line_of<'a>(lines: &'a [String], key: &str) -> Option<&'a String> {
    lines.iter().find(|l| key_of(l) == key)
}

// The lines of a kept file, oldest first.
pub(super) fn kept_lines(path: Option<&Path>) -> Vec<String> {
    path.and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

// Add the key `new` to a kept file's lines, kept at `at` (none: a stand on a line that names no time keeps its key with none), the
// last eight kept.
pub(super) fn keep_line(
    path: Option<&Path>,
    mut lines: Vec<String>,
    new: Option<String>,
    at: Option<u64>,
) {
    if let (Some(path), Some(new)) = (path, new) {
        lines.retain(|l| key_of(l) != new);
        lines.push(at.map_or_else(|| new.clone(), |at| format!("{new} {at}")));
        let from = lines.len().saturating_sub(KEEP);
        let _ = std::fs::create_dir_all(path.parent().unwrap_or(path));
        let _ = std::fs::write(path, lines[from..].join("\n") + "\n");
    }
}

// A stand's line: `cmd` of the crate shown `shown` unchanged, and when the green it stands on was kept.
pub(in crate::rustc) fn line(cmd: &str, shown: &str, kept: Option<u64>) -> String {
    let when = when(kept);
    format!("rust-checks: {cmd} unchanged on {shown} - its last green result stands ({when})\n")
}

// When a green was kept, as a stand's line says it.
pub(super) fn when(kept: Option<u64>) -> String {
    kept.map_or_else(
        || "kept at an unrecorded time".to_owned(),
        |at| {
            let (year, month, day, hour, min, sec) = l7r_shared::log::civil(at);
            let ago = ago(now().saturating_sub(at));
            format!("kept {year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z, {ago}")
        },
    )
}

// An age in its largest whole unit, seconds to two minutes, minutes to two hours, hours to two days, then days.
pub(in crate::rustc) fn ago(secs: u64) -> String {
    match secs {
        0..120 => format!("{secs} s ago"),
        120..7_200 => format!("{} min ago", secs / 60),
        7_200..172_800 => format!("{} h ago", secs / 3_600),
        _ => format!("{} days ago", secs / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::{keep_line, kept_lines};

    // A stand on a line that names no time keeps its key with none, and the file keeps its last eight lines (lane-279's r330: the
    // timeless arm no test reached).
    #[test]
    fn a_key_kept_with_no_time_is_kept_bare_and_the_file_keeps_its_last_eight() {
        let dir = std::env::temp_dir().join(format!("477-t85-stood-{}", std::process::id()));
        let path = dir.join("kept/test-a");
        let old: Vec<String> = (0..9).map(|i| format!("k{i} {i}")).collect();
        keep_line(Some(&path), old, Some("k3".to_owned()), None);
        let got = kept_lines(Some(&path));
        assert_eq!(got.len(), 8, "{got:?}");
        assert_eq!(got.last().map(String::as_str), Some("k3"));
        assert!(!got.iter().any(|l| l == "k3 3"), "{got:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
