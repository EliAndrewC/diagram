// A spec pass that the SESSION closed. A round's reviewer may say CHANGES REQUIRED and the session still close the pass FAITHFUL,
// its wording findings applied on the round arbiter's direction. The session records that close in the Review history of
// `spec.md` or of a dated spec part (`spec-2026-12-15.md`). The reviewer's transcript still says CHANGES REQUIRED, and the ruling
// is a `continue`, not a closing one. So without this reading the pass would run on, and the first review of the next amendment
// would be held as one more round past the cap.
//
// A close counts only where the ruling it names backs it, so that a line the session writes alone never resets the round cap.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{Map, Value};

use super::{re, verdict_of, HISTORY, NEXT_SECTION};
use karo_base::state::field;
use karo_check_rounds::checks;

// The round arbiter's ruling that a history entry names, as in `@7`.
static RULING: LazyLock<Regex> = LazyLock::new(|| re(r"@(\d+)\b"));

// The entries of `text`'s Review history, each a `- ` line with the lines it wraps to, trimmed; none where there is no such
// section.
fn entries(text: &str) -> Vec<String> {
    let Ok(Some(head)) = HISTORY.find(text) else {
        return Vec::new();
    };
    let mut body = &text[head.end()..];
    if let Ok(Some(next)) = NEXT_SECTION.find(body) {
        body = &body[..next.start()];
    }
    let mut out: Vec<String> = Vec::new();
    for line in body.split_inclusive('\n') {
        if line.starts_with("- ") {
            out.push(line.to_owned());
        } else if let Some(entry) = out.last_mut() {
            entry.push_str(line);
        }
    }
    out.iter().map(|e| e.trim().to_owned()).collect()
}

fn entries_of(path: &Path) -> Vec<String> {
    entries(&String::from_utf8_lossy(
        &std::fs::read(path).unwrap_or_default(),
    ))
}

// The spec files of a feature directory that may hold its review history: the dated parts `spec-<...>.md` in the order of their
// names, then `spec.md`.
fn spec_files(feature_dir: &Path) -> Vec<PathBuf> {
    let mut parts: Vec<PathBuf> = std::fs::read_dir(feature_dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|ext| ext == "md")
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("spec-"))
        })
        .collect();
    parts.sort();
    parts.push(feature_dir.join("spec.md"));
    parts
}

// The Review history's last entry, or "": that of the newest dated part that has one, else of `spec.md`. A feature may keep its
// amendments' rounds in dated parts, `spec.md`'s own entry only pointing there.
// PROCESS: LATER_ROUND_READS_DIFF.verdict_recovered
pub(super) fn last_entry(spec_md: &Path) -> String {
    let dir = spec_md.parent().unwrap_or_else(|| Path::new(""));
    let mut files = spec_files(dir);
    files.pop();
    files
        .iter()
        .rev()
        .find_map(|p| entries_of(p).pop())
        .or_else(|| entries_of(spec_md).pop())
        .unwrap_or_default()
}

// Whether `entry` names a ruling of `rulings` on this pass that closes it, or one that directs a close: a `continue` whose `what`
// says to close.
// PROCESS: LATER_ROUND_READS_DIFF.pass_restarted
fn backed(entry: &str, prefix: &str, rulings: &Map<String, Value>) -> bool {
    let Ok(Some(c)) = RULING.captures(entry) else {
        return false;
    };
    rulings.get(&format!("{prefix}{}", &c[1])).is_some_and(|r| {
        ["accept", "process-fault"].contains(&field(r, "ruling"))
            || (field(r, "ruling") == "continue"
                && field(r, "what").to_lowercase().contains("close"))
    })
}

// Whether the session recorded a FAITHFUL close of pass `pass_no` since the round was dispatched: a spec file of `feature_dir`
// has a Review history entry ruled FAITHFUL that the same file in `snap`, the directory as that round's dispatch saw it, does not
// hold, and the entry names a ruling of the round arbiter on the pass that backs it.
// PROCESS: LATER_ROUND_READS_DIFF.pass_restarted
pub(super) fn since(root: &Path, feature: &str, pass_no: u64, dirs: (&Path, &Path)) -> bool {
    let (snap, feature_dir) = dirs;
    let prefix = super::spec_cap_prefix(feature, pass_no);
    let rulings = checks::arbiter::rulings(root, &prefix);
    spec_files(feature_dir).iter().any(|now| {
        let old = now
            .file_name()
            .map(|n| entries_of(&snap.join(n)))
            .unwrap_or_default();
        entries_of(now).iter().any(|n| {
            !old.contains(n) && verdict_of(n) == "FAITHFUL" && backed(n, &prefix, &rulings)
        })
    })
}
