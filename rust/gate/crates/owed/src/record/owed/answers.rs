//! The record of what a check answered (from `record_owed.py`, feature 449 T87): `<git common dir>/record-checks/<slug>.json`, per unit, its fingerprint and every fingerprint ever answered. One writer here; the guards read it.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_core::build;
use l7r_shared::checks;
use l7r_shared::env::Rooted;
use l7r_shared::escape::enough;
use l7r_shared::html_text::unescape;
use l7r_shared::layout::{self, Layout, Shape};
use l7r_shared::pyjson;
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
pub use cli::{file_outside, file_outside_in, file_outside_with, keep_noted_rows, run_in, Outside};
pub use depiction::{amendment1_depiction_answered, legacy_depiction_answered};

/// A round's own EDIT blocks settled it.
pub const SETTLED: &str = "settled - only its round's own EDIT blocks were applied, verbatim, since it was answered (make apply-edits)";
/// Another check's fix outside the quotation and its claim settled it.
pub const FIXED: &str = "settled - another check's fix outside the quotation and its claim";
/// The checks a reply's counts line may name.
const BATCH_CHECKS: [&str; 7] = [
    "modal-depiction",
    "modal-form",
    "modal-research",
    "quote-check",
    "record-format",
    "intro-check",
    "entry-drift",
];

