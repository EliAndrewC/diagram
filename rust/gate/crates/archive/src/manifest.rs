// The manifest, and the archiving of one URL.
//
// The manifest is one row for each cited URL, `research/archive/<id[:2]>/<id>.json` in this repository. The record's build reads it
// through the `research` crate's `record::archive`, and that module is asked here for what is cited, so that the two agree.
//
// Beside the live fetch, and whatever it brings, each of the GM's downloads that `research/archive/gm-copies.json` matches to a key
// is copied to `gm-copies/<file>` in the archive.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_text::pyjson::{dumps, py_str, sorted, truthy};
use l7r_gate_research::record::archive::{self as rec, Cited};
use serde_json::{json, Map, Value};

use crate::capture::{merged, split_large, Capture, Held, PART, SERVED_KEPT};
use crate::fetch::{front_page, pdf_text, served_page, stand_in, Client, Fetched};
use crate::store::Archive;
use crate::viewer;
use crate::{Error, Result};

// The greatest age, in days, at which the page cache's text may stand in for a page that could not be had: a hundred years, which means
// any age, since an old copy is better than none.
pub const CACHE_ANY_AGE_DAYS: f64 = 365.0 * 100.0;
// The archive's folder for the GM's copies.
pub const GM_DEST: &str = "gm-copies";
// How long to wait for the archive's lock, in seconds.
pub const LOCK_WAIT: f64 = 600.0;

fn os_error(e: &std::io::Error, what: &Path) -> Error {
    Error::new("OSError", format!("{e}: '{}'", what.display()))
}

#[must_use]
pub fn research(root: &Path) -> PathBuf {
    root.join("research")
}

#[must_use]
pub fn manifest_dir(root: &Path) -> PathBuf {
    research(root).join(rec::ARCHIVE_DIR)
}

// A URL's row, in a folder of the first two digits of its id as its captures are.
#[must_use]
pub fn row_path(root: &Path, url: &str) -> PathBuf {
    let uid = rec::url_id(url);
    manifest_dir(root)
        .join(&uid[..2])
        .join(format!("{uid}.json"))
}

fn hex_name(name: &str, len: Option<usize>) -> bool {
    let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    match len {
        Some(n) => name.len() == n && name.bytes().all(hex),
        None => name.bytes().next().is_some_and(hex),
    }
}

