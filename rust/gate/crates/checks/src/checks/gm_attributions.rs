// A ruling attributed to the GM points at his recorded words.
//
// WHY: a rule under the GM's name is not questioned, so a session's own rule that a comment calls his is built on and enforced on the
// maps. He never made the ruling that dry plots are rectangles laid out against the canal, which a comment said he had
// (`F449/request.md`, "2026-11-24, the GM never ruled that dry plots are rectangles").
//
// What is checked: an HTML comment of a research page (`research/questions/*.html`), a CANON claim line (`<label> - CANON...`, in the
// Rust under `rust/` that the claims walk reads, `rust/parked` included), and every line of the two procedure documents and their parts.
// One that names a ruling of the GM's ([`NAMES`]) must name, in the same comment or line, a record that holds his words and exists, a
// feature's file by its number (`F498/request.md`) or by its path:
// `specs/open/features/<NNN-slug>/request.md` or a part of it (or the `gm-request.md` gm-assistant opens for him),
// `specs/open/features/<NNN-slug>/gm-review.jsonl` (a `make gm-reviewed` row, which carries `gm_words`), or a
// feature's dated rulings file, `specs/open/features/<NNN-slug>/rulings-YYYY-MM-DD.md` or a part of a day split for its size (`rulings-YYYY-MM-DD/part-<n>.md`), which
// holds his rulings verbatim.
//
// NOT a record: a `tasks.md`, an `audit.md` or a commit message that quotes him. Each quotes a sentence of his second-hand, beside a
// session's own sentences and for the session's purpose, and since the words are not checked (below) a pointer at one would pass on a
// session's sentence. A comment whose words stand only in such a file names the file in plain words, without calling them a ruling.
//
// A text that says no record of his words backs it ([`DISCLAIMS`]) names no ruling of his, and is not refused.
//
// Whether the record named really holds those words is not checked. The comments paraphrase rather than quote, so a mechanical match of
// words would refuse most correct pointers; a pointer to the wrong record passes, and is the reviewers' to catch.
//
// A run is recorded by `usage_log` under `USAGE_LOG_TOOL`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_records::features::lookup::PATTERN;

use super::Outcome;

pub(super) const USAGE_LOG_TOOL: &str = "check-gm-attributions";
const PAGES: &str = "research/questions";
const PROCEDURES: &[&str] = &[
    "map-data/buildings/drawing.md",
    "map-data/buildings/programs/magistracies.md",
    "map-data/buildings/programs/country-shrines.md",
];
// The trees under `rust/` that hold no research claim, the project's own tools beside them (`tools` of its names): the tooling, whose tests write attributions as fixtures.
const NOT_CLAIMS: [&str; 5] = ["gate", "guard", "browser", "embed", "target"];
const FIX: &str = "name the record that holds his words - F498/request.md (the feature's number), F498/gm-review.jsonl (a make gm-reviewed row) or a dated F498/rulings-YYYY-MM-DD.md; with none, it is not his ruling: say whose it is (F451/request.md, '2026-11-24: a ruling attributed to the GM names his recorded words')";

fn compiled(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The words that name a ruling of the GM's. A date after "GM" counts, since that is how a comment cites him.
pub(super) static NAMES: LazyLock<Regex> = LazyLock::new(|| {
    compiled(
        r"(?i)\b(?:the GM's|a GM) (?:ruling|catch|word|decision|rule|doctrine|correction)s?\b|\bthe GM ruled\b|\bGM,? \d{4}-\d{2}",
    )
});
static POINTER: LazyLock<Regex> = LazyLock::new(|| {
    compiled(
        &["(?:", PATTERN, r"[A-Za-z0-9._-]+/|\bF\d{3}/)(?:(?:gm-)?request(?:/[A-Za-z0-9._-]+)?\.md|gm-review\.jsonl|rulings-\d{4}-\d{2}-\d{2}(?:/part-\d+)?\.md)"].concat(),
    )
});
// The words by which a text says that no record of the GM's words backs it.
static DISCLAIMS: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"(?i)\bno record of (?:the GM's|his) words\b"));
static CANON: LazyLock<Regex> = LazyLock::new(|| compiled(r"\s-\s+CANON\b"));

// PROCESS: TARGET_TIME_RATCHETED.quick_on_the_run
// Whether `text` may name a ruling: every form of [`NAMES`] holds "GM", in either case. The pattern costs far more than this look, and
// most comments fail it (S2112).
fn may_name(text: &str) -> bool {
    let mut pairs = text.as_bytes().windows(2);
    pairs.any(|w| w.eq_ignore_ascii_case(b"gm"))
}

// Whether `line` is a CANON claim. The word is looked for first, since almost no line holds it.
fn is_claim(line: &str) -> bool {
    line.contains("CANON") && CANON.is_match(line).unwrap_or(false)
}

