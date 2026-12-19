// The moved material rewritten (489 D4, D6, D7): a moved task's line, plan section, review record and queue entry, renumbered and
// with every bare reference qualified, so a bare `T<n>` never reads as the successor's own task of that number.
//
// D6: each bare `T<n>` is qualified - to its new reference where `T<n>` moved, whichever successor took it; to `<closing> T<n>`
// where it did not; and in a line or section that itself came into the closing feature by an earlier move (its old reference
// first, `(470 T86)`), to that origin feature. A qualified reference (`477 T241`, `477:T241`) is left as it is; a decision id
// (`T621-D1`) is the record's to renumber (D7), so in prose it is left too.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::tasks::id_key;
use serde_json::{json, Value};

use crate::tick::text::re;

// A task reference not inside a word, not after `477:` or a plan unit's `#` (`plan:477-x#T5`), not a decision id (`T5-D1`); bare
// where [`bare_at`] says so.
static ID: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\w:#])T\d+[a-z]?\b(?!-D\d)"));

// Is the reference at byte `at` of `text` bare: not after a feature number and a space or hyphen (`477 T5`, `477-T5` as an ask's
// trigger names it)? A number that ends a word is no feature (`T4 T5`, `T05-T07`: the second bare too).
fn bare_at(text: &str, at: usize) -> bool {
    let before = &text[..at];
    let Some(rest) = before.strip_suffix([' ', '-']) else {
        return true;
    };
    let word = rest.trim_end_matches(|c: char| c.is_ascii_digit());
    word.len() == rest.len() || word.ends_with(|c: char| c.is_alphanumeric() || c == '_')
}

// The bare task references of `text`, each its byte range and its id as written.
pub(crate) fn bare(text: &str) -> Vec<(std::ops::Range<usize>, &str)> {
    ID.find_iter(text)
        .map_while(Result::ok)
        .filter(|m| bare_at(text, m.start()))
        .map(|m| (m.range(), m.as_str()))
        .collect()
}

// A box line's earlier move, its old reference first after the id and any leading tags: `- [ ] T07 (470 T86)`, `(moved from 470
// T86)`, `- [ ] T07 [bugfix] (470 T86)`.
static ORIGIN: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^- \[[ xX]\] T\d+[a-z]?(?: \[[^\]\n]*\])* \((?:moved from )?(\d+) T\d+[a-z]?\)")
});

// Where the move sends the closing feature's tasks: each moved id's key (`T241`) to its new feature number and id.
pub(crate) type Moved = BTreeMap<String, (String, String)>;

// The feature a moved line or section reads its bare references in: the origin its line names, else the closing feature.
pub(crate) fn origin(line: &str, closing: &str) -> String {
    ORIGIN
        .captures(line)
        .ok()
        .flatten()
        .map_or_else(|| closing.to_owned(), |c| c[1].to_owned())
}

// `text` with every bare reference qualified, as `from` reads them (the closing feature, or the origin of an earlier move):
// where `from` is the closing feature and the task moved, to its new reference; else to `<from> T<n>`.
pub(crate) fn qualify(text: &str, from: &str, closing: &str, moved: &Moved) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (at, id) in bare(text) {
        out += &text[last..at.start];
        let _ = match moved.get(&id_key(id)).filter(|_| from == closing) {
            Some((f, new)) => write!(out, "{f} {new}"),
            None => write!(out, "{from} {id}"),
        };
        last = at.end;
    }
    out + &text[last..]
}

// The box block `block` of `old` (its line and the lines under it) as the successor carries it: the new id, the old reference
// first (D4), the rest qualified.
pub(crate) fn box_line(block: &str, old: &str, new: &str, closing: &str, moved: &Moved) -> String {
    let from = origin(block, closing);
    let head = format!("- [ ] {old}");
    let rest = block.strip_prefix(&head).unwrap_or(block);
    format!(
        "- [ ] {new} (moved from {closing} {old}){}",
        qualify(rest, &from, closing, moved)
    )
}