// Every row file, sorted: `research/archive/<two hex digits>/<a hex digit>*.json`.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the glob's `*.json` matched the name's case exactly, as this does"
)]
#[must_use]
pub fn row_files(root: &Path) -> Vec<PathBuf> {
    let names = |d: &Path| -> Vec<String> {
        std::fs::read_dir(d)
            .map(|r| {
                r.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default()
    };
    let base = manifest_dir(root);
    let mut out = Vec::new();
    for shard in names(&base).into_iter().filter(|n| hex_name(n, Some(2))) {
        let dir = base.join(&shard);
        for f in names(&dir) {
            if hex_name(&f, None) && f.ends_with(".json") && dir.join(&f).is_file() {
                out.push(dir.join(f));
            }
        }
    }
    out.sort();
    out
}

// The archive's directory for a URL's captures: `<id[:2]>/<id>`.
#[must_use]
pub fn capture_base(url: &str) -> String {
    let uid = rec::url_id(url);
    format!("{}/{uid}", &uid[..2])
}

// # Errors
// A file that is unreadable, not UTF-8 or not JSON.
pub fn load_row(path: &Path) -> Result<Value> {
    let text = std::fs::read(path).map_err(|e| os_error(&e, path))?;
    let text = String::from_utf8(text).map_err(|e| {
        Error::new(
            "UnicodeDecodeError",
            format!("'utf-8' codec can't decode: {e}"),
        )
    })?;
    karo_text::pyjson::loads(&text).map_err(|e| Error::new("JSONDecodeError", e.to_string()))
}

// The URL's row; none where it is missing, or is no JSON object.
#[must_use]
pub fn read_row(root: &Path, url: &str) -> Option<Map<String, Value>> {
    let text = std::fs::read_to_string(row_path(root, url)).ok()?;
    match karo_text::pyjson::loads(&text).ok()? {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

// Writes a row with its keys sorted, through a temporary file renamed over the old one so that no reader meets half a row.
//
// # Errors
// A write.
pub fn write_row(root: &Path, url: &str, row: &Value) -> Result<()> {
    let path = row_path(root, url);
    let up = path.parent().unwrap_or(&path);
    std::fs::create_dir_all(up).map_err(|e| os_error(&e, up))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    std::fs::write(&tmp, dumps(&sorted(row), Some(1), false) + "\n")
        .map_err(|e| os_error(&e, &tmp))?;
    std::fs::rename(&tmp, &path).map_err(|e| os_error(&e, &path))
}

// The table of the GM's files, by name: each one's keys and, once it is copied, its place in the archive (`archived`). No table means no
// files, but one that will not parse is an error: read as empty, it would leave every one of the GM's files uncopied while the rows
// looked normal.
//
// # Errors
// The table is not JSON or has no `files`.
pub fn gm_table(root: &Path) -> Result<Map<String, Value>> {
    let path = manifest_dir(root).join(rec::GM_COPIES);
    if !path.is_file() {
        return Ok(Map::new());
    }
    let table = load_row(&path)?;
    match table.get("files") {
        Some(Value::Object(m)) => Ok(m.clone()),
        Some(_) => Err(Error::new(
            "TypeError",
            "the table's files are not a mapping",
        )),
        None => Err(Error::new("KeyError", "'files'")),
    }
}

// Each key with the GM's files that copy its source, the files in name order.
//
// # Errors
// As [`gm_table`].
pub fn gm_copies(root: &Path) -> Result<Vec<(String, Vec<String>)>> {
    let table = gm_table(root)?;
    let mut names: Vec<&String> = table.keys().collect();
    names.sort();
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for name in names {
        let keys = table[name]
            .get("keys")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for key in keys.iter().map(py_str) {
            match out.iter_mut().find(|(k, _)| *k == key) {
                Some((_, v)) => v.push(name.clone()),
                None => out.push((key, vec![name.clone()])),
            }
        }
    }
    Ok(out)
}

// The folder of the GM's downloads: `KARO_GM_SOURCES`, else `/host-l7r-repo/academic-sources`.
#[must_use]
pub fn gm_dir() -> PathBuf {
    std::env::var_os("KARO_GM_SOURCES").map_or_else(
        || PathBuf::from("/host-l7r-repo/academic-sources"),
        PathBuf::from,
    )
}

// The extension of a file name with its dot, in lower case; a leading dot starts no extension.
fn suffix_lower(name: &Path) -> String {
    let n = name
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let n = n.trim_start_matches('.');
    n.rfind('.')
        .map_or_else(String::new, |i| n[i..].to_lowercase())
}

// Puts the GM's file `name` in the archive and returns its path there; call it under the lock. Its place is the one the table gives
// (`archived`), else `gm-copies/<name>`; where nothing stands there yet, it is copied from the inbox. A PDF's text is written beside it
// as `<name>.txt`, which `make archive-find` searches. The path is empty where the file is neither in the archive nor in the inbox, or
// is too large.
//
// # Errors
// A copy or a commit.
pub fn place_gm(store: &Archive, name: &str, entry: &Value) -> Result<String> {
    let dest = entry
        .get("archived")
        .filter(|v| truthy(v))
        .map_or_else(|| format!("{GM_DEST}/{name}"), py_str);
    let source = store.gm.join(name);
    // a file over GitHub's limit is never placed: GitHub would refuse the commit, and every later push of the archive with it. The inbox
    // leaves such a file waiting, but [`archive_url`] and [`sync_gm_copies`] come here without the inbox's check
    if !store.dir.join(&dest).exists() && source.exists() && crate::ops::too_big(&source).is_empty()
    {
        store.copy_in(&dest, &source)?;
        if source.is_file() && suffix_lower(&source) == ".pdf" {
            // a file that vanished after it was copied counts as a PDF with no text
            let text = pdf_text(&std::fs::read(&source).unwrap_or_default());
            if !text.is_empty() {
                store.put_file(
                    &format!("{dest}.txt"),
                    text.as_bytes(),
                    &format!("the text of {dest}"),
                )?;
            }
        }
    }
    Ok(if store.dir.join(&dest).exists() {
        dest
    } else {
        String::new()
    })
}

// The UTC time in the form that names a capture's directory, `YYYYMMDDTHHMMSSZ`.
#[must_use]
pub fn stamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, mo, d, h, mi, s) = karo_os::log::civil(secs);
    format!("{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}Z")
}

// The UTC time in ISO 8601, to the second.
#[must_use]
pub fn now_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, mo, d, h, mi, s) = karo_os::log::civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}+00:00")
}

