// A page that a library shows in a viewer. The viewer renders whole and shows text, its buttons and the book's title, so it passed for a
// copy while it held no page: on 2026-12-24 2,048 of the 2,057 cited dl.ndl.go.jp/pid addresses had such a row. What is kept of a viewer is
// therefore the picture of the page it shows, and where the address leads to no picture the capture is no copy: `partial`, unless the GM's
// download stands in for it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use fancy_regex::Regex;
use karo_text::pyjson::py_str;
use serde_json::{json, Map, Value};

use crate::capture::{files_of, record_of, with, Capture, Held};
use crate::fetch::{failure, fetch, Client, Fetched};
use crate::{Error, Result};

// The National Diet Library's viewer, of a work (`/pid/<work>`) or of one frame of it (`/pid/<work>/1/<frame>`), and archive.org's.
static VIEWER: LazyLock<Regex> = LazyLock::new(|| {
    crate::re(r"^https?://(?:dl\.ndl\.go\.jp/(?:info:ndljp/)?pid/|(?:www\.)?archive\.org/details/)")
});
static NDL_FRAME: LazyLock<Regex> = LazyLock::new(|| {
    crate::re(r"^https?://dl\.ndl\.go\.jp/pid/([0-9]+)/1/0*([1-9][0-9]{0,6})/?(?:[?#].*)?$")
});

#[must_use]
pub fn is_viewer(url: &str) -> bool {
    VIEWER.is_match(url).unwrap_or(false)
}

// The address of the picture of the one page a viewer's address names; none where it names a whole work, or no viewer. It is the IIIF
// address the research runs read, 2,400 pixels wide.
#[must_use]
pub fn picture_of(url: &str) -> Option<String> {
    let c = NDL_FRAME.captures(url).ok()??;
    Some(format!(
        "https://dl.ndl.go.jp/api/iiif/{}/R{:0>7}/full/2400,/0/default.jpg",
        &c[1], &c[2]
    ))
}

// What a row's `final_url` says where the page is a file a session downloaded, and came from no address the archive fetched.
pub const SESSION_FILE: &str = "a file a session downloaded";

// Whether a row calls a viewer a copy: it says archived, of a viewer's address, and what it holds is neither the page's picture nor a file
// a session downloaded.
#[must_use]
pub fn passed_for_copy(url: &str, row: &Value) -> bool {
    let is = |k: &str| row.get(k).map_or_else(String::new, py_str);
    is_viewer(url)
        && matches!(
            is("outcome").as_str(),
            "archived" | "archived-earlier-snapshot"
        )
        && is("final_url") != SESSION_FILE
        && picture_of(url).is_none_or(|p| p != is("final_url"))
}

// The capture of a viewer's page as its picture, or why there is none. `had_text` is as [`capture`] takes it.
fn picture(
    client: &mut dyn Client,
    url: &str,
    had_text: &str,
    record_dir: &Path,
) -> Result<std::result::Result<Capture, String>> {
    let Some(at) = picture_of(url) else {
        return Ok(Err("its address names no one page".to_owned()));
    };
    let mut got = fetch(client, &at, record_dir)?;
    let (kind, reason) = failure(&at, &got);
    if !kind.is_empty() {
        return Ok(Err(format!("its picture could not be had, {reason}")));
    }
    if !got.content_type.starts_with("image/") {
        return Ok(Err(format!("its picture came as {}", got.content_type)));
    }
    got.text = if had_text.is_empty() {
        fetch(client, url, record_dir)?.text
    } else {
        had_text.to_owned()
    };
    let origin = if got.url == at {
        "live".to_owned()
    } else {
        got.url.clone()
    };
    got.final_url = at;
    Ok(Ok(Capture {
        outcome: "archived".to_owned(),
        files: files_of(&got),
        record: record_of(url, &got, &origin),
        reason: String::new(),
    }))
}

