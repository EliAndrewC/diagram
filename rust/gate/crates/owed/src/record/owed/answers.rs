// The record of what a check answered: `<git common dir>/record-checks/<slug>.json`, one file for each unit, with its fingerprint and
// every fingerprint ever answered. Every answer is written through here, but that `record merge-answers` joins another tree's files to
// these by itself. The guards only read them.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::env::Rooted;
use l7r_base::escape::enough;
use l7r_base::html_text::unescape;
use l7r_base::layout;
use l7r_base::pyjson;
use l7r_check_rounds::checks;
use l7r_gate_core::build;
use serde_json::{json, Map, Value};

use super::{listing, units_in, zfill4, FAMILIES};
use crate::record::args::Parsed;
use crate::record::delta::Delta;
use crate::record::modals;
use crate::record::repo::{self, fail, git, read_universal, utc_now, Fail};
use crate::record::units::{
    self as ru, pairs_of, question, re, Unit, HREF, NOTE, ORIG_STORED, ORIG_TOKEN, PASSAGE,
};
use crate::Reply;

mod cli;
mod depiction;
pub use super::reply::{reply_of, reply_text, unescaped};
pub use cli::{
    file_outside, file_outside_home, file_outside_in, file_outside_with, keep_noted_rows,
    keeps_notes, run_in, Outside,
};
pub use depiction::{amendment1_depiction_answered, legacy_depiction_answered, modals_then};

// The result [`settle`] records. Its words name the commonest case, a round's own EDIT blocks; the other changes that [`settle`] carries
// an answer over are recorded with it too.
pub const SETTLED: &str = "settled - only its round's own EDIT blocks were applied, verbatim, since it was answered (make apply-edits)";
// The result recorded where a quotation's note changed only by another check's fix, outside the quotation and its claim.
pub const FIXED: &str = "settled - another check's fix outside the quotation and its claim";
// The checks a reply's counts line may name.
const BATCH_CHECKS: [&str; 7] = [
    "modal-depiction",
    "modal-form",
    "modal-research",
    "quote-check",
    "record-format",
    "intro-check",
    "entry-drift",
];

// The checks whose finding a hand fix may be declared to answer (`FIXED_BY=`): every check of the record but quote-check, whose own finding
// owes its confirming pass.
const OTHER_CHECKS: [&str; 10] = [
    "entry-drift",
    "intro-check",
    "modal-depiction",
    "modal-form",
    "modal-research",
    "record-format",
    "record-style",
    "source-applicability",
    "source-reader",
    "translation-check",
];

