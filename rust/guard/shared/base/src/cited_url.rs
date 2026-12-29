// A cited URL as the source archive names it: the one rule for the gate's research tools and for the two guards that look a URL
// up in the archive. A second copy that cleaned a URL differently would look it up under an id the archive never wrote.

use std::path::{Path, PathBuf};

use crate::sha256;
use karo_os::html_text::unescape;

// `url` less the punctuation a sentence leaves after it: a trailing `.`, `,`, `;` or `:`, and a closing parenthesis only where
// the URL did not open one, since `(https://.../Edo)` wraps a URL and `町屋_(商家)` is part of one.
#[must_use]
pub fn trimmed(url: &str) -> &str {
    let mut url = url;
    loop {
        let excess = url.ends_with(')') && url.matches(')').count() > url.matches('(').count();
        if !(excess || url.ends_with(['.', ',', ';', ':'])) {
            return url;
        }
        url = &url[..url.len() - 1];
    }
}

// A URL as it is cited: entity-unescaped (the record is HTML - `&amp;` in a query is `&`), its fragment dropped, and [`trimmed`].
#[must_use]
pub fn clean(url: &str) -> String {
    let whole = unescape(url);
    trimmed(whole.split('#').next().unwrap_or("")).to_owned()
}

// A cited URL's manifest id: the first 12 hex of the SHA-256 of the URL as cited ([`clean`]).
#[must_use]
pub fn url_id(url: &str) -> String {
    sha256::hex(clean(url).as_bytes())[..12].to_owned()
}

// The files of a capture that hold its page's words: the text read from what the site served, and the text the page cache held. Where
// the site gave no page, or one the browser could not render, the second may stand alone, or hold what the first lacks.
const TEXTS: [&str; 2] = ["text.txt", "page-cache-text.txt"];

// The text files a capture's directory holds, those that are empty left out.
#[must_use]
pub fn held_texts(capture: &Path) -> Vec<PathBuf> {
    TEXTS
        .iter()
        .map(|name| capture.join(name))
        .filter(|at| std::fs::metadata(at).is_ok_and(|m| m.len() > 0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{clean, held_texts, trimmed, url_id};

    // Catches a capture whose words stand in the page cache's file being read as holding none, alone or beside a `text.txt`.
    #[test]
    fn a_captures_words_are_in_either_file() {
        let d = karo_os::tempdir::TempDir::new("base-held-texts");
        let (served, cache) = (d.join("text.txt"), d.join("page-cache-text.txt"));
        assert!(held_texts(&d).is_empty());
        std::fs::write(&cache, "the page").unwrap();
        assert_eq!(held_texts(&d), [cache.clone()]);
        std::fs::write(&served, "").unwrap();
        assert_eq!(held_texts(&d), [cache.clone()]);
        std::fs::write(&served, "no results").unwrap();
        assert_eq!(held_texts(&d), [served, cache]);
    }

    // The expected answers are those of the Python code that wrote the archive's first ids.
    #[test]
    fn a_url_is_cleaned_as_the_archive_cleans_it() {
        assert_eq!(trimmed("https://e.org/a_(b))."), "https://e.org/a_(b)");
        assert_eq!(trimmed("https://e.org/x);:,"), "https://e.org/x");
        assert_eq!(
            clean("https://e.org/?a=1&amp;b=2#frag."),
            "https://e.org/?a=1&b=2"
        );
        assert_eq!(clean("https://e.org/&eacute;."), "https://e.org/\u{e9}");
        assert_eq!(url_id("https://example.org/"), "8198d1bac40a");
    }
}