// Captures one cited URL: a viewer's as the module's comment says, any other as [`crate::capture::capture`] does. `had_text` is the viewer's
// text from an earlier capture, the title and contents that `make archive-find` searches; with it the viewer is not asked again.
//
// # Errors
// As [`crate::capture::capture`].
pub fn capture(
    client: &mut dyn Client,
    url: &str,
    held: &Held<'_>,
    had_text: &str,
    record_dir: &Path,
) -> Result<Capture> {
    if !is_viewer(url) {
        return crate::capture::capture(client, url, held, record_dir);
    }
    let why = match picture(client, url, had_text, record_dir)? {
        Ok(kept) => return Ok(kept),
        Err(why) => why,
    };
    if let Some(file) = held.file.filter(|f| !f.is_html()) {
        let mut file = file.clone();
        file.final_url = SESSION_FILE.to_owned();
        return Ok(Capture {
            outcome: "archived".to_owned(),
            files: files_of(&file),
            record: record_of(url, &file, SESSION_FILE),
            reason: format!("{why}: the file a session downloaded is kept"),
        });
    }
    let held = &Held {
        file: None,
        ..*held
    };
    let mut got = crate::capture::capture(client, url, held, record_dir)?;
    if matches!(
        got.outcome.as_str(),
        "archived" | "archived-earlier-snapshot" | "partial"
    ) {
        let outcome = if held.gm_copy {
            "archived-gm-copy"
        } else {
            "partial"
        };
        got.outcome = outcome.to_owned();
        got.reason = format!("a viewer, not the page it shows: {why}");
        got.record = with(got.record, "whole_page", json!(false));
    }
    Ok(got)
}

// The text an earlier capture of a viewer holds, for [`capture`]; empty for any other page, and where there is none.
#[must_use]
pub fn earlier_text(url: &str, row: &Map<String, Value>, archive: &Path) -> String {
    let path = row.get("path").map_or_else(String::new, py_str);
    if !is_viewer(url) || path.is_empty() {
        return String::new();
    }
    std::fs::read_to_string(archive.join(path).join("text.txt")).unwrap_or_default()
}

// The pictures already downloaded, by the address each came from.
pub type Pictures = Arc<HashMap<String, PathBuf>>;

// Reads a table of them, a line `<the viewer's address>\t<the file>` for each, the address with or without its `https://`.
//
// # Errors
// A table that will not read; a line whose address leads to no picture, or whose file is no JPEG that ends where a JPEG ends.
pub fn kept_pictures(table: &Path) -> Result<Pictures> {
    let text = std::fs::read_to_string(table)
        .map_err(|e| Error::new("OSError", format!("{e}: '{}'", table.display())))?;
    let mut out = HashMap::new();
    for line in text.lines() {
        let (url, file) = line.split_once('\t').unwrap_or((line, ""));
        let url = format!("https://{}", url.trim_start_matches("https://"));
        let body = std::fs::read(file).unwrap_or_default();
        let whole = body.starts_with(b"\xff\xd8") && body.ends_with(b"\xff\xd9");
        let Some(at) = picture_of(&url).filter(|_| whole) else {
            let said = format!("no whole picture of one page: {line}");
            return Err(Error::new("ValueError", said));
        };
        out.insert(at, PathBuf::from(file));
    }
    Ok(Arc::new(out))
}

// A browser that answers from the pictures already downloaded, and asks the site for the rest.
pub struct Kept {
    pub inner: Box<dyn Client>,
    pub pictures: Pictures,
}

impl Client for Kept {
    fn get(&mut self, url: &str) -> Fetched {
        let held = self.pictures.get(url);
        let Some((file, body)) = held.and_then(|f| Some((f, std::fs::read(f).ok()?))) else {
            return self.inner.get(url);
        };
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        Fetched {
            url: format!("a kept download, {name}"),
            status: Some(200),
            final_url: url.to_owned(),
            content_type: "image/jpeg".to_owned(),
            body,
            ..Fetched::default()
        }
    }

    fn render(&mut self, url: &str) -> (String, String) {
        self.inner.render(url)
    }
}

#[cfg(test)]
mod tests;