// The folder that holds the working copy, its lock and the page cache; `KARO_SOURCES_HOME` moves them all.
#[must_use]
pub fn home_of(root: &Path) -> PathBuf {
    karo_maps_record::consulted::home(root)
}

fn strings(v: &[String]) -> Value {
    json!(v)
}

// What came of a capture: its directory (none where it had no files), the GM's copies placed, and why it is not pushed (empty where it is).
struct Landed<'a> {
    rel: Option<&'a str>,
    gm_paths: Vec<String>,
    waits: &'a str,
}

// The page a row's capture truly holds in its served bytes where its text is a [`stand_in`]: a capture of those bytes, with the text read
// from them. None where the text is the page's, or the bytes are no page either ([`served_page`]).
fn page_behind(row: &Map<String, Value>, archive: &Path) -> Option<Capture> {
    let had = |k: &str| row.get(k).map_or_else(String::new, py_str);
    let at = archive.join(had("path"));
    let shown = std::fs::read_to_string(at.join("text.txt")).ok()?;
    stand_in(&shown)?;
    let body = std::fs::read(at.join("served.html")).ok()?;
    let text = served_page(&body)?;
    let was = std::fs::read_to_string(at.join("capture.json")).ok()?;
    let Ok(Value::Object(mut record)) = serde_json::from_str(&was) else {
        return None;
    };
    record.insert("whole_page".into(), json!(false));
    record.insert("bytes_from".into(), json!(had("path")));
    let (outcome, reason) = if had("outcome") == "archived-earlier-snapshot" {
        (had("outcome"), had("reason"))
    } else {
        ("partial".to_owned(), SERVED_KEPT.to_owned())
    };
    Some(Capture {
        outcome,
        files: vec![
            ("served.html".to_owned(), body),
            ("text.txt".to_owned(), text.into_bytes()),
        ],
        record,
        reason,
    })
}

// Takes out of a row the paths of captures that hold what a site put in the page's place ([`stand_in`]), so that neither is kept as a copy. Returns
// whether its present capture was one, or was the site's front page ([`front_page`]).
fn drop_stand_ins(url: &str, row: &mut Map<String, Value>, archive: &Path) -> bool {
    let landed = row.get("final_url").map_or_else(String::new, py_str);
    let mut present = landed.starts_with("http") && front_page(url, &landed);
    if present {
        if row.get("first") == row.get("path") {
            row.insert("first".into(), json!(""));
        }
        row.insert("path".into(), json!(""));
    }
    for k in ["path", "first"] {
        let at = row.get(k).map_or_else(String::new, py_str);
        let text = std::fs::read_to_string(archive.join(&at).join("text.txt")).unwrap_or_default();
        if stand_in(&text).is_some() {
            row.insert(k.into(), json!(""));
            present |= k == "path";
        }
    }
    present
}

// The URL's row after a capture. Where the capture brought no files, the old row's path stays; its first capture and its copies always
// do. A capture not pushed, or whose push failed, is `pending-upload` since `held_since`, its real outcome under `held` and its reason under
// `held_reason` until [`restore`] puts them back.
fn row_of(
    url: &str,
    who: &Cited,
    got: &Capture,
    landed: &Landed<'_>,
    old: &Map<String, Value>,
) -> Map<String, Value> {
    let text_of = |m: &Map<String, Value>, k: &str| m.get(k).map_or_else(String::new, py_str);
    let mut gm: Vec<String> = landed.gm_paths.clone();
    if let Some(Value::Array(had)) = old.get("gm_copies") {
        gm.extend(had.iter().map(py_str));
    }
    gm.sort();
    gm.dedup();
    let first = old
        .get("first")
        .filter(|v| truthy(v))
        .cloned()
        .unwrap_or_else(|| json!(landed.rel.unwrap_or_default()));
    let mut row = Map::new();
    row.insert("url".into(), json!(url));
    row.insert("keys".into(), strings(&who.keys));
    row.insert("notes".into(), strings(&who.notes));
    row.insert("outcome".into(), json!(got.outcome));
    let path = landed.rel.map_or_else(
        || old.get("path").cloned().unwrap_or(json!("")),
        |r| json!(r),
    );
    row.insert("path".into(), path);
    row.insert("first".into(), first);
    row.insert("captured".into(), json!(now_iso()));
    row.insert("sha256".into(), json!(text_of(&got.record, "sha256")));
    row.insert("revision".into(), json!(text_of(&got.record, "revision")));
    row.insert("final_url".into(), json!(text_of(&got.record, "final_url")));
    row.insert("reason".into(), json!(got.reason));
    row.insert("gm_copies".into(), json!(gm));
    if !landed.waits.is_empty() {
        row.insert("held".into(), json!(got.outcome));
        row.insert("held_reason".into(), json!(got.reason));
        row.insert("held_since".into(), json!(now_iso()));
        row.insert("outcome".into(), json!("pending-upload"));
        row.insert("reason".into(), json!(landed.waits));
    }
    row
}

