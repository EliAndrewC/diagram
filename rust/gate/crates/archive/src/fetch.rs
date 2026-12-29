// One fetch of a URL. A plain request brings the bytes. A web page is then rendered, for its MHTML snapshot and its visible text. The text
// of a PDF comes from `pdftotext`, that of a Word `.doc` from `catdoc`, and that of a text file is the file.
//
// The browser stands behind the trait [`Client`], so that a test can put tables in its place.

use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_os::html_text::unescape;
use karo_text::py_text::{strip, SPACE_CLASS};
use l7r_gate_research::pages::bot_check;
use serde_json::Value;

use crate::{Error, Result};

// What one fetch of a URL brought back. `error` is set where the request itself failed, and then there is no status.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fetched {
    pub url: String,
    pub status: Option<i64>,
    pub final_url: String,
    pub content_type: String,
    pub body: Vec<u8>,
    pub mhtml: String,
    pub text: String,
    pub error: String,
}

impl Fetched {
    #[must_use]
    pub fn failed(url: &str, error: &str) -> Self {
        Self {
            url: url.to_owned(),
            error: error.to_owned(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn is_html(&self) -> bool {
        self.content_type.contains("html")
    }

    // Where the fetch ended after its redirects, or the URL asked where the browser named none.
    #[must_use]
    pub fn landed(&self) -> &str {
        if self.final_url.is_empty() {
            &self.url
        } else {
            &self.final_url
        }
    }
}

// The browser as this crate uses it. An implementation that reaches real sites keeps the gap between two requests to one host, and the
// retries.
pub trait Client {
    // One request.
    fn get(&mut self, url: &str) -> Fetched;
    // The page's MHTML and visible text, both empty where it will not render.
    fn render(&mut self, url: &str) -> (String, String);
}

// Each media type and its file extension, from a table made of Python's `mimetypes` and the system's `/etc/mime.types`. It is kept as a
// file so that an extension does not depend on what the machine has installed.
static MIME: LazyLock<Vec<(&'static str, &'static str)>> = LazyLock::new(|| {
    include_str!("mimetypes.tsv")
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .collect()
});

// A URL's path with no query, no fragment, and no `;params` after its last segment.
fn url_path(url: &str) -> String {
    let parts = l7r_gate_research::verbatim::fetch::urlsplit(url).unwrap_or_default();
    let path = &parts[2];
    let tail = path.rfind('/').map_or(0, |i| i);
    match path[tail..].find(';') {
        Some(i) => path[..tail + i].to_owned(),
        None => path.clone(),
    }
}

// The extension of a path's last segment with its dot, or empty; leading dots start no extension, and `a.` gives `.`.
fn suffix(path: &str) -> String {
    let name = path
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .next_back()
        .unwrap_or_default()
        .trim_start_matches('.');
    name.rfind('.')
        .map_or_else(String::new, |i| name[i..].to_owned())
}

// The extension for the served file, by its type, else by its URL, else `.bin`.
#[must_use]
pub fn ext_of(content_type: &str, url: &str) -> String {
    let kind = strip(content_type.split(';').next().unwrap_or_default()).to_lowercase();
    if kind.contains("html") {
        return ".html".to_owned();
    }
    if let Some((_, ext)) = MIME.iter().find(|(t, _)| *t == kind) {
        return match *ext {
            ".jpe" => ".jpg",
            ".htm" => ".html",
            e => e,
        }
        .to_owned();
    }
    let suffix = suffix(&url_path(url)).to_lowercase();
    let fits = suffix.len() >= 2
        && suffix.len() <= 6
        && suffix[1..]
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    if fits {
        suffix
    } else {
        ".bin".to_owned()
    }
}

// A PDF's text; empty where it has none or `pdftotext` fails.
#[must_use]
pub fn pdf_text(body: &[u8]) -> String {
    tool_text(body, "pdf", "pdftotext", &["-layout"], &["-"])
}

// The text of a Word `.doc`, so that passages quoted from one can be checked; empty where `catdoc` fails. `-w` turns off catdoc's wrap at
// 72 columns, which would cut a quoted passage.
#[must_use]
pub fn doc_text(body: &[u8]) -> String {
    tool_text(body, "doc", "catdoc", &["-d", "utf-8", "-w"], &[])
}

// The output of `tool`, run on `body` written to a scratch file `f.<ext>`, its name between the arguments `before` and `after`; empty
// where any of it fails.
fn tool_text(body: &[u8], ext: &str, tool: &str, before: &[&str], after: &[&str]) -> String {
    let dir = std::env::temp_dir().join(format!(
        "l7r-archive-{ext}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    let path = dir.join(format!("f.{ext}"));
    let done = std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&path, body))
        .and_then(|()| {
            Command::new(tool)
                .args(before)
                .arg(&path)
                .args(after)
                .output()
        });
    let _ = std::fs::remove_dir_all(&dir);
    match done {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).into_owned(),
        _ => String::new(),
    }
}

static TAGS: LazyLock<Regex> = LazyLock::new(|| {
    // each closing tag is spelled out, not a back-reference to the opening one: `fancy_regex` would match that in the same case alone,
    // and miss `<SCRIPT>...</script>`
    crate::re(r"(?si)<script\b.*?</script>|<style\b.*?</style>|<noscript\b.*?</noscript>|<[^>]+>")
});
static BLANKS: LazyLock<Regex> = LazyLock::new(|| crate::re("[ \t]+"));
static LINE_ENDS: LazyLock<Regex> = LazyLock::new(|| crate::re(&format!("[{SPACE_CLASS}]+\n")));
static REVISION: LazyLock<Regex> =
    LazyLock::new(|| crate::re("\"wgRevisionId\"[ \t\n\r\x0b\x0c]*:[ \t\n\r\x0b\x0c]*([0-9]+)"));
static SNAPSHOT_TS: LazyLock<Regex> =
    LazyLock::new(|| crate::re(r"^(https?://web\.archive\.org/web/)(\d{14})/"));

// The text of an HTML document as served, for a page that would not render.
#[must_use]
pub fn served_text(body: &[u8]) -> String {
    let decoded = String::from_utf8_lossy(body);
    let untagged = TAGS.replace_all(&decoded, " ");
    let unescaped = unescape(&untagged);
    let squeezed = BLANKS.replace_all(&unescaped, " ");
    strip(&LINE_ENDS.replace_all(&squeezed, "\n")).to_owned()
}

// A `MediaWiki` page's revision id, from the configuration in the page; empty for any other page.
#[must_use]
pub fn revision(body: &[u8]) -> String {
    let text = String::from_utf8_lossy(body);
    REVISION
        .captures(&text)
        .ok()
        .flatten()
        .map_or_else(String::new, |c| c[1].to_owned())
}

// The statuses of a site that is there but refuses an automated reader: a bot wall, a login, a rate limit. The difference matters to
// [`crate::capture`], which tries the GM's copy first for a refused page and a snapshot first for a dead one.
pub const REFUSING: [i64; 5] = [401, 403, 406, 429, 451];

// Why a page is refused whose site answered with its bot check.
pub const BOT_WALL: &str = "the site's bot check came in place of the page";

// Why a page is refused that the browser was shown as the site's error page, though its bytes came with status 200.
pub const ERROR_SHOWN: &str = "the site showed its error page in place of the page";
// The most characters an error page shows: a longer text that opens with such a number is a page (a journal's page 445, on 2026-12-26).
// PROCESS: GUESS - above the longest error page met (108 characters), far below the shortest such page (18,770); no process decision sets it.
const ERROR_MAX: usize = 700;

// Why a web page's text is not the page but what a site puts in its place, a bot check or an error page; none where it is the page.
#[must_use]
pub fn stand_in(text: &str) -> Option<&'static str> {
    if bot_check(text) {
        return Some(BOT_WALL);
    }
    (text.chars().count() <= ERROR_MAX && error_text(text)).then_some(ERROR_SHOWN)
}

// The text of a web page's served bytes where they are the page, and none where they show nothing or are a [`stand_in`] themselves. WHY: a
// site can serve the page and put its bot check before the browser that asks next, so the bytes are judged by their own words.
#[must_use]
pub fn served_page(body: &[u8]) -> Option<String> {
    Some(served_text(body)).filter(|text| !text.is_empty() && stand_in(text).is_none())
}

static FRONT_NAME: LazyLock<Regex> = LazyLock::new(|| {
    crate::re(
        r"(?i)^[a-z]*(home|index|default|error|404|not[-_]?found)(\.(html?|php|aspx?|jsp|cgi))?$",
    )
});

// Whether a fetch of a deeper path ended at the site's front page: at its root, or at a page named as a front or an error page is, with
// no part of the cited path in its own. An address whose query names the page is not judged by the name.
#[must_use]
pub fn front_page(cited: &str, landed: &str) -> bool {
    let (deep, landed) = (url_path(cited), url_path(landed));
    let of = |path: &str| -> Vec<String> {
        let parts = path.split('/').filter(|p| !p.is_empty());
        parts.map(str::to_owned).collect()
    };
    let (deep, landed) = (of(&deep), of(&landed));
    let Some(name) = landed.last() else {
        return !deep.is_empty();
    };
    !deep.is_empty()
        && !cited.contains('?')
        && FRONT_NAME.is_match(name).unwrap_or(false)
        && !landed.iter().any(|p| deep.contains(p))
}

// How a live fetch failed, `dead` or `refused`, and why; both empty where it brought the page. Refused is a [`REFUSING`] status, or a web
// page that showed no text or a [`stand_in`], which comes with status 200. Dead is a network error, any other
// status of 400 or more, an empty body, or a redirect from a deeper path to the site's front page ([`front_page`]), which is how some
// sites answer for a page that is gone.
#[must_use]
pub fn failure(cited: &str, got: &Fetched) -> (&'static str, String) {
    if !got.error.is_empty() {
        return ("dead", got.error.clone());
    }
    let status = got
        .status
        .map_or_else(|| "None".to_owned(), |s| s.to_string());
    match got.status {
        Some(s) if REFUSING.contains(&s) => return ("refused", format!("HTTP {status}")),
        None => return ("dead", format!("HTTP {status}")),
        Some(s) if s >= 400 => return ("dead", format!("HTTP {status}")),
        _ => {}
    }
    if got.body.is_empty() {
        return ("dead", "an empty response".to_owned());
    }
    if front_page(cited, got.landed()) {
        return (
            "dead",
            format!("redirected to the site's front page ({})", got.final_url),
        );
    }
    if got.is_html() && strip(&got.text).is_empty() {
        return ("refused", "the page showed no text".to_owned());
    }
    if let Some(why) = stand_in(&got.text).filter(|_| got.is_html()) {
        return ("refused", why.to_owned());
    }
    ("", String::new())
}

// The address of a Wayback snapshot's bytes as archived (`id_` after its time), without the archive's toolbar.
#[must_use]
pub fn snapshot_raw(url: &str) -> String {
    SNAPSHOT_TS.replace(url, "${1}${2}id_/").into_owned()
}

// Fetches one URL: its bytes, a web page's render, and the text. A render that is a [`stand_in`] is dropped where the bytes are the page. A `.doc` is known by its type, else by its URL. A URL on a blocked
// domain is refused before any request.
//
// # Errors
// `Blocked`, or a blocked list that will not load.
pub fn fetch(client: &mut dyn Client, url: &str, record_dir: &Path) -> Result<Fetched> {
    // PROCESS: PAGE_FETCH_CHECKED_FIRST.blocked_fetch_refused
    l7r_gate_research::record::blocked::check(url, "an archive fetch", record_dir)?;
    let mut got = client.get(url);
    if !got.error.is_empty() || got.status.is_none_or(|s| s >= 400) {
        return Ok(got);
    }
    if got.is_html() {
        let at = got.landed().to_owned();
        (got.mhtml, got.text) = client.render(&at);
        if got.mhtml.is_empty() {
            got.text = served_text(&got.body);
        } else if stand_in(&got.text).is_some() {
            if let Some(page) = served_page(&got.body) {
                (got.mhtml, got.text) = (String::new(), page);
            }
        }
    } else if got.content_type.contains("pdf") || got.body.starts_with(b"%PDF-") {
        got.text = pdf_text(&got.body);
    } else if got.content_type.contains("msword")
        || suffix(&url_path(got.landed())).eq_ignore_ascii_case(".doc")
    {
        got.text = doc_text(&got.body);
    } else if got.content_type.starts_with("text/") {
        got.text = String::from_utf8_lossy(&got.body).into_owned();
    }
    Ok(got)
}

static ERROR_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    crate::re(r"(?i)^[ \t\r\n]*((http[ \t]+)?(error[ \t]+)?[45][0-9]{2}\b|too many requests)")
});