// Each closed HTML comment of `text`, with the byte it opens at.
fn comments(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let start = at + text[at..].find("<!--")?;
        let inside = start + "<!--".len();
        at = inside + text[inside..].find("-->")? + "-->".len();
        Some((start, &text[start..at]))
    })
}

// One attribution with no record behind it.
#[derive(Debug)]
struct Found {
    file: String,
    line: usize,
    kind: &'static str,
    says: String,
    // A pointer it names that does not exist.
    missing: Option<String>,
}

// The words by which `text` names a ruling of the GM's, and the first pointer it gives, if any (none of them resolves). `None` when it
// names no ruling, or names a record that exists.
// PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named
// PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.second_hand_refused
// PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.disclaimer_passes
fn unbacked(root: &Path, text: &str) -> Option<(String, Option<String>)> {
    if !may_name(text) {
        return None;
    }
    let says = NAMES.find(text).ok().flatten()?.as_str().to_owned();
    if DISCLAIMS.is_match(text).unwrap_or(false) {
        return None;
    }
    let pointers: Vec<String> = POINTER
        .find_iter(text)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect();
    if pointers.iter().any(|p| {
        root.join(karo_gate_core::spec_dir::found(root, p))
            .is_file()
    }) {
        return None;
    }
    Some((says, pointers.into_iter().next()))
}

fn found(root: &Path, file: &str, line: usize, kind: &'static str, text: &str) -> Option<Found> {
    let (says, missing) = unbacked(root, text)?;
    Some(Found {
        file: file.to_owned(),
        line,
        kind,
        says,
        missing,
    })
}

fn sorted_dir(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

fn page_findings(root: &Path, out: &mut Vec<Found>) {
    for path in sorted_dir(&root.join(PAGES)) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if !name.ends_with(".html") {
            continue;
        }
        let file = format!("{PAGES}/{name}");
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        for (start, comment) in comments(&text) {
            // the lines above are counted for a comment refused alone
            out.extend(found(root, &file, 0, "comment", comment).map(|f| Found {
                line: 1 + text[..start].matches('\n').count(),
                ..f
            }));
        }
    }
}

// Every `.rs` under `dir`, its path relative to `root`.
fn rust_files(root: &Path, dir: &Path, out: &mut Vec<String>) {
    for path in sorted_dir(dir) {
        if path.is_dir() {
            rust_files(root, &path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(
                path.strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
}

fn claim_findings(root: &Path, out: &mut Vec<Found>) {
    let mut files = Vec::new();
    let names = karo_project::Names::at(root);
    let tools = names.list("tools");
    for tree in sorted_dir(&root.join("rust")) {
        let name = tree
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let tooling =
            NOT_CLAIMS.contains(&name.as_str()) || tools.contains(&format!("rust/{name}").as_str());
        if tree.is_dir() && !tooling {
            rust_files(root, &tree, &mut files);
        }
    }
    for file in files {
        let text = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
        for (at, line) in text.lines().enumerate() {
            if is_claim(line) {
                out.extend(found(root, &file, at + 1, "claim", line));
            }
        }
    }
    // each document's head, then the parts a split left beside it, so that a finding names the file its line stands in
    let mut files = Vec::new();
    for &doc in PROCEDURES {
        files.push(doc.to_owned());
        let part = |n| karo_gate_core::split_doc::part_path(doc, n);
        files.extend((1..).map(part).take_while(|p| root.join(p).is_file()));
    }
    for file in &files {
        let file = file.as_str();
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        for (at, line) in text.lines().enumerate() {
            let kind = if is_claim(line) {
                "claim"
            } else {
                "prose line"
            };
            out.extend(found(root, file, at + 1, kind, line));
        }
    }
}

// Every attribution in the tree with no record behind it, pages first.
fn findings(root: &Path) -> Vec<Found> {
    let mut out = Vec::new();
    page_findings(root, &mut out);
    claim_findings(root, &mut out);
    out
}

// PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named
fn refusals(found: &[Found]) -> String {
    let mut out = String::new();
    for f in found {
        let pointer = f
            .missing
            .as_ref()
            .map_or_else(String::new, |p| format!(" ({p} does not exist)"));
        let _ = writeln!(out, "check-gm-attributions: {}:{}: a {} names a ruling of the GM's (\"{}\") with no pointer to his recorded words{pointer} - {FIX}", f.file, f.line, f.kind, f.says);
    }
    out
}

pub(super) fn cli(args: &[String]) -> Outcome {
    let rest = args;
    if rest.len() > 1 || rest.first().is_some_and(|a| a.starts_with("--")) {
        return Outcome::usage("usage: karo-gate check gm-attributions [ROOT]\n");
    }
    let root = PathBuf::from(rest.first().map_or(".", String::as_str));
    let found = findings(&root);
    let said = refusals(&found);
    if said.is_empty() {
        Outcome::out(String::new())
    } else {
        Outcome::refuse(said)
    }
}

#[cfg(test)]
mod tests;
