// A ruling attributed to the GM points at his recorded words.
//
// WHY: a rule under the GM's name is not questioned, so a session's own rule that a comment calls his is built on and enforced on the
// maps. He never made the ruling that dry plots are rectangles laid out against the canal, which a comment said he had
// (`docs/gm-rulings.md`, "NOT a ruling: dry plots as rectangles against the canal").
//
// What is checked: an HTML comment of a research page (`research/questions/*.html`), a CANON claim line (`<label> - CANON...`, in the
// Rust under `rust/` that the claims walk reads, `rust/parked` included), and every line of the two procedure documents and their parts.
// One that names a ruling of the GM's ([`NAMES`]) must name, in the same comment or line, a record that holds his words and exists, a
// feature's file by its number (`F498/request.md`) or by its path:
// `specs/open/features/<NNN-slug>/request.md` or a part of it (or the `gm-request.md` gm-assistant opens for him), `docs/gm-rulings.md` or one of its
// parts (`docs/gm-rulings/part-<n>.md`), `specs/open/features/<NNN-slug>/gm-review.jsonl` (a `make gm-reviewed` row, which carries `gm_words`), or a
// feature's dated rulings file, `specs/open/features/<NNN-slug>/rulings-YYYY-MM-DD.md`, which holds his rulings verbatim.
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
// THE BASELINE (`docs/settings/gm-attribution-baseline.jsonl`) lists the attributions that had no pointer when the check began, too many
// to mend at once. Each is keyed by its file and its whitespace-normalized text, not its line, so an edit elsewhere on the page keeps it
// listed; editing the comment itself changes its text, so the edited comment owes its pointer. A listed one is not refused; one not
// listed is. The baseline only shrinks: an entry the merge base's copy lacks is refused, `--prune` drops the entries no longer found and
// adds none, and `--seed` writes the list only where there is none. Fixing a listed comment is page work, which waits for the research
// switch (`docs/settings/switches.json`).
//
// A run is recorded by `usage_log` under `USAGE_LOG_TOOL`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::lookup::PATTERN;
use serde_json::{json, Value};

use super::{git_text, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-gm-attributions";
const BASELINE: &str = "docs/settings/gm-attribution-baseline.jsonl";
const PAGES: &str = "research/questions";
const PROCEDURES: [&str; 2] = [
    "docs/guidance/maps/buildings.md",
    "docs/guidance/maps/building-programs.md",
];
// The trees under `rust/` that hold no research claim: the tooling, whose tests write attributions as fixtures.
const NOT_CLAIMS: [&str; 5] = ["gate", "guard", "browser", "embed", "target"];
const FIX: &str = "name the record that holds his words - F498/request.md (the feature's number), docs/gm-rulings.md, F498/gm-review.jsonl (a make gm-reviewed row) or a dated F498/rulings-YYYY-MM-DD.md; with none, it is not his ruling: say whose it is (docs/gm-rulings.md, 'NOT a ruling', the GM 2026-11-24)";

fn compiled(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The words that name a ruling of the GM's. A date after "GM" counts, since that is how a comment cites him.
pub(super) static NAMES: LazyLock<Regex> = LazyLock::new(|| {
    compiled(
        r"(?i)\b(?:the GM's|a GM) (?:ruling|catch|word|decision|rule|doctrine|correction)s?\b|\bthe GM ruled\b|\bGM,? \d{4}-\d{2}",
    )
});
static POINTER: LazyLock<Regex> = LazyLock::new(|| {
    compiled(
        &["(?:", PATTERN, r"[A-Za-z0-9._-]+/|\bF\d{3}/)(?:(?:gm-)?request(?:/[A-Za-z0-9._-]+)?\.md|gm-review\.jsonl|rulings-\d{4}-\d{2}-\d{2}\.md)|docs/gm-rulings(?:/part-\d+)?\.md"].concat(),
    )
});
// The words by which a text says that no record of the GM's words backs it.
static DISCLAIMS: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"(?i)\bno record of (?:the GM's|his) words\b"));
static COMMENT: LazyLock<Regex> = LazyLock::new(|| compiled(r"(?s)<!--.*?-->"));
static CANON: LazyLock<Regex> = LazyLock::new(|| compiled(r"\s-\s+CANON\b"));

// One attribution with no record behind it.
#[derive(Debug)]
struct Found {
    file: String,
    line: usize,
    kind: &'static str,
    says: String,
    key: String,
    excerpt: String,
    // A pointer it names that does not exist.
    missing: Option<String>,
}

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// The words by which `text` names a ruling of the GM's, and the first pointer it gives, if any (none of them resolves). `None` when it
// names no ruling, or names a record that exists.
// PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named
// PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.second_hand_refused
// PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.disclaimer_passes
fn unbacked(root: &Path, text: &str) -> Option<(String, Option<String>)> {
    let says = NAMES.find(text).ok().flatten()?.as_str().to_owned();
    if DISCLAIMS.is_match(text).unwrap_or(false) {
        return None;
    }
    let pointers: Vec<String> = POINTER
        .find_iter(text)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect();
    if pointers
        .iter()
        .any(|p| root.join(l7r_gate_core::spec_dir::found(root, p)).is_file())
    {
        return None;
    }
    Some((says, pointers.into_iter().next()))
}

