// PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.other_fix_settles
//
// Apply the ready-made edits a check agent's report ends its findings with: `l7r-gate record apply-edits` (`make apply-edits`).
//
// - An EDIT block is applied only where its old text occurs exactly once in a record file or a pop-up's file.
// - A GLOSSARY block reserves its file under the host-wide lock ([`super::reserve`]).
//
// Then the round settles. The owed units of the reply's check are fingerprinted before and after the blocks go in, and a unit
// whose content only those blocks moved is settled with the round's answer. Without this, applying a check's own fix would owe
// that check again.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::number_ranges;
use l7r_gate_research::prepass::prepass_words;
use l7r_gate_research::pyre::py;
use l7r_hooks::guards::house_style_hooks::americanize_within;
use l7r_text::env::Rooted;
use l7r_text::py_text::{repr, strip};
use l7r_text::pyjson::{dumps, py_str};
use serde_json::{json, Value};

use super::reserve::{reserve, Ask, Refused};
use crate::record::args::{parse_with, Spec};
use crate::record::bundle::modal::research_held;
use crate::record::owed::answers::reply_text;
use crate::Reply;

const RECORD: &str = "research/";
const MODALS: &str = l7r_text::map_data_path!("interactive/classes/");
const SHEET_MODALS: &str = l7r_text::map_data_path!("interactive/compound_kinds/");
const MODAL_FILES: &str = l7r_text::map_data_path!("interactive/assets/modals/");
const ROOTS: [&str; 4] = [RECORD, MODALS, SHEET_MODALS, MODAL_FILES];
const TERMS: &str = l7r_text::map_data_path!("interactive/assets/glossary/");

static EDIT: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(
        r"(?sm)^(?P<ind>[ \t]*)EDIT[ \t]+(?:\((?P<cat>[A-Za-z][A-Za-z -]*)\)[ \t]+)?`?(?P<path>[^\n`]+?)`?[ \t]*\n\k<ind><<<\n(?P<old>.*?)\n\k<ind>===\n(?:(?P<new>.*?)\n)??\k<ind>>>>[ \t]*$",
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});
static GLOSSARY: LazyLock<Regex> = LazyLock::new(|| {
    l7r_gate_core::record::units::re(
        r"(?m)^[ \t]*GLOSSARY[ \t]+(?P<term>[^|\n]+?)[ \t]*\|[ \t]*(?P<variants>[^|\n]*?)[ \t]*\|[ \t]*(?P<def>[^\n]+?)[ \t]*$",
    )
});
static QUESTION: LazyLock<Regex> =
    LazyLock::new(|| py(r"(?:^|/)research/questions/(\d{4})-[^/]*\.html$"));
static MODAL: LazyLock<Regex> = LazyLock::new(|| py(r"modals/(\w+)/([^/]+)\.md$"));

// An EDIT block, its new text as the reply wrote it: the house style is applied where the text lands (`apply_edit`), since only
// there can a quotation around it be seen and left alone.
//
// - `brk`: the new text is a lone empty line, which means a paragraph break.
// - `category`: what its header names (`EDIT (LINKS) <path>`), empty for none.
// - `finding`: the reply's text since the block before it, where a reversal states its `REVERSES round <n>:` and its evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub n: usize,
    pub path: String,
    pub old: String,
    pub new: String,
    pub brk: bool,
    pub category: String,
    pub finding: String,
}

// A GLOSSARY block: the term, its variants and its definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    pub n: usize,
    pub term: String,
    pub variants: Vec<String>,
    pub def: String,
}

// One block of a reply, numbered from 1 in the reply's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Edit(Edit),
    Glossary(Term),
}

impl Block {
    pub(super) fn n(&self) -> usize {
        match self {
            Self::Edit(e) => e.n,
            Self::Glossary(t) => t.n,
        }
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "a `map_err` adapter, named so each call stays one line"
)]
fn os_error(e: std::io::Error) -> String {
    format!("OSError: {e}")
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "a `map_err` adapter, named so each call stays one line"
)]
fn record_error(e: l7r_gate_research::Error) -> String {
    format!("{}: {}", e.kind, e.message)
}

