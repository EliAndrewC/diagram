// The source archive's housekeeping and lookups.
//
// - The inbox ([`process_inbox`]): the folder where the GM puts downloaded files is a queue. Each file or saved-page folder in it, but the
//   GM's own lists, waits until a session says which source it copies, or that it copies none. It is then copied to `gm-copies/<name>`
//   in the archive, and deleted from the folder only once its push is confirmed. `research/archive/gm-copies.json` keeps its name,
//   keys and archive path, so that a copy is still found when its file is gone.
// - The kept uncited pages ([`consulted`]): the pages a session read that the record does not cite but the `uncited` crate's filter
//   kept. No other uncited page is archived.
// - The lookup ([`find::find`]): what the archive holds, asked before anything is looked for on the web.
// - The cited pages ([`archive_urls`]): archived when a session records that it cites them, by `make source-outcome
//   OUTCOME=cited:<key>`.
// - The move to the present layout ([`relayout::relayout`]).

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use karo_base::cited_url::clean;
use karo_maps_record::attempts;
use karo_maps_record::consulted::{self, norm};
use karo_text::pyjson::{dumps, py_str};
use serde_json::{json, Map, Value};

use crate::backfill::{lane, lanes, Lane};
use crate::fetch::Client;
use crate::manifest::{
    archive_url, gm_table, load_row, manifest_dir, place_gm, push_settled, research, row_files,
    LOCK_WAIT,
};
use crate::store::Archive;
use crate::{Error, Result};

pub mod find;
pub mod relayout;
pub mod unheld;

// The GM's own notes in the inbox, never archived: they list what to fetch and are no sources.
pub const GM_LISTS: [&str; 2] = ["TO-DOWNLOAD.md", "for-the-gm-fetch-list.md"];
// The largest file GitHub takes in a push, in bytes.
pub const GITHUB_FILE_LIMIT: u64 = 100 * 1024 * 1024;
// The list of the uncited pages that the filter kept. The `uncited` crate writes it.
pub const KEPT: &str = "specs/312-uncited-source-catalog/kept.jsonl";

pub(crate) fn os_error(e: &std::io::Error, what: &Path) -> Error {
    Error::new("OSError", format!("{e}: '{}'", what.display()))
}

pub(crate) fn mkdir(p: &Path) -> Result<()> {
    std::fs::create_dir_all(p).map_err(|e| os_error(&e, p))
}

// Removes an empty directory.
pub(crate) fn rmdir(p: &Path) -> Result<()> {
    std::fs::remove_dir(p).map_err(|e| os_error(&e, p))
}

pub(crate) fn unlink(p: &Path) -> Result<()> {
    std::fs::remove_file(p).map_err(|e| os_error(&e, p))
}

// Removes a directory and all it holds.
pub(crate) fn rmtree(p: &Path) -> Result<()> {
    std::fs::remove_dir_all(p).map_err(|e| os_error(&e, p))
}

pub(crate) fn write_file(p: &Path, text: &str) -> Result<()> {
    std::fs::write(p, text).map_err(|e| os_error(&e, p))
}

// The field `k` of a mapping, as text. The errors are named and worded as Python's for the same mistake.
//
// # Errors
// `KeyError` where the field is missing, `TypeError` where the value is no mapping.
pub fn field(x: &Value, k: &str) -> Result<String> {
    match x {
        Value::Object(m) => m
            .get(k)
            .map(py_str)
            .ok_or_else(|| Error::new("KeyError", format!("'{k}'"))),
        Value::Array(_) => Err(Error::new(
            "TypeError",
            "list indices must be integers or slices, not str",
        )),
        Value::String(_) => Err(Error::new(
            "TypeError",
            "string indices must be integers, not 'str'",
        )),
        other => Err(Error::new(
            "TypeError",
            format!(
                "'{}' object is not subscriptable",
                karo_maps_record::blocked::type_name(other)
            ),
        )),
    }
}

// The field `k` of a mapping as text, empty where it is missing.
//
// # Errors
// `AttributeError` where the value is no mapping.
pub fn get_text(x: &Value, k: &str) -> Result<String> {
    match x {
        Value::Object(m) => Ok(m.get(k).map(py_str).unwrap_or_default()),
        other => Err(Error::new(
            "AttributeError",
            format!(
                "'{}' object has no attribute 'get'",
                karo_maps_record::blocked::type_name(other)
            ),
        )),
    }
}