// Gives a row that waits for its upload its real outcome and reason back. Returns whether it waited.
fn restore(row: &mut Map<String, Value>) -> bool {
    let waits = row.get("outcome").and_then(Value::as_str) == Some("pending-upload")
        && row.get("held").is_some_and(truthy);
    if waits {
        let outcome = row.shift_remove("held").unwrap_or_default();
        let reason = row.shift_remove("held_reason").unwrap_or(json!(""));
        row.shift_remove("held_since");
        row.insert("outcome".into(), outcome);
        row.insert("reason".into(), reason);
    }
    waits
}

// Archives one cited URL with the GM's files for its keys, writes its row, and pushes where `push` asks. A row not pushed waits for the
// caller's [`push_settled`]. Returns the row.
//
// # Errors
// A blocked URL, the GM's table, the lock, a write or a commit.
pub fn archive_url(
    root: &Path,
    url: &str,
    who: &Cited,
    client: &mut dyn Client,
    store: &Archive,
    push: bool,
) -> Result<Map<String, Value>> {
    archive_from(root, url, who, client, store, push, None)
}

// [`archive_url`] with the file a session downloaded of the page, archived where the site does not serve it.
//
// # Errors
// As [`archive_url`].
pub fn archive_from(
    root: &Path,
    url: &str,
    who: &Cited,
    client: &mut dyn Client,
    store: &Archive,
    push: bool,
    file: Option<&Fetched>,
) -> Result<Map<String, Value>> {
    let url = rec::clean(url);
    let record_dir = research(root);
    // PROCESS: PAGE_FETCH_CHECKED_FIRST.blocked_never_stored
    l7r_gate_research::record::blocked::check(&url, "the archive", &record_dir)?;
    let copies = gm_copies(root)?;
    let table = gm_table(root)?;
    let mut mine: Vec<String> = Vec::new();
    for k in &who.keys {
        for (key, names) in &copies {
            if key == k {
                mine.extend(names.iter().cloned());
            }
        }
    }
    mine.sort();
    mine.dedup();
    let cache = l7r_gate_research::pages::cached(&store.home, &url, CACHE_ANY_AGE_DAYS, false)?;
    let mut old = read_row(root, &url).unwrap_or_default();
    // a copy that still waits for its upload is an earlier copy as much as any
    restore(&mut old);
    let behind = page_behind(&old, &store.dir);
    let walled = drop_stand_ins(&url, &mut old, &store.dir);
    let mut got = viewer::capture(
        client,
        &url,
        &Held {
            gm_copy: !mine.is_empty(),
            cache_text: cache.as_ref().map_or("", |c| c.text.as_str()),
            file,
        },
        &viewer::earlier_text(&url, &old, &store.dir),
        &record_dir,
    )?;
    // the page's own bytes, held already, are better than none, and stand beside the page cache's text
    let bare = ["unreachable", "partial"].contains(&got.outcome.as_str())
        && !got.files.iter().any(|(name, _)| name.starts_with("served"));
    let mut taken = None;
    if let Some(mut page) = behind.filter(|_| bare) {
        page.files = merged(page.files, got.files);
        got = page;
        taken = old.get("captured").cloned();
    }
    let (files, parts) = split_large(std::mem::take(&mut got.files), PART);
    let when = stamp();
    let mut rel = format!("{}/{when}", capture_base(&url));
    let mut record = got.record.clone();
    record.insert("captured".into(), json!(when));
    record.insert("keys".into(), strings(&who.keys));
    record.insert("notes".into(), strings(&who.notes));
    record.insert("outcome".into(), json!(got.outcome));
    record.insert("parts".into(), Value::Object(parts));
    let mut gm_paths: Vec<String> = Vec::new();
    let waits = {
        let _held = store.locked(LOCK_WAIT)?;
        store.ensure()?;
        if !files.is_empty() {
            let mut all = files.clone();
            all.push((
                "capture.json".to_owned(),
                (dumps(&Value::Object(record), Some(1), false) + "\n").into_bytes(),
            ));
            rel = store.put(&rel, &all, &format!("{}: {url}", got.outcome))?;
        }
        for name in &mine {
            let p = place_gm(store, name, table.get(name).unwrap_or(&Value::Null))?;
            if !p.is_empty() {
                gm_paths.push(p);
            }
        }
        let failure = if push { store.push()? } else { String::new() };
        match (push, failure.is_empty()) {
            (true, true) => String::new(),
            (true, false) => format!("push failed: {failure}"),
            (false, _) => "not pushed yet".to_owned(),
        }
    };
    let had = |k: &str| old.get(k).map_or_else(String::new, py_str);
    // an earlier copy stands when the page cannot be had again, but a viewer that passed for one is none, and so is a stand-in
    let lost =
        got.outcome == "unreachable" || (viewer::is_viewer(&url) && got.outcome == "partial");
    let stands = lost
        && !walled
        && !viewer::passed_for_copy(&url, &Value::Object(old.clone()))
        && rec::ARCHIVED.contains(&had("outcome").as_str())
        && !had("path").is_empty();
    if stands {
        (got.outcome, got.reason) = (had("outcome"), had("reason"));
        for k in ["sha256", "revision", "final_url"] {
            got.record.insert(k.into(), json!(had(k)));
        }
    }
    let landed = Landed {
        rel: (!files.is_empty() && !stands).then_some(rel.as_str()),
        gm_paths,
        waits: &waits,
    };
    let mut row = row_of(&url, who, &got, &landed, &old);
    if stands {
        row.insert("captured".into(), json!(had("captured")));
    }
    if let Some(when) = taken {
        row.insert("captured".into(), when);
    }
    write_row(root, &url, &Value::Object(row.clone()))?;
    Ok(row)
}