fn dedent(text: &str, indent: &str) -> String {
    if indent.is_empty() {
        return text.to_owned();
    }
    text.split('\n')
        .map(|l| l.strip_prefix(indent).unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
}

// Every EDIT and GLOSSARY block, in the report's order.
#[must_use]
pub fn blocks(report: &str) -> Vec<Block> {
    let mut found: Vec<(usize, Block)> = Vec::new();
    let mut since = 0;
    for m in EDIT.captures_iter(report).map_while(Result::ok) {
        let g = |k: &str| m.name(k).map_or("", |x| x.as_str());
        let ind = g("ind");
        let new = m.name("new").map(|x| x.as_str());
        let (start, end) = m.get(0).map_or((0, 0), |x| (x.start(), x.end()));
        let finding = report.get(since..start).unwrap_or("").to_owned();
        since = end;
        found.push((
            start,
            Block::Edit(Edit {
                n: 0,
                path: strip(g("path")).to_owned(),
                old: dedent(g("old"), ind),
                new: dedent(new.unwrap_or(""), ind),
                brk: new == Some(""),
                category: g("cat").trim().to_uppercase(),
                finding,
            }),
        ));
    }
    for m in GLOSSARY.captures_iter(report).map_while(Result::ok) {
        let g = |k: &str| m.name(k).map_or("", |x| x.as_str());
        let variants = g("variants")
            .split(',')
            .map(strip)
            .filter(|v| !v.is_empty() && *v != "-")
            .map(str::to_owned)
            .collect();
        found.push((
            m.get(0).map_or(0, |x| x.start()),
            Block::Glossary(Term {
                n: 0,
                term: strip(g("term")).to_owned(),
                variants,
                def: strip(g("def")).to_owned(),
            }),
        ));
    }
    found.sort_by_key(|f| f.0);
    found
        .into_iter()
        .enumerate()
        .map(|(i, (_, mut b))| {
            match &mut b {
                Block::Edit(e) => e.n = i + 1,
                Block::Glossary(t) => t.n = i + 1,
            }
            b
        })
        .collect()
}

// The file an EDIT names, if it lies under the record or a pop-up's files.
fn resolve(root: &Path, path: &str) -> Option<PathBuf> {
    // an absolute path replaces the root in `join`, and is then held to the same folders
    let p = l7r_gate_research::resolve(&root.join(path));
    ROOTS
        .iter()
        .any(|r| p.starts_with(root.join(r)))
        .then_some(p)
}

fn read(p: &Path) -> Result<String, String> {
    let raw = std::fs::read(p).map_err(os_error)?;
    let text = String::from_utf8(raw).map_err(|e| format!("UnicodeDecodeError: {e}"))?;
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

// For a modal-form reply's EDIT on a pop-up: the wording a research round fixed that its old text holds and its new text drops,
// empty for none.
fn held_dropped(root: &Path, path: &str, old: &str, new: &str) -> Result<String, String> {
    let Some(m) = MODAL.captures(path).ok().flatten() else {
        return Ok(String::new());
    };
    let Some(target) = resolve(root, path).filter(|t| t.is_file()) else {
        return Ok(String::new());
    };
    let held = held_of(root, &format!("{}/{}", &m[1], &m[2]), &read(&target)?);
    Ok(held
        .into_iter()
        .find(|h| old.contains(h.as_str()) && !new.contains(h.as_str()))
        .unwrap_or_default())
}

#[cfg(test)]
thread_local! {
    // The wording a test says modal-research rounds fixed, in place of the transcripts `research_held` reads.
    static HELD: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

// The wording research rounds fixed on the pop-up `uid` that still stands in `text`.
fn held_of(root: &Path, uid: &str, text: &str) -> Vec<String> {
    #[cfg(test)]
    if let Some(held) = HELD.with(|h| h.borrow().clone()) {
        return held;
    }
    research_held(root, uid, text)
}

// The file with the block's one occurrence replaced, and the byte range the new text takes in it. A break becomes a blank line,
// and a whole line that is emptied takes its newline with it.
fn replaced(text: &str, old: &str, new: &str, brk: bool) -> (String, usize, usize) {
    let i = text.find(old).unwrap_or(0);
    let mut j = i + old.len();
    let whole =
        (i == 0 || text[..i].ends_with('\n')) && (j == text.len() || text[j..].starts_with('\n'));
    let new = if brk {
        if whole {
            ""
        } else {
            "\n\n"
        }
    } else if new.is_empty() && whole {
        j += usize::from(j < text.len());
        ""
    } else {
        new
    };
    (
        format!("{}{new}{}", &text[..i], &text[j..]),
        i,
        i + new.len(),
    )
}

// One EDIT block applied, skipped as already applied, or refused with why.
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
fn apply_edit(root: &Path, b: &Edit, dry: bool, form: bool) -> Result<String, String> {
    let Edit {
        path,
        old,
        new,
        brk,
        ..
    } = b;
    if form {
        let h = held_dropped(root, path, old, new)?;
        if !h.is_empty() {
            return Ok(format!("REFUSED - a modal-form EDIT drops wording a research round fixed ({}); reword around it, or put the fact to modal-research", repr(&h.chars().take(80).collect::<String>())));
        }
    }
    let Some(target) = resolve(root, path) else {
        return Ok(format!(
            "REFUSED - {path} is not under {RECORD}, {MODAL_FILES}, {MODALS} or {SHEET_MODALS}"
        ));
    };
    if !target.is_file() {
        return Ok(format!("REFUSED - no file {path}"));
    }
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let text = read(&target)?;
    let count = text.matches(old.as_str()).count();
    if !old.is_empty()
        && new.contains(old.as_str())
        && text.contains(new.as_str())
        && text.matches(new.as_str()).count() >= count
    {
        return Ok(format!("already applied to {name}"));
    }
    if count != 1 {
        return Ok(format!(
            "REFUSED - the old text occurs {count} times in {name}, not once"
        ));
    }
    if !dry {
        let (out, at, end) = replaced(&text, old, new, *brk);
        // the new text is corrected once it stands in the file, not before, so that a quotation the file holds around it
        // is seen and left alone
        std::fs::write(&target, americanize_within(&out, at, end)).map_err(os_error)?;
    }
    Ok(format!("applied to {name}"))
}

// A GLOSSARY block's file reserved under the host-wide lock, or skipped where the term is on file.
fn apply_term(root: &Path, b: &Term, dry: bool) -> Result<String, String> {
    let Term {
        term,
        variants,
        def,
        ..
    } = b;
    let mut have = HashSet::new();
    for path in number_ranges::listed(&root.join(TERMS)) {
        if path.extension().is_some_and(|x| x == "json") {
            let data: Value = l7r_text::pyjson::loads(&read(&path)?)
                .map_err(|e| format!("JSONDecodeError: {e}"))?;
            let t = data.get("term").map_or_else(String::new, |v| {
                v.as_str().map(str::to_lowercase).unwrap_or_default()
            });
            have.insert(t);
        }
    }
    if have.contains(&term.to_lowercase()) {
        return Ok(format!("skipped - '{term}' is already a glossary term"));
    }
    let mut all = vec![term.clone()];
    all.extend(variants.iter().filter(|v| *v != term).cloned());
    let entry = json!({"term": term, "def": def, "variants": all});
    if dry {
        return Ok(format!("would add a file for {}", repr(term)));
    }
    let ask = Ask {
        kind: "glossary",
        key: term,
        root,
        mirror: None,
        stub: Some(dumps(&entry, Some(1), false) + "\n"),
        timeout: 30.0,
        url: "",
        tags: "",
        command: std::env::args().collect::<Vec<_>>().join(" "),
        var: &l7r_records::consulted::var,
    };
    match reserve(&ask) {
        Ok(path) => Ok(format!(
            "added {}",
            path.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        )),
        Err(Refused::Refusal(why)) => Ok(format!("REFUSED - {why}")),
        Err(Refused::Raised(kind, why)) => Err(format!("{kind}: {why}")),
    }
}

// The question numbers whose files the report's EDIT blocks name.
fn touched_questions(found: &[Block]) -> Vec<String> {
    let mut out: Vec<String> = found
        .iter()
        .filter_map(|b| match b {
            Block::Edit(e) => QUESTION
                .captures(&e.path)
                .ok()
                .flatten()
                .map(|c| c[1].to_owned()),
            Block::Glossary(_) => None,
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

// Whether `root` is a repository's top level.
fn is_repo(root: &Path) -> bool {
    let (ok, top) = l7r_gate_core::cohort::git(root, &["rev-parse", "--show-toplevel"]);
    ok && l7r_gate_research::resolve(Path::new(strip(&top))) == l7r_gate_research::resolve(root)
}

mod frozen;
mod rerun;
mod round;
mod settled;

fn usage(e: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("apply_edits.py: error: {e}\n"),
        code: 2,
    }
}

// `l7r-gate record apply-edits <report> [--root R] [--skip 2,5] [--dry-run]`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_in(args, &Rooted::process(cwd))
}

// [`cli`] in `cwd` with the environment it carries, so that a test's round settles into the test's own answer records and never
// into those a session's exported `RECORD_CHECKS_DIR` names.
#[must_use]
pub fn cli_in(args: &[String], cwd: &Rooted) -> Reply {
    let specs = [
        Spec::value("--root"),
        Spec::value("--skip"),
        Spec::flag("--dry-run"),
        Spec::value("--rerun-ok"),
    ];
    let p = match parse_with(args, &specs, 1) {
        Ok(p) if !p.positional.is_empty() => p,
        Ok(_) => return usage("the following arguments are required: report"),
        Err(e) => return usage(&e),
    };
    let root = cwd.at(l7r_gate_research::resolve(&cwd.join(p.text("--root", "."))));
    let report = match reply_text(&cwd.join(&p.positional[0])) {
        Ok(r) => r,
        Err(e) => {
            return Reply {
                stdout: String::new(),
                stderr: e + "\n",
                code: 1,
            }
        }
    };
    // an EDIT line the parser cannot read refuses the whole reply before any block is applied or settled, since the round
    // would otherwise settle with a fix left out
    let unread = l7r_check_rounds::checks::reply::unread_edits(&report);
    if !unread.is_empty() {
        return Reply { stdout: String::new(), stderr: format!("apply-edits: refused, nothing applied - each EDIT block is {} (451 T195); these lines stand in no block it reads:\n  {}\nput each in the form and run it again\n", l7r_check_rounds::checks::reply::EDIT_FORM, unread.join("\n  ")), code: 2 };
    }
    let found = blocks(&report);
    let form = l7r_text::py_text::py_lines(&report)
        .into_iter()
        .map(strip)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .starts_with("modal-form:");
    if found.is_empty() {
        return Reply { stdout: String::new(), stderr: "apply-edits: the report carries no EDIT or GLOSSARY block - apply its findings by hand\n".to_owned(), code: 2 };
    }
    let mut skip = HashSet::new();
    for s in p
        .text("--skip", "")
        .split(',')
        .filter(|s| !strip(s).is_empty())
    {
        match strip(s).parse::<i64>() {
            Ok(n) => {
                skip.insert(usize::try_from(n).unwrap_or(usize::MAX));
            }
            Err(_) => {
                return Reply {
                    stdout: String::new(),
                    stderr: format!(
                        "ValueError: invalid literal for int() with base 10: {}\n",
                        repr(s)
                    ),
                    code: 1,
                }
            }
        }
    }
    let dry = p.on("--dry-run");
    if !dry {
        let why = frozen::refusal(&root, &report, &found, &skip);
        if !why.is_empty() {
            return Reply {
                stdout: String::new(),
                stderr: why,
                code: 2,
            };
        }
    }
    // a re-run's wording EDITs on text answered before are listed, not applied, unless `--rerun-ok` gives a reason
    // (`rerun.rs`)
    let held = rerun::held(&root, &report, &found, &skip);
    let asked = skip.clone();
    let said = if dry {
        String::new()
    } else {
        match rerun::hold(&root, &mut skip, &held, p.text("--rerun-ok", "")) {
            Ok(s) => s,
            Err(e) => {
                return Reply {
                    stdout: String::new(),
                    stderr: e + "\n",
                    code: 2,
                }
            }
        }
    };
    let mut out = round::run(&root, &report, &found, (&skip, &asked), dry, form);
    out.stdout = said + &out.stdout;
    out
}

#[cfg(test)]
mod tests;

// What `apply` tallied over the blocks.
#[derive(Default)]
struct Tally {
    refused: usize,
    terms: usize,
    edited: usize,
}

impl Tally {
    // The tallies of a round's two passes together.
    fn plus(&self, other: &Self) -> Self {
        Self {
            refused: self.refused + other.refused,
            terms: self.terms + other.terms,
            edited: self.edited + other.edited,
        }
    }
}

// The blocks `apply` leaves out: those skipped, those of them `--skip` named, those refused with why, and those of the other pass.
type Passed<'a> = (
    &'a HashSet<usize>,
    &'a HashSet<usize>,
    &'a BTreeMap<usize, String>,
    &'a HashSet<usize>,
);

// Every block applied, skipped or refused, each reported on its own line. Those in `held` belong to the round's other pass and
// are passed over. Of those in `skip`, `asked` holds the ones `--skip` named; the rest a re-run's hold put there.
fn apply(
    root: &Path,
    found: &[Block],
    (skip, asked, refused, held): Passed,
    dry: bool,
    form: bool,
    said: &mut String,
) -> Result<Tally, String> {
    let mut t = Tally::default();
    for b in found.iter().filter(|b| !held.contains(&b.n())) {
        if let (Some(why), Block::Edit(e)) = (refused.get(&b.n()), b) {
            t.refused += 1;
            let _ = writeln!(said, "  {}. {why}   ({})", b.n(), e.path);
            continue;
        }
        if skip.contains(&b.n()) {
            let why = if asked.contains(&b.n()) {
                "skipped (--skip)"
            } else {
                "held - a re-run's EDIT on text answered before, listed and not applied"
            };
            let _ = writeln!(said, "  {}. {why}", b.n());
            continue;
        }
        let (word, what) = match b {
            Block::Edit(e) => (apply_edit(root, e, dry, form)?, e.path.clone()),
            Block::Glossary(t) => (apply_term(root, t, dry)?, format!("GLOSSARY {}", t.term)),
        };
        t.refused += usize::from(word.starts_with("REFUSED"));
        t.terms += usize::from(word.starts_with("added"));
        t.edited += usize::from(word.starts_with("applied"));
        let _ = writeln!(said, "  {}. {word}   ({what})", b.n());
    }
    Ok(t)
}

// An EDIT someone already applied by hand is put back to its old text, so that the settling sees the round's own blocks move the
// unit.
fn unapply_by_hand(
    root: &Path,
    found: &[Block],
    skip: &HashSet<usize>,
    said: &mut String,
) -> Result<(), String> {
    for b in found.iter().filter_map(|b| {
        if let Block::Edit(e) = b {
            Some(e)
        } else {
            None
        }
    }) {
        let Edit {
            n, path, old, new, ..
        } = b;
        if skip.contains(n) || old.is_empty() || new.contains(old.as_str()) {
            continue;
        }
        let Some(target) = resolve(root, path).filter(|t| t.is_file()) else {
            continue;
        };
        let text = read(&target)?;
        if !text.is_empty()
            && !text.contains(old.as_str())
            && text.matches(new.as_str()).count() == 1
        {
            std::fs::write(&target, text.replacen(new.as_str(), old, 1)).map_err(os_error)?;
            let _ = writeln!(
                said,
                "  {n}. found applied by hand - settled through its reply   ({path})"
            );
        }
    }
    Ok(())
}

// The words of each question's prepass, for a record-format round.
fn words_of(
    root: &Path,
    questions: &[String],
) -> Result<BTreeMap<String, HashSet<String>>, String> {
    questions
        .iter()
        .map(|q| {
            prepass_words(root, q)
                .map(|w| (q.clone(), w))
                .map_err(record_error)
        })
        .collect()
}

// A JSON value as text, or `default` where there is none.
fn text(v: Option<&Value>, default: &str) -> String {
    v.map_or_else(|| default.to_owned(), py_str)
}