// A page's text opens as a site's error page does, by a 4xx or 5xx status or `Too Many Requests`.
#[must_use]
pub fn error_text(text: &str) -> bool {
    ERROR_TEXT.is_match(text).unwrap_or(false)
}

static ERROR_TITLE: LazyLock<Regex> =
    LazyLock::new(|| crate::re(r"(?i)<title[^>]*>[ \t\r\n]*(error[ \t]+)?[45][0-9]{2}\b"));

// The file at `path` that a session downloaded of `url`, as the fetch that would have brought it: a PDF by its first bytes, anything else
// by its name.
//
// # Errors
// `OSError` for a file that will not read, `ValueError` for one that is empty, an error page or a site's bot check: none
// is a copy of the source.
pub fn session_file(url: &str, path: &Path) -> Result<Fetched> {
    let body = std::fs::read(path)
        .map_err(|e| Error::new("OSError", format!("{e}: '{}'", path.display())))?;
    let refused = |why: &str| {
        Err(Error::new(
            "ValueError",
            format!("'{}' {why}: no copy of {url}", path.display()),
        ))
    };
    if body.is_empty() {
        return refused("is empty");
    }
    let suffix = suffix(&path.to_string_lossy()).to_lowercase();
    let content_type = if body.starts_with(b"%PDF-") {
        "application/pdf"
    } else if matches!(suffix.as_str(), ".html" | ".htm") {
        "text/html"
    } else {
        MIME.iter()
            .find(|(_, ext)| *ext == suffix)
            .map_or("application/octet-stream", |(t, _)| *t)
    };
    let text = match content_type {
        "application/pdf" => pdf_text(&body),
        "text/html" => served_text(&body),
        "application/msword" => doc_text(&body),
        t if t.starts_with("text/") => String::from_utf8_lossy(&body).into_owned(),
        _ => String::new(),
    };
    if content_type == "text/html"
        && ERROR_TITLE
            .is_match(&String::from_utf8_lossy(&body))
            .unwrap_or(false)
    {
        return refused("is an error page");
    }
    if content_type == "text/html" && bot_check(&text) {
        return refused("is the site's bot check");
    }
    Ok(Fetched {
        url: url.to_owned(),
        content_type: content_type.to_owned(),
        body,
        text,
        ..Fetched::default()
    })
}

