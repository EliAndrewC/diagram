//! A CRATE'S ROW INDEX ROLLED OVER BY TOPIC AT THE HAND-IN (477 T423, RN-190, the left half of 477 T411). Each gate crate's
//! `rust/gate/crates/<crate>/CLAUDE.md` is its module table, one entry a line (468 T03), grown a row a task; past make quick's md-size
//! bar its rows were split by hand into `guide/` parts by topic (468 T281, 477 T151, 477 T411), each opening with when to load it and
//! listed in the index's parts table (`| part | its rows |`), and lane-382 ejected 477 T151 on `lane/CLAUDE.md` past the bar. A roll by
//! age, as plan.md and tasks.md roll, would scatter a topic's rows across parts no line can name, so this roll keeps topics whole:
//! - a row's topic is the first path it names in backticks (`hand_in/relocated.rs` - `hand_in/relocated`); a part claims the topics its
//!   index row names in backticks (`carry/`, `lay.rs`), a row going to the part with the longest topic its own starts with;
//! - a row the index holds whose topic a part claims moves into that part, where it was written ("a new entry goes in its topic's
//!   part");
//! - an index still past the bar moves its largest topic (by its first path component, `widget/x.rs` - `widget`) into a new part
//!   `guide/<nn>-<topic>-rows.md`, listed in the index (a parts table made where it has none), until it is within the bar;
//! - a part past the bar moves out its largest topic one component deeper, never all its rows, as a new part the same way.
//!
//! A row naming no path (`make plan-split`, `l7r-gate land`) and the crate's own row (its first cell filled) stay where they are; a
//! file no move brings within the bar is left for md-size's refusal (`super::super::md_size`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use l7r_shared::speckit::archive::MD_BOUND;

/// The crates whose row indexes this rolls, `docs/settings/md-rolling.jsonl`'s rows for them (477 T423).
pub(in crate::land) const CRATES: &str = "rust/gate/crates/";
const INDEX: &str = "CLAUDE.md";
const GUIDE: &str = "guide/";
const TABLE: &str = "| crate | look here when | builds on |";
const PARTS: &str = "| part | its rows |";
/// The deepest topic a part past the bar is split by: past it every row names one module.
/// PROCESS: NONE
const DEEPEST: usize = 6;

/// Each crate directory (`rust/gate/crates/<crate>`) whose index or a part of it one of `paths` names.
pub(in crate::land) fn crates_of(paths: &[String]) -> Vec<String> {
    let mut out: Vec<String> = paths
        .iter()
        .filter_map(|p| {
            let (name, rest) = p.strip_prefix(CRATES)?.split_once('/')?;
            let ours = rest == INDEX
                || rest.strip_prefix(GUIDE).is_some_and(|r| {
                    !r.contains('/') && Path::new(r).extension().is_some_and(|e| e == "md")
                });
            (ours && !name.is_empty()).then(|| format!("{CRATES}{name}"))
        })
        .collect();
    out.dedup();
    out
}

/// The crate at `dir` rolled over in place: the files written, relative to `dir` (the index first), none where nothing moved.
pub(in crate::land) fn roll(dir: &Path) -> Result<Vec<String>, String> {
    let read = |rel: &str| {
        std::fs::read_to_string(dir.join(rel))
            .map_err(|e| format!("hand-in: reading {}: {e}", dir.join(rel).display()))
    };
    if !dir.join(INDEX).is_file() {
        return Ok(Vec::new());
    }
    let mut files = BTreeMap::new();
    files.insert(INDEX.to_owned(), read(INDEX)?);
    if let Ok(entries) = std::fs::read_dir(dir.join(GUIDE)) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if Path::new(&name).extension().is_some_and(|e| e == "md") {
                let rel = format!("{GUIDE}{name}");
                files.insert(rel.clone(), read(&rel)?);
            }
        }
    }
    let name = dir
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let rolled = rolled(&name, &files);
    let mut written: Vec<String> = Vec::new();
    for (rel, text) in &rolled {
        if files.get(rel) != Some(text) {
            if rel != INDEX {
                std::fs::create_dir_all(dir.join(GUIDE)).map_err(|e| format!("hand-in: {e}"))?;
            }
            std::fs::write(dir.join(rel), text)
                .map_err(|e| format!("hand-in: writing {rel}: {e}"))?;
            written.push(rel.clone());
        }
    }
    written.sort_by_key(|r| r != INDEX);
    Ok(written)
}

/// A crate file (the index or a part) as lines.
struct Doc {
    lines: Vec<String>,
}

impl Doc {
    fn new(text: &str) -> Self {
        Self {
            lines: text.lines().map(str::to_owned).collect(),
        }
    }

    fn text(&self) -> String {
        let mut out = self.lines.join("\n");
        out.push('\n');
        out
    }

    fn len(&self) -> usize {
        self.lines.iter().map(|l| l.len() + 1).sum()
    }

