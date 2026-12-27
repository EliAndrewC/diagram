// The claims index, and what a tree owes it: each claim of each unit in scope, the fingerprints of its code and its research, the
// committed index (`docs/generated/claims-index.json`), the page snapshots (`docs/generated/claims-pages.json`), and which claims a
// change owes a check, and why.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::sha256;
use l7r_check_rounds::checks::pages::read_page;
use l7r_text::pyjson::{dumps, sorted};
use serde_json::{Map, Value};

use super::bundle::{cited_pages, follow_names, read_pages};
use super::grammar::Claim;
use super::scope::all_units;
use super::units::{lstripped, Unit};
use crate::record::repo::{fail, Fail};
use crate::record::units::{digest, re};

pub const INDEX: &str = "docs/generated/claims-index.json";
pub const DEFERRED: &str = l7r_text::settings_dir::CLAIMS_DEFERRED;
// Why a row carried across the port of its code from Python is owed: its code is in another language, so its check is a full one.
const PORTED: &str = "ported";
pub const STORE: &str = "docs/generated/claims-pages.json";
pub const QUESTIONS: &str = "research/questions";
pub const SECTION_TRIAGE: &str = "section triage";
pub const CODE_TRIAGE: &str = "code triage";
pub const TRIAGED: [&str; 3] = ["triage", SECTION_TRIAGE, CODE_TRIAGE];

// The index's rows, in the order they were read or written.
pub type Index = Map<String, Value>;
// The page snapshots: a findings digest -> its blocks' digests.
pub type Store = Map<String, Value>;

// One claim as the tree holds it now: its key, the unit, the claim, and its fingerprints.
#[derive(Clone, Debug)]
pub struct Row {
    pub key: String,
    pub unit: Rc<Unit>,
    pub claim: Claim,
    pub code: String,
    pub research: String,
}

impl Row {
    pub fn uid(&self) -> String {
        self.unit.uid()
    }
}

// The claims by key, in the order first inserted: a key set again keeps its place.
#[derive(Default, Debug)]
pub struct Cur {
    rows: Vec<Row>,
    at: HashMap<String, usize>,
}

impl Cur {
    pub fn insert(&mut self, row: Row) {
        if let Some(&i) = self.at.get(&row.key) {
            self.rows[i] = row;
        } else {
            self.at.insert(row.key.clone(), self.rows.len());
            self.rows.push(row);
        }
    }

    pub fn get(&self, key: &str) -> Option<&Row> {
        self.at.get(key).map(|&i| &self.rows[i])
    }

    pub fn contains(&self, key: &str) -> bool {
        self.at.contains_key(key)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    // The rows by key, sorted.
    pub fn sorted(&self) -> Vec<&Row> {
        let mut v: Vec<&Row> = self.rows.iter().collect();
        v.sort_by(|a, b| a.key.cmp(&b.key));
        v
    }

    // The uid of every unit that carries a claim.
    pub fn uids(&self) -> HashSet<String> {
        self.rows.iter().map(Row::uid).collect()
    }
}

// Does a JSON value hold anything: not null, false, zero or empty?
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

// Is the field `key` of `row` the text `text`?
pub fn is(row: &Value, key: &str, text: &str) -> bool {
    row.get(key).and_then(Value::as_str) == Some(text)
}

// The field `key` of `row` as text, empty where it is absent or no string.
pub fn field<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or_default()
}

// The file name at the end of a pointer.
pub fn page_name(ptr: &str) -> &str {
    ptr.rsplit_once('/').map_or(ptr, |p| p.1)
}

// The digest of what a claim is checked against: a question's heading and its non-intro blocks' words.
pub fn findings_of(page_text: &str) -> String {
    findings_of_page(&read_page(page_text))
}

// [`findings_of`] of a page already parsed, so that a caller which also needs its blocks parses it once.
fn findings_of_page(page: &l7r_check_rounds::checks::pages::Page) -> String {
    let mut parts: Vec<&str> = vec![&page.heading];
    parts.extend(
        page.blocks
            .iter()
            .filter(|b| !b.intro)
            .map(|b| b.words.as_str()),
    );
    digest(&parts)
}

