// The process claims as the tree holds them now: each `PROCESS:` citation that `cite` reads, a claim of the unit it sits in,
// fingerprinted on that unit's text (`code`) and on each cited ident's `ident.json` and decision blocks - `decision.md`'s, or
// `CLAUDE.md`'s then `why.md`'s - (`pages`, `research`), as a research claim is on its unit and its cited pages.
//
// Its unit goes by the file's kind. In Rust it is the item (`units::items`) whose lines, with the comments and attributes directly
// above it, hold the citation, else the whole file (a module header's citation). In Markdown it is the section under the nearest heading
// above it, to the next heading of its level or higher, else the whole file. In a script, a Makefile or TOML it is the run of non-blank
// lines around it. A unit renamed or moved is a new claim, owed a fresh check.

use std::path::Path;

use serde_json::{json, Map, Value};

use super::cite;
use crate::claims::units::{items, section_blocks, sha};

// The two words that stand in an ident's place.
pub const WORDS: [&str; 2] = ["GUESS", "NONE"];

// One process claim where it stands.
#[derive(Clone, Debug)]
pub struct Claim {
    // `<path>::<unit>#<IDENT>[+<IDENT>...]`, `@<n>` after it for the n-th (2 on) of one unit citing the same.
    pub key: String,
    pub path: String,
    // The citation's line, 1 on.
    pub line: usize,
    // The citation's line as written, trimmed.
    pub said: String,
    pub names: Vec<String>,
    pub unit: String,
    // The unit's first line, 1 on, and its text.
    pub first: usize,
    pub text: String,
    pub code: String,
    // IDENT -> {"blocks": [its decision blocks' digests], "ident": its `ident.json`'s digest}.
    pub pages: Map<String, Value>,
    pub research: String,
}

impl Claim {
    // The idents it cites, `GUESS` and `NONE` left out.
    pub fn idents(&self) -> impl Iterator<Item = &String> {
        self.names.iter().filter(|n| !WORDS.contains(&n.as_str()))
    }
}

// An ident's decision files at `root` in their order, each with its text ("" where it has none): `decision.md` in the old layout,
// `CLAUDE.md` then `why.md` in the new (`super::decision_files`).
pub fn decision(root: &Path, ident: &str) -> Vec<(&'static str, String)> {
    let dir = root.join(super::DIR).join(ident);
    super::decision_files(&dir)
        .iter()
        .map(|f| (*f, std::fs::read_to_string(dir.join(f)).unwrap_or_default()))
        .collect()
}

// An ident's decision blocks at `root`: each of its decision files' blocks (`blocks`), chained in the files' order.
pub fn decision_blocks(root: &Path, ident: &str) -> Vec<(String, String)> {
    decision(root, ident)
        .iter()
        .flat_map(|(_, text)| blocks(text))
        .collect()
}

// Whether a decision named exactly `ident` stands at `root`, cited or not: a directory of that name holding an `ident.json`. The name
// is matched against the listing, so that a path (`<IDENT>/`) is no ident.
pub fn stands(root: &Path, ident: &str) -> bool {
    std::fs::read_dir(root.join(super::DIR)).is_ok_and(|dir| {
        dir.flatten()
            .any(|e| e.file_name() == ident && e.path().join("ident.json").is_file())
    })
}

// An ident's `ident.json` at `root`, "" where it has none.
pub fn ident_json(root: &Path, ident: &str) -> String {
    std::fs::read_to_string(root.join(super::DIR).join(ident).join("ident.json"))
        .unwrap_or_default()
}

// A decision file's blocks, folded as a procedure section's are (`units::section_blocks`), each with its digest.
pub fn blocks(text: &str) -> Vec<(String, String)> {
    section_blocks(text)
        .into_iter()
        .map(|b| (sha(&b), b))
        .collect()
}