// # Errors
// A row that will not read, or has no `url`.
pub fn row_url(path: &Path) -> Result<String> {
    field(&load_row(path)?, "url")
}

// Writes the table of the GM's files, sorted by name; the file's other fields are kept.
//
// # Errors
// A table that is not JSON or not a mapping, or the write.
pub fn write_table(root: &Path, table: &Map<String, Value>) -> Result<()> {
    let path = manifest_dir(root).join(l7r_gate_research::record::archive::GM_COPIES);
    let mut doc = if path.is_file() {
        load_row(&path)?
    } else {
        json!({"_about": "Feature 309: the GM's downloaded files."})
    };
    let mut names: Vec<&String> = table.keys().collect();
    names.sort();
    let files: Map<String, Value> = names
        .into_iter()
        .map(|k| (k.clone(), table[k].clone()))
        .collect();
    let Value::Object(m) = &mut doc else {
        return Err(Error::new(
            "TypeError",
            "list indices must be integers or slices, not str",
        ));
    };
    m.insert("files".into(), Value::Object(files));
    let up = path.parent().unwrap_or(&path);
    mkdir(up)?;
    write_file(&path, &(dumps(&doc, Some(1), false) + "\n"))
}

// Whether `rel` is in `origin/main` as this copy last pushed or fetched it, which is how a push is confirmed.
//
// # Errors
// git cannot start.
// NAMES MAIN: the source archive's own repository, which has main alone
pub fn on_github(store: &Archive, rel: &str) -> Result<bool> {
    let done = store.git(&["ls-tree", "--name-only", "origin/main", "--", rel], false)?;
    Ok(done.status.success() && !String::from_utf8_lossy(&done.stdout).trim().is_empty())
}

// A directory's entries, unsorted, each with whether it is itself a directory; a link to one is not.
fn scan(dir: &Path) -> Vec<(PathBuf, bool)> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| (e.path(), e.file_type().is_ok_and(|t| t.is_dir())))
        .collect()
}

// The files under `path`, in the order Python's `Path.rglob("*")` gives them, which a test holds: first those directly in `path`, then
// those of each directory below it. Directories are worked from a stack: the last one pushed is taken, and the files of each of its
// subdirectories are listed as that one is pushed. A link to a file counts as a file; a link to a directory is not entered.
fn files_under(path: &Path, out: &mut Vec<PathBuf>) {
    let files = |dir: &Path, out: &mut Vec<PathBuf>| {
        out.extend(
            scan(dir)
                .into_iter()
                .map(|(p, _)| p)
                .filter(|p| p.is_file()),
        );
    };
    files(path, out);
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for (sub, is_dir) in scan(&dir) {
            if is_dir {
                files(&sub, out);
                stack.push(sub);
            }
        }
    }
}

fn size_of(path: &Path) -> u64 {
    std::fs::metadata(path).map_or(0, |m| m.len())
}

// The files at `path`, or inside it where it is a directory, that GitHub would refuse, each with its size in MB. This is asked before
// anything is committed: once such a file is committed to the shared archive every push of it fails, until someone undoes the commit
// by hand.
#[must_use]
pub fn too_big(path: &Path) -> Vec<String> {
    let mut files = Vec::new();
    if path.is_file() {
        files.push(path.to_path_buf());
    } else {
        files_under(path, &mut files);
    }
    files
        .iter()
        .filter(|f| size_of(f) > GITHUB_FILE_LIMIT)
        .map(|f| {
            let name = f
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            format!("{name} ({} MB)", size_of(f) / (1024 * 1024))
        })
        .collect()
}

// The refusal for an inbox file over GitHub's limit. It says how to split the PDF by the file's own size, into parts of at most 90% of the
// limit: a fixed number of pages would leave the parts of a heavy scan over the limit too.
#[must_use]
pub fn refused_line(name: &str, big: &[String], path: &Path) -> String {
    let size = if path.is_file() { size_of(path) } else { 0 };
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "math.ceil of a file's size over a float, as the Python computed it"
    )]
    let parts = ((size as f64) / (0.9 * GITHUB_FILE_LIMIT as f64))
        .ceil()
        .max(2.0) as u64;
    format!(
        "  REFUSED {name}: over GitHub's 100 MB file limit ({}), so it is not archived - split the PDF into at least {parts} parts \
         (`qpdf --show-npages {name}` gives N; `qpdf --split-pages=<N / {parts}, rounded up> {name} <stem>-part.pdf`), check each part is \
         under 90 MB, archive the parts with MATCH='<part>=<key> ...', then delete the original; it stays in the inbox",
        big.join(", ")
    )
}