// Copies every GM file that the table matches to a key into the archive, pushes, and names it in every row of that key; nothing is
// fetched. A row whose live fetch left it `partial` or `unreachable` becomes `archived-gm-copy`. Returns the number of changes, in which a row
// changed for two keys counts twice.
//
// # Errors
// A row or the table that will not read, the lock, a copy; a failed push (`RuntimeError`), when no row is written.
pub fn sync_gm_copies(root: &Path, store: &Archive) -> Result<usize> {
    let copies = gm_copies(root)?;
    let table = gm_table(root)?;
    let mut rows: Vec<Value> = row_files(root)
        .iter()
        .map(|p| load_row(p))
        .collect::<Result<_>>()?;
    let mut placed: Vec<(String, Vec<String>)> = Vec::new();
    let failure = {
        let _held = store.locked(LOCK_WAIT)?;
        store.ensure()?;
        for (key, names) in copies {
            let mut paths = Vec::new();
            for name in &names {
                let p = place_gm(store, name, table.get(name).unwrap_or(&Value::Null))?;
                if !p.is_empty() {
                    paths.push(p);
                }
            }
            placed.push((key, paths));
        }
        store.push()?
    };
    if !failure.is_empty() {
        return Err(Error::new(
            "RuntimeError",
            format!("the GM's copies are committed but the push failed: {failure}"),
        ));
    }
    let mut changed = 0;
    for (key, paths) in &placed {
        for row in &mut rows {
            changed += usize::from(name_copies(root, row, key, paths)?);
        }
    }
    Ok(changed)
}