// The unit holding line `at` (1 on) of `text`, the file at `path`: (its name, its first line, its text).
fn unit_of(path: &str, text: &str, at: usize) -> (String, usize, String) {
    let lines: Vec<&str> = text.lines().collect();
    let whole = || ("(file)".to_owned(), 1, text.to_owned());
    let span = |lo: usize, hi: usize| lines[lo - 1..hi.min(lines.len())].join("\n");
    let ext = Path::new(path)
        .extension()
        .and_then(std::ffi::OsStr::to_str);
    if ext == Some("rs") {
        // `items` yields no two items over one line (an `impl` gives its items, not itself; a body is not entered), so the one item
        // holding the line is the smallest
        let held = items(text, 0, "", false).into_iter().find_map(
            |(qual, _kind, first, last, _doc, _body)| {
                let mut top = first;
                while top > 1 {
                    let above = lines[top - 2].trim_start();
                    if above.starts_with("//") || above.starts_with("#[") {
                        top -= 1;
                    } else {
                        break;
                    }
                }
                (top <= at && at <= last).then_some((top, last, qual))
            },
        );
        return held.map_or_else(whole, |(top, last, qual)| (qual, top, span(top, last)));
    }
    if ext == Some("md") {
        let level = |l: &str| {
            let n = l.chars().take_while(|c| *c == '#').count();
            (n > 0 && l[n..].starts_with(' ')).then_some(n)
        };
        let Some(head) = (1..=at).rev().find(|&i| level(lines[i - 1]).is_some()) else {
            return whole();
        };
        let own = level(lines[head - 1]).unwrap_or(1);
        let end = (head + 1..=lines.len())
            .find(|&i| level(lines[i - 1]).is_some_and(|n| n <= own))
            .map_or(lines.len(), |i| i - 1);
        let name = lines[head - 1].trim_start_matches('#').trim().to_owned();
        return (name, head, span(head, end));
    }
    let blank = |i: usize| lines[i - 1].trim().is_empty();
    let lo = (1..at).rev().find(|&i| blank(i)).map_or(1, |i| i + 1);
    let hi = (at + 1..=lines.len())
        .find(|&i| blank(i))
        .map_or(lines.len(), |i| i - 1);
    let base = path.rsplit('/').next().unwrap_or(path);
    let target = (ext == Some("mk") || base.starts_with("Makefile"))
        .then(|| (lo..=hi).find_map(|i| rule_target(lines[i - 1])))
        .flatten();
    let name = target.map_or_else(
        || {
            (lo..=hi)
                .map(|i| lines[i - 1].trim())
                .find(|l| !l.starts_with('#'))
                .unwrap_or_else(|| lines[at - 1].trim())
                .to_owned()
        },
        str::to_owned,
    );
    (name, lo, span(lo, hi))
}

// A Makefile rule line's first target, none for a comment, a recipe line, an assignment (`:=`, `::=`, `=`) or another line. A citation's
// key takes the target alone, since the commas of a recipe's help text would break `claims-bundle UNITS=`, a comma-separated list.
fn rule_target(line: &str) -> Option<&str> {
    if line.starts_with(['#', '\t', ' ']) {
        return None;
    }
    let colon = line.find(':')?;
    let (head, rest) = (&line[..colon], &line[colon..]);
    let assigns = head.contains('=') || rest.trim_start_matches(':').starts_with('=');
    (!assigns).then(|| head.split_whitespace().next()).flatten()
}

// The pages of a claim citing `names` at `root`, and their digest.
fn pages(root: &Path, names: &[String]) -> (Map<String, Value>, String) {
    let mut out = Map::new();
    for n in names.iter().filter(|n| !WORDS.contains(&n.as_str())) {
        let digests: Vec<String> = decision_blocks(root, n)
            .into_iter()
            .map(|(d, _)| d)
            .collect();
        out.insert(
            n.clone(),
            json!({"blocks": digests, "ident": sha(&ident_json(root, n))}),
        );
    }
    let research = sha(&Value::Object(out.clone()).to_string());
    (out, research)
}

// The claims of one file's text at `path`, read at `root`.
pub fn of_file(root: &Path, path: &str, text: &str) -> Vec<Claim> {
    let mut out: Vec<Claim> = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    for c in cite::of(path, text) {
        if c.names.is_empty() {
            // a citation naming nothing is `check process-idents`' refusal, no claim
            continue;
        }
        let (unit, first, body) = unit_of(path, text, c.line);
        let base = format!("{path}::{unit}#{}", c.names.join("+"));
        let n = out
            .iter()
            .filter(|o| o.key == base || o.key.starts_with(&format!("{base}@")))
            .count();
        let key = if n == 0 {
            base
        } else {
            format!("{base}@{}", n + 1)
        };
        let (pages, research) = pages(root, &c.names);
        out.push(Claim {
            key,
            path: path.to_owned(),
            line: c.line,
            said: lines[c.line - 1].trim().to_owned(),
            names: c.names,
            unit,
            first,
            code: sha(&body),
            text: body,
            pages,
            research,
        });
    }
    out
}

// Every process claim at `root`, by key.
pub fn all(root: &Path) -> Vec<Claim> {
    let mut out: Vec<Claim> = cite::files(root)
        .iter()
        .filter_map(|p| {
            std::fs::read_to_string(root.join(p))
                .ok()
                .map(|t| of_file(root, p, &t))
        })
        .flatten()
        .collect();
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}
