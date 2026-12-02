//! The GM's campaign notes as a citation's page (474 T42). A footnote citing an `l7r-*` key links its registry entry
//! (`../SOURCES.html#l7r-...`), a link into this project, so every passage of it was NOT-CHECKED and the note NOT-READABLE - though the
//! notes are canon, the one source the record never judges unreadable. Such a note is pointed instead at the GitHub sections of the
//! GM's notes its registry entry names, and each is read from the mounted checkout (`/host-l7r-repo`, `l7r` at its root and
//! `gm-assistant` under it), never fetched: the raw markdown keeps a table row a quotation copies (`| 100 | Total | 3000 | 600 |`)
//! that GitHub's rendered page would not. A section is its heading, GitHub's anchor for it, down to the next heading of its level or
//! above; a link with no anchor reads the whole file. The page text is the raw section and, after it, the same with its emphasis, code
//! and link markup dropped, since a quotation may copy either (`**Do hamlets have their own village headsman?**`, or
//! `<em>surrounding county</em>` for `*surrounding county*`).

use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_shared::html_text::unescape;
use serde_json::{json, Map, Value};

use super::fetch::Got;
use crate::re;
use crate::sources::Entry;

/// Where the GM's notes are mounted.
pub const NOTES_ROOT: &str = "/host-l7r-repo";

/// Each repository of the GM's notes on GitHub, and where it sits under [`NOTES_ROOT`].
const REPOS: [(&str, &str); 2] = [
    ("https://github.com/EliAndrewC/l7r/blob/master/", ""),
    (
        "https://github.com/EliAndrewC/gm-assistant/blob/main/",
        "gm-assistant/",
    ),
];

static NOTES_URL: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"https://github\.com/EliAndrewC/(?:l7r/blob/master|gm-assistant/blob/main)/[^\s()<>"]+"#)
});
static HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"^(#{1,6})[ \t]+(.*?)[ \t#]*$"));
static LINK: LazyLock<Regex> = LazyLock::new(|| re(r"!?\[([^\]]*)\]\([^)]*\)"));
static EMPHASIS: LazyLock<Regex> = LazyLock::new(|| re(r"\*+|`+"));

/// The key prefix of the registry entries that are the GM's campaign notes.
const CANON_PREFIX: &str = "l7r-";

/// A GitHub URL of the GM's notes as its path under the mount and its anchor ("" for none); None for any other URL.
#[must_use]
pub fn local_path(url: &str) -> Option<(String, String)> {
    let (prefix, under) = REPOS.iter().find(|(p, _)| url.starts_with(p))?;
    let rest = &url[prefix.len()..];
    let (path, anchor) = rest.split_once('#').unwrap_or((rest, ""));
    Some((format!("{under}{path}"), anchor.to_owned()))
}

/// Markdown's emphasis, code and link markup dropped: the text a reader of the rendered page sees.
#[must_use]
pub fn plain(markdown: &str) -> String {
    let linked = LINK.replace_all(markdown, "$1");
    EMPHASIS.replace_all(&linked, "").into_owned()
}

/// GitHub's anchor for a heading: its visible text lowercased, every character but a letter, a digit, a space, `-` or `_` dropped,
/// each space a hyphen.
#[must_use]
pub fn slug(heading: &str) -> String {
    plain(heading)
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

/// The section of `markdown` whose GitHub anchor is `anchor` (a repeated heading's later anchors `-1`, `-2` ...): its heading down
/// to the next heading of its level or above; None where no heading has that anchor. A `#` line inside a code fence is no heading.
#[must_use]
pub fn section(markdown: &str, anchor: &str) -> Option<String> {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut fenced = false;
    let mut start: Option<(usize, usize)> = None;
    for (i, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let Some(c) = HEADING.captures(line).ok().flatten() else {
            continue;
        };
        let level = c[1].len();
        if let Some((from, at)) = start {
            if level <= at {
                return Some(lines[from..i].join("\n"));
            }
            continue;
        }
        let base = slug(&c[2]);
        let n = seen.entry(base.clone()).or_insert(0);
        let id = if *n == 0 { base } else { format!("{base}-{n}") };
        *n += 1;
        if id == anchor {
            start = Some((i, level));
        }
    }
    start.map(|(from, _)| lines[from..].join("\n"))
}

/// The page a GM's-notes URL names, read under `root`; None where the URL is not the GM's notes, which the caller fetches as before.
#[must_use]
pub fn read(root: &Path, url: &str) -> Option<Got> {
    let (rel, anchor) = local_path(url)?;
    let at = root.join(&rel);
    let Ok(text) = std::fs::read_to_string(&at) else {
        return Some(Got::state(
            "NOT-CHECKED",
            &format!(
                "the GM's notes are not mounted here ({} unread)",
                at.display()
            ),
        ));
    };
    let Some(raw) = (if anchor.is_empty() {
        Some(text)
    } else {
        section(&text, &anchor)
    }) else {
        return Some(Got::state(
            "NOT-CHECKED",
            &format!("the GM's notes {rel} have no heading #{anchor} - check by hand"),
        ));
    };
    let shown = plain(&raw);
    let mut got = Got::fetched(if shown == raw {
        raw
    } else {
        format!("{raw}\n\n{shown}")
    });
    got.live = true;
    Some(got)
}

/// Each `l7r-*` registry key to the GitHub URLs of the GM's notes its citation line names, in its order; a key naming none is left out.
#[must_use]
pub fn note_links(entries: &[(String, Entry)]) -> HashMap<String, Vec<String>> {
    entries
        .iter()
        .filter(|(k, _)| k.starts_with(CANON_PREFIX))
        .filter_map(|(k, e)| {
            let mut urls: Vec<String> = Vec::new();
            for m in NOTES_URL.find_iter(&e.cite).map_while(Result::ok) {
                let url = unescape(m.as_str());
                if !urls.contains(&url) {
                    urls.push(url);
                }
            }
            (!urls.is_empty()).then(|| (k.clone(), urls))
        })
        .collect()
}

/// Each citation of a key in `links` pointed at the sections of the GM's notes its registry entry names, in place of its own links.
pub fn point_at_notes<S: std::hash::BuildHasher>(
    notes: &mut [Map<String, Value>],
    links: &HashMap<String, Vec<String>, S>,
) {
    for note in notes {
        let urls = note
            .get("key")
            .and_then(Value::as_str)
            .and_then(|k| links.get(k));
        if let Some(urls) = urls {
            if note.get("class").and_then(Value::as_str) == Some("citation") {
                note.insert("links".into(), json!(urls));
            }
        }
    }
}

#[cfg(test)]
mod tests;