// What the session said of the inbox's new files: each one's keys, a later word for a name replacing an earlier one, and the entry of the
// download list that a file answers.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Matched {
    pub keys: Vec<(String, Vec<String>)>,
    pub downloads: Vec<(String, String)>,
}

fn upsert<T>(list: &mut Vec<(String, T)>, name: &str, value: T) {
    match list.iter_mut().find(|(n, _)| n == name) {
        Some((_, v)) => *v = value,
        None => list.push((name.to_owned(), value)),
    }
}

impl Matched {
    pub fn set(&mut self, name: &str, keys: Vec<String>) {
        upsert(&mut self.keys, name, keys);
    }
}

// The value of a decimal digit in any script, as Python's `int()` takes one. Unicode's decimal digits (category `Nd`) stand in runs of ten
// that start at a zero, so the table holds every zero of Unicode 16.
#[must_use]
pub fn decimal(c: char) -> Option<u32> {
    const ZEROS: &[u32] = &[
        0x30, 0x660, 0x6F0, 0x7C0, 0x966, 0x9E6, 0xA66, 0xAE6, 0xB66, 0xBE6, 0xC66, 0xCE6, 0xD66,
        0xDE6, 0xE50, 0xED0, 0xF20, 0x1040, 0x1090, 0x17E0, 0x1810, 0x1946, 0x19D0, 0x1A80, 0x1A90,
        0x1B50, 0x1BB0, 0x1C40, 0x1C50, 0xA620, 0xA8D0, 0xA900, 0xA9D0, 0xA9F0, 0xAA50, 0xABF0,
        0xFF10, 0x104A0, 0x10D30, 0x10D40, 0x11066, 0x110F0, 0x11136, 0x111D0, 0x112F0, 0x11450,
        0x114D0, 0x11650, 0x116C0, 0x116D0, 0x116DA, 0x11730, 0x118E0, 0x11950, 0x11BF0, 0x11C50,
        0x11D50, 0x11DA0, 0x11F50, 0x16130, 0x16A60, 0x16AC0, 0x16B50, 0x16D70, 0x1CCF0, 0x1D7CE,
        0x1D7D8, 0x1D7E2, 0x1D7EC, 0x1D7F6, 0x1E140, 0x1E2F0, 0x1E4F0, 0x1E5F1, 0x1E950, 0x1FBF0,
    ];
    let n = u32::from(c);
    ZEROS
        .iter()
        .find(|z| (**z..**z + 10).contains(&n))
        .map(|z| n - z)
}

// A whole number from the command line, read as Python's `int()` reads one: space around it, a sign, digits of any script, single
// underscores between them. None where it is no number; one too large for an `i64` becomes the largest there is.
#[must_use]
pub fn py_int(text: &str) -> Option<i64> {
    let t = karo_text::py_text::strip(text);
    let (neg, digits) = match t.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    if digits.is_empty()
        || digits.starts_with('_')
        || digits.ends_with('_')
        || digits.contains("__")
    {
        return None;
    }
    let mut n: i64 = 0;
    for c in digits.chars().filter(|c| *c != '_') {
        n = n.saturating_mul(10).saturating_add(i64::from(decimal(c)?));
    }
    Some(if neg { -n } else { n })
}

// The id in a word that names an entry of the download list: `17` or `H3`, with or without a `#` before it.
fn entry_id(value: &str) -> Option<&str> {
    let v = value.strip_prefix('#').unwrap_or(value);
    let digits = v.strip_prefix('H').unwrap_or(v);
    (!digits.is_empty() && digits.chars().all(|c| decimal(c).is_some())).then_some(v)
}

// Reads the words `<file>=<key>[,<key>]` and `<file>=#17` or `<file>=H3`. An entry's id is kept, and gives the file the registry keys that
// entry of the download list names, or none where it names none. A word with no `=` is passed over.
//
// # Errors
// The line to print where the list has no such id, or will not load.
pub fn resolve_matches(root: &Path, raw: &[String]) -> std::result::Result<Matched, String> {
    let mut out = Matched::default();
    for m in raw {
        let Some((name, value)) = m.split_once('=') else {
            continue;
        };
        let Some(eid) = entry_id(karo_text::py_text::strip(value)) else {
            out.set(
                name,
                value
                    .split(',')
                    .filter(|k| !k.is_empty())
                    .map(str::to_owned)
                    .collect(),
            );
            continue;
        };
        let keys = l7r_gate_downloads::record::access_tags::entry_keys_of(eid, root)?;
        out.set(name, keys);
        upsert(&mut out.downloads, name, eid.to_owned());
    }
    Ok(out)
}

