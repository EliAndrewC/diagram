// The URLs each kept, uncited page names (`research/sources/040-uncited-works`), read once a page and kept in the tree's own git
// directory. WHY (502 T40): the filter's verdict on a URL read all 1,057 pages, and a fetch's guard asked it once a URL, so on
// 2026-12-22 a command naming three URLs waited 143.6 s on a busy disk and the day's such waits summed to 116 minutes, while the same
// pages took 0.05 s to read from memory.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::{base, UNCITED};
use crate::consulted::{self, norm};
use l7r_base::blocked::Fault;

// The kept list, in the tree's own git directory.
const KEPT: &str = "uncited-urls.json";
// PROCESS: NONE - the kept list's form, moved where [`norm`] or what a page's row holds changes, so an older one is read again
const FORM: u64 = 1;
// PROCESS: NONE - how old the directory's last change must be for its stamp alone to stand: a page written in the clock tick of the
// listing leaves the stamp as it was
const SETTLED: Duration = Duration::from_secs(2);

// One page: its stamp, and the URLs it names, normalized.
type Pages = BTreeMap<String, (String, Vec<String>)>;

// A file's or directory's last change, in nanoseconds; "" where it cannot be read.
fn changed(meta: Option<&std::fs::Metadata>) -> String {
    meta.and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or_else(String::new, |d| d.as_nanos().to_string())
}

// Whether the directory last changed long enough ago that its stamp names every page in it ([`SETTLED`]).
fn settled(meta: Option<&std::fs::Metadata>) -> bool {
    meta.and_then(|m| m.modified().ok())
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age > SETTLED)
}

fn urls_of(page: &Path) -> Result<Vec<String>, Fault> {
    let raw = std::fs::read(page).map_err(|e| Fault::new("OSError", e.to_string()))?;
    let body =
        String::from_utf8(raw).map_err(|e| Fault::new("UnicodeDecodeError", e.to_string()))?;
    let body = body.replace("\r\n", "\n").replace('\r', "\n");
    Ok(consulted::URL
        .find_iter(&body)
        .map_while(Result::ok)
        .map(|m| norm(m.as_str()))
        .collect())
}

// The kept list's directory stamp and pages; none where it is missing, of another form or another directory's.
fn kept(file: &Path, dir: &Path) -> Option<(String, Pages)> {
    let text = std::fs::read_to_string(file).ok()?;
    let held: Value = serde_json::from_str(&text).ok()?;
    if held["form"] != json!(FORM) || held["dir"] != json!(dir.to_string_lossy()) {
        return None;
    }
    let pages = serde_json::from_value(held["pages"].clone()).ok()?;
    Some((held["changed"].as_str()?.to_owned(), pages))
}

// Every kept, uncited page by name with the URLs it names. Where the directory stands as it was listed, the kept list alone answers -
// a page rewritten in place, its URL changed, is seen at the directory's next change; else only the pages whose size or time moved are
// read. A list that cannot be kept is read afresh by the next call.
//
// # Errors
// A page that cannot be read, or is not UTF-8.
pub(super) fn pages(root: &Path) -> Result<Vec<(String, Vec<String>)>, Fault> {
    let dir = base(root).join(UNCITED);
    let file = l7r_base::layout::own_git_dir(root).join(KEPT);
    let meta = std::fs::metadata(&dir).ok();
    let stamp = changed(meta.as_ref());
    let (was, mut old) = kept(&file, &dir).unwrap_or_default();
    if !stamp.is_empty() && was == stamp {
        return Ok(old.into_iter().map(|(n, (_, urls))| (n, urls)).collect());
    }
    let mut now = Pages::new();
    let listed: Vec<PathBuf> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "html"))
        .collect();
    for page in listed {
        let name = page
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let m = std::fs::metadata(&page).ok();
        let mark = format!("{}:{}", changed(m.as_ref()), m.map_or(0, |m| m.len()));
        let row = match old.remove(&name).filter(|(at, _)| *at == mark) {
            Some(row) => row,
            None => (mark, urls_of(&page)?),
        };
        now.insert(name, row);
    }
    let whole = if settled(meta.as_ref()) {
        stamp
    } else {
        String::new()
    };
    let held = json!({"form": FORM, "dir": dir.to_string_lossy(), "changed": whole, "pages": now});
    let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
    let _ = std::fs::write(&tmp, held.to_string()).and_then(|()| std::fs::rename(&tmp, &file));
    Ok(now.into_iter().map(|(n, (_, urls))| (n, urls)).collect())
}

#[cfg(test)]
mod tests;
