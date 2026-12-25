// The rules of the research doctrine that the site's build enforces by refusing a record that breaks them (its rows 2, 3, 8, 10, 12, 13,
// 16, 17, 19, 45, 46 and 57, in `docs/guidance/research/research-doctrine/part-2.md` and `part-3.md`): a note of no form, a citation
// quoting nothing, a foreign quotation left unmarked, a settled note without its two dated passes, a key bare or linked to the wrong kind
// of target, a registry entry with no URL or READ date, a canon entry not linking the GM's notes on GitHub, a session note shown, a
// Sources roster and an intro of the wrong shape. Each refusal names its place and what to write instead; [`site`] gathers them with its
// own, so one run names them all.
//
// [`site`]: crate::record::site

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::citations::{footnote_form, is_settled};
use crate::sources::{link_target, not_read, Entry};
use crate::{drop_all, re};
use l7r_base::html_text::unescape;

static COMMENT: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<!--.*?-->"));
static TAG: LazyLock<Regex> = LazyLock::new(|| re(r"<[^>]+>"));
// An original, as the notes' reader restores it: `<span class="orig">` around it, or a bare `original: 「...」`.
static ORIGINAL: LazyLock<Regex> = LazyLock::new(|| {
    re("(?s)<span class=\"orig\">.*?</span>|original:\\s*\u{300c}[^\u{300d}]*\u{300d}")
});
static QUOTE: LazyLock<Regex> = LazyLock::new(|| re("\u{300c}([^\u{300c}\u{300d}]*)\u{300d}"));
static CJK: LazyLock<Regex> = LazyLock::new(|| re(r"[\p{Han}\p{Hiragana}\p{Katakana}\p{Hangul}]"));
static KEY_LINK: LazyLock<Regex> =
    LazyLock::new(|| re(r#"<a href="([^"]*)"><code>([a-z0-9][a-z0-9-]*)</code></a>"#));
static CODE: LazyLock<Regex> = LazyLock::new(|| re(r"<code>([a-z0-9][a-z0-9-]*)</code>"));
static SEARCHED: LazyLock<Regex> = LazyLock::new(|| re(r"searched (\d{4}-\d{2}-\d{2})"));
static URL: LazyLock<Regex> = LazyLock::new(|| re(r"https?://|URL: none"));
// The date an entry's page was read: `READ <date>`, or an uncited work's `WRITTEN <date> from the page as saved`.
static READ: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:READ|WRITTEN)[^\n]{0,40}?\d{4}-\d{2}-\d{2}"));
// Where a canon entry's sections are linked (row 16): the GM's notes on GitHub.
pub const CANON_HOME: &str = "https://github.com/EliAndrewC/l7r/blob/master/setting/";
const INTRO: &str = r#"<p class="intro">"#;

// What the registry says of the keys a note may cite.
pub struct Keys<'a> {
    pub canon: &'a BTreeSet<String>,
    pub entries: &'a BTreeMap<String, Entry>,
}

// PROCESS: CITATION_QUOTES_ITS_SOURCE.form_refused_at_build
// A note's refusals, `place` naming it (`<page> note <key>`).
#[must_use]
pub fn note_refusals(place: &str, body: &str, keys: &Keys) -> Vec<String> {
    let form = footnote_form(body, keys.canon).unwrap_or_else(|| {
        "it is no citation (a key linked to its page), absence note (`no publicly readable source<!-- searched <date>: ... -->`) or grounds note (`no source is owed: <reason>`)".to_owned()
    });
    let shown = drop_all(&COMMENT, body);
    let mut out = Vec::new();
    if !["citation", "absence", "grounds"].contains(&form.as_str()) {
        out.push(format!("{place}: {form} (doctrine rows 8, 10, 13)"));
    }
    if form == "citation" {
        out.extend(quoted_refusal(place, &shown));
    }
    out.extend(foreign_refusal(place, &shown));
    out.extend(settled_refusal(place, body, &form));
    out.extend(key_refusals(place, &shown, keys));
    out
}

// Row 2: a citation quotes the passage it rests on, in 「」 or in quotation marks.
fn quoted_refusal(place: &str, shown: &str) -> Option<String> {
    let text = drop_all(&TAG, shown);
    let quotes = ['\u{300c}', '"', '\u{201c}'];
    (!text.contains(quotes)).then(|| {
        format!("{place}: a citation that quotes nothing - quote the passage it rests on, verbatim, in 「」 (doctrine row 2)")
    })
}

// Row 3: a quotation mostly in Chinese, Japanese or Korean script stands in English, marked `(translated; original: 「...」)`.
fn foreign_refusal(place: &str, shown: &str) -> Option<String> {
    if shown.contains("(translated") {
        return None;
    }
    let english = drop_all(&ORIGINAL, shown);
    QUOTE
        .captures_iter(&english)
        .map_while(Result::ok)
        .find(|q| {
            let foreign = q[1].chars().filter(|c| is_cjk(*c)).count();
            foreign * 2 > q[1].chars().filter(|c| c.is_alphabetic()).count()
        })
        .map(|q| {
            let head: String = q[1].chars().take(20).collect();
            format!("{place}: 「{head}」 is quoted in its own language - quote it in English, marked `(translated; original: 「...」)` (doctrine row 3)")
        })
}