static REPLY_FIRST: LazyLock<Regex> = LazyLock::new(|| re(r"^`?([a-z]+(?:-[a-z]+)+):"));
static REPLY_ANY: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"(?m)^`?({}): \S", BATCH_CHECKS.join("|"))));
static RUN: LazyLock<Regex> = LazyLock::new(|| re("\u{300c}([^\u{300c}\u{300d}]+)\u{300d}"));
static TAG: LazyLock<Regex> = LazyLock::new(|| re(r"<[^>]+>"));
static OUTSIDE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^#*\s*\**OUTSIDE THE CHANGE\**\s*:?\s*$"));
/// The heading the agent files give a note that names no wrong outcome (feature 451 T219): listed, never filed (451 T229).
static NOTED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#*\s*\**NOTED,? NOT FILED\**\s*:?\s*$"));
static ROW: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*-\s*`?([^|`]+?)`?\s*\|\s*(.+?)\s*\|\s*(.+?)\s*$"));
static PAGE_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^page: (\S+) ([0-9a-f]{40})$"));
static UNIT_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^unit: (.+) (\S+)$"));

/// The checks an agent's dispatch answers: `CHECK=modal-research` answers its three units.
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

/// `urllib.parse.quote(slug, safe="")`.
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

/// The clone's answer records: `RECORD_CHECKS_DIR` (a test's throwaway store), else its git dir.
#[must_use]
pub fn store(root: &Path) -> PathBuf {
    store_given(root, record_checks_dir())
}

/// `RECORD_CHECKS_DIR`, the store a caller names (a landing's replay, a fixture): the process's in a real run, none in this crate's
/// own tests, so a session's exported store never takes their answers (feature 451 T38: 11 tests turned red with it exported,
/// observed 2026-11-20); a test names its store through [`store_given`] and its kin.
#[cfg(not(test))]
pub(crate) fn record_checks_dir() -> Option<std::ffi::OsString> {
    std::env::var_os("RECORD_CHECKS_DIR")
}

/// `RECORD_CHECKS_DIR` in this crate's tests: none.
#[cfg(test)]
pub(crate) fn record_checks_dir() -> Option<std::ffi::OsString> {
    None
}

/// [`store`] with `RECORD_CHECKS_DIR` read from the environment `root` carries (feature 451 T38): a dependent crate's test hands
/// its own, so a session's exported store neither takes its answers nor answers for it (record 3 and bundle 1 tests turned red
/// with it exported, observed 2026-11-20).
#[must_use]
pub fn store_in(root: &Rooted) -> PathBuf {
    store_given(root, root.opt("RECORD_CHECKS_DIR").map(Into::into))
}

/// [`store`] with `RECORD_CHECKS_DIR` given. The common directory is the layout resolver's, read from the files (463 T057): a
/// worktree's `.git` is a FILE, so `<tree>/.git` is never a store; git is asked only where no `.git` stands above the root.
pub(super) fn store_given(root: &Path, named: Option<std::ffi::OsString>) -> PathBuf {
    store_named(named, &mut || {
        layout::common_dir(root).unwrap_or_else(|| Delta::new(root).git_dir())
    })
}

/// [`store_given`] with the git directory asked of a computation's reads, only where no store was named (one body, not
/// generic, so every caller's run counts toward its coverage).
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

/// A unit's record, or `{}` for none or an unreadable one.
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

/// Record an answer: every fingerprint ever answered is kept.
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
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

/// The field a re-run's answer carries (451 T232): `{"fingerprint", "was"}`, the text it judged and the result the unit already held
/// at it. Measured 2026-11-25 (451 T232): the two answers that differed on one fingerprint (sheet/guest-quarters' gaps on 11-24,
/// sheet/barracks' form on the re-run) each paired a round judging only a change with a later one judging more, so a re-run's new
/// finding is one on text an earlier answer stood on - a wording one listed, not applied, by `make apply-edits` (a factual one applies).
pub const RERUN: &str = "rerun";
/// The field an answer from a bundle carries (451 T232): its MANIFEST's digest, so the same bundle recorded again is told from a
/// re-run, whose bundle holds one more earlier round.
pub const MANIFEST: &str = "manifest";

/// [`write_answer`] for a check's reply, marking the record a re-run where `fp` was answered before (451 T232): the earlier result
/// stands beside the new one, and `make apply-edits` holds the re-run's wording EDITs on that unit while its fingerprint stands.
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
pub fn answer_unit(
    store_dir: &Path,
    slug: &str,
    fp: &str,
    result: &str,
    pages: Option<&Value>,
    manifest: &str,
) -> Result<(), Fail> {
    let old = read_answer(store_dir, slug);
    // the same bundle recorded again (after a refused line or a hold) is the same round, never a re-run: its mark, if any, stays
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

/// The result a unit held before a re-run on the text it holds now (451 T232), or none: no re-run, or its text moved since.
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

/// What `make record-checked` says of each unit of `done` it recorded as a re-run (451 T232), one line each.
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

/// [`write_answer`] judged by `judge`, the build whose answer it is (feature 451 T197): kept under `builds`, by fingerprint, so a
/// landing alone can tell an answer judged by other builders' uncommitted code; `None` (a build the launcher named not) records none.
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
    for k in ["readings", "passages", "hrefs", "reply_quotes"] {
        if let Some(v) = old
            .get(k)
            .filter(|v| v.as_array().is_some_and(|a| !a.is_empty()))
        {
            rec.insert(k.to_owned(), v.clone());
        }
    }
    write_record(store_dir, slug, &rec, Some(1), true)
}

/// A unit whose content moved from `before` to `after` by nothing but its round's own EDIT blocks is not owed that check again ("answered" or "pending"; "" for neither).
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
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
            // a settled answer is its judge's, never the settling build's: nothing judged it again (451 T197)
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

/// The checks whose units a reply answers.
pub fn reply_checks(reply: &str) -> Vec<String> {
    let first = reply
        .lines()
        .map(l7r_shared::py_text::strip)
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

/// `fp` answered, or, for a source-reader note, its `reading` answered under another fingerprint.
pub fn answered(store_dir: &Path, slug: &str, fp: &str, reading: &str) -> bool {
    let rec = read_answer(store_dir, slug);
    rec.get("fingerprint").and_then(Value::as_str) == Some(fp)
        || holds(&rec, "answered", fp)
        || (!reading.is_empty() && holds(&rec, "readings", reading))
}

/// The other session clones' answer stores.
fn sibling_stores(root: &Path) -> Vec<PathBuf> {
    siblings_given(root, record_checks_dir())
}

/// [`sibling_stores`] with `RECORD_CHECKS_DIR` given: a test's throwaway store has no siblings. Read through the layout resolver
/// (463 T057): the session clones standing under the main checkout's `.clones`, each by its own common directory - so a tree
/// sharing this one's (a builder's `<clone>-b1`) is no sibling - in either shape; none for a clone shape's repository standing in
/// no `.clones` (a scratch world, the mirror itself).
pub(super) fn siblings_given(root: &Path, named: Option<std::ffi::OsString>) -> Vec<PathBuf> {
    if !named.is_none_or(|d| d.is_empty()) {
        return Vec::new();
    }
    let Some(here) = Layout::of(root) else {
        return Vec::new();
    };
    let checkout = here.main_checkout();
    if here.shape() == Shape::Clone && checkout == here.coordinator() {
        return Vec::new();
    }
    let mut stores: Vec<PathBuf> = std::fs::read_dir(checkout.join(layout::CLONES))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|d| d.join(".git").exists())
        .filter_map(|d| layout::common_dir(&d))
        .filter(|c| c != here.common())
        .map(|c| c.join("record-checks"))
        .filter(|d| d.is_dir())
        .collect();
    stores.sort();
    stores.dedup();
    stores
}

/// An answer at these exact words in another clone's store, copied into this one.
fn adopt(s: &Path, others: &[PathBuf], slug: &str, fp: &str, reading: &str) -> Result<bool, Fail> {
    for o in others {
        if !answered(o, slug, fp, reading) {
            continue;
        }
        let rec = read_answer(o, slug);
        std::fs::create_dir_all(s).map_err(fail)?;
        let mut mine = read_answer(s, slug);
        let mut have = strings(mine.get("answered"));
        let mut extra: Vec<String> = rec
            .get("fingerprint")
            .and_then(Value::as_str)
            .filter(|f| !f.is_empty())
            .map(str::to_owned)
            .into_iter()
            .collect();
        extra.extend(
            strings(rec.get("answered"))
                .into_iter()
                .filter(|f| !f.is_empty()),
        );
        for f in extra {
            if !have.contains(&f) {
                have.push(f);
            }
        }
        mine.insert("answered".to_owned(), json!(have));
        let mut readings: Vec<String> = strings(mine.get("readings"));
        readings.extend(strings(rec.get("readings")));
        readings.sort();
        readings.dedup();
        mine.insert("readings".to_owned(), json!(readings));
        let mut builds = mine
            .get("builds")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        for (f, b) in rec
            .get("builds")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            builds.entry(f.clone()).or_insert_with(|| b.clone());
        }
        if !builds.is_empty() {
            mine.insert("builds".to_owned(), Value::Object(builds));
        }
        if !mine.contains_key("fingerprint") {
            mine.insert(
                "fingerprint".to_owned(),
                rec.get("fingerprint").cloned().unwrap_or(Value::Null),
            );
        }
        write_record(s, slug, &mine, None, false)?;
        return Ok(true);
    }
    Ok(false)
}

/// The 「...」 runs of a text, whitespace dropped; the text itself where it has none.
fn runs_of(text: &str) -> Vec<String> {
    let squeeze = |t: &str| {
        t.chars()
            .filter(|c| !l7r_shared::py_text::is_space(*c))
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

/// (the pages, the passages' runs) a source-reader reads of one note in the tree now; both empty for a note not found.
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

/// Add what a source-reader answer read - its pages and passages - and the passages its reply quoted.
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

/// A source-reader note changed by nothing but passages its last reader quoted itself, on the pages it read: not owed again.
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

/// Add a source-reader or quote-check answer's `reading` to its record (with `qkeys`, a quote-check answer's quotation key).
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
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

/// A landing alone's reading of the builds its answers were judged by (feature 451 T197): outside a landing it judges nothing, so an
/// answer stands as it always did.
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

    /// Why `u`, answered at its fingerprint by a build holding uncommitted files that no commit of the landing, or since that build, holds
    /// ([`build::Own`], T225), is owed again.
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

/// Every owed unit with no current answer.
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
pub fn unanswered(root: &Path) -> Result<Vec<Unit>, Fail> {
    let delta = &mut Delta::new(root);
    let rows = units_in(delta, None, None, &FAMILIES, "")?;
    unanswered_in(delta, rows)
}

/// Those of `rows` (every owed unit of the tree now) with no current answer, on the reads of the computation that found them.
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
pub fn unanswered_in(delta: &mut Delta, rows: Vec<Unit>) -> Result<Vec<Unit>, Fail> {
    let s = delta.store();
    let root = delta.root();
    let others = sibling_stores(root);
    let modals_now = modals::modals_now(root, true)?;
    let mut owed: Vec<Unit> = Vec::new();
    let mut judged = Judged::new(root);
    for u in rows {
        if answered(&s, &u.slug, &u.fingerprint, &u.reading)
            || adopt(&s, &others, &u.slug, &u.fingerprint, &u.reading)?
            || legacy_depiction_answered(root, &s, &u.slug, &modals_now)?
            || amendment1_depiction_answered(root, &s, &u.slug, &modals_now)?
        {
            if let Some(why) = judged.mixed(&s, &u) {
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

/// `secrets.token_hex(3)`.
fn token_hex() -> String {
    let mut bytes = [0u8; 3];
    let _ = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut bytes));
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// A stated reason, written where `make audit` reads every escape: the run records' store (`l7r_shared::records`, 462 T595).
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
pub fn bypass_log(root: &Path, target: &str, why: &str) -> Result<(), Fail> {
    let now = utc_now();
    let bl = l7r_shared::records::log_dir(root, l7r_shared::records::BYPASS).join(&now[..7]);
    std::fs::create_dir_all(&bl).map_err(fail)?;
    let head = git(root, &["rev-parse", "--short", "HEAD"]);
    let rec = json!({"utc": now, "target": target, "commit": head.trim(), "why": why});
    let stamp = format!("{}Z", now.replace(['-', ':'], "").trim_end_matches('Z'));
    let name = format!("{stamp}-{}.json", token_hex());
    std::fs::write(bl.join(name), pyjson::dumps(&rec, Some(2), true) + "\n").map_err(fail)
}

/// {slug: `quotation_key`} of quote-check note units at `rev` (None: the working tree); no write-up is read.
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
pub fn quotation_keys(
    root: &Path,
    rev: Option<&str>,
    slugs: &[String],
) -> Result<std::collections::HashMap<String, String>, Fail> {
    quotation_keys_in(&mut Delta::new(root), rev, slugs)
}

/// [`quotation_keys`], on one computation's reads.
fn quotation_keys_in(
    delta: &mut Delta,
    rev: Option<&str>,
    slugs: &[String],
) -> Result<std::collections::HashMap<String, String>, Fail> {
    let record = super::read_at_in(delta, rev, Some(&HashSet::new()))?;
    Ok(slugs
        .iter()
        .filter(|s| s.starts_with("quote-check:") && !s.ends_with("#unfootnoted"))
        .map(|s| (s.clone(), ru::quotation_key(&record, s)))
        .collect())
}

/// A hand fix of another check's finding, declared on quote-check notes: answered at today's words where the quotation and its claim stand, all or none.
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
pub fn fixed_answer(
    root: &Path,
    q: &str,
    notes: &str,
    fixed_by: &str,
) -> Result<(Vec<String>, Vec<String>), Fail> {
    let wanted: HashSet<&str> = notes.split(',').filter(|k| !k.is_empty()).collect();
    // one computation's reads for the owed units, the store, the merge base and the base's record (feature 449 T164): each asked of
    // git once, where four computations asked the merge base, the git directory and the base's listing again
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
    let now = quotation_keys_in(delta, None, &slugs)?;
    let base_rev = delta.merge_base();
    let base = if base_rev.is_empty() {
        std::collections::HashMap::default()
    } else {
        quotation_keys_in(delta, Some(&base_rev), &slugs)?
    };
    let refused: Vec<String> = owed
        .iter()
        .filter(|u| {
            now.get(&u.slug).is_none_or(|key| {
                !holds(&read_answer(&s, &u.slug), "qkeys", key) && Some(key) != base.get(&u.slug)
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
            now.get(&u.slug).map_or("", String::as_str),
            "qkeys",
        )?;
    }
    Ok((owed.into_iter().map(|u| u.slug).collect(), Vec::new()))
}

/// Why a record without a bundle is refused, or "".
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

/// What the named subject of an answer is: its q, note keys, key and kind names.
pub struct Named<'a> {
    pub q: &'a str,
    pub notes: &'a str,
    pub key: &'a str,
    pub kind: &'a str,
}

/// The bundle's answer, from its `MANIFEST.md`.
fn answer_from_bundle(
    s: &Path,
    checks: &[String],
    result: &str,
    bundle: &str,
) -> Result<Vec<String>, Fail> {
    let manifest = Path::new(bundle).join("MANIFEST.md");
    let text = read_universal(&manifest)?.unwrap_or_default();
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

/// The units answered, and the tree's owed units where they were computed to find them (none for a bundle's answer).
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

/// Record the answer for every unit of `check` the bundle carried, or that the tree owes on the named subject, and close that check's dispatches on those subjects.
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
pub fn answer(
    root: &Path,
    check: &str,
    result: &str,
    bundle: &str,
    named: &Named,
    reply: &str,
) -> Result<Vec<String>, Fail> {
    // ONE COMPUTATION'S READS for the answer and the readings it keeps (feature 449 T164): the owed units the answer was matched
    // against are the tree's units now - an answer record feeds no unit - so they give the readings too, where the Python computed them
    // twice in the port, and the store is asked of git once; a bundle's answer computed none, so it computes them here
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
            quotation_keys(root, None, &done)?
        } else {
            std::collections::HashMap::default()
        };
        for slug in &done {
            keep_reading(
                &s,
                slug,
                readings.get(slug.as_str()).copied().unwrap_or(""),
                "readings",
            )?;
            keep_reading(&s, slug, qk.get(slug).map_or("", String::as_str), "qkeys")?;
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
