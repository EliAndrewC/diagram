// A cited URL as the source archive names it: the one rule for the gate's research tools and for the two guards that look a URL
// up in the archive. A second copy that cleaned a URL differently would look it up under an id the archive never wrote.

use crate::sha256;
use l7r_os::html_text::unescape;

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

#[cfg(test)]
mod tests {
    use super::{clean, trimmed, url_id};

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