fn is_cjk(c: char) -> bool {
    let mut buf = [0u8; 4];
    CJK.is_match(c.encode_utf8(&mut buf)).unwrap_or(false)
}

// Row 12: only an absence note is settled, and only after two passes on different dates.
fn settled_refusal(place: &str, body: &str, form: &str) -> Option<String> {
    if !is_settled(body) {
        return None;
    }
    if form != "absence" {
        return Some(format!("{place}: `settled` on a note that is not an absence note - only a search is settled (doctrine row 12)"));
    }
    let dates: BTreeSet<String> = SEARCHED
        .captures_iter(body)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    (dates.len() < 2).then(|| {
        format!("{place}: settled after {} dated search(es) - settling takes two passes on different dates, each `searched <date>` (doctrine row 12)", dates.len())
    })
}

// Row 17: every key a note names is a link, to the page read or, for a work not read, to its registry entry.
fn key_refusals(place: &str, shown: &str, keys: &Keys) -> Vec<String> {
    let mut out = Vec::new();
    for c in KEY_LINK.captures_iter(shown).map_while(Result::ok) {
        let (target, key) = (unescape(&c[1]), &c[2]);
        let Some(entry) = keys.entries.get(key) else {
            continue;
        };
        let want = link_target(key, &entry.line, "../");
        let registry = want.contains("SOURCES.html#");
        if registry != target.contains("SOURCES.html#") || (registry && target != want) {
            out.push(format!("{place}: `{key}` links to {target} - link it to {want} (doctrine row 17: a work read links its page, one not read its registry entry)"));
        }
    }
    let unlinked = drop_all(&KEY_LINK, shown);
    for c in CODE.captures_iter(&unlinked).map_while(Result::ok) {
        let key = &c[1];
        if let Some(entry) = keys.entries.get(key) {
            let want = link_target(key, &entry.line, "../");
            out.push(format!("{place}: `{key}` is bare - write it `<a href=\"{want}\"><code>{key}</code></a>` (doctrine row 17)"));
        }
    }
    out
}

// PROCESS: CITATION_QUOTES_ITS_SOURCE.form_refused_at_build
// A registry entry's refusals (rows 16 and 19).
#[must_use]
pub fn entry_refusals(key: &str, entry: &Entry, canon: &BTreeSet<String>) -> Vec<String> {
    let place = format!("the registry entry `{key}`");
    let mut out = Vec::new();
    if !URL.is_match(&entry.line).unwrap_or(false) {
        out.push(format!("{place}: its citation line holds no URL - write the URL it was read at, or `URL: none - <why>` (doctrine row 19)"));
    }
    let dated = READ.is_match(&entry.line).unwrap_or(false);
    if !dated && !not_read(&entry.line) {
        out.push(format!("{place}: its citation line holds no READ date - add `<!-- READ <YYYY-MM-DD> -->`, the day its page was read (doctrine row 19)"));
    }
    if canon.contains(key) && !entry.line.contains(CANON_HOME) {
        out.push(format!("{place}: a canon entry links the GM's notes on GitHub, each section quoted followed by its heading's URL under {CANON_HOME} (doctrine row 16)"));
    }
    out
}

// PROCESS: RECORD_PAGE_WRITTEN_FOR_READER.shape_refused_at_build
// A question fragment's refusals (rows 45, 46 and 57), `place` its file.
#[must_use]
pub fn fragment_refusals(place: &str, fragment: &str) -> Vec<String> {
    let shown = drop_all(&COMMENT, fragment);
    let mut out = Vec::new();
    for word in ["Grounds:", "Evidence:"] {
        if shown.contains(word) {
            out.push(format!("{place}: `{word}` is shown - a session note is an HTML comment, `<!-- {word} ... -->` (doctrine row 45)"));
        }
    }
    if shown.contains("<strong>Sources:</strong>") {
        out.push(format!("{place}: a `Sources:` roster - a section's sources are the keys its footnotes cite; delete it (doctrine row 57)"));
    }
    out.extend(intro_refusals(place, &shown));
    out
}

// Row 46: one intro, the question's first paragraph, citing nothing.
fn intro_refusals(place: &str, shown: &str) -> Vec<String> {
    let mut out = Vec::new();
    if shown.contains(r#"class="intro""#) && !shown.contains(INTRO) {
        out.push(format!(
            "{place}: an intro is written `{INTRO}`, on a paragraph (doctrine row 46)"
        ));
    }
    let Some(at) = shown.find(INTRO) else {
        return out;
    };
    if shown.matches(r#"class="intro""#).count() > 1 {
        out.push(format!(
            "{place}: more than one intro - a question opens with one (doctrine row 46)"
        ));
    }
    if shown[..at].contains("<p") {
        out.push(format!("{place}: the intro is not the question's first paragraph - move it to open the question (doctrine row 46)"));
    }
    let rest = &shown[at..];
    let end = rest.find("</p>").unwrap_or(rest.len());
    if rest[..end].contains(r#"class="fn""#) {
        out.push(format!("{place}: the intro cites a note - an intro cites nothing; move the claim and its note to the findings (doctrine row 46)"));
    }
    out
}

#[cfg(test)]
mod tests;