// A page's findings digest and its non-intro blocks as (digest, words).
pub type Blocks = (String, Vec<(String, String)>);

// The pages read in one run, by name, in the order first read.
#[derive(Default)]
pub struct PageMemo {
    pub order: Vec<String>,
    pub pages: HashMap<String, Blocks>,
}

impl PageMemo {
    // The snapshots of every page read: findings digest -> its blocks' digests.
    pub fn snapshots(&self) -> Store {
        let mut out = Store::new();
        for name in &self.order {
            let (fp, blocks) = &self.pages[name];
            out.insert(
                fp.clone(),
                Value::Array(
                    blocks
                        .iter()
                        .map(|(d, _)| Value::String(d.clone()))
                        .collect(),
                ),
            );
        }
        out
    }
}

// A cited question's findings digest and its non-intro blocks, read once a run; a missing file is `missing` with no blocks.
pub fn page_blocks<'a>(
    name: &str,
    qdir: &Path,
    memo: &'a mut PageMemo,
) -> Result<&'a Blocks, Fail> {
    if !memo.pages.contains_key(name) {
        let f = qdir.join(name);
        let got = if f.is_file() {
            let text = crate::record::repo::read_text(&f)?;
            let page = read_page(&text);
            (
                findings_of_page(&page),
                page.blocks
                    .iter()
                    .filter(|b| !b.intro)
                    .map(|b| (digest(&[&b.words]), b.words.clone()))
                    .collect(),
            )
        } else {
            ("missing".to_owned(), Vec::new())
        };
        memo.order.push(name.to_owned());
        memo.pages.insert(name.to_owned(), got);
    }
    Ok(&memo.pages[name])
}

// The research fingerprint of one claim's pages, empty where it cites none; a missing file is `missing`.
// PROCESS: RESEARCH_CLAIMS_CHECKED.verdict_fingerprinted
pub fn research_fp(
    pointers: &[String],
    qdir: &Path,
    memo: &mut HashMap<String, String>,
) -> Result<String, Fail> {
    if pointers.is_empty() {
        return Ok(String::new());
    }
    let mut parts = Vec::new();
    for ptr in pointers {
        let name = page_name(ptr).to_owned();
        if !memo.contains_key(&name) {
            let f = qdir.join(&name);
            let fp = if f.is_file() {
                findings_of(&crate::record::repo::read_text(&f)?)
            } else {
                "missing".to_owned()
            };
            memo.insert(name.clone(), fp);
        }
        parts.push(memo[&name].clone());
    }
    Ok(digest(
        &parts.iter().map(String::as_str).collect::<Vec<_>>(),
    ))
}

// Every claim of every unit in scope at `skill`, its questions under `qdir`.
pub fn current(skill: &Path, qdir: &Path) -> Result<Cur, Fail> {
    rows_of(all_units(skill, true)?, qdir)
}

// Every claim of `pairs`, its research read under `qdir`.
pub fn rows_of(pairs: Vec<super::units::Pair>, qdir: &Path) -> Result<Cur, Fail> {
    let mut memo = HashMap::new();
    // the research fingerprint of each set of cited pages, worked out once a run: most claims cite the same pages as another, and
    // working it out anew for each would scan those pages for pointers thousands of times over
    let mut by_cited: HashMap<Vec<String>, String> = HashMap::new();
    let mut out = Cur::default();
    for (unit, _errors) in pairs {
        let unit = Rc::new(unit);
        for claim in &unit.claims {
            let cited = cited_pages(claim);
            let research = if let Some(fp) = by_cited.get(&cited) {
                fp.clone()
            } else {
                // every page that the claim's check reads (`read_pages`), its account's included, so that an edit of any owes the claim
                let fp = research_fp(&follow_names(&cited, qdir), qdir, &mut memo)?;
                by_cited.insert(cited, fp.clone());
                fp
            };
            out.insert(Row {
                key: unit.key(claim),
                unit: unit.clone(),
                claim: claim.clone(),
                code: unit.code(claim),
                research,
            });
        }
    }
    Ok(out)
}