    /// The table opening with `head`: its header line's index and the end of its rows.
    fn table(&self, head: &str) -> Option<(usize, usize)> {
        let at = self.lines.iter().position(|l| l.trim_end() == head)?;
        let end = (at + 1..self.lines.len())
            .find(|&i| !self.lines[i].starts_with('|'))
            .unwrap_or(self.lines.len());
        Some((at, end))
    }

    /// The module table's rows that may move: each one's line index and topic.
    fn movable(&self) -> Vec<(usize, String)> {
        let Some((at, end)) = self.table(TABLE) else {
            return Vec::new();
        };
        (at + 2..end)
            .filter_map(|i| Some((i, topic(&self.lines[i])?)))
            .collect()
    }

    /// `rows` taken out, in order.
    fn take(&mut self, rows: &[usize]) -> Vec<String> {
        let taken = rows.iter().map(|&i| self.lines[i].clone()).collect();
        let mut at = 0;
        self.lines.retain(|_| {
            at += 1;
            !rows.contains(&(at - 1))
        });
        taken
    }

    /// `rows` appended to the module table's end, the table made at the file's end where it has none.
    fn put(&mut self, rows: Vec<String>) {
        let end = if let Some((_, end)) = self.table(TABLE) {
            end
        } else {
            if self.lines.last().is_some_and(|l| !l.is_empty()) {
                self.lines.push(String::new());
            }
            self.lines.push(TABLE.to_owned());
            self.lines.push("|---|---|---|".to_owned());
            self.lines.len()
        };
        self.lines.splice(end..end, rows);
    }
}

/// The first backticked span of `line` after its first cell, where that cell is empty (a further entry, 468 T03).
fn first_span(line: &str) -> Option<&str> {
    let (first, rest) = line.strip_prefix('|')?.split_once('|')?;
    if !first.trim().is_empty() {
        return None;
    }
    let (_, after) = rest.split_once('`')?;
    Some(after.split_once('`')?.0)
}

/// A backticked span's topic, where it names a path: `src/` and a trailing `/` or `.rs` dropped (`hand_in/` and `hand_in.rs` are
/// `hand_in`).
fn key(span: &str) -> Option<String> {
    let path = span.strip_prefix("src/").unwrap_or(span);
    let named = !path.is_empty()
        && !path.contains(' ')
        && !path.starts_with('-')
        && (Path::new(path).extension().is_some_and(|e| e == "rs") || path.contains('/'));
    named
        .then(|| {
            path.trim_end_matches('/')
                .trim_end_matches(".rs")
                .to_owned()
        })
        .filter(|k| !k.is_empty())
}

/// A row's topic: the path its first span names.
fn topic(line: &str) -> Option<String> {
    key(first_span(line)?)
}

/// `topic` cut to its first `depth` components.
fn cut(topic: &str, depth: usize) -> String {
    topic.split('/').take(depth).collect::<Vec<_>>().join("/")
}

/// Whether `topic` is `claim` or under it.
fn under(topic: &str, claim: &str) -> bool {
    topic == claim
        || topic
            .strip_prefix(claim)
            .is_some_and(|r| r.starts_with('/'))
}

/// Every part the index lists and the topics its row claims: `(part, topic)`, the index's own (`this file`) as `CLAUDE.md`.
fn claims(index: &Doc) -> Vec<(String, String)> {
    let Some((at, end)) = index.table(PARTS) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in &index.lines[at + 2..end] {
        let Some((first, rest)) = line.strip_prefix('|').and_then(|l| l.split_once('|')) else {
            continue;
        };
        let part = match first.split_once("](") {
            Some((_, target)) => target.split(')').next().unwrap_or_default().to_owned(),
            None => INDEX.to_owned(),
        };
        let spans = rest.split('`').skip(1).step_by(2);
        out.extend(spans.filter_map(key).map(|k| (part.clone(), k)));
    }
    out
}

/// The part claiming `topic` with its longest claim, where one does.
fn owner<'c>(topic: &str, claims: &'c [(String, String)]) -> Option<&'c str> {
    claims
        .iter()
        .filter(|(_, c)| under(topic, c))
        .max_by_key(|(_, c)| c.len())
        .map(|(p, _)| p.as_str())
}