static REPLY_FIRST: LazyLock<Regex> = LazyLock::new(|| re(r"^`?([a-z]+(?:-[a-z]+)+):"));
static REPLY_ANY: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"(?m)^`?({}): \S", BATCH_CHECKS.join("|"))));
static RUN: LazyLock<Regex> = LazyLock::new(|| re("\u{300c}([^\u{300c}\u{300d}]+)\u{300d}"));
static TAG: LazyLock<Regex> = LazyLock::new(|| re(r"<[^>]+>"));
static OUTSIDE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^#*\s*\**OUTSIDE THE CHANGE\**\s*:?\s*$"));
// The heading the agent files give a note that names no wrong outcome: such a note is listed, never filed.
static NOTED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#*\s*\**NOTED,? NOT FILED\**\s*:?\s*$"));
static ROW: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*-\s*`?([^|`]+?)`?\s*\|\s*(.+?)\s*\|\s*(.+?)\s*$"));
static PAGE_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^page: (\S+) ([0-9a-f]{40})$"));
static UNIT_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^unit: (.+) (\S+)$"));
static LINK_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^link: (\S+) (\S*)$"));
// The field of every link a quote-check note's answers read, each with its words (`units::link_pair`), and that of the moves a round's own
// EDITs made of them before the round was recorded, each by the pair before it.
pub const LINKS: &str = "links";
const LINK_SETTLES: &str = "link_settles";

// The unit checks an agent's reply answers: `modal-research` answers three, any other its own.
fn agent_checks(check: &str) -> Vec<String> {
    if check == "modal-research" {
        modals::RESEARCH_CHECKS
            .iter()
            .map(|c| (*c).to_owned())
            .collect()
    } else {
        vec![check.to_owned()]
    }
}

// A slug as a file name: percent-encoded, every byte but an ASCII letter, a digit and `_.-~`.
fn quoted(slug: &str) -> String {
    let mut out = String::new();
    for b in slug.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~".contains(&b) {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

// The repository's answer records: the directory `RECORD_CHECKS_DIR` names, else one in its git directory.
#[must_use]
pub fn store(root: &Path) -> PathBuf {
    store_given(root, record_checks_dir())
}

// `RECORD_CHECKS_DIR`, the store a caller names, such as a fixture's. In this crate's own tests it is none, so that a store a session
// exports never takes their answers; a test names its store through [`store_given`] and its kin.
#[cfg(not(test))]
pub(crate) fn record_checks_dir() -> Option<std::ffi::OsString> {
    std::env::var_os("RECORD_CHECKS_DIR")
}

// `RECORD_CHECKS_DIR` in this crate's tests: none.
#[cfg(test)]
pub(crate) fn record_checks_dir() -> Option<std::ffi::OsString> {
    None
}

// [`store`] with `RECORD_CHECKS_DIR` read from the environment `root` carries: a dependent crate's test hands its own, so that a store a
// session exports neither takes its answers nor answers for it.
#[must_use]
pub fn store_in(root: &Rooted) -> PathBuf {
    store_given(root, root.opt("RECORD_CHECKS_DIR").map(Into::into))
}

// [`store`] with `RECORD_CHECKS_DIR` given. The git directory is read from the files (`layout::common_dir`), since a worktree's `.git` is
// a file and `<tree>/.git` is then no directory to keep a store in; git is asked only where no `.git` stands above the root.
pub(super) fn store_given(root: &Path, named: Option<std::ffi::OsString>) -> PathBuf {
    store_named(named, &mut || {
        layout::common_dir(root).unwrap_or_else(|| Delta::new(root).git_dir())
    })
}

// [`store_given`] with the git directory asked for only where no store was named. It takes a `dyn` closure and is not generic, so that it
// is compiled once and every caller's run counts toward its coverage.
pub(crate) fn store_named(
    named: Option<std::ffi::OsString>,
    git_dir: &mut dyn FnMut() -> PathBuf,
) -> PathBuf {
    if let Some(dir) = named.filter(|d| !d.is_empty()) {
        return dir.into();
    }
    git_dir().join("record-checks")
}

fn file_of(store_dir: &Path, slug: &str) -> PathBuf {
    store_dir.join(quoted(slug) + ".json")
}

// A unit's record, or `{}` for none or an unreadable one.
#[must_use]
pub fn read_answer(store_dir: &Path, slug: &str) -> Map<String, Value> {
    std::fs::read_to_string(file_of(store_dir, slug))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn write_record(
    store_dir: &Path,
    slug: &str,
    rec: &Map<String, Value>,
    indent: Option<usize>,
    ascii: bool,
) -> Result<(), Fail> {
    let body = pyjson::dumps(&Value::Object(rec.clone()), indent, ascii) + "\n";
    std::fs::write(file_of(store_dir, slug), body).map_err(fail)
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_owned))
        .collect()
}

fn holds(rec: &Map<String, Value>, field: &str, text: &str) -> bool {
    rec.get(field)
        .and_then(Value::as_array)
        .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(text)))
}

// The links halves of the quotation keys an answer keeps; empty for one that kept none, or only keys older than the links in them.
fn links_read(rec: &Map<String, Value>) -> Vec<&str> {
    rec.get("qkeys")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|k| ru::links_half(k.as_str()?))
        .collect()
}

// Whether a quote-check note's answer is known to have read other links than those of `key`, the note's quotation key now.
// PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim
#[must_use]
pub fn link_unread(store_dir: &Path, slug: &str, key: &str) -> bool {
    let rec = read_answer(store_dir, slug);
    let read = links_read(&rec);
    !read.is_empty() && !read.iter().any(|l| Some(*l) == ru::links_half(key))
}

// Whether `pair` (`units::link_pair`) is known unread: at the same words the note's answers read other links and not this one. A record that
// kept no link at these words cannot say. One from before the pairs were kept is asked by its last answer's quotation keys.
fn pair_unread(rec: &Map<String, Value>, pair: &str) -> bool {
    let (words, links) = pair.split_once('@').unwrap_or((pair, ""));
    let kept = links_kept(rec);
    if kept.is_empty() {
        let read = links_read(rec);
        return !read.is_empty() && !read.contains(&links);
    }
    let mut beside = kept
        .iter()
        .filter(|p| p.split_once('@').is_some_and(|(w, _)| w == words))
        .peekable();
    beside.peek().is_some() && !beside.any(|p| p == pair)
}

// Every link pair a record's answers read.
#[must_use]
pub fn links_kept(rec: &Map<String, Value>) -> Vec<String> {
    strings(rec.get(LINKS))
}

fn unit_link_unread(store_dir: &Path, u: &Unit) -> bool {
    u.links
        .as_ref()
        .is_some_and(|pair| pair_unread(&read_answer(store_dir, &u.slug), pair))
}

// Whether `u` is answered as it stands: at its words, and, for a quote-check note, at a link its answers are not known to have missed.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.moved_link_owes
#[must_use]
pub fn stands(store_dir: &Path, u: &Unit) -> bool {
    answered(store_dir, &u.slug, &u.fingerprint, &u.reading) && !unit_link_unread(store_dir, u)
}

// Whether quote-check has read a note as its quotation key `now` has it: its answer `rec` keeps that key, or main's words (`base`) have
// it. A key kept before the links were in it cannot say which page was read. It counts where the answer keeps no newer key and main's
// note, if there is one, links the same pages.
// PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim
fn quotation_read(rec: &Map<String, Value>, now: &str, base: Option<&String>) -> bool {
    if holds(rec, "qkeys", now) || base.is_some_and(|b| b == now) {
        return true;
    }
    let (quotation, links) = now.split_once('@').unwrap_or((now, ""));
    let on_main = base.and_then(|b| ru::links_half(b)).unwrap_or("");
    holds(rec, "qkeys", quotation)
        && links_read(rec).is_empty()
        && (on_main.is_empty() || on_main == links)
}

// Records an answer; every fingerprint ever answered is kept.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn write_answer(
    store_dir: &Path,
    slug: &str,
    fp: &str,
    result: &str,
    pages: Option<&Value>,
) -> Result<(), Fail> {
    write_judged(
        store_dir,
        slug,
        fp,
        result,
        pages,
        build::current().as_ref(),
    )
}

// The field a re-run's answer carries: `{"fingerprint", "was"}`, the text it judged and the result the unit already held at that text. A
// re-run's new finding is one on text an earlier answer let stand, so a wording one is listed by `make apply-edits` and not applied; a
// factual one is applied.
pub const RERUN: &str = "rerun";
// The field an answer from a bundle carries: its manifest's digest, by which the same bundle recorded again is told from a re-run, whose
// manifest differs because its bundle holds one more earlier round.
pub const MANIFEST: &str = "manifest";

// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.rerun_wording_held
// [`write_answer`] for a check's reply, marking the record a re-run where `fp` was answered before: the earlier result stands beside the
// new one, and `make apply-edits` holds the re-run's wording EDITs on that unit while its fingerprint stands.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn answer_unit(
    store_dir: &Path,
    slug: &str,
    fp: &str,
    result: &str,
    pages: Option<&Value>,
    manifest: &str,
) -> Result<(), Fail> {
    let old = read_answer(store_dir, slug);
    // The same bundle recorded again (after a refused line or a hold) is the same round and no re-run: its mark, if any, stays.
    let same = !manifest.is_empty() && old.get(MANIFEST).and_then(Value::as_str) == Some(manifest);
    let mark = if same {
        old.get(RERUN).cloned()
    } else if answered(store_dir, slug, fp, "") {
        let was = old.get("result").and_then(Value::as_str).unwrap_or("");
        Some(json!({"fingerprint": fp, "was": was}))
    } else {
        None
    };
    write_answer(store_dir, slug, fp, result, pages)?;
    if manifest.is_empty() && mark.is_none() {
        return Ok(());
    }
    let mut rec = read_answer(store_dir, slug);
    if !manifest.is_empty() {
        rec.insert(MANIFEST.to_owned(), json!(manifest));
    }
    if let Some(m) = mark {
        rec.insert(RERUN.to_owned(), m);
    }
    write_record(store_dir, slug, &rec, Some(1), true)
}

// The result a unit held before a re-run on the text it holds now, or None where no re-run judged it or its text moved since.
#[must_use]
pub fn rerun_at(store_dir: &Path, slug: &str) -> Option<String> {
    let rec = read_answer(store_dir, slug);
    let mark = rec.get(RERUN)?;
    (mark.get("fingerprint") == rec.get("fingerprint")).then(|| {
        mark.get("was")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    })
}

// What `make record-checked` says of the units of `done` that it recorded as a re-run, one line each.
#[must_use]
pub fn rerun_said(store_dir: &Path, done: &[String]) -> String {
    let mut out = String::new();
    for slug in done {
        if let Some(was) = rerun_at(store_dir, slug) {
            let _ = writeln!(out, "record-checked: {slug} - a re-run on text answered before (was: {was}); its wording EDITs are held by make apply-edits and listed in noted.jsonl, not applied (451 T232)");
        }
    }
    out
}

// [`write_answer`] judged by `judge`, the build whose answer it is, kept under `builds` by fingerprint, so that a landing can tell an
// answer judged by other builders' uncommitted code. `None`, where the launcher named no build, records none.
fn write_judged(
    store_dir: &Path,
    slug: &str,
    fp: &str,
    result: &str,
    pages: Option<&Value>,
    judge: Option<&Value>,
) -> Result<(), Fail> {
    std::fs::create_dir_all(store_dir).map_err(fail)?;
    let old = read_answer(store_dir, slug);
    let mut builds = old
        .get("builds")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut seen: Vec<Value> = old
        .get("answered")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|f| f.as_str() != Some(fp))
        .cloned()
        .collect();
    seen.push(json!(fp));
    let mut settles = old
        .get("settles")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let settled = settles.remove(fp);
    for f in std::iter::once(json!(fp)).chain(settled.iter().cloned()) {
        let f = f.as_str().unwrap_or("").to_owned();
        match judge {
            Some(b) => builds.insert(f, b.clone()),
            None => builds.remove(&f),
        };
    }
    if let Some(after) = settled {
        seen.push(after);
    }
    let mut rec = Map::new();
    rec.insert("unit".to_owned(), json!(slug));
    rec.insert("fingerprint".to_owned(), json!(fp));
    rec.insert("answered".to_owned(), Value::Array(seen));
    rec.insert("result".to_owned(), json!(result));
    rec.insert("utc".to_owned(), json!(utc_now()));
    if let Some(p) = pages.filter(|p| p.as_object().is_some_and(|m| !m.is_empty())) {
        rec.insert("pages".to_owned(), p.clone());
    }
    if !settles.is_empty() {
        rec.insert("settles".to_owned(), Value::Object(settles));
    }
    if !builds.is_empty() {
        rec.insert("builds".to_owned(), Value::Object(builds));
    }
    for k in ["readings", "passages", "hrefs", "reply_quotes", LINKS] {
        if let Some(v) = old
            .get(k)
            .filter(|v| v.as_array().is_some_and(|a| !a.is_empty()))
        {
            rec.insert(k.to_owned(), v.clone());
        }
    }
    if let Some(moves) = old.get(LINK_SETTLES) {
        rec.insert(LINK_SETTLES.to_owned(), moves.clone());
    }
    write_record(store_dir, slug, &rec, Some(1), true)
}

// Carries a unit's answer from `before` to `after` where the caller knows that the change between them owes no new check: a round's own EDIT
// blocks, another round's that changed no fact, or a split's page added to a `Drawing:` line. It gives "answered"; "pending" where `before`
// has no answer yet, whose answer will then cover `after` too; and "" where there is nothing to carry.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.own_edits_settle
pub fn settle(store_dir: &Path, slug: &str, before: &str, after: &str) -> Result<String, Fail> {
    if before.is_empty() || after.is_empty() || before == after {
        return Ok(String::new());
    }
    let mut rec = read_answer(store_dir, slug);
    if answered(store_dir, slug, before, "") {
        if !holds(&rec, "answered", after) {
            let result = format!(
                "{SETTLED}; was: {}",
                rec.get("result").and_then(Value::as_str).unwrap_or("")
            );
            // A settled answer stays its judge's and is never the settling build's, since nothing judged it again.
            let judge = rec.get("builds").and_then(|b| b.get(before));
            write_judged(store_dir, slug, after, &result, rec.get("pages"), judge)?;
        }
        return Ok("answered".to_owned());
    }
    std::fs::create_dir_all(store_dir).map_err(fail)?;
    if !rec.contains_key("unit") {
        rec.insert("unit".to_owned(), json!(slug));
    }
    let mut settles = rec
        .get("settles")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    settles.insert(before.to_owned(), json!(after));
    rec.insert("settles".to_owned(), Value::Object(settles));
    write_record(store_dir, slug, &rec, Some(1), true)?;
    Ok("pending".to_owned())
}

// A quote-check note as it stands in one state of the tree: its fingerprint, its quotation key and its link pair.
#[derive(Clone, Default)]
pub struct NoteRead {
    pub fingerprint: String,
    pub key: String,
    pub pair: String,
}

// The [`NoteRead`] of the quote-check note `slug` in `rec`.
#[must_use]
pub fn note_read(rec: &ru::Record, slug: &str) -> NoteRead {
    NoteRead {
        fingerprint: ru::fingerprint(rec, slug),
        key: ru::quotation_key(rec, slug),
        pair: ru::link_pair(rec, slug).unwrap_or_default(),
    }
}

// [`settle`] for a quote-check note, whose link a round's own EDIT may have moved with or without its words. Where the note was answered
// at the words and the link before, those after are kept as read; else the move waits for the round's own answer ([`keep_link`]).
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.own_edits_settle
pub fn settle_note(
    store_dir: &Path,
    slug: &str,
    before: &NoteRead,
    after: &NoteRead,
) -> Result<String, Fail> {
    if answered(store_dir, slug, &before.fingerprint, "")
        && !pair_unread(&read_answer(store_dir, slug), &before.pair)
    {
        settle(store_dir, slug, &before.fingerprint, &after.fingerprint)?;
        keep_reading(store_dir, slug, &after.key, "qkeys")?;
        keep_reading(store_dir, slug, &after.pair, LINKS)?;
        return Ok("answered".to_owned());
    }
    std::fs::create_dir_all(store_dir).map_err(fail)?;
    let mut rec = read_answer(store_dir, slug);
    rec.entry("unit").or_insert_with(|| json!(slug));
    for (field, from, to) in [
        ("settles", &before.fingerprint, &after.fingerprint),
        (LINK_SETTLES, &before.pair, &after.pair),
    ] {
        if from != to {
            let mut moves = rec
                .get(field)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            moves.insert(from.to_owned(), json!(to));
            rec.insert(field.to_owned(), Value::Object(moves));
        }
    }
    write_record(store_dir, slug, &rec, Some(1), true)?;
    Ok("pending".to_owned())
}

// Keeps what a quote-check answer read of a note: its quotation key and its link pair, at the pair its bundle held (`held`) where the
// bundle says one, since a link moved while the check ran was not read, else at the tree's (`now`). A move by the round's own EDITs, put in
// before the round was recorded, is kept with it.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.own_edits_settle
fn keep_link(
    store_dir: &Path,
    slug: &str,
    now: &NoteRead,
    held: Option<&String>,
) -> Result<(), Fail> {
    let read = held.unwrap_or(&now.pair);
    let mut rec = read_answer(store_dir, slug);
    let moves = rec.remove(LINK_SETTLES);
    write_record(store_dir, slug, &rec, Some(1), true)?;
    let moved = moves
        .as_ref()
        .and_then(|m| m.get(read))
        .and_then(Value::as_str);
    let quotation = now.key.split('@').next().unwrap_or("");
    for pair in std::iter::once(read.as_str()).chain(moved) {
        let links = ru::links_half(pair).unwrap_or("");
        keep_reading(store_dir, slug, &format!("{quotation}@{links}"), "qkeys")?;
        keep_reading(store_dir, slug, pair, LINKS)?;
    }
    Ok(())
}

// The checks whose units a reply answers, read from its counts line; none where it has no such line.
pub fn reply_checks(reply: &str) -> Vec<String> {
    let first = reply
        .lines()
        .map(l7r_base::py_text::strip)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let found = REPLY_FIRST
        .captures(first)
        .ok()
        .flatten()
        .or_else(|| REPLY_ANY.captures(reply).ok().flatten());
    found.map_or_else(Vec::new, |m| {
        if &m[1] == "modal-research" {
            agent_checks("modal-research")
        } else {
            vec![m[1].to_owned()]
        }
    })
}

// Whether `fp` is answered or, for a source-reader or quote-check note, its `reading` was answered under another fingerprint.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_stands
pub fn answered(store_dir: &Path, slug: &str, fp: &str, reading: &str) -> bool {
    let rec = read_answer(store_dir, slug);
    rec.get("fingerprint").and_then(Value::as_str) == Some(fp)
        || holds(&rec, "answered", fp)
        || (!reading.is_empty() && holds(&rec, "readings", reading))
}

// The 「...」 runs of a text, whitespace dropped; the text itself where it has none.
fn runs_of(text: &str) -> Vec<String> {
    let squeeze = |t: &str| {
        t.chars()
            .filter(|c| !l7r_base::py_text::is_space(*c))
            .collect::<String>()
    };
    let found: Vec<String> = RUN
        .captures_iter(text)
        .map_while(Result::ok)
        .map(|c| squeeze(&c[1]))
        .collect();
    if found.is_empty() {
        vec![squeeze(text)]
    } else {
        found
    }
}

// What a source-reader reads of one note in the tree now, its pages and its passages' runs; both empty for a note not found.
fn note_parts(root: &Path, subject: &str) -> Result<(Vec<String>, Vec<String>), Fail> {
    let (stem, note) = subject.split_once('#').unwrap_or((subject, ""));
    if stem.contains('.') {
        return Ok((Vec::new(), Vec::new()));
    }
    let dir = root.join("research/questions");
    let prefix = format!("{stem}-");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(&prefix) && n.as_bytes().ends_with(b".notes.html"))
        .collect();
    names.sort();
    for name in names {
        let originals = dir.join(format!(
            "{}.originals.html",
            name.trim_end_matches(".notes.html")
        ));
        let table: std::collections::HashMap<String, String> = read_universal(&originals)?
            .map_or_else(Vec::new, |t| pairs_of(&ORIG_STORED, &t))
            .into_iter()
            .collect();
        let text = repo::read_text(&dir.join(&name))?;
        if let Some(body) = pairs_of(&NOTE, &text)
            .into_iter()
            .find(|(k, _)| k == note)
            .map(|p| p.1)
        {
            let origs: Vec<String> = ORIG_TOKEN
                .captures_iter(&body)
                .map_while(Result::ok)
                .map(|c| table.get(&c[1]).cloned().unwrap_or_default())
                .collect();
            let passages = if origs.is_empty() {
                let token_free = ORIG_TOKEN.replace_all(&body, "");
                let bare = TAG.replace_all(&token_free, "");
                pairs_of(&PASSAGE, &unescape(&bare))
                    .into_iter()
                    .map(|(a, b)| if a.is_empty() { b } else { a })
                    .collect()
            } else {
                origs
            };
            let hrefs = pairs_of(&HREF, &body).into_iter().map(|p| p.0).collect();
            return Ok((hrefs, passages.iter().flat_map(|p| runs_of(p)).collect()));
        }
    }
    Ok((Vec::new(), Vec::new()))
}

fn sorted_union(old: Vec<String>, new: Vec<String>) -> Value {
    let mut all = old;
    all.extend(new);
    all.sort();
    all.dedup();
    json!(all)
}

// Adds to a source-reader's answer what it read, the note's pages and passages, and the passages its reply quoted.
pub(super) fn keep_parts(
    store_dir: &Path,
    slug: &str,
    root: &Path,
    reply: &str,
) -> Result<(), Fail> {
    let mut rec = read_answer(store_dir, slug);
    if rec.is_empty() {
        return Ok(());
    }
    let (hrefs, runs) = note_parts(root, slug.split_once(':').map_or("", |p| p.1))?;
    let old_hrefs = strings(rec.get("hrefs"));
    rec.insert("hrefs".to_owned(), sorted_union(old_hrefs, hrefs));
    let old_passages = strings(rec.get("passages"));
    rec.insert("passages".to_owned(), sorted_union(old_passages, runs));
    if !reply.is_empty() {
        let quotes = runs_of(reply)
            .into_iter()
            .filter(|r| r.chars().count() > 1)
            .collect();
        let old_quotes = strings(rec.get("reply_quotes"));
        rec.insert("reply_quotes".to_owned(), sorted_union(old_quotes, quotes));
    }
    write_record(store_dir, slug, &rec, Some(1), true)
}

// Whether a source-reader note changed by nothing but passages its readers quoted themselves, on pages they read, with at least one passage
// they read still there: then it is not owed again.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_stands
fn readers_own(root: &Path, store_dir: &Path, slug: &str) -> Result<bool, Fail> {
    let rec = read_answer(store_dir, slug);
    let known: HashSet<String> = strings(rec.get("passages")).into_iter().collect();
    if known.is_empty() {
        return Ok(false);
    }
    let (hrefs, runs) = note_parts(root, slug.split_once(':').map_or("", |p| p.1))?;
    let quoted = strings(rec.get("reply_quotes"));
    let read: HashSet<String> = strings(rec.get("hrefs")).into_iter().collect();
    Ok(!runs.is_empty()
        && hrefs.iter().all(|h| read.contains(h))
        && runs.iter().any(|r| known.contains(r))
        && runs
            .iter()
            .all(|r| known.contains(r) || quoted.iter().any(|q| q.contains(r.as_str()))))
}

// Adds `reading` to an answer's list `field`: `readings` for what a source-reader or quote-check answer read, `qkeys` for a quote-check
// answer's quotation key.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn keep_reading(store_dir: &Path, slug: &str, reading: &str, field: &str) -> Result<(), Fail> {
    let mut rec = read_answer(store_dir, slug);
    if reading.is_empty() || rec.is_empty() || holds(&rec, field, reading) {
        return Ok(());
    }
    let mut list = rec
        .get(field)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    list.push(json!(reading));
    rec.insert(field.to_owned(), Value::Array(list));
    write_record(store_dir, slug, &rec, Some(1), true)
}

// How a landing reads the builds its answers were judged by. Only a landing asks: anywhere else an answer stands whatever build gave it.
struct Judged<'a> {
    landing: bool,
    own: build::Own<'a>,
}

impl<'a> Judged<'a> {
    fn new(root: &'a Path) -> Self {
        Self {
            landing: build::landing(),
            own: build::Own::at(root),
        }
    }

    // Why `u`, though answered at its fingerprint, is owed again: the build that answered it held uncommitted files that no commit of this
    // landing, and none since that build, holds ([`build::Own`]). None where the answer stands.
    // PROCESS: RECORD_CHECKS_OWED_BY_WORDS.foreign_build_reasked
    fn mixed(&mut self, store_dir: &Path, u: &Unit) -> Option<String> {
        if !self.landing {
            return None;
        }
        let rec = read_answer(store_dir, &u.slug);
        let judge = rec.get("builds").and_then(|b| b.get(&u.fingerprint));
        let own = &mut self.own;
        let paths = build::mixed(judge, build::RECORD, &mut |c, p, b| own.holds(c, p, b));
        (!paths.is_empty()).then(|| {
            format!(
                "answered by an l7r-gate built with other builders' uncommitted code ({}), not this landing's: re-judge it here (451 T197)",
                paths.join(", ")
            )
        })
    }
}

// Why a note answered at its words is owed again: its link opens a page no answer read.
const LINK_MOVED: &str =
    "the note's link changed since it was answered (READABLE on the page it now opens)";

// Every owed unit with no current answer.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn unanswered(root: &Path) -> Result<Vec<Unit>, Fail> {
    let delta = &mut Delta::new(root);
    let rows = units_in(delta, None, None, &FAMILIES, "")?;
    unanswered_in(delta, rows)
}

// The units of `rows` that have no current answer, on the reads of the computation that found them.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_stands
pub fn unanswered_in(delta: &mut Delta, rows: Vec<Unit>) -> Result<Vec<Unit>, Fail> {
    let s = delta.store();
    let root = delta.root();
    let modals_now = modals::modals_now(root, true)?;
    let fresh = |u: &Unit| answered(&s, &u.slug, &u.fingerprint, &u.reading);
    let depictions = rows.iter().filter(|u| u.check() == "modal-depiction");
    let moved: Vec<&str> = depictions
        .filter(|u| !fresh(u))
        .map(|u| u.slug.as_str())
        .collect();
    let then = modals_then(root, &s, &moved, &modals_now);
    let mut owed: Vec<Unit> = Vec::new();
    let mut judged = Judged::new(root);
    for u in rows {
        if fresh(&u)
            || legacy_depiction_answered(root, &s, &u.slug, &modals_now, &then)?
            || amendment1_depiction_answered(root, &s, &u.slug, &modals_now, &then)?
        {
            // PROCESS: RECORD_CHECKS_OWED_BY_WORDS.moved_link_owes
            if unit_link_unread(&s, &u) {
                owed.push(Unit {
                    occasion: LINK_MOVED.to_owned(),
                    ..u
                });
            } else if let Some(why) = judged.mixed(&s, &u) {
                owed.push(Unit { occasion: why, ..u });
            }
            continue;
        }
        owed.push(u);
    }
    let quote_owed: HashSet<String> = owed
        .iter()
        .filter(|u| u.check() == "quote-check")
        .map(|u| u.subject().to_owned())
        .collect();
    let mut out = Vec::new();
    for u in owed {
        if u.check() == "source-reader"
            && !quote_owed.contains(u.subject())
            && readers_own(root, &s, &u.slug)?
        {
            continue;
        }
        out.push(u);
    }
    Ok(out)
}

// Three random bytes in hex, which keep two entries of one second apart. A failed read is safe to ignore: it leaves zeros, and
// only an entry of that same second would then be overwritten.
fn token_hex() -> String {
    let mut bytes = [0u8; 3];
    let _ = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut bytes));
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

// Keeps a stated reason with the run records (`l7r_records::records`), where `make audit` reads every escape.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn bypass_log(root: &Path, target: &str, why: &str) -> Result<(), Fail> {
    let now = utc_now();
    let bl = l7r_records::records::log_dir(root, l7r_records::records::BYPASS).join(&now[..7]);
    std::fs::create_dir_all(&bl).map_err(fail)?;
    let head = git(root, &["rev-parse", "--short", "HEAD"]);
    let rec = json!({"utc": now, "target": target, "commit": head.trim(), "why": why});
    let stamp = format!("{}Z", now.replace(['-', ':'], "").trim_end_matches('Z'));
    let name = format!("{stamp}-{}.json", token_hex());
    std::fs::write(bl.join(name), pyjson::dumps(&rec, Some(2), true) + "\n").map_err(fail)
}

// What stands (`NoteRead`) of each quote-check note unit in `slugs`, at `rev` (None: the working tree); no write-up is
// read.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn quotation_keys(
    root: &Path,
    rev: Option<&str>,
    slugs: &[String],
) -> Result<std::collections::HashMap<String, String>, Fail> {
    let read = notes_read_in(&mut Delta::new(root), rev, slugs)?;
    Ok(read.into_iter().map(|(slug, n)| (slug, n.key)).collect())
}

// [`quotation_keys`] with each note's fingerprint and link pair, on one computation's reads.
fn notes_read_in(
    delta: &mut Delta,
    rev: Option<&str>,
    slugs: &[String],
) -> Result<std::collections::HashMap<String, NoteRead>, Fail> {
    let asked: HashSet<String> = slugs
        .iter()
        .filter_map(|s| Some(question(s.split_once(':')?.1)))
        .collect();
    let record = super::read_at_in(delta, rev, Some(&HashSet::new()), Some(&asked))?;
    Ok(slugs
        .iter()
        .filter(|s| s.starts_with("quote-check:") && !s.ends_with("#unfootnoted"))
        .map(|s| (s.clone(), note_read(&record, s)))
        .collect())
}

// PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared
// Answers quote-check notes that a hand fix of another check's finding changed, as the caller declares: at today's words, where the
// quotation, its link and its claim stand. It answers all of them or none, and gives the units answered and the units refused.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn fixed_answer(
    root: &Path,
    q: &str,
    notes: &str,
    fixed_by: &str,
) -> Result<(Vec<String>, Vec<String>), Fail> {
    let wanted: HashSet<&str> = notes.split(',').filter(|k| !k.is_empty()).collect();
    // One computation's reads serve the owed units, the store, the merge base and the base's record, so git is asked for each once.
    let delta = &mut Delta::new(root);
    let s = delta.store();
    let rows = units_in(delta, None, None, &FAMILIES, "")?;
    let owed: Vec<Unit> = unanswered_in(delta, rows)?
        .into_iter()
        .filter(|u| {
            u.check() == "quote-check"
                && question(u.subject()) == zfill4(q)
                && wanted.contains(u.subject().split_once('#').map_or("", |p| p.1))
        })
        .collect();
    let slugs: Vec<String> = owed.iter().map(|u| u.slug.clone()).collect();
    let now = notes_read_in(delta, None, &slugs)?;
    let base_rev = delta.merge_base();
    let base = if base_rev.is_empty() {
        std::collections::HashMap::default()
    } else {
        notes_read_in(delta, Some(&base_rev), &slugs)?
    };
    let refused: Vec<String> = owed
        .iter()
        .filter(|u| {
            now.get(&u.slug).is_none_or(|n| {
                let on_main = base.get(&u.slug).map(|b| &b.key);
                !quotation_read(&read_answer(&s, &u.slug), &n.key, on_main)
            })
        })
        .map(|u| u.slug.clone())
        .collect();
    if !refused.is_empty() {
        return Ok((Vec::new(), refused));
    }
    for u in &owed {
        let pages = read_answer(&s, &u.slug).get("pages").cloned();
        write_answer(
            &s,
            &u.slug,
            &u.fingerprint,
            &format!("{FIXED}: {fixed_by}"),
            pages.as_ref(),
        )?;
        keep_reading(
            &s,
            &u.slug,
            now.get(&u.slug).map_or("", |n| n.key.as_str()),
            "qkeys",
        )?;
        keep_reading(&s, &u.slug, u.links.as_deref().unwrap_or(""), LINKS)?;
    }
    Ok((owed.into_iter().map(|u| u.slug).collect(), Vec::new()))
}

// Why a record without a bundle is refused, or "".
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read
#[must_use]
pub fn bundle_less_refusal(check: &str, notes: &str, reason: &str) -> String {
    if check == "source-reader" && !notes.is_empty() {
        return String::new();
    }
    if !reason.is_empty() && enough(reason) {
        return String::new();
    }
    if !reason.is_empty() {
        return "REASON needs two words and eight characters - it is kept in the bypass records for the audit".to_owned();
    }
    format!(
        "a {check} answer without BUNDLE= records today's content, which the check may never have read: pass the BUNDLE= it read, or REASON=\"<why>\" (written to the bypass records). A fix that applies a check's findings is owed its second round."
    )
}

// What an answer names its subject by: a question, its notes' keys, a source's key, or pop-up kinds.
pub struct Named<'a> {
    pub q: &'a str,
    pub notes: &'a str,
    pub key: &'a str,
    pub kind: &'a str,
}

// The manifest a `BUNDLE=` names: `MANIFEST.md` in the bundle's directory, or that file where it is named itself, as `make check-bundle`
// prints it.
#[must_use]
pub fn bundle_manifest(bundle: &str) -> std::path::PathBuf {
    let given = Path::new(bundle);
    if given.is_file() {
        given.to_path_buf()
    } else {
        given.join("MANIFEST.md")
    }
}

// Answers the units of `checks` that the bundle's manifest lists, each at the fingerprint it lists.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read
fn answer_from_bundle(
    s: &Path,
    checks: &[String],
    result: &str,
    bundle: &str,
) -> Result<Vec<String>, Fail> {
    let text = read_universal(&bundle_manifest(bundle))?.unwrap_or_default();
    let mut pages = Map::new();
    for c in PAGE_LINE.captures_iter(&text).map_while(Result::ok) {
        pages.insert(c[1].to_owned(), json!(c[2].to_owned()));
    }
    let pages = Value::Object(pages);
    let sum = ru::digest(&[&text]);
    let mut done = Vec::new();
    for c in UNIT_LINE.captures_iter(&text).map_while(Result::ok) {
        if checks.iter().any(|ch| c[1].split(':').next() == Some(ch)) {
            answer_unit(s, &c[1], &c[2], result, Some(&pages), &sum)?;
            done.push(c[1].to_owned());
        }
    }
    Ok(done)
}

// The link pair of each quote-check note a bundle's manifest names, as the bundle held it; none with no bundle.
fn links_held(bundle: &str) -> Result<std::collections::HashMap<String, String>, Fail> {
    if bundle.is_empty() {
        return Ok(std::collections::HashMap::default());
    }
    let text = read_universal(&bundle_manifest(bundle))?.unwrap_or_default();
    Ok(LINK_LINE
        .captures_iter(&text)
        .map_while(Result::ok)
        .map(|c| (c[1].to_owned(), c[2].to_owned()))
        .collect())
}

// The units answered, and the tree's owed units where they were computed to find them (None for a bundle's answer).
type Answered = (Vec<String>, Option<Vec<Unit>>);

fn answer_inner(
    delta: &mut Delta,
    check: &str,
    result: &str,
    bundle: &str,
    named: &Named,
) -> Result<Answered, Fail> {
    let s = delta.store();
    let checks = agent_checks(check);
    if !bundle.is_empty() {
        return Ok((answer_from_bundle(&s, &checks, result, bundle)?, None));
    }
    let wanted: HashSet<&str> = named.notes.split(',').filter(|k| !k.is_empty()).collect();
    let mut done = Vec::new();
    let rows = units_in(delta, None, None, &FAMILIES, "")?;
    for u in &rows {
        if !checks.iter().any(|c| c == u.check()) {
            continue;
        }
        let note = u.subject().split_once('#').map_or("", |p| p.1);
        let by_q = !named.q.is_empty()
            && question(u.subject()) == zfill4(named.q)
            && (wanted.is_empty() || wanted.contains(note));
        let by_key = !named.key.is_empty() && u.subject() == named.key;
        let by_kind = !named.kind.is_empty() && named.kind.split(',').any(|k| k == u.subject());
        if by_q || by_key || by_kind {
            answer_unit(&s, &u.slug, &u.fingerprint, result, None, "")?;
            done.push(u.slug.clone());
        }
    }
    Ok((done, Some(rows)))
}

// Records the answer for every unit of `check` that the bundle carried, or that the tree owes on the named subject, and closes that
// check's dispatches on those subjects.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn answer(
    root: &Path,
    check: &str,
    result: &str,
    bundle: &str,
    named: &Named,
    reply: &str,
) -> Result<Vec<String>, Fail> {
    // One computation's reads serve the answer and the readings it keeps. Recording an answer changes no unit, so the owed units the answer
    // was matched against give the readings too; a bundle's answer computed none, and they are computed here.
    let delta = &mut Delta::new(root);
    let (done, rows) = answer_inner(delta, check, result, bundle, named)?;
    if !done.is_empty() && (check == "source-reader" || check == "quote-check") {
        let s = delta.store();
        let now: Vec<Unit> = match rows {
            Some(rows) => rows,
            None => units_in(delta, None, None, &FAMILIES, "")?,
        };
        let readings: std::collections::HashMap<&str, &str> = now
            .iter()
            .filter(|u| u.check() == check)
            .map(|u| (u.slug.as_str(), u.reading.as_str()))
            .collect();
        let qk = if check == "quote-check" {
            notes_read_in(&mut Delta::new(root), None, &done)?
        } else {
            std::collections::HashMap::default()
        };
        let held = links_held(bundle)?;
        for slug in &done {
            keep_reading(
                &s,
                slug,
                readings.get(slug.as_str()).copied().unwrap_or(""),
                "readings",
            )?;
            if let Some(note) = qk.get(slug) {
                keep_link(&s, slug, note, held.get(slug))?;
            }
            if check == "source-reader" {
                keep_parts(&s, slug, root, reply)?;
            }
        }
    }
    if !done.is_empty() {
        checks::rounds::record_answer(root, check, &done);
    }
    Ok(done)
}
