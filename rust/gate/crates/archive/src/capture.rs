// One capture: the outcome for a cited URL, and the files that go in the archive for it.
//
// The live page is fetched first. One that came but would not render is `partial`, with its served HTML and text. Where the fetch failed,
// the file a session downloaded, where one is given, is archived in its place. Else the order of what stands in for the page depends on
// how it failed. A dead page takes a Wayback snapshot, then the GM's downloaded copy, else it is `unreachable`. A page that refused an
// automated reader takes the GM's copy first, then a snapshot, then what text of it is held, as `partial`, else it is `unreachable`.
//
// The body of an answer of status 400 or more is never kept: it is the site's error page and no copy of the source. Nor is a
// [`stand_in`], whatever its status.

use std::path::Path;

use karo_base::sha256;
use karo_text::py_text::strip;
use serde_json::{json, Map, Value};

use crate::fetch::{
    error_text, ext_of, failure, fetch, revision, snapshot_raw, stand_in, wayback, Client, Fetched,
};
use crate::Result;

// The files of a capture by name, in the order they are written.
pub type Files = Vec<(String, Vec<u8>)>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    pub outcome: String,
    pub files: Vec<(String, Vec<u8>)>,
    pub record: Map<String, Value>,
    pub reason: String,
}

// The files a fetch gives: `served.<ext>`, then `page.mhtml` where the page rendered and `text.txt` where it has text.
#[must_use]
pub fn files_of(got: &Fetched) -> Vec<(String, Vec<u8>)> {
    let mut out = vec![(
        format!("served{}", ext_of(&got.content_type, got.landed())),
        got.body.clone(),
    )];
    if !got.mhtml.is_empty() {
        out.push(("page.mhtml".to_owned(), got.mhtml.clone().into_bytes()));
    }
    if !got.text.is_empty() {
        out.push(("text.txt".to_owned(), got.text.clone().into_bytes()));
    }
    out
}

// What `capture.json` says of a fetch. [`crate::manifest::archive_url`] adds the time, the citations, the outcome and the parts.
#[must_use]
pub fn record_of(url: &str, got: &Fetched, origin: &str) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("url".into(), json!(url));
    m.insert("fetched_url".into(), json!(got.url));
    // a signed link to a site's store is good for a minute, and its signature is nothing to keep
    let landed = match got.landed().split_once('?') {
        Some((at, query)) if query.contains("X-Amz-Signature=") => at,
        _ => got.landed(),
    };
    m.insert("final_url".into(), json!(landed));
    m.insert(
        "status".into(),
        got.status.map_or(Value::Null, |s| json!(s)),
    );
    m.insert("content_type".into(), json!(got.content_type));
    m.insert("sha256".into(), json!(sha256::hex(&got.body)));
    m.insert("bytes".into(), json!(got.body.len()));
    m.insert(
        "revision".into(),
        json!(if got.is_html() {
            revision(&got.body)
        } else {
            String::new()
        }),
    );
    m.insert("origin".into(), json!(origin));
    m.insert("whole_page".into(), json!(!got.mhtml.is_empty()));
    m
}

// `a` with `k` set to `v`; a key that is there already keeps its place in the order.
#[must_use]
pub fn with(mut a: Map<String, Value>, k: &str, v: Value) -> Map<String, Value> {
    a.insert(k.to_owned(), v);
    a
}

// A capture made from the newest Wayback snapshot of `url`; none where there is no snapshot, or the snapshot itself is dead ([`failure`])
// or holds a [`stand_in`], or is a web page that shows no text. Its view with the archive's toolbar is taken for the text and the whole
// page, but not where that view is itself a stand-in: then the snapshot's bytes as archived speak for themselves.
// One that the Wayback Machine refused to serve (it answers a busy hour with HTTP 429) is taken only where the page then rendered with
// text, and without the refusal's own page.
//
// # Errors
// As [`fetch`] and [`wayback`].
pub fn from_snapshot(
    client: &mut dyn Client,
    url: &str,
    reason: &str,
    record_dir: &Path,
) -> Result<Option<Capture>> {
    let Some((at, when)) = wayback(client, url)? else {
        return Ok(None);
    };
    let mut old = fetch(client, &snapshot_raw(&at), record_dir)?;
    if failure(&at, &old).0 == "dead" {
        return Ok(None);
    }
    if old.is_html() {
        let (mhtml, shown) = client.render(&at);
        if stand_in(&shown).is_none() {
            old.mhtml = mhtml;
            if !shown.is_empty() {
                old.text = shown;
            }
        }
    }
    if old.is_html() && (strip(&old.text).is_empty() || stand_in(&old.text).is_some()) {
        return Ok(None);
    }
    let mut files = files_of(&old);
    if old.status.is_none_or(|s| s >= 400) {
        if old.mhtml.is_empty() || old.text.is_empty() || error_text(&old.text) {
            return Ok(None);
        }
        files.retain(|(name, _)| !name.starts_with("served"));
    }
    Ok(Some(Capture {
        outcome: "archived-earlier-snapshot".to_owned(),
        files,
        record: with(
            record_of(url, &old, &format!("wayback {when}")),
            "live_failure",
            json!(reason),
        ),
        reason: reason.to_owned(),
    }))
}