// A JSON file's object, or an empty one where there is no file.
pub fn load_map(path: &Path) -> Result<Map<String, Value>, Fail> {
    if !path.is_file() {
        return Ok(Map::new());
    }
    let text = std::fs::read_to_string(path).map_err(fail)?;
    map_of(&text).map_err(|e| format!("{}: {e}", path.display()))
}

// A JSON text's object.
pub fn map_of(text: &str) -> Result<Map<String, Value>, Fail> {
    match serde_json::from_str::<Value>(text)
        .map_err(|e| format!("json.decoder.JSONDecodeError: {e}"))?
    {
        Value::Object(m) => Ok(m),
        other => Err(format!("not an object: {other}")),
    }
}

// Writes `text` to `path`, making its directory first: git keeps no empty directory, so a fresh tree has none until a record is written.
pub(crate) fn write(path: &Path, text: &str) -> Result<(), Fail> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(fail)?;
    std::fs::write(path, text).map_err(fail)
}

// Appends `line` to `path`, making its directory first as [`write`] does.
pub(crate) fn append(path: &Path, line: &str) -> Result<(), Fail> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(fail)?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(fail)?;
    std::io::Write::write_all(&mut f, line.as_bytes()).map_err(fail)
}

// The index's text: JSON, its keys sorted and characters outside ASCII kept as themselves.
pub(super) fn index_text(rows: &Index) -> String {
    dumps(&sorted(&Value::Object(rows.clone())), Some(1), false) + "\n"
}

// Writes the index as [`index_text`] gives it.
pub fn save_index(path: &Path, rows: &Index) -> Result<(), Fail> {
    write(path, &index_text(rows))
}

// The snapshots' text: JSON, as [`index_text`] gives the index. A curly quotation mark is kept as itself so that the house-style check sees the
// words inside it as a quotation; escaped as `\u201c`, it would leave a quoted British spelling looking like ours.
pub(super) fn store_text(store: &Store) -> String {
    dumps(&sorted(&Value::Object(store.clone())), Some(0), false) + "\n"
}

// Writes the snapshots as [`store_text`] gives them.
pub fn save_store(path: &Path, store: &Store) -> Result<(), Fail> {
    write(path, &store_text(store))
}