// Names the GM's copies at `paths` in a row that `key` cites. Returns whether the row changed.
fn name_copies(root: &Path, row: &mut Value, key: &str, paths: &[String]) -> Result<bool> {
    let keyed = row
        .get("keys")
        .and_then(Value::as_array)
        .is_some_and(|ks| ks.iter().any(|k| py_str(k) == key));
    if !keyed || paths.is_empty() {
        return Ok(false);
    }
    let before = row.clone();
    let mut gm: Vec<String> = row
        .get("gm_copies")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(py_str).collect())
        .unwrap_or_default();
    gm.extend(paths.iter().cloned());
    gm.sort();
    gm.dedup();
    row["gm_copies"] = json!(gm);
    // a row that waits for its upload has its own outcome under `held`
    let waits = row.get("held").is_some_and(truthy);
    let at = if waits { "held" } else { "outcome" };
    let outcome = row
        .get(at)
        .ok_or_else(|| Error::new("KeyError", "'outcome'"))?;
    if matches!(outcome.as_str(), Some("partial" | "unreachable")) {
        row[at] = json!("archived-gm-copy");
    }
    if *row == before {
        return Ok(false);
    }
    write_row(root, &py_str(&row["url"]), row)?;
    Ok(true)
}

// Every cited URL that has no row, whose row still waits for its upload, or whose row calls a viewer a copy ([`viewer::passed_for_copy`]).
//
// # Errors
// The record's or the manifest's refusal.
pub fn owed(root: &Path) -> Result<Vec<(String, Cited)>> {
    let dir = research(root);
    let rows = rec::load(&dir)?;
    Ok(rec::cited(&dir)?
        .into_iter()
        .filter(|(u, _)| match rows.get(&rec::url_id(u)) {
            None => true,
            Some(r) => match r.get("outcome") {
                None | Some(Value::Null) => true,
                Some(o) => o == "pending-upload" || viewer::passed_for_copy(u, r),
            },
        })
        .collect())
}

// Pushes the archive and, where that goes through, settles the rows that waited for it. Returns git's complaint, empty where it went.
// Both stand under one lock: a capture is committed under it before its row is written, so every row met waiting here was in the push.
//
// # Errors
// The lock, git, or a row that will not settle.
pub fn push_settled(root: &Path, store: &Archive) -> Result<String> {
    let _held = store.locked(LOCK_WAIT)?;
    let failure = store.push()?;
    if failure.is_empty() {
        settle(root)?;
    }
    Ok(failure)
}

// Gives the rows that waited for an upload their real outcome back; called once a push has gone through. Returns their number.
//
// # Errors
// A row that will not read or write.
pub fn settle(root: &Path) -> Result<usize> {
    let mut n = 0;
    for path in row_files(root) {
        let mut row = load_row(&path)?;
        if row.as_object_mut().is_some_and(restore) {
            write_row(root, &py_str(&row["url"]), &row)?;
            n += 1;
        }
    }
    Ok(n)
}

// The coverage table: the count of each outcome, the reason of each `unreachable` or `partial` URL, and the first 50 cited URLs with no
// row. Exit 1 where there is any such URL.
//
// # Errors
// The record's or the manifest's refusal; a row with no outcome.
pub fn report(root: &Path, out: &mut String) -> Result<i32> {
    let dir = research(root);
    let rows = rec::load(&dir)?;
    let mut counts: Vec<(String, usize)> = Vec::new();
    let (mut missing, mut failed) = (Vec::new(), Vec::new());
    for (url, _) in rec::cited(&dir)? {
        let row = rows.get(&rec::url_id(&url));
        let outcome = match row {
            Some(r) => py_str(
                r.get("outcome")
                    .ok_or_else(|| Error::new("KeyError", "'outcome'"))?,
            ),
            None => "(none)".to_owned(),
        };
        match counts.iter_mut().find(|(o, _)| *o == outcome) {
            Some((_, n)) => *n += 1,
            None => counts.push((outcome.clone(), 1)),
        }
        match row {
            None => missing.push(url),
            Some(r) if outcome == "unreachable" || outcome == "partial" => {
                let reason = r.get("reason").map_or_else(String::new, py_str);
                failed.push(format!("{outcome:11} {url} - {reason}"));
            }
            Some(_) => {}
        }
    }
    let total: usize = counts.iter().map(|(_, n)| n).sum();
    let _ = writeln!(out, "archive coverage: {total} cited URL(s)");
    for outcome in rec::OUTCOMES.iter().copied().chain(["(none)"]) {
        if let Some((_, n)) = counts.iter().find(|(o, _)| o == outcome) {
            let _ = writeln!(out, "  {outcome:26} {n:5}");
        }
    }
    for line in &failed {
        let _ = writeln!(out, "  {line}");
    }
    for url in missing.iter().take(50) {
        let _ = writeln!(out, "  no row: {url}");
    }
    Ok(i32::from(!missing.is_empty()))
}

#[cfg(test)]
mod tests;
