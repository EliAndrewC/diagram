// The claims INDEX and what a tree owes it (`scripts/record/claims.py`'s rows and fingerprints and `claims_owed.py`, ported by feature
// 449 T82): each claim of each unit in scope, its code and research fingerprints, the committed index (`docs/generated/claims-index.json`), the page
// snapshots (`docs/generated/claims-pages.json`), and which claims a change owes a check, and why.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::pyjson::{dumps, sorted};
use l7r_base::sha256;
use l7r_check_rounds::checks::pages::read_page;
use serde_json::{Map, Value};

use super::bundle::{cited_pages, follow_names, read_pages};
use super::grammar::Claim;
use super::scope::all_units;
use super::units::{lstripped, Unit};
use crate::record::repo::{fail, Fail};
use crate::record::units::{digest, re};

pub const INDEX: &str = "docs/generated/claims-index.json";
pub const DEFERRED: &str = "docs/settings/claims-deferred.json";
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

// key -> Row, in the Python dict's order: a key set again keeps its place.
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

    // Every unit's uid.
    pub fn uids(&self) -> HashSet<String> {
        self.rows.iter().map(Row::uid).collect()
    }
}

// Python's truth of a JSON value.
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

// `row.get(key) == text`.
pub fn is(row: &Value, key: &str, text: &str) -> bool {
    row.get(key).and_then(Value::as_str) == Some(text)
}

// `row.get(key, "")` as text (a non-string as its JSON).
pub fn field<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or_default()
}

// The name a pointer names: `ptr.rsplit("/", 1)[1]`.
pub fn page_name(ptr: &str) -> &str {
    ptr.rsplit_once('/').map_or(ptr, |p| p.1)
}

// The digest of what a claim is checked against: a question's heading and its non-intro blocks' words.
pub fn findings_of(page_text: &str) -> String {
    findings_of_page(&read_page(page_text))
}

// [`findings_of`] of a page already read, so a reader that keeps its blocks reads it once (462 T620: [`page_blocks`] read each page
// twice, once for the digest and once for the blocks).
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

// The research fingerprint of one claim's pointers (empty for a class claim); a missing file is `missing`.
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

// key -> Row for every claim of every unit in scope at `skill`, its questions under `qdir`.
pub fn current(skill: &Path, qdir: &Path) -> Result<Cur, Fail> {
    rows_of(all_units(skill, true)?, qdir)
}