fn entry_mut<'a>(
    table: &'a mut Map<String, Value>,
    name: &str,
    made: Value,
) -> Result<&'a mut Map<String, Value>> {
    match table.entry(name.to_owned()).or_insert(made) {
        Value::Object(m) => Ok(m),
        other => Err(Error::new(
            "TypeError",
            format!(
                "'{}' object does not support item assignment",
                karo_maps_record::blocked::type_name(other)
            ),
        )),
    }
}

// The files placed, each with its archive path, and the names left waiting.
pub type Placed = (Vec<(String, String)>, Vec<String>);

// Archives every inbox file whose keys are known, confirms the push, then deletes the file. It is deleted only where its path is found in
// `origin/main`, so a failed push deletes nothing.
//
// A new file, one that `gm-copies.json` does not hold, waits until `matched` gives its keys, an empty list for a file that copies no
// cited source (`make archive-inbox NONE=<file>`). A file archived without that word and deleted would never be matched to its source.
// The entry of the download list that a file answers is kept beside its keys, so that the copy of a source that has no key yet is found
// once it gets one.
//
// # Errors
// The table, the lock, a copy or a commit; a failed push (`RuntimeError`), after the table is written; a file that cannot be removed
// once it is pushed.
pub fn process_inbox(root: &Path, store: &Archive, matched: &Matched) -> Result<Placed> {
    let inbox = &store.gm;
    let mut table = gm_table(root)?;
    for (name, keys) in &matched.keys {
        let made = json!({"evidence": "matched by the session at the inbox (feature 309 FR-012)"});
        entry_mut(&mut table, name, made)?.insert("keys".into(), json!(keys));
    }
    for (name, eid) in &matched.downloads {
        entry_mut(&mut table, name, json!({"keys": []}))?.insert("download".into(), json!(eid));
    }
    let names: Vec<String> = sorted_entries(inbox, false)
        .iter()
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|n| !GM_LISTS.contains(&n.as_str()))
        .collect();
    // a file over GitHub's limit waits even when its keys are known, and [`inbox`] says how to split it
    let (waiting, names): (Vec<String>, Vec<String>) = names
        .into_iter()
        .partition(|n| !table.contains_key(n) || !too_big(&inbox.join(n)).is_empty());
    let mut placed = Vec::new();
    if names.is_empty() {
        return Ok((placed, waiting));
    }
    let failure = {
        let _held = store.locked(LOCK_WAIT)?;
        store.ensure()?;
        for name in &names {
            let dest = place_gm(store, name, &table[name])?;
            if !dest.is_empty() {
                entry_mut(&mut table, name, Value::Null)?.insert("archived".into(), json!(dest));
                placed.push((name.clone(), dest));
            }
        }
        store.push()?
    };
    write_table(root, &table)?;
    if !failure.is_empty() {
        return Err(Error::new(
            "RuntimeError",
            format!("the inbox is archived locally but the push failed, so nothing was deleted: {failure}"),
        ));
    }
    let confirmed = placed
        .iter()
        .map(|(name, dest)| on_github(store, dest).map(|held| (name, held)))
        .collect::<Result<Vec<_>>>()?;
    for (name, _) in confirmed.into_iter().filter(|(_, held)| *held) {
        let target = inbox.join(name);
        if target.is_dir() && !target.is_symlink() {
            rmtree(&target)?;
        } else {
            unlink(&target)?;
        }
    }
    Ok((placed, waiting))
}

// `make archive-inbox`: archives the inbox and reports the files placed and those that wait, each with what it waits for, then names
// the GM's copies in their rows.
//
// # Errors
// As [`process_inbox`] and [`crate::manifest::sync_gm_copies`].
pub fn inbox(root: &Path, store: &Archive, matched: &Matched, out: &mut String) -> Result<()> {
    let (placed, waiting) = process_inbox(root, store, matched)?;
    let _ = writeln!(
        out,
        "archive: {} inbox file(s) archived, pushed and removed from {}",
        placed.len(),
        store.gm.display()
    );
    for (name, dest) in &placed {
        let _ = writeln!(out, "  {name} -> {dest}");
    }
    for name in &waiting {
        let big = too_big(&store.gm.join(name));
        if big.is_empty() {
            let _ = writeln!(
                out,
                "  WAITING {name}: a new download - read its first page, find the source it copies, then `make archive-inbox \
                 MATCH='{name}=<key>'` - or MATCH='{name}=#<id>' for the download-list entry it answers (feature 313), or NONE='{name}' \
                 if it copies no cited source"
            );
        } else {
            let _ = writeln!(out, "{}", refused_line(name, &big, &store.gm.join(name)));
        }
    }
    crate::manifest::sync_gm_copies(root, store)?;
    Ok(())
}