fn found(root: &Path, file: &str, line: usize, kind: &'static str, text: &str) -> Option<Found> {
    let (says, missing) = unbacked(root, text)?;
    let flat = normalized(text);
    Some(Found {
        file: file.to_owned(),
        line,
        kind,
        says,
        key: l7r_base::sha256::hex(flat.as_bytes())[..16].to_owned(),
        excerpt: flat.chars().take(120).collect(),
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
        for m in COMMENT.find_iter(&text).map_while(Result::ok) {
            let line = 1 + text[..m.start()].matches('\n').count();
            out.extend(found(root, &file, line, "comment", m.as_str()));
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
    for tree in sorted_dir(&root.join("rust")) {
        let name = tree
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if tree.is_dir() && !NOT_CLAIMS.contains(&name.as_str()) {
            rust_files(root, &tree, &mut files);
        }
    }
    for file in files {
        let text = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
        for (at, line) in text.lines().enumerate() {
            if CANON.is_match(line).unwrap_or(false) {
                out.extend(found(root, &file, at + 1, "claim", line));
            }
        }
    }
    // each document's head, then the parts a split left beside it, so that a finding names the file its line stands in
    let mut files = Vec::new();
    for doc in PROCEDURES {
        files.push(doc.to_owned());
        let part = |n| l7r_gate_core::split_doc::part_path(doc, n);
        files.extend((1..).map(part).take_while(|p| root.join(p).is_file()));
    }
    for file in &files {
        let file = file.as_str();
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        for (at, line) in text.lines().enumerate() {
            let kind = if CANON.is_match(line).unwrap_or(false) {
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

// A baseline's rows and their `(file, key)`s, in its order.
fn rows(text: &str) -> Vec<(Value, (String, String))> {
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .map(|v| {
            let id = (
                v["file"].as_str().unwrap_or("").to_owned(),
                v["key"].as_str().unwrap_or("").to_owned(),
            );
            (v, id)
        })
        .collect()
}

fn row(f: &Found) -> String {
    json!({"file": f.file, "key": f.key, "kind": f.kind, "says": f.says, "excerpt": f.excerpt})
        .to_string()
        + "\n"
}

// The entries of the merge base's baseline, where the base has one; at a hand-in, of the base it names
// (`l7r_gate_core::delta_base`).
fn base_ids(root: &Path) -> Option<BTreeSet<(String, String)>> {
    let base = l7r_gate_core::delta_base::of(root);
    let spec = format!("{}:{BASELINE}", base.trim());
    if base.trim().is_empty() || git_text(root, &["cat-file", "-t", &spec]).trim() != "blob" {
        return None;
    }
    Some(
        rows(&git_text(root, &["show", &spec]))
            .into_iter()
            .map(|(_, id)| id)
            .collect(),
    )
}

// PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.baseline_shrinks
fn refusals(root: &Path, listed: &[(Value, (String, String))], found: &[Found]) -> String {
    let ids: BTreeSet<(String, String)> = listed.iter().map(|(_, id)| id.clone()).collect();
    let mut out = String::new();
    for f in found
        .iter()
        .filter(|f| !ids.contains(&(f.file.clone(), f.key.clone())))
    {
        let pointer = f
            .missing
            .as_ref()
            .map_or_else(String::new, |p| format!(" ({p} does not exist)"));
        let _ = writeln!(out, "check-gm-attributions: {}:{}: a {} names a ruling of the GM's (\"{}\") with no pointer to his recorded words{pointer} - {FIX}", f.file, f.line, f.kind, f.says);
    }
    let now: BTreeSet<(String, String)> = found
        .iter()
        .map(|f| (f.file.clone(), f.key.clone()))
        .collect();
    for (file, key) in ids.difference(&now) {
        let _ = writeln!(out, "check-gm-attributions: {BASELINE} lists {file} {key}, no longer found (fixed or edited) - drop it: scripts/gates/l7r-gate.sh check gm-attributions --prune");
    }
    if let Some(base) = base_ids(root) {
        for (file, key) in ids.difference(&base) {
            let _ = writeln!(out, "check-gm-attributions: {BASELINE} gained {file} {key}, which the merge base's copy does not list - the baseline only shrinks: take the entry out and give the attribution its pointer ({FIX})");
        }
    }
    out
}

fn write(root: &Path, text: &str) -> Outcome {
    match std::fs::write(root.join(BASELINE), text) {
        Ok(()) => Outcome::out(String::new()),
        Err(e) => Outcome::refuse(format!(
            "check-gm-attributions: cannot write {BASELINE}: {e}\n"
        )),
    }
}

pub(super) fn cli(args: &[String]) -> Outcome {
    let (mode, rest) = match args.first().map(String::as_str) {
        Some(m @ ("--prune" | "--seed")) => (m, &args[1..]),
        _ => ("", args),
    };
    if rest.len() > 1 || rest.first().is_some_and(|a| a.starts_with("--")) {
        return Outcome::usage("usage: l7r-gate check gm-attributions [--prune | --seed] [ROOT]\n");
    }
    let root = PathBuf::from(rest.first().map_or(".", String::as_str));
    let have = std::fs::read_to_string(root.join(BASELINE)).ok();
    let found = findings(&root);
    match (mode, have) {
        ("--seed", Some(_)) => Outcome::refuse(format!("check-gm-attributions: {BASELINE} exists and only shrinks - --prune drops the entries no longer found\n")),
        ("--seed", None) => write(&root, &found.iter().map(row).collect::<String>()),
        ("--prune", None) => Outcome::out(String::new()),
        ("--prune", Some(have)) => {
            let now: BTreeSet<(String, String)> = found.iter().map(|f| (f.file.clone(), f.key.clone())).collect();
            let kept: String = rows(&have)
                .into_iter()
                .filter(|(_, id)| now.contains(id))
                .map(|(v, _)| v.to_string() + "\n")
                .collect();
            write(&root, &kept)
        }
        (_, have) => {
            let said = refusals(&root, &rows(&have.unwrap_or_default()), &found);
            if said.is_empty() {
                Outcome::out(String::new())
            } else {
                Outcome::refuse(said)
            }
        }
    }
}

#[cfg(test)]
mod tests;
