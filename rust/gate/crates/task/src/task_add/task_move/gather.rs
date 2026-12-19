// The open boxes a move carries (489 D8, FR-004): every open box of the closing feature, from tasks.md, the parts its index lists
// and then every other file under its `tasks/`, unlisted or stale (485's three), in name order - FR-004 and FR-007 set no
// listed-parts limit.
//
// A box standing twice - the same id and the same text - is carried once, its listed copy the one carried, every copy ticked at the
// move (D12). A box the move cannot place is REFUSED BY NAME (its file, line and id), the move writing nothing: two open boxes of one
// id whose text differs, and an open box in an unlisted part whose id is ticked or archived elsewhere in the feature (485 T177's
// stale T57). The GM review box (`- [ ] GM review`) carries no id and is no task: it stays.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use l7r_records::features::archive::tasks_parts;
use l7r_records::features::tasks::{id_key, line_id};

// One open box as it stands in one file: its id, its whole block (its column-0 line and the indented lines under it), the file by
// its path under the feature directory, its 1-based line, and whether that file is tasks.md or a listed part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Box {
    pub id: String,
    pub text: String,
    pub file: String,
    pub line: usize,
    pub listed: bool,
}

// What the gather found: the boxes to carry, each once, in order; every copy of each (by id key), for the tick; the refusals.
#[derive(Debug, Default)]
pub(crate) struct Found {
    pub open: Vec<Box>,
    pub copies: BTreeMap<String, Vec<Box>>,
    pub refused: Vec<String>,
}

// The files a box may stand in, by their paths under `d`, each with whether it is listed: tasks.md and its listed parts, then every
// other file under `tasks/` in name order.
pub(crate) fn files(d: &Path) -> Vec<(String, bool)> {
    let rel = |p: &Path| {
        p.strip_prefix(d)
            .unwrap_or(p)
            .to_string_lossy()
            .into_owned()
    };
    let listed: Vec<PathBuf> = tasks_parts::files(d);
    let mut out: Vec<(String, bool)> = listed.iter().map(|p| (rel(p), true)).collect();
    let mut rest: Vec<String> = std::fs::read_dir(d.join(tasks_parts::DIR))
        .map(|r| {
            r.map_while(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.is_file() && !listed.contains(p))
                .map(|p| rel(&p))
                .collect()
        })
        .unwrap_or_default();
    rest.sort();
    out.extend(rest.into_iter().map(|p| (p, false)));
    out
}

// The column-0 box blocks of `text`: (line, whether open, id, the block's text).
pub(crate) fn blocks(text: &str) -> Vec<(usize, bool, String, String)> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let Some(id) = line_id(l) else { continue };
        let open = l.starts_with("- [ ] ");
        let under = lines[i + 1..]
            .iter()
            .take_while(|n| n.starts_with(' ') || n.starts_with('\t'))
            .count();
        out.push((i + 1, open, id.to_owned(), lines[i..=i + under].concat()));
    }
    out
}

// The open boxes of the feature at `d`, `done` its archived tasks' text: each once, every copy, and every box it cannot place.
pub(crate) fn gather(d: &Path, done: &str) -> Found {
    let mut found = Found::default();
    let mut ticked: Vec<String> = Vec::new();
    let mut all: Vec<Box> = Vec::new();
    for (file, listed) in files(d) {
        let text = std::fs::read_to_string(d.join(&file)).unwrap_or_default();
        for (line, open, id, block) in blocks(&text) {
            if open {
                all.push(Box {
                    id,
                    text: block,
                    file: file.clone(),
                    line,
                    listed,
                });
            } else {
                ticked.push(id_key(&id));
            }
        }
    }
    let gone = |key: &str, id: &str| {
        ticked.iter().any(|t| t == key) || l7r_records::features::tasks::archived(done, id)
    };
    for b in all {
        let key = id_key(&b.id);
        if !b.listed && gone(&key, &b.id) {
            found.refused.push(format!(
                "{}:{} {} - an open box in an unlisted part whose task is ticked or archived elsewhere in the feature: remove the stale part",
                b.file, b.line, b.id
            ));
            continue;
        }
        let copies = found.copies.entry(key).or_default();
        match copies.first() {
            None => found.open.push(b.clone()),
            Some(first) if first.text != b.text => found.refused.push(format!(
                "{}:{} {} - an open box whose text differs from its copy at {}:{}: keep one",
                b.file, b.line, b.id, first.file, first.line
            )),
            Some(_) => {}
        }
        copies.push(b);
    }
    found
}
