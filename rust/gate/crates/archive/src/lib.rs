// The source archive: a copy of every source the record cites, kept in a private repository, `EliAndrewC/diagram-research`.
//
// It is a hedge against a website going offline, failing to be maintained or changing its URLs in a redesign. So every cited web page
// and PDF is copied, also from a site that seems at no risk, and a web page is copied whole, with its images and styles and not only
// its HTML. The repository is private because much of what it holds is copyrighted.
//
// A capture is one directory, `<id[:2]>/<id>/<UTC time>/`, where the id is made from the URL. The first two hex digits of the id are a
// level of their own so that no directory grows past a few hundred entries: GitHub lists only the first 1,000 of one. It holds:
//
// - `served.<ext>`: the bytes the site served, unaltered; for a page cited in a library's viewer, the picture of that page ([`viewer`]).
// - `page.mhtml`: a web page as Chromium rendered it, whole in one file that any Chromium browser opens offline.
// - `text.txt`: the readable text.
// - `page-cache-text.txt`: the text the page cache held, where nothing better could be had.
// - `capture.json`: the URL cited and the URL fetched, the time, the status, the type, the SHA-256, the registry keys and notes that
//   cite it, and the revision of a `MediaWiki` page.
//
// A file larger than [`capture::PART`] bytes is written in parts.
//
// The browser (`rust/browser/`) is run as a program ([`client`]) and is no dependency of this crate, so that building the gate never
// compiles it.
//
// The modules: [`fetch`] is one fetch, [`capture`] one capture, [`viewer`] that of a page a viewer shows, [`store`] the working
// copy, [`manifest`] the rows and the archiving of one URL, [`backfill`] many URLs in lanes, [`ops`] the housekeeping and the lookups,
// [`cli`] `karo-gate record archive ...`.

use std::fmt;

pub mod backfill;
pub mod capture;
pub mod cli;
pub mod client;
pub mod fetch;
pub mod manifest;
pub mod ops;
pub mod store;
pub mod viewer;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
pub(crate) mod testkit;
// the tests' world, for the other crates whose tests drive the archive
#[cfg(all(not(test), feature = "testkit"))]
pub mod testkit;

// A refusal. Its kind is named as Python names its exceptions (`OSError`, `KeyError`), and is printed before the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub kind: &'static str,
    pub message: String,
}

impl Error {
    #[must_use]
    pub fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)
    }
}

impl From<l7r_gate_research::Error> for Error {
    fn from(e: l7r_gate_research::Error) -> Self {
        Self::new(e.kind, e.message)
    }
}

impl From<karo_maps_record::blocked::Fault> for Error {
    fn from(f: karo_maps_record::blocked::Fault) -> Self {
        Self::new(f.kind, f.message)
    }
}

// Compiles a pattern written in the source, with no backtracking limit. A page whose `<script>` never closes makes a lazy pattern scan to
// the page's end, which takes more than the million steps `fancy_regex` allows by default; at that limit `replace_all` panics and
// other searches return an error.
#[must_use]
pub(crate) fn re(pattern: &str) -> fancy_regex::Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

pub type Result<T> = std::result::Result<T, Error>;

pub use karo_gate_core::Reply;

#[cfg(test)]
mod tests;