// A directory's entries in path order, none where it is no directory; `hidden` takes those whose names start with a dot too.
#[must_use]
pub fn sorted_entries(dir: &Path, hidden: bool) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| hidden || !e.file_name().to_string_lossy().starts_with('.'))
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

// The `.html` files of a directory in name order, hidden ones too; none where it is no directory.
#[must_use]
pub fn html_files(dir: &Path) -> Vec<PathBuf> {
    sorted_entries(dir, true)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|x| x == "html"))
        .collect()
}

// # Errors
// Unreadable, or not UTF-8.
pub fn read_text(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|e| os_error(&e, path))?;
    String::from_utf8(bytes).map_err(|e| {
        Error::new(
            "UnicodeDecodeError",
            format!("'utf-8' codec can't decode: {e}"),
        )
    })
}

// Every URL in a text, as it stands there: punctuation right after one stays on it.
#[must_use]
pub fn urls_in(text: &str) -> Vec<String> {
    consulted::URL
        .find_iter(text)
        .map_while(std::result::Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect()
}

// Every URL that a session has read and that has no row, sorted. They come from the page cache and from the log of sources consulted;
// where both hold a page, the cache's spelling is taken.
//
// # Errors
// A row, a cache entry's `meta.json` or that log that will not read.
pub fn consulted_urls(root: &Path) -> Result<Vec<String>> {
    let home = consulted::home(root);
    let mut seen_norm = HashSet::new();
    for p in row_files(root) {
        seen_norm.insert(norm(&row_url(&p)?));
    }
    let mut urls: Vec<(String, String)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut add = |n: String, u: String| {
        if !index.contains_key(&n) {
            index.insert(n.clone(), urls.len());
            urls.push((n, u));
        }
    };
    for shard in sorted_entries(&home.join(l7r_gate_research::pages::CACHE), true) {
        for entry in sorted_entries(&shard, true) {
            let meta = entry.join("meta.json");
            if meta.is_file() {
                let url = get_text(&load_row(&meta)?, "url")?;
                if url.starts_with("http") {
                    add(norm(&url), clean(&url));
                }
            }
        }
    }
    for row in consulted::read(&home)? {
        let n = get_text(&row, "url")?;
        if !n.is_empty() {
            // the URL as it was read: the normalized form drops `www.`, which some hosts need
            let raw = get_text(&row, "raw")?;
            add(
                n.clone(),
                if raw.starts_with("http") {
                    clean(&raw)
                } else {
                    format!("https://{n}")
                },
            );
        }
    }
    let mut out: Vec<String> = urls
        .into_iter()
        .filter(|(n, _)| !seen_norm.contains(n))
        .map(|(_, u)| u)
        .collect();
    out.sort();
    Ok(out)
}

// The URLs of the uncited pages the filter kept: those on its list, and those in the entries written for them.
//
// # Errors
// The kept list or an entry that will not read.
pub fn kept_urls(root: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let kept = karo_gate_core::spec_dir::found(&attempts::base(root), KEPT);
    for x in attempts::read(root, &kept)? {
        out.push(field(&x, "raw")?);
    }
    for f in html_files(&attempts::base(root).join(attempts::UNCITED)) {
        out.extend(urls_in(&read_text(&f)?));
    }
    Ok(out)
}

// Those of `urls`, cleaned, that have no row yet: a page read again is not captured again.
//
// # Errors
// A row that will not read.
pub fn unarchived(root: &Path, urls: &[String]) -> Result<Vec<String>> {
    let mut have = HashSet::new();
    for p in row_files(root) {
        have.insert(norm(&row_url(&p)?));
    }
    let mut out: Vec<String> = Vec::new();
    for url in urls.iter().map(|u| clean(u)) {
        if url.starts_with("http") && !have.contains(&norm(&url)) && !out.contains(&url) {
            out.push(url);
        }
    }
    Ok(out)
}

// Those of `urls` that the filter kept and that have no row: a page it did not keep is never archived.
//
// # Errors
// As [`kept_urls`] and [`unarchived`].
pub fn kept_only(root: &Path, urls: &[String]) -> Result<Vec<String>> {
    let keep: HashSet<String> = kept_urls(root)?.iter().map(|u| norm(u)).collect();
    Ok(unarchived(root, urls)?
        .into_iter()
        .filter(|u| keep.contains(&norm(u)))
        .collect())
}

// The first `n` of `xs`; a negative `n` drops that many from the end.
#[must_use]
pub fn head<T: Clone>(xs: &[T], n: i64) -> Vec<T> {
    let len = i64::try_from(xs.len()).unwrap_or(i64::MAX);
    let end = if n >= 0 { n.min(len) } else { (len + n).max(0) };
    xs[..usize::try_from(end).unwrap_or(0)].to_vec()
}

// What a run of lanes reaches: how a browser is started, where the lines go, and the working copy.
pub struct Reach<'a> {
    pub start: &'a (dyn Fn(&Path) -> Result<Box<dyn Client>> + Sync),
    pub say: &'a (dyn Fn(&str) + Sync),
    pub store: &'a Archive,
}