// What stands in for a page that could not be fetched: whether the GM's copy is held, the page cache's text (empty where none), and the
// file a session downloaded ([`crate::fetch::session_file`]).
#[derive(Debug, Clone, Copy, Default)]
pub struct Held<'a> {
    pub gm_copy: bool,
    pub cache_text: &'a str,
    pub file: Option<&'a Fetched>,
}

// What a `partial` row says it holds where the site answered with an error page or a [`stand_in`].
pub const CACHE_KEPT: &str = "the page cache's text is kept";

// What a `partial` row says it holds where the page came and the browser could not show it.
pub const SERVED_KEPT: &str = "the page would not render whole: its served HTML and text are kept";

// Captures one cited URL, in the order the module's comment gives.
//
// # Errors
// As [`fetch`] and [`wayback`].
pub fn capture(
    client: &mut dyn Client,
    url: &str,
    held: &Held<'_>,
    record_dir: &Path,
) -> Result<Capture> {
    let live = fetch(client, url, record_dir)?;
    let (kind, reason) = failure(url, &live);
    let cached: Vec<(String, Vec<u8>)> =
        if held.cache_text.is_empty() || stand_in(held.cache_text).is_some() {
            Vec::new()
        } else {
            vec![(
                "page-cache-text.txt".to_owned(),
                held.cache_text.as_bytes().to_vec(),
            )]
        };
    if kind.is_empty() && live.is_html() && live.mhtml.is_empty() {
        return Ok(Capture {
            outcome: "partial".to_owned(),
            files: merged(files_of(&live), cached),
            record: record_of(url, &live, "live"),
            reason: SERVED_KEPT.to_owned(),
        });
    }
    if kind.is_empty() {
        return Ok(Capture {
            outcome: "archived".to_owned(),
            files: files_of(&live),
            record: record_of(url, &live, "live"),
            reason: String::new(),
        });
    }
    if let Some(file) = held.file {
        let kept = format!("{reason}: the file a session downloaded is kept");
        return Ok(Capture {
            outcome: "archived".to_owned(),
            files: files_of(file),
            record: with(
                record_of(url, file, "a file a session downloaded"),
                "live_failure",
                json!(reason),
            ),
            reason: kept,
        });
    }
    let error_page =
        live.status.is_none_or(|s| s >= 400) || (live.is_html() && stand_in(&live.text).is_some());
    let served = if error_page || live.body.is_empty() {
        Vec::new()
    } else {
        files_of(&live)
    };
    let base = if live.body.is_empty() {
        let mut m = Map::new();
        m.insert("url".into(), json!(url));
        m.insert("live_failure".into(), json!(reason));
        m
    } else {
        with(record_of(url, &live, "live"), "live_failure", json!(reason))
    };
    let gm = held.gm_copy.then(|| Capture {
        outcome: "archived-gm-copy".to_owned(),
        files: served.clone(),
        record: with(base.clone(), "origin", json!("the GM's downloaded copy")),
        reason: reason.clone(),
    });
    let otherwise = |outcome: &str, files: Vec<(String, Vec<u8>)>| Capture {
        outcome: outcome.to_owned(),
        files,
        record: base.clone(),
        reason: reason.clone(),
    };
    if kind == "refused" {
        if let Some(gm) = gm {
            return Ok(gm);
        }
        let found = from_snapshot(client, url, &reason, record_dir)?;
        return Ok(found.unwrap_or_else(|| {
            let kept = merged(served, cached);
            if kept.is_empty() {
                return otherwise("unreachable", kept);
            }
            let mut partial = otherwise("partial", kept);
            if error_page {
                partial.reason = format!("{reason}: {CACHE_KEPT}");
            }
            partial
        }));
    }
    let found = from_snapshot(client, url, &reason, record_dir)?;
    Ok(found
        .or(gm)
        .unwrap_or_else(|| otherwise("unreachable", cached)))
}

// The files of `a`, then those of `b`; a name in both keeps its place and takes `b`'s bytes.
pub fn merged(a: Vec<(String, Vec<u8>)>, b: Vec<(String, Vec<u8>)>) -> Vec<(String, Vec<u8>)> {
    let mut out = a;
    for (k, v) in b {
        match out.iter_mut().find(|(n, _)| *n == k) {
            Some(slot) => slot.1 = v,
            None => out.push((k, v)),
        }
    }
    out
}

// The largest file stored whole, in bytes: GitHub refuses a file over 100 MB, and 95 MiB leaves a little room.
pub const PART: usize = 95 * (1 << 20);

// Cuts each file larger than `part` bytes into `<name>.part1`, `<name>.part2` and so on. Returns the files, and for each one cut its
// number of parts, its SHA-256 and its size, by which it can be joined again and checked.
#[must_use]
pub fn split_large(files: Files, part: usize) -> (Files, Map<String, Value>) {
    let mut out = Vec::new();
    let mut parts = Map::new();
    for (name, body) in files {
        if body.len() <= part {
            out.push((name, body));
            continue;
        }
        let pieces: Vec<&[u8]> = body.chunks(part.max(1)).collect();
        for (n, piece) in pieces.iter().enumerate() {
            out.push((format!("{name}.part{}", n + 1), piece.to_vec()));
        }
        parts.insert(
            name,
            json!({"parts": pieces.len(), "sha256": sha256::hex(&body), "bytes": body.len()}),
        );
    }
    (out, parts)
}

#[cfg(test)]
mod tests;
