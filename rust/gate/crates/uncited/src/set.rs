// The pages still to judge. The set is computed and never stored, so that a run after more research holds only the pages read since.
//
// It is every URL of the sources ledger and the page cache that has no archive manifest row, and every manifest row that nothing
// cites. Left out are a URL that a registry entry carries (cited under another spelling, or an uncited entry already written), one
// that the ledger marks as cited, one with a verdict, one on a blocked domain, and the GM's own notes.

use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_maps_record::consulted::{self, norm};
use karo_text::pyjson::{py_str, truthy};

use crate::lists::{field, get, read, urls_of};
use crate::{key_of, name_of, py, read_text, registry_files, Result, KEPT, NOT_KEPT};

// The GM's own campaign notes are canon and never a source, so no page of theirs enters the set.
static CANON: LazyLock<Regex> =
    LazyLock::new(|| py(r"(?i)^github\.com/eliandrewc/|^raw\.githubusercontent\.com/eliandrewc/"));
static KOTOBANK: LazyLock<Regex> = LazyLock::new(|| py(r"^kotobank\.jp/word/[^/]*-(\d+)$"));
static OPENALEX: LazyLock<Regex> = LazyLock::new(|| py(r"^api\.openalex\.org/works/doi:(.+)$"));
static GITHUB_RAW: LazyLock<Regex> =
    LazyLock::new(|| py(r"^raw\.githubusercontent\.com/([^/]+)/([^/]+)/([^/]+)/"));
// Chinese Wikipedia and Wikisource serve one page under a path for each variant of the script.
static ZH_VARIANT: LazyLock<Regex> = LazyLock::new(|| {
    py(r"^zh\.(wikipedia|wikisource)\.org/(?:zh-(?:hans|hant|cn|tw|hk|sg|mo)|wiki)/")
});
// Hosts that serve one file under two names: the first name is read as the second.
const HOST_ALIASES: [(&str, &str); 2] = [
    ("mdpi-res.com/", "res.mdpi.com/"),
    ("online.bunka.go.jp/", "bunka.nii.ac.jp/"),
];

// The URLs with a verdict, kept or not.
//
// # Errors
// A list that will not read, or a line with no URL.
pub fn judged(root: &Path) -> Result<HashSet<String>> {
    let mut out = urls_of(&read(root, NOT_KEPT)?)?;
    out.extend(urls_of(&read(root, KEPT)?)?);
    Ok(out)
}

// Every URL any registry entry carries, cited or uncited, normalized.
//
// # Errors
// An entry that will not read.
pub fn registry_norms(root: &Path) -> Result<HashSet<String>> {
    let mut out = HashSet::new();
    for f in registry_files(root) {
        out.extend(
            l7r_gate_archive::ops::urls_in(&read_text(&f)?)
                .iter()
                .map(|u| norm(u)),
        );
    }
    Ok(out)
}

// The manifest rows that nothing cites, neither a key nor a footnote: pages archived before anyone had judged them.
//
// # Errors
// A row that will not read.
pub fn prehold(root: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for p in l7r_gate_archive::manifest::row_files(root) {
        let r = l7r_gate_archive::manifest::load_row(&p)?;
        if !get(&r, "keys")?.is_some_and(truthy) && !get(&r, "notes")?.is_some_and(truthy) {
            out.push(field(&r, "url")?);
        }
    }
    Ok(out)
}

// The URLs that the ledger marks `cited:<key>` where the registry still has an entry for the key: pages cited under another spelling
// of their URL, which no entry carries. A mark whose key has no entry is not a citation, and its page is judged like any other.
//
// # Errors
// The ledger that will not read, a row that is no mapping or has no URL.
pub fn cited_marks(root: &Path) -> Result<HashSet<String>> {
    let keys: HashSet<String> = registry_files(root)
        .iter()
        .filter_map(|f| key_of(&name_of(f)).map(str::to_owned))
        .collect();
    let mut out = HashSet::new();
    for r in consulted::read(&consulted::home(root))? {
        let outcome = get(&r, "outcome")?.map(py_str).unwrap_or_default();
        if let Some(key) = outcome.strip_prefix("cited:") {
            if keys.contains(crate::strip(key)) {
                out.insert(field(&r, "url")?);
            }
        }
    }
    Ok(out)
}

// One key for one work: the known spellings of a page's normalized URL made one, so that a page served under several of them is
// judged and written up once.
#[must_use]
pub fn work(n: &str) -> String {
    let n = ZH_VARIANT.replace(n, "zh.${1}.org/wiki/");
    // a file's raw URL is read as the URL of its page
    let n = GITHUB_RAW.replace(&n, "github.com/${1}/${2}/blob/${3}/");
    // Kotobank serves an entry by its number, whatever word is in front of it
    let n = KOTOBANK.replace(&n, "kotobank.jp/word/${1}");
    // OpenAlex's record of a DOI is read as the work the DOI names
    let n = OPENALEX.replace(&n, "doi.org/${1}").into_owned();
    for (alias, host) in HOST_ALIASES {
        if let Some(rest) = n.strip_prefix(alias) {
            return format!("{host}{rest}");
        }
    }
    n
}

// Whether a normalized URL is one of the GM's own notes.
#[must_use]
pub fn canon(n: &str) -> bool {
    CANON.is_match(n).unwrap_or(false)
}

// The set, sorted: each work once, under the first spelling of its URL that was met.
//
// # Errors
// A list, the registry, the ledger, the cache or the blocked list that will not read.
pub fn uncited_set(root: &Path) -> Result<Vec<String>> {
    let mut skip_from = judged(root)?;
    skip_from.extend(registry_norms(root)?);
    skip_from.extend(cited_marks(root)?);
    let skip: HashSet<String> = skip_from.iter().map(|n| work(n)).collect();
    let rules = l7r_gate_research::record::blocked::domains(&crate::record_dir(root))?;
    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut all = l7r_gate_archive::ops::consulted_urls(root)?;
    all.extend(prehold(root)?);
    for u in all {
        let n = work(&norm(&u));
        if !skip.contains(&n)
            && karo_maps_record::blocked::blocked(&u, &rules).is_none()
            && !canon(&n)
            && seen.insert(n)
        {
            out.push(u);
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests;