/// The roll-over of a crate's files (`CLAUDE.md` and its `guide/` parts, by path from the crate): every file afterwards.
fn rolled(name: &str, files: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut docs: BTreeMap<String, Doc> = files
        .iter()
        .map(|(r, t)| (r.clone(), Doc::new(t)))
        .collect();
    let Some(index) = docs.get_mut(INDEX) else {
        return files.clone();
    };
    // the index's rows whose topic a part claims, moved into it
    let claimed = claims(index);
    let mut moving: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut gone = Vec::new();
    for (at, topic) in index.movable() {
        if let Some(part) =
            owner(&topic, &claimed).filter(|p| *p != INDEX && files.contains_key(*p))
        {
            moving
                .entry(part.to_owned())
                .or_default()
                .push(index.lines[at].clone());
            gone.push(at);
        }
    }
    index.take(&gone);
    for (part, lines) in moving {
        if let Some(doc) = docs.get_mut(&part) {
            doc.put(lines);
        }
    }
    // each file past the bar: its largest topic into a part of its own, until it is within the bar or nothing moves
    let mut queue = vec![INDEX.to_owned()];
    queue.extend(docs.keys().filter(|k| *k != INDEX).cloned());
    while let Some(rel) = queue.pop() {
        let Some(doc) = docs.get(&rel) else { continue };
        if doc.len() <= MD_BOUND {
            continue;
        }
        let Some((topic, rows)) =
            largest(doc, &rel, &docs.get(INDEX).map(claims).unwrap_or_default())
        else {
            continue;
        };
        let part = next_part(&docs, &topic);
        let lines = docs
            .get_mut(&rel)
            .map(|d| d.take(&rows))
            .unwrap_or_default();
        let mut new = Doc::new(&opening(name, &topic, &rel));
        new.put(lines);
        docs.insert(part.clone(), new);
        if let Some(index) = docs.get_mut(INDEX) {
            list(index, &part, &topic);
        }
        queue.push(rel);
        queue.push(part);
    }
    docs.into_iter().map(|(r, d)| (r, d.text())).collect()
}

/// The topic of `doc` (`rel`) to move out and its rows: the largest by bytes, the index's own topics (`this file`) taken last; in the
/// index by first component, in a part one component deeper each time all its rows share one, never all of a part's rows.
fn largest(doc: &Doc, rel: &str, claimed: &[(String, String)]) -> Option<(String, Vec<usize>)> {
    let movable = doc.movable();
    let own = |t: &str| claimed.iter().any(|(p, c)| p == INDEX && under(t, c));
    for depth in 1..=DEEPEST {
        let mut groups: BTreeMap<String, (usize, Vec<usize>)> = BTreeMap::new();
        for (at, topic) in &movable {
            let g = groups.entry(cut(topic, depth)).or_default();
            g.0 += doc.lines[*at].len() + 1;
            g.1.push(*at);
        }
        if rel != INDEX && groups.len() < 2 {
            continue;
        }
        return groups
            .into_iter()
            .max_by_key(|(t, (bytes, _))| (!own(t), *bytes))
            .map(|(t, (_, rows))| (t, rows));
    }
    None
}

/// The next part's path for `topic`: `guide/<nn>-<topic>-rows.md`, `nn` one past the highest the crate holds or its index lists.
fn next_part(docs: &BTreeMap<String, Doc>, topic: &str) -> String {
    let listed = docs.get(INDEX).map(claims).unwrap_or_default();
    let highest = docs
        .keys()
        .chain(listed.iter().map(|(p, _)| p))
        .filter_map(|r| {
            r.strip_prefix(GUIDE)?
                .split('-')
                .next()?
                .parse::<usize>()
                .ok()
        })
        .max()
        .unwrap_or(0);
    format!(
        "{GUIDE}{:02}-{}-rows.md",
        highest + 1,
        topic.replace(['/', '_', '.'], "-")
    )
}

/// The topic's spans as a parts table names them: `x.rs`, `x/`, or a path with its own extension alone.
fn spans(topic: &str) -> String {
    if topic.rsplit('/').next().is_some_and(|l| l.contains('.')) {
        format!("`{topic}`")
    } else {
        format!("`{topic}.rs`, `{topic}/`")
    }
}

/// A new part's opening, its rows moved out of `from`.
fn opening(name: &str, topic: &str, from: &str) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "Load this file when: working on the `{name}` crate's `{topic}` modules ({}).\n",
        spans(topic)
    );
    let _ = writeln!(out, "# `{CRATES}{name}/` - the `{topic}` rows\n");
    let _ = writeln!(out, "These rows of the `{name}` crate's table were moved out of `{from}` by its roll-over at make quick's md-size bar (477 T423);");
    let _ = writeln!(out, "[`../CLAUDE.md`](../CLAUDE.md) is the index and lists this part. A path a row names bare is under the crate's `src/` unless it");
    let _ = writeln!(out, "says otherwise; one entry a line, as there.\n");
    out
}

/// `part` listed in the index's parts table, the table made before the module table where it has none.
fn list(index: &mut Doc, part: &str, topic: &str) {
    let row = format!("| [`{part}`]({part}) | the `{topic}` rows ({}), rolled over at the md-size bar (477 T423) |", spans(topic));
    let at = if let Some((_, end)) = index.table(PARTS) {
        end
    } else {
        let head = index.table(TABLE).map_or(index.lines.len(), |(at, _)| at);
        let made = [
            "This file is the crate's index; its rows by topic are split into parts (477 T423, make quick's md-size bar), each opening",
            "with when to load it - a new entry goes in its topic's part:",
            "",
            PARTS,
            "|---|---|",
            "| this file | every other row |",
            "",
        ];
        index.lines.splice(head..head, made.map(str::to_owned));
        head + 6
    };
    index.lines.insert(at, row);
}

#[cfg(test)]
mod tests;