// key -> Row for every claim of `pairs`, their research read under `qdir`.
pub fn rows_of(pairs: Vec<super::units::Pair>, qdir: &Path) -> Result<Cur, Fail> {
    let mut memo = HashMap::new();
    // the research fingerprint of each set of cited pages, worked out once a run: claims citing the same pages are most of them, and
    // each read and scanned its pages for pointers again (462 T619: 3,697 claims, 40M instructions of `read_pages` and 12M of their
    // digests in `claims triage-owed`'s 2,208M, callgrind 2026-11-29)
    let mut by_cited: HashMap<Vec<String>, String> = HashMap::new();
    let mut out = Cur::default();
    for (unit, _errors) in pairs {
        let unit = Rc::new(unit);
        for claim in &unit.claims {
            let cited = cited_pages(claim);
            let research = if let Some(fp) = by_cited.get(&cited) {
                fp.clone()
            } else {
                // every page the claim cites, its account's too, as its bundle reads them (`read_pages`): an edit of one owes the claim
                // (449 T249)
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
    match serde_json::from_str::<Value>(&text)
        .map_err(|e| format!("json.decoder.JSONDecodeError: {e}"))?
    {
        Value::Object(m) => Ok(m),
        other => Err(format!("{}: not an object: {other}", path.display())),
    }
}

// Writes `text` to `path`, its directory made first: the records under `docs/records/` (feature 484 T11) are read where git keeps no
// empty directory, so a fresh tree or fixture has none until a record is written.
pub(crate) fn write(path: &Path, text: &str) -> Result<(), Fail> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(fail)?;
    std::fs::write(path, text).map_err(fail)
}

// Appends `line` to `path`, its directory made first, as [`write`] does.
pub(crate) fn append(path: &Path, line: &str) -> Result<(), Fail> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(fail)?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(fail)?;
    std::io::Write::write_all(&mut f, line.as_bytes()).map_err(fail)
}

// The index, sorted, as `json.dumps(indent=1, sort_keys=True, ensure_ascii=False)` writes it.
pub fn save_index(path: &Path, rows: &Index) -> Result<(), Fail> {
    write(
        path,
        &(dumps(&sorted(&Value::Object(rows.clone())), Some(1), false) + "\n"),
    )
}

// The snapshots, as `json.dumps(indent=0, sort_keys=True, ensure_ascii=False)` writes them: a block's curly quotation kept as itself,
// as the index's is, so the house-style delta check reads it as a quotation, not a `\u201c` beside a quoted British word (500 T03).
pub fn save_store(path: &Path, store: &Store) -> Result<(), Fail> {
    write(
        path,
        &(dumps(&sorted(&Value::Object(store.clone())), Some(0), false) + "\n"),
    )
}

// The index rows that still speak of something: a claim in scope, or an UNCLAIMED row whose unit still exists.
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

// {new key: old key} for every claim of a unit moved to another file with its code intact (405 T53, T58).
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

// Each moved claim's row carried to its new key and the old one dropped; how many moved.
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

// The owed keys `impl-drift` must judge: every owed key but those owed only a triage.
pub fn judged(due: &[(String, String)]) -> Vec<String> {
    due.iter()
        .filter(|(_, why)| !TRIAGED.contains(&why.as_str()))
        .map(|(k, _)| k.clone())
        .collect()
}

static RESEARCH_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?ms)^[ \t]*(?:"""|''')?Research:.*?(?="""|'''|^[ \t]*$)"#));
// This module's patterns, for the command's start to compile side by side ([`super::warm`], feature 449 T167).
pub(super) static WARM: [&LazyLock<Regex>; 1] = [&RESEARCH_BLOCK];

// A file's text split on `\n`; None where it cannot be opened (Python's `OSError`), the failure where it is not UTF-8.
fn lines_of(root: &Path, path: &str) -> Result<Option<Vec<String>>, Fail> {
    let split = |t: &str| t.split('\n').map(str::to_owned).collect();
    // a procedure document is shown whole, its section's lines where its units put them (484 T36)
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

// (the 1-based line the unit's text starts at, the text): its lines, with the comment block directly above it.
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
        while end < lines.len() && !l7r_base::py_text::strip(&lines[end]).is_empty() {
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

// Is a claim whose code fingerprint moved changed in its `Research:` lines alone (the body as last judged)?
pub fn relabeled_only(was: &Value, row: &Row, root: &Path) -> Result<bool, Fail> {
    if !truthy(was.get("body"))
        || was.get("body").and_then(Value::as_str) != Some(&body_of(root, &row.unit)?)
    {
        return Ok(false);
    }
    // a Rust unit's core holds the values of the constants it reads (feature 449 T166): where its row recorded them, a value changed
    // since is code changed, though the unit's own text is not - before T166 this test passed any change its body did not show
    if was
        .get("reads")
        .is_some_and(|r| r.as_str() != Some(&row.unit.reads))
    {
        return Ok(false);
    }
    // a claim that only named its items, its class word kept, is as it was judged (feature 451 T204): the row stored the claim with
    // its class, which `normalized` drops once the claim names an item, so the stored claim is read against the claim unanchored
    // a MISLABELED verdict is answered mechanically by the relabel it prescribed - the backing alone changed, its account word for
    // word - never by a restated account, which is owed its check (feature 451 T213: before it, any rewrite passed once the body held)
    Ok(is(was, "claim", &row.claim.normalized())
        || is(was, "claim", &row.claim.unanchored())
        || (is(was, "verdict", "MISLABELED")
            && was
                .get("claim")
                .and_then(Value::as_str)
                .is_some_and(|c| account_of(c) == account_of(&row.claim.normalized()))))
}

// A stored or normalized claim line's account, read as [`super::grammar::parse_claim`] splits it: after its first ` - `, after the
// backing's first `: `; "" where it states none.
fn account_of(line: &str) -> &str {
    let (_, _, rest) = super::grammar::partition(line, " - ");
    l7r_base::py_text::strip(super::grammar::partition(rest, ": ").2)
}

// `was.get("claim") not in (None, text)`.
pub fn claim_rewritten(was: &Value, text: &str) -> bool {
    was.get("claim")
        .is_some_and(|c| !c.is_null() && c.as_str() != Some(text))
}

// A MISLABELED verdict answered by the relabel it prescribed (385 T23, plan D45): the backing alone changed since the verdict.
//
// The backing is read from the claim as its finding's row kept it said, class word and all (`said`, feature 451 T221): a claim on a
// tagged item leaves its class word out of its fingerprint, so the shrine-tree trio's relabel - a page cited as a finding, then as a
// `GUESS` on that page's item - moved nothing a row held, and their MISLABELED verdicts printed in `make claims-report` after the
// correction. A row recorded before T221 keeps no such line: it is answered only where its stored claim differs from the claim with
// and without its anchors - before T221 a MISLABELED claim that only named its item read as rewritten, and so as answered.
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

// The keys of the findings a relabel answered ([`relabel_answered`]): what the push's carry, the report and the clean gate leave out.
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

// Why a finding is owed again once its unit's claims are not the ones it was judged beside.
pub const SIBLINGS: &str = "its unit's claims changed since the finding";

// A unit's claim labels, fingerprinted: what a finding's row keeps (`siblings`, feature 451 T221). `audit/palette.rs`'s MISLABELED
// asked for claims of their own on three of its table's rows; they were written beside the judged claim, which did not move, so its
// verdict stood in the report with nothing owed.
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

// Why a claim whose cited research moved is owed: in full where a block it rested on is gone, its row predates the snapshots or it cites a page its check never read; else the triage.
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
    // a page only a split's pointer reaches, never read by the claim's check, owes no full round: the split shows on the cited page,
    // its moved blocks as moved (451 T196)
    let unread = cited_pages(&row.claim)
        .iter()
        .any(|p| !pages.contains_key(p.as_str()));
    if unsnapped || unread {
        return Ok("research changed".to_owned());
    }
    if let Some(rests) = was.get("rests").and_then(Value::as_array) {
        let now = standing(&read_pages(&row.claim, qdir), qdir, memo)?;
        // a rest stands where its page left it, or verbatim on a page that page's pointers reach: moved by a split (451 T196)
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

// (key, why) for every claim with no row, whose code moved, or whose research moved.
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

// A landing alone's reading of the builds its clears were made by (feature 451 T197): a clear by a build holding uncommitted code
// other than the landing's own is not the landing's answer; outside a landing, and with no tree to read the landing's blobs from,
// every clear stands. The index a landing reads has each such row at its last clean answer ([`super::landing::read`], T223), so the
// one this still finds mixed has none, and is owed in full.
pub(super) struct Landing<'a> {
    own: l7r_gate_core::build::Own<'a>,
}

impl<'a> Landing<'a> {
    fn of(qdir: Option<&'a Path>) -> Option<Self> {
        Self::at(qdir.and_then(Path::parent).and_then(Path::parent)?)
    }

    // The landing at `root`, or `None` outside a landing alone.
    pub(super) fn at(root: &'a Path) -> Option<Self> {
        l7r_gate_core::build::landing().then(|| Self {
            own: l7r_gate_core::build::Own::at(root),
        })
    }

    // The uncommitted files the build that answered `was` held that no commit of the landing, or since that build, holds
    // ([`l7r_gate_core::build::Own`], T225); none for a clean or unrecorded build.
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

// Has the claim of `row` the code its row `was` was judged at? Its fingerprint, or the one it had before it named its items, its class
// word kept (feature 451 T204: a doc section's claim stores no body for `relabeled_only` to read, its code the claim alone). The one
// reading of "did this claim's code move" that `claims-owed` and the triage's code hunks both ask (451 T211: the triage compared the
// fingerprint alone, and forced every claim T192's `#item` anchors renamed).
pub fn code_kept(was: &Value, row: &Row) -> bool {
    is(was, "code", &row.code) || is(was, "code", &row.unit.code_unanchored(&row.claim))
}

fn owed_one(
    row: &Row,
    was: &Value,
    qdir: Option<&Path>,
    store: &Store,
    memo: &mut PageMemo,
) -> Result<Option<String>, Fail> {
    if was.get("ported").is_some() && !is(was, "code", &row.code) {
        // carried across a port (feature 449 T166, Q10): the code changed language, so a full check of the new code, never a triage
        return Ok(Some(super::ports::PORTED.to_owned()));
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
    if row.unit.line_keyed()
        && was.get("section").is_some()
        && was.get("section").and_then(Value::as_str) != Some(&row.unit.core)
    {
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
    // a section's `fix: code` drift is judged again once the code that draws it moves (feature 451 T220)
    let root = qdir.and_then(Path::parent).and_then(Path::parent);
    Ok(root
        .is_some_and(|r| super::drawn::moved(was, r))
        .then(|| super::drawn::DRAWN.to_owned()))
}

#[cfg(test)]
mod tests;