// The index rows that still speak of something: a claim in scope, or an UNCLAIMED row whose unit still carries a claim.
pub fn live_rows(cur: &Cur, index: &Index) -> Index {
    let uids = cur.uids();
    index
        .iter()
        .filter(|(k, v)| {
            cur.contains(k)
                || (is(v, "verdict", "UNCLAIMED")
                    && uids.contains(k.rsplit_once('#').map_or(k.as_str(), |p| p.0)))
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

// {new key: old key} for every claim of a unit that moved to another file with its code unchanged.
pub fn moved(cur: &Cur, index: &Index) -> BTreeMap<String, String> {
    let mut gone: HashMap<&str, Vec<&String>> = HashMap::new();
    for k in index.keys() {
        if !cur.contains(k) {
            if let Some((_, tail)) = k.split_once("::") {
                gone.entry(tail).or_default().push(k);
            }
        }
    }
    let mut out = BTreeMap::new();
    for row in cur.iter() {
        if index.contains_key(&row.key) {
            continue;
        }
        let Some((_, tail)) = row.key.split_once("::") else {
            continue;
        };
        let olds: Vec<&&String> = gone
            .get(tail)
            .into_iter()
            .flatten()
            .filter(|k| is(&index[k.as_str()], "code", &row.code))
            .collect();
        if olds.len() == 1 {
            out.insert(row.key.clone(), (*olds[0]).clone());
        }
    }
    out
}

// Carries each moved claim's row to its new key and drops the old one; returns how many moved.
pub fn rekey(cur: &Cur, index: &mut Index) -> usize {
    let moves = moved(cur, index);
    for (new, old) in &moves {
        let row = index[old].clone();
        index.insert(new.clone(), row);
    }
    for old in moves.values().collect::<HashSet<_>>() {
        index.shift_remove(old);
    }
    moves.len()
}

// The owed keys that `impl-drift` must judge: every one but those owed only a triage.
pub fn judged(due: &[(String, String)]) -> Vec<String> {
    due.iter()
        .filter(|(_, why)| !TRIAGED.contains(&why.as_str()))
        .map(|(k, _)| k.clone())
        .collect()
}

static RESEARCH_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?ms)^[ \t]*(?:"""|''')?Research:.*?(?="""|'''|^[ \t]*$)"#));
// This module's patterns, listed so that the command's start can compile them side by side ([`super::warm`]).
pub(super) static WARM: [&LazyLock<Regex>; 1] = [&RESEARCH_BLOCK];

// A file's lines; `None` where it cannot be opened, an error where it is not UTF-8.
fn lines_of(root: &Path, path: &str) -> Result<Option<Vec<String>>, Fail> {
    let split = |t: &str| t.split('\n').map(str::to_owned).collect();
    // a procedure document can be split into parts, and its units' line numbers count through the whole of it
    if super::units::PROCEDURES.iter().any(|(d, _)| *d == path) {
        return Ok(super::units::procedure_text(root, path)?.map(|t| split(&t)));
    }
    match std::fs::read(root.join(path)) {
        Err(_) => Ok(None),
        Ok(bytes) => {
            let text = String::from_utf8(bytes).map_err(|e| format!("UnicodeDecodeError: {e}"))?;
            Ok(Some(split(&crate::record::repo::universal(&text))))
        }
    }
}

fn at(lines: &[String], i: usize) -> Result<&str, Fail> {
    lines
        .get(i)
        .map(String::as_str)
        .ok_or_else(|| "IndexError: list index out of range".to_owned())
}

fn indent(line: &str) -> usize {
    line.chars().count() - lstripped(line).chars().count()
}

// (the 1-based line at which the unit's text starts, the text): its lines, with the `#` and `@` lines directly above it.
pub fn source_span(root: &Path, unit: &Unit) -> Result<Option<(usize, String)>, Fail> {
    let Some(lines) = lines_of(root, &unit.path)? else {
        return Ok(None);
    };
    let mut start = unit.lineno.saturating_sub(1);
    while start > 0 && lstripped(at(&lines, start - 1)?).starts_with(['#', '@']) {
        start -= 1;
    }
    let mut end = unit.end_lineno;
    if unit.kind == "class" {
        let own = indent(at(&lines, unit.lineno.saturating_sub(1))?);
        for k in unit.lineno..unit.end_lineno {
            let line = at(&lines, k)?;
            let st = lstripped(line);
            if ["def ", "async def ", "class ", "@"]
                .iter()
                .any(|p| st.starts_with(p))
                && indent(line) > own
            {
                end = k;
                break;
            }
        }
    }
    if unit.kind == "constant"
        && end < lines.len()
        && lstripped(&lines[end]).starts_with(['"', '\''])
    {
        while end < lines.len() && !l7r_text::py_text::strip(&lines[end]).is_empty() {
            end += 1;
        }
    }
    let stop = end.min(lines.len());
    let start_at = start.min(stop);
    Ok(Some((start + 1, lines[start_at..stop].join("\n"))))
}

// A unit's source with its `Research:` section taken out, fingerprinted; "" where its file cannot be opened.
pub fn body_of(root: &Path, unit: &Unit) -> Result<String, Fail> {
    let Some((_, text)) = source_span(root, unit)? else {
        return Ok(String::new());
    };
    Ok(sha256::hex(RESEARCH_BLOCK.replace_all(&text, "").as_bytes())[..16].to_owned())
}

// Does a claim whose code fingerprint moved need no check for it? It needs none where its unit's body, without the `Research:` lines, and
// the constants it reads are as last judged, and the claim is unchanged, only names its items, or answers a MISLABELED verdict by
// changing its backing alone.
pub fn relabeled_only(was: &Value, row: &Row, root: &Path) -> Result<bool, Fail> {
    if !truthy(was.get("body"))
        || was.get("body").and_then(Value::as_str) != Some(&body_of(root, &row.unit)?)
    {
        return Ok(false);
    }
    // a Rust unit's core holds the values of the constants it reads, so where the row recorded them, a changed value is changed code,
    // though the unit's own text is as it was
    if was
        .get("reads")
        .is_some_and(|r| r.as_str() != Some(&row.unit.reads))
    {
        return Ok(false);
    }
    // the row may have stored the claim before it named its items, with the class word that `normalized` drops once it does, so the
    // stored claim is also compared with the claim unanchored
    // a MISLABELED verdict is answered by the relabel it asked for, the backing alone changed and the account word for word; a
    // restated account is a new statement and is owed its check
    Ok(is(was, "claim", &row.claim.normalized())
        || is(was, "claim", &row.claim.unanchored())
        || (is(was, "verdict", "MISLABELED")
            && was
                .get("claim")
                .and_then(Value::as_str)
                .is_some_and(|c| account_of(c) == account_of(&row.claim.normalized()))))
}

// The account of a stored or normalized claim line, split as [`super::grammar::parse_claim`] splits it: what follows the first `: ` after
// the first ` - `; empty where there is none.
fn account_of(line: &str) -> &str {
    let (_, _, rest) = super::grammar::partition(line, " - ");
    l7r_text::py_text::strip(super::grammar::partition(rest, ": ").2)
}

// Does `was` hold a claim, and one that is not `text`?
pub fn claim_rewritten(was: &Value, text: &str) -> bool {
    was.get("claim")
        .is_some_and(|c| !c.is_null() && c.as_str() != Some(text))
}

// Has a MISLABELED verdict been answered by the relabel it asked for: only the backing changed since the verdict?
//
// The backing is read from `said`, the claim as its finding's row kept it, class word and all. The fingerprint cannot show the change,
// since a claim on a tagged item leaves its class word out of it, and an answered verdict would stay in `make claims-report`. A row
// with no `said` is answered only where its stored claim differs from today's both with and without its class word, so that merely
// naming an item does not pass for a relabel.
pub fn relabel_answered(was: &Value, row: &Row, root: &Path) -> Result<bool, Fail> {
    if !is(was, "verdict", "MISLABELED") {
        return Ok(false);
    }
    let now = row.claim.unanchored();
    let moved = match was.get("said").and_then(Value::as_str) {
        Some(said) => said != now,
        None => claim_rewritten(was, &row.claim.normalized()) && claim_rewritten(was, &now),
    };
    Ok(moved && relabeled_only(was, row, root)?)
}

// The keys of the findings that a relabel has answered ([`relabel_answered`]). The push's carry, the report and the clean gate leave
// them out.
pub fn answered(cur: &Cur, index: &Index, root: &Path) -> Result<HashSet<String>, Fail> {
    let mut out = HashSet::new();
    for (k, v) in index {
        if let Some(row) = cur.get(k) {
            if relabel_answered(v, row, root)? {
                out.insert(k.clone());
            }
        }
    }
    Ok(out)
}

// The reason given when a finding is owed again because its unit's claims are no longer the ones it was judged beside.
pub const SIBLINGS: &str = "its unit's claims changed since the finding";

// A unit's claim labels, fingerprinted; a finding's row keeps it as `siblings`. A finding can be answered by writing another claim beside
// the judged one, which itself does not move, so without this the verdict would stand with nothing owed.
pub fn siblings_of(unit: &Unit) -> String {
    let mut labels: Vec<&str> = unit.claims.iter().map(|c| c.label.as_str()).collect();
    labels.sort_unstable();
    digest(&labels)
}

// Is `was` a finding whose unit's claims changed since it was judged?
fn siblings_moved(was: &Value, row: &Row) -> bool {
    super::reply::FINDINGS.contains(&field(was, "verdict"))
        && was
            .get("siblings")
            .is_some_and(|s| s.as_str() != Some(&siblings_of(&row.unit)))
}

// `page:digest` for every block now standing on the questions `pointers` cite.
pub fn standing(
    pointers: &[String],
    qdir: &Path,
    memo: &mut PageMemo,
) -> Result<HashSet<String>, Fail> {
    let mut out = HashSet::new();
    for ptr in pointers {
        let name = page_name(ptr);
        for (d, _) in &page_blocks(name, qdir, memo)?.1 {
            out.insert(format!("{name}:{d}"));
        }
    }
    Ok(out)
}

// Why a claim whose cited research moved is owed: a full check where a block it rested on is gone, where its row records no pages or
// the store has no snapshot of one, or where it cites a page its check never read; else a triage.
// PROCESS: RESEARCH_CLAIMS_CHECKED.recheck_scoped
pub fn research_why(
    row: &Row,
    was: &Value,
    qdir: &Path,
    store: &Store,
    memo: &mut PageMemo,
) -> Result<String, Fail> {
    let Some(pages) = was.get("pages").and_then(Value::as_object) else {
        return Ok("research changed".to_owned());
    };
    let unsnapped = pages
        .values()
        .any(|d| d.as_str().is_none_or(|d| !store.contains_key(d)));
    // a page reached only by a split's pointer owes no full check though the claim's check never read it: the triage shows the
    // blocks that left the cited page as moved
    let unread = cited_pages(&row.claim)
        .iter()
        .any(|p| !pages.contains_key(p.as_str()));
    if unsnapped || unread {
        return Ok("research changed".to_owned());
    }
    if let Some(rests) = was.get("rests").and_then(Value::as_array) {
        let now = standing(&read_pages(&row.claim, qdir), qdir, memo)?;
        // a block still stands where it is on its own page, or word for word on a page that page's pointers reach, moved there by a split
        let stands = |r: &str| {
            now.contains(r)
                || r.split_once(':').is_some_and(|(p, d)| {
                    follow_names(&[p.to_owned()], qdir)
                        .iter()
                        .any(|t| now.contains(&format!("{t}:{d}")))
                })
        };
        if !rests.iter().all(|r| r.as_str().is_some_and(stands)) {
            return Ok("rests changed".to_owned());
        }
    }
    Ok("triage".to_owned())
}

// (key, why) for every claim owed a check, by key.
// PROCESS: RESEARCH_CLAIMS_CHECKED.owed_refused
// PROCESS: RESEARCH_CLAIMS_CHECKED.verdict_fingerprinted
pub fn owed(
    cur: &Cur,
    index: &Index,
    qdir: Option<&Path>,
    store: Option<&Store>,
) -> Result<Vec<(String, String)>, Fail> {
    let mut out = Vec::new();
    let mut memo = PageMemo::default();
    let moves = moved(cur, index);
    let empty = Store::new();
    let mut landing = Landing::of(qdir);
    for row in cur.sorted() {
        let own = index.get(&row.key);
        let was = if truthy(own) {
            own
        } else {
            index.get(moves.get(&row.key).map_or("", String::as_str))
        };
        let Some(was) = was else {
            out.push((row.key.clone(), "new".to_owned()));
            continue;
        };
        let why = owed_one(row, was, qdir, store.unwrap_or(&empty), &mut memo)?;
        if let Some(why) = why.or_else(|| landing.as_mut().and_then(|l| l.mixed(was))) {
            out.push((row.key.clone(), why));
        }
    }
    Ok(out)
}

// How a landing reads the builds that answered the rows. An answer by a build that held uncommitted code other than the landing's own,
// among the code that a claims answer can run, is no answer for the landing; outside a landing, or with no tree to read the landing's
// code from, every answer stands. The index that a landing reads already has each such row at its last clean answer
// ([`super::landing::read`]), so a row still found mixed here has none in the history searched, and is owed in full.
pub(super) struct Landing<'a> {
    own: l7r_gate_core::build::Own<'a>,
}

impl<'a> Landing<'a> {
    fn of(qdir: Option<&'a Path>) -> Option<Self> {
        Self::at(qdir.and_then(Path::parent).and_then(Path::parent)?)
    }

    // The landing at `root`, or `None` where this run is not a landing's.
    pub(super) fn at(root: &'a Path) -> Option<Self> {
        l7r_gate_core::build::landing().then(|| Self {
            own: l7r_gate_core::build::Own::at(root),
        })
    }

    // The uncommitted files, among those a claims answer can run, that the build which answered `was` held and that no commit of the
    // landing, or since that build, holds ([`l7r_gate_core::build::Own`]); none for a clean or unrecorded build.
    pub(super) fn paths(&mut self, was: &Value) -> Vec<String> {
        let own = &mut self.own;
        l7r_gate_core::build::mixed(
            was.get("build"),
            l7r_gate_core::build::CLAIMS,
            &mut |c, p, b| own.holds(c, p, b),
        )
    }

    fn mixed(&mut self, was: &Value) -> Option<String> {
        let paths = self.paths(was);
        (!paths.is_empty()).then(|| {
            format!(
                "triaged by an l7r-gate built with other builders' uncommitted code ({}), not this landing's, and the index's history holds no earlier answer of it by a clean build to triage again from: re-judge it here (451 T197, T223)",
                paths.join(", ")
            )
        })
    }
}

// Is the claim's code as it was when its row `was` was judged? It is where the fingerprint matches, or the one the claim would have had
// before it named its items, its class word kept. A procedure section's claim needs the second here: the claim stands inside the
// section's text, so naming an item moves the body that `relabeled_only` compares, and some rows store no body. `claims-owed` and the
// triage both ask this, so that they cannot disagree on whether a claim's code moved.
pub fn code_kept(was: &Value, row: &Row) -> bool {
    is(was, "code", &row.code) || is(was, "code", &row.unit.code_unanchored(&row.claim))
}

// Did the text of the procedure section that `row`'s claim stands in move since `was` recorded it? The claim's `code` never says so: it
// holds the claim's own line alone. False for a Rust unit, whose `code` holds the unit too, and where `was` recorded no text.
pub fn section_moved(was: &Value, row: &Row) -> bool {
    row.unit.line_keyed()
        && was
            .get("section")
            .is_some_and(|s| s.as_str() != Some(&row.unit.core))
}

fn owed_one(
    row: &Row,
    was: &Value,
    qdir: Option<&Path>,
    store: &Store,
    memo: &mut PageMemo,
) -> Result<Option<String>, Fail> {
    if was.get("ported").is_some() && !is(was, "code", &row.code) {
        // carried across a port: the code is in another language now, so it owes a full check and never a triage
        return Ok(Some(PORTED.to_owned()));
    }
    let relabeled = |q: &Path| -> Result<bool, Fail> {
        let root = q.parent().and_then(Path::parent).unwrap_or(Path::new(""));
        relabeled_only(was, row, root)
    };
    if !code_kept(was, row) && !qdir.map(relabeled).transpose()?.unwrap_or(false) {
        let text = row.claim.normalized();
        let full =
            is(was, "triage", "touched") || row.unit.line_keyed() || claim_rewritten(was, &text);
        return Ok(Some(
            if full { "code changed" } else { CODE_TRIAGE }.to_owned(),
        ));
    }
    if is(was, "triage", "touched") {
        return Ok(Some("triage touched".to_owned()));
    }
    if section_moved(was, row) {
        return Ok(Some(SECTION_TRIAGE.to_owned()));
    }
    if was.get("research").and_then(Value::as_str) != Some(&row.research) {
        return Ok(Some(match qdir {
            Some(q) => research_why(row, was, q, store, memo)?,
            None => "research changed".to_owned(),
        }));
    }
    if siblings_moved(was, row) {
        return Ok(Some(SIBLINGS.to_owned()));
    }
    // a section's `fix: code` finding is judged again once the code that draws it moves
    let root = qdir.and_then(Path::parent).and_then(Path::parent);
    Ok(root
        .is_some_and(|r| super::drawn::moved(was, r))
        .then(|| super::drawn::DRAWN.to_owned()))
}

#[cfg(test)]
mod tests;
