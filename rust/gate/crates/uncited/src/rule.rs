// The verdicts that need no judgment and so no agent: a search, listing, API or raw URL (`no-substance`), a page whose text is that
// of a page some registry entry carries, cited or not, or of one earlier in the set (`duplicate`), and a malformed URL that no route
// can fetch (`unreadable`).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_maps_record::consulted;
use l7r_gate_archive::fetch::Fetched;
use serde_json::json;

use crate::lists::{line, not_kept};
use crate::set::registry_norms;
use crate::{py, squeeze, strip, text_of, Result, SHELL_CHARS};

// The URLs of searches and listings, in the forms met in the sources ledger.
static SEARCH: LazyLock<Regex> = LazyLock::new(|| {
    py(concat!(
        r"(?i)duckduckgo|google\.[a-z.]+/search|bing\.com/search|baidu\.com/s\?|search\?|/search/|advancedsearch",
        r"|[?&](q|query|keyword|kw|wd|search)=|/results?\b|/wiki/(?:Category|Special|特別|特殊|Kategorie):|/wiki/カテゴリ:|/wiki/Category%3A"
    ))
});
static API: LazyLock<Regex> =
    LazyLock::new(|| py(r"(?i)/api/|api\.php|action=raw|output=json|\.json\b"));
// Not a URL at all but a piece of a shell command or a pattern, which the ledger took from a command line:
// `https://kotobank.jp/word/${enc}`, `...?title=$(python3`, `[^`.
static SHELL: LazyLock<Regex> = LazyLock::new(|| py(r"[$`{}\s]|\[\^"));

// A URL a fetch can be aimed at: it parses, has a dotted host, and is no shell fragment.
#[must_use]
pub fn wellformed(url: &str) -> bool {
    let Ok(parts) = l7r_gate_research::verbatim::fetch::urlsplit(url) else {
        return false;
    };
    // the host alone: what follows the last `@`, without its port, or without its brackets
    let info = parts[1]
        .rsplit_once('@')
        .map_or(parts[1].as_str(), |(_, h)| h);
    let host = match info.split_once('[') {
        Some((_, rest)) => rest.split(']').next().unwrap_or_default(),
        None => info.split(':').next().unwrap_or_default(),
    };
    host.contains('.') && !SHELL.is_match(url).unwrap_or(false)
}

// A search, listing, API or raw URL.
#[must_use]
pub fn no_substance(url: &str) -> bool {
    SEARCH.is_match(url).unwrap_or(false) || API.is_match(url).unwrap_or(false)
}

// The access state that a failed fetch shows, one of [`crate::ACCESS`].
#[must_use]
pub fn access_of(got: &Fetched) -> &'static str {
    match got.status {
        Some(401 | 402) => "paywalled",
        Some(403 | 406 | 429 | 451) => "bot-refused",
        Some(404 | 410) => "gone",
        _ => "down",
    }
}

// A hash of a text that is the same however its whitespace is laid out.
#[must_use]
pub fn digest(text: &str) -> String {
    karo_base::sha256::hex(strip(&squeeze(text)).as_bytes())
}

// Writes the not-kept line of each URL that needs no agent, and passes over a page with no saved text. Returns the counts that
// `make uncited DO=rule` prints, which leave out the malformed URLs.
//
// # Errors
// The registry, the cache or the not-kept list.
pub fn rule(root: &Path, urls: &[String]) -> Result<serde_json::Value> {
    let home = consulted::home(root);
    let mut cited = HashSet::new();
    for u in registry_norms(root)? {
        if let Some(t) = text_of(&home, &format!("https://{u}"))?.filter(|t| !t.is_empty()) {
            cited.insert(digest(&t));
        }
    }
    let mut seen: HashMap<String, String> = HashMap::new();
    let mut out = Vec::new();
    let (mut substance, mut duplicate) = (0, 0);
    for u in urls {
        if no_substance(u) {
            out.push(line(
                u,
                &["no-substance".to_owned()],
                "rule",
                "a search, listing, API or raw URL",
                "",
            )?);
            substance += 1;
            continue;
        }
        if !wellformed(u) {
            out.push(line(
                u,
                &["unreadable".to_owned()],
                "rule",
                "a malformed URL no route can fetch (a fragment, or a shell variable)",
                "gone",
            )?);
            continue;
        }
        let Some(t) = text_of(&home, u)?.filter(|t| !strip(t).is_empty()) else {
            continue;
        };
        let d = digest(&t);
        if cited.contains(&d) {
            out.push(line(
                u,
                &["duplicate".to_owned()],
                "rule",
                "the same text as a cited page",
                "",
            )?);
            duplicate += 1;
        } else if let Some(first) = seen.get(&d) {
            out.push(line(
                u,
                &["duplicate".to_owned()],
                "rule",
                &format!("the same text as {first}"),
                "",
            )?);
            duplicate += 1;
        } else {
            seen.insert(d, u.clone());
        }
    }
    not_kept(root, &out)?;
    Ok(json!({"no-substance": substance, "duplicate": duplicate}))
}

// Whether a page has no saved text, or only a shell of one ([`SHELL_CHARS`]).
//
// # Errors
// The cache's read.
pub fn needs_fetch(home: &Path, url: &str) -> Result<bool> {
    Ok(text_of(home, url)?.is_none_or(|t| crate::chars(strip(&t)) < SHELL_CHARS))
}

#[cfg(test)]
mod tests;