// The plan section `section` of `old` as the successor carries it: each heading's leading id renumbered to `new`, every other bare
// reference qualified as its line's are (`from`).
pub(crate) fn section(
    section: &str,
    old: &str,
    new: &str,
    from: &str,
    closing: &str,
    moved: &Moved,
) -> String {
    section
        .split_inclusive('\n')
        .map(|l| {
            let hashes = l.len() - l.trim_start_matches('#').len();
            if hashes > 0 && l[hashes..].starts_with(' ') {
                let body = l[hashes..].trim_start();
                if let Some(after) = body
                    .strip_prefix(old)
                    .filter(|a| !a.starts_with(|c: char| c.is_ascii_alphanumeric()))
                {
                    return format!(
                        "{} {new}{}",
                        &l[..hashes],
                        qualify(after, from, closing, moved)
                    );
                }
            }
            qualify(l, from, closing, moved)
        })
        .collect()
}

// A review record of `old` carried as `new`'s (D7): where its digest was the old section's (`old_sha`), under the new section's
// (`new_sha`) with its decisions renumbered; where it was not, under its old digest, so a stale review stays stale. Either way a
// `moved_from` names the old reference and digest.
pub(crate) fn record(
    entry: &Value,
    old_ref: &str,
    old: &str,
    new: &str,
    old_sha: &str,
    new_sha: &str,
) -> Value {
    let mut out = entry.clone();
    let recorded = entry["section_sha256"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    if recorded == old_sha {
        out["section_sha256"] = json!(new_sha);
        if let Some(ds) = out["decisions"].as_array_mut() {
            let lead = format!("{old}-D");
            for d in ds {
                if let Some(n) = d["id"]
                    .as_str()
                    .and_then(|i| i.strip_prefix(&lead))
                    .map(str::to_owned)
                {
                    d["id"] = json!(format!("{new}-D{n}"));
                }
            }
        }
    }
    out["moved_from"] = json!({"task": old_ref, "section_sha256": recorded});
    out
}

// A queue entry `line` of the closing feature carried into successor `to`: its tasks renumbered, each `waits=` task qualified
// (`<feature>:T<n>`, bare where the same successor took it), a wait on a task left behind done dropped and said in `note=`, the
// note's bare references qualified.
pub(crate) fn queue_entry(line: &str, to: &str, closing: &str, moved: &Moved) -> String {
    let (head, note) = match line.find(" note=") {
        Some(at) => (&line[..at], Some(&line[at + " note=".len()..])),
        None => (line, None),
    };
    let mut dropped: Vec<String> = Vec::new();
    let mut words: Vec<String> = Vec::new();
    for (i, w) in head.split(' ').enumerate() {
        if i == 0 {
            // a task of the entry left behind done is no task of the successor's: dropped
            let tasks: Vec<String> = w
                .split(',')
                .filter_map(|t| moved.get(&id_key(t)).map(|(_, n)| n.clone()))
                .collect();
            words.push(tasks.join(","));
        } else if let Some(waits) = w.strip_prefix("waits=") {
            let kept: Vec<String> = waits
                .split(',')
                .filter_map(|t| {
                    if !t.starts_with('T') || !t[1..].starts_with(|c: char| c.is_ascii_digit()) {
                        return Some(t.to_owned());
                    }
                    match moved.get(&id_key(t)) {
                        Some((f, n)) if f == to => Some(n.clone()),
                        Some((f, n)) => Some(format!("{f}:{n}")),
                        None => {
                            dropped.push(format!("{closing} {t}"));
                            None
                        }
                    }
                })
                .collect();
            if !kept.is_empty() {
                words.push(format!("waits={}", kept.join(",")));
            }
        } else {
            words.push(w.to_owned());
        }
    }
    let mut notes: Vec<String> = dropped
        .iter()
        .map(|t| format!("waits on {t} dropped: done at the move"))
        .collect();
    if let Some(n) = note {
        notes.insert(0, qualify(n, closing, closing, moved));
    }
    if !notes.is_empty() {
        words.push(format!("note={}", notes.join("; ")));
    }
    words.join(" ")
}