pub const WAYBACK: &str = "https://archive.org/wayback/available?url=";

// The newest snapshot the Wayback Machine holds of `url`, as its URL and its 14-digit time; none where it holds none or gives no answer.
//
// # Errors
// An answer in JSON whose shape is not the API's: the answer, its `archived_snapshots` or their `closest` being no object.
pub fn wayback(client: &mut dyn Client, url: &str) -> Result<Option<(String, String)>> {
    let asked = format!(
        "{WAYBACK}{}",
        l7r_gate_research::verbatim::fetch::quote(url, "")
    );
    let got = client.get(&asked);
    if !got.error.is_empty() || got.status != Some(200) {
        return Ok(None);
    }
    let Ok(text) = std::str::from_utf8(&got.body) else {
        return Ok(None);
    };
    let Ok(answer) = karo_text::pyjson::loads(text) else {
        return Ok(None);
    };
    let attribute = |v: &Value| -> Result<()> {
        if v.is_object() {
            Ok(())
        } else {
            Err(Error::new(
                "AttributeError",
                format!("'{}' object has no attribute 'get'", py_type(v)),
            ))
        }
    };
    attribute(&answer)?;
    let empty = Value::Object(serde_json::Map::new());
    let snaps = answer.get("archived_snapshots").unwrap_or(&empty);
    attribute(snaps)?;
    let closest = snaps.get("closest").unwrap_or(&empty);
    attribute(closest)?;
    let truthy = |k: &str| closest.get(k).is_some_and(karo_text::pyjson::truthy);
    if !truthy("available") || !truthy("url") {
        return Ok(None);
    }
    let at = karo_text::pyjson::py_str(&closest["url"]).replacen("http://", "https://", 1);
    let when = closest
        .get("timestamp")
        .map_or_else(String::new, karo_text::pyjson::py_str);
    Ok(Some((at, when)))
}

// The name of a JSON value's type in Python's words, for the message of an `AttributeError`.
fn py_type(v: &Value) -> &'static str {
    match v {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) if n.is_f64() => "float",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

#[cfg(test)]
mod tests;