// `make archive-sources CONSULTED=1`: archives the kept uncited pages in lanes as the backfill does, since at about 30 s a page a single
// lane would take hours over a thousand. `limit` 0 is no limit. Where the last push fails it says so and stops with exit 1, the waiting rows
// left waiting for the next run's push.
//
// # Errors
// The lists, the lock, the first error a lane met, or a row that will not settle.
pub fn consulted(root: &Path, limit: i64, workers: i64, reach: &Reach<'_>) -> Result<i32> {
    let mut all = consulted_urls(root)?;
    all.extend(kept_urls(root)?);
    let todo = kept_only(root, &all)?;
    let mut todo = if limit == 0 { todo } else { head(&todo, limit) };
    (reach.say)(&format!(
        "archive: {} kept uncited URL(s) with no copy yet, in up to {workers} lane(s) (feature 312: only what the filter kept)",
        todo.len()
    ));
    let store = reach.store;
    {
        let _held = store.locked(LOCK_WAIT)?;
        store.ensure()?;
    }
    todo.sort();
    let who = l7r_gate_research::record::archive::cited(&research(root))?;
    let jobs = lanes(&todo, usize::try_from(workers.max(1)).unwrap_or(1));
    let first_error: Arc<Mutex<Option<Error>>> = Arc::new(Mutex::new(None));
    std::thread::scope(|s| {
        for job in &jobs {
            let (who, first_error) = (&who, Arc::clone(&first_error));
            s.spawn(move || {
                let how = Lane {
                    root,
                    who,
                    start: reach.start,
                    say: reach.say,
                };
                if let Err(e) = lane(&how, job, store) {
                    if let Ok(mut f) = first_error.lock() {
                        f.get_or_insert(e);
                    }
                }
            });
        }
    });
    if let Some(e) = first_error.lock().ok().and_then(|mut f| f.take()) {
        return Err(e);
    }
    let failure = push_settled(root, store)?;
    if !failure.is_empty() {
        (reach.say)(&format!(
            "archive: the final push failed - {failure}; the captures wait in {}",
            store.dir.display()
        ));
        return Ok(1);
    }
    Ok(0)
}

// Archives those of the pages that have no row, with one browser for them all and a push after each; each outcome is a line on `err`.
// `store` is called only where a page is owed, because it runs a process to get the token.
//
// # Errors
// The record, the browser, or a capture.
pub fn archive_urls(
    root: &Path,
    urls: &[String],
    start: &dyn Fn(&Path) -> Result<Box<dyn Client>>,
    store: &dyn Fn(&Path) -> Archive,
    err: &mut String,
) -> Result<()> {
    let todo = unarchived(root, urls)?;
    if todo.is_empty() {
        return Ok(());
    }
    let store = store(root);
    let store = &store;
    let who = l7r_gate_research::record::archive::cited(&research(root))?;
    let mut client = start(root)?;
    for url in &todo {
        let cited = who
            .iter()
            .find(|(u, _)| u == url)
            .map(|(_, c)| c.clone())
            .unwrap_or_default();
        let row = archive_url(root, url, &cited, client.as_mut(), store, true)?;
        let _ = writeln!(
            err,
            "archive: {} - {url}",
            row.get("outcome").map(py_str).unwrap_or_default()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests;
