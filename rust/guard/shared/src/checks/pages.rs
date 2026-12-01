//! The words a check reads of a subject (from `record_units.read_page` and `hm_checks.subject_blocks`): a question's pages and a pop-up's paragraphs, what the first-look and reversal tests compare.

use std::borrow::Cow;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::html_text::unescape;
use crate::py_text;

fn re(pattern: &str) -> Regex {
    crate::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// GUARD_EDIT_OK: 462 T566 - the research page reader scanned by hand, the same blocks and words, no guard weakened
// THE PAGE IS READ BY HAND (462 T566): the patterns `(?s)<!--.*?-->`, `<sup class="fn" data-note="([^"]+)"></sup>`, `(?i)<br[\s]*/?>`,
// `<[^>]+>`, `[\s]+` (Python's whitespace) and the block openers `<(p|li|blockquote|td|dd)\b([^>]*)>` are each a scan below matching
// what the pattern matched; the patterns stay in the tests as the oracle. The openers' Unicode `\b` kept the regex engine off its DFA on
// a page holding any non-ASCII character, about 110k instructions a block: the reader was 499M of the claims walk's 2,593M
// (`claims triage-owed`, 124 pages, observed 2026-11-29, method: callgrind).
static HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<h[23][^>]*>(.*?)</h[23]>"));
static INTRO: LazyLock<Regex> = LazyLock::new(|| re(r#"\bclass="intro""#));
/// A word character to the regex crate's Unicode `\b`, asked of a character past ASCII.
static WORD: LazyLock<Regex> = LazyLock::new(|| re(r"\A\w"));
const BLOCK_TAGS: [&str; 5] = ["p", "li", "blockquote", "td", "dd"];
const MARK_OPEN: &str = "<sup class=\"fn\" data-note=\"";
const MARK_CLOSE: &str = "\"></sup>";

/// A match `at` found in the text it was given: its start, its end and what replaces it.
type Found = Option<(usize, usize, String)>;

/// `text` with each match `at` finds replaced, left to right: `at(rest)` is the first match in `rest`, `None` past the last.
fn replace_each(text: &str, at: impl Fn(&str) -> Found) -> Cow<'_, str> {
    let (mut out, mut rest) = (String::new(), text);
    while let Some((s, e, with)) = at(rest) {
        out.push_str(&rest[..s]);
        out.push_str(&with);
        rest = &rest[e..];
    }
    if rest.len() == text.len() {
        return Cow::Borrowed(text);
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// The first `(?s)<!--.*?-->`.
fn comment_at(rest: &str) -> Found {
    let s = rest.find("<!--")?;
    let e = rest[s + 4..].find("-->")? + s + 7;
    Some((s, e, String::new()))
}

/// The first `<sup class="fn" data-note="([^"]+)"></sup>`: its start, its end and its key.
fn mark_span(rest: &str) -> Option<(usize, usize, &str)> {
    let mut from = 0;
    loop {
        let s = rest[from..].find(MARK_OPEN)? + from;
        let key_at = s + MARK_OPEN.len();
        let key = rest[key_at..].split('"').next().unwrap_or_default();
        if !key.is_empty() && rest[key_at + key.len()..].starts_with(MARK_CLOSE) {
            return Some((s, key_at + key.len() + MARK_CLOSE.len(), key));
        }
        from = s + 1;
    }
}

/// The note mark that opens `rest`, if one does: its end and its key.
fn mark_here(rest: &str) -> Option<(usize, &str)> {
    let after = rest.strip_prefix(MARK_OPEN)?;
    let key = after.split('"').next().unwrap_or_default();
    (!key.is_empty() && after[key.len()..].starts_with(MARK_CLOSE))
        .then(|| (MARK_OPEN.len() + key.len() + MARK_CLOSE.len(), key))
}

/// The first note mark, as ` [^key]`.
fn mark_at(rest: &str) -> Found {
    mark_span(rest).map(|(s, e, key)| (s, e, format!(" [^{key}]")))
}

/// The note keys `inner` carries, in order, once each.
fn marks_of(inner: &str) -> Vec<String> {
    let (mut marks, mut rest) = (Vec::<String>::new(), inner);
    while let Some((_, e, key)) = mark_span(rest) {
        if !marks.iter().any(|k| k == key) {
            marks.push(key.to_owned());
        }
        rest = &rest[e..];
    }
    marks
}

/// The end of the `(?i)<br[\s]*/?>` (Python's whitespace) that opens `rest`, if one does.
fn break_end(rest: &str) -> Option<usize> {
    if !rest.get(1..3).is_some_and(|b| b.eq_ignore_ascii_case("br")) {
        return None;
    }
    let tail = rest[3..].trim_start_matches(py_text::is_space);
    let tail = tail.strip_prefix('/').unwrap_or(tail);
    tail.starts_with('>').then(|| rest.len() - tail.len() + 1)
}

/// The first `(?i)<br[\s]*/?>` (Python's whitespace), as a space.
fn break_at(rest: &str) -> Found {
    let mut from = 0;
    loop {
        let s = rest[from..].find('<')? + from;
        if let Some(e) = break_end(&rest[s..]) {
            return Some((s, s + e, " ".to_owned()));
        }
        from = s + 1;
    }
}

/// The note marks, breaks and tags of a comment-free `text` replaced in ONE scan, as the passes [`mark_at`], [`break_at`] and
/// [`tag_at`] replace them one after another; `None` where the scan cannot tell it would read the same - a tag holding a `<` before
/// its `>` (a mark or a break the earlier passes replace may lie inside it) or a mark whose key holds a `<` (the later passes read the
/// key) - and the passes must run. The three passes and the comments' were 35M of the 63M of `words` in `claims triage-owed` (472 T09,
/// callgrind 2026-12-01).
fn markup_gone(text: &str) -> Option<Cow<'_, str>> {
    let (mut out, mut done, mut from) = (String::new(), 0, 0);
    while let Some(i) = text[from..].find('<') {
        let s = from + i;
        let rest = &text[s..];
        let (end, key, space) = if let Some((e, key)) = mark_here(rest) {
            if key.contains('<') {
                return None;
            }
            (e, Some(key), false)
        } else if let Some(e) = break_end(rest) {
            (e, None, true)
        } else {
            // `<[^>]+>`; past a `<` with no `>` after it nothing more matches, and `<>` is no tag
            let Some(gt) = rest[1..].find('>') else {
                break;
            };
            if gt == 0 {
                from = s + 1;
                continue;
            }
            if rest[1..=gt].contains('<') {
                return None;
            }
            (gt + 2, None, false)
        };
        out.push_str(&text[done..s]);
        if let Some(k) = key {
            out.push_str(" [^");
            out.push_str(k);
            out.push(']');
        } else if space {
            out.push(' ');
        }
        done = s + end;
        from = done;
    }
    if done == 0 {
        return Some(Cow::Borrowed(text));
    }
    out.push_str(&text[done..]);
    Some(Cow::Owned(out))
}

/// The first `<[^>]+>`; with no `>` past a `<`, no later `<` matches either.
fn tag_at(rest: &str) -> Found {
    let mut from = 0;
    loop {
        let s = rest[from..].find('<')? + from;
        let e = rest[s + 1..].find('>')? + s + 1;
        if e > s + 1 {
            return Some((s, e + 1, String::new()));
        }
        from = s + 1;
    }
}

/// The block tag `body` opens at `s` (a `<`), as `<(?:p|li|blockquote|td|dd)\b` reads it: the name, then no word character.
fn opener(body: &str, s: usize) -> Option<&'static str> {
    let after = &body[s + 1..];
    BLOCK_TAGS.into_iter().find(|t| {
        after
            .strip_prefix(t)
            .is_some_and(|r| match r.chars().next() {
                None => true,
                Some(c) if c.is_ascii() => !(c.is_ascii_alphanumeric() || c == '_'),
                Some(_) => !WORD.is_match(r).unwrap_or(false),
            })
    })
}

/// Where the first block opener at or past `pos` starts, and its tag.
fn next_opener(body: &str, pos: usize) -> Option<(usize, &'static str)> {
    let mut from = pos;
    loop {
        let s = body[from..].find('<')? + from;
        if let Some(tag) = opener(body, s) {
            return Some((s, tag));
        }
        from = s + 1;
    }
}

/// (tag, attributes, inner text) of every block of `body`, as `_BLOCK.finditer` reads them. `record_units`' `_BLOCK` is
/// `<(p|li|blockquote|td|dd)\b([^>]*)>(.*?)(?:</\1>|(?=<(?:p|li|blockquote|td|dd)\b)|\Z)`: a block runs to its own closing tag or to the
/// next opening tag, whichever comes first, else to the end. An opener with no `>` after it opens nothing, and nor can a later one.
fn blocks_of(body: &str) -> Vec<(&str, &str, &str)> {
    let (mut out, mut pos) = (Vec::new(), 0);
    while let Some((s, tag)) = next_opener(body, pos) {
        let attrs_at = s + 1 + tag.len();
        let Some(gt) = body[attrs_at..].find('>') else {
            break;
        };
        let (attrs, start) = (&body[attrs_at..attrs_at + gt], attrs_at + gt + 1);
        let closing = format!("</{tag}>");
        let close = body[start..].find(&closing).map(|i| start + i);
        let next = next_opener(body, start).map(|n| n.0);
        let (end, resume) = match (close, next) {
            (Some(c), Some(n)) if c < n => (c, c + closing.len()),
            (Some(c), None) => (c, c + closing.len()),
            (_, Some(n)) => (n, n),
            (None, None) => (body.len(), body.len()),
        };
        out.push((tag, attrs, &body[start..end]));
        pos = resume;
    }
    out
}

/// One block of a question page as its reader meets it (`record_units.Block`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Block {
    /// The block's words.
    pub words: String,
    /// The note keys it carries, in order, once each.
    pub marks: Vec<String>,
    /// Whether it is the question's intro.
    pub intro: bool,
}

/// A question page: its heading and every block in order (`record_units.Page`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Page {
    /// The heading's words, or "".
    pub heading: String,
    /// The blocks, in order.
    pub blocks: Vec<Block>,
}

impl Page {
    /// The intro's words, or "".
    #[must_use]
    pub fn intro(&self) -> &str {
        self.blocks
            .iter()
            .find(|b| b.intro)
            .map_or("", |b| b.words.as_str())
    }
}

/// A fragment's words: comments and markup gone, entities decoded, whitespace collapsed, each note mark a `[^key]` (`record_units.words`).
#[must_use]
pub fn words(text: &str) -> String {
    let t = replace_each(text, comment_at);
    if let Some(t) = markup_gone(&t) {
        return py_text::collapse(&unescape(&t));
    }
    let t = replace_each(&t, mark_at);
    let t = replace_each(&t, break_at);
    let t = replace_each(&t, tag_at);
    py_text::collapse(&unescape(&t))
}

/// A question page as its reader meets it: the heading, then every block in order, the intro flagged (`record_units.read_page`).
#[must_use]
pub fn read_page(text: &str) -> Page {
    let body = replace_each(text, comment_at);
    let heading = HEADING
        .captures(&body)
        .ok()
        .flatten()
        .map_or_else(String::new, |c| words(c.get(1).map_or("", |g| g.as_str())));
    let blocks = blocks_of(&body)
        .into_iter()
        .filter_map(|(tag, attrs, inner)| {
            let w = words(inner);
            if w.is_empty() {
                return None;
            }
            let marks = marks_of(inner);
            let intro = tag == "p" && INTRO.is_match(attrs).unwrap_or(false);
            Some(Block {
                words: w,
                marks,
                intro,
            })
        })
        .collect();
    Page { heading, blocks }
}

/// A question page's block words, in order (`record_units.read_page`'s blocks).
fn page_blocks(text: &str) -> Vec<String> {
    read_page(text)
        .blocks
        .into_iter()
        .map(|b| b.words)
        .collect()
}

#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "a glob of the record's lowercase file names"
)]
fn question_pages(root: &Path, number: &str) -> Vec<String> {
    let dir = root.join("research/questions");
    let prefix = format!("{number}-");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(&prefix) && n.ends_with(".html"))
        .collect();
    names.sort();
    names
        .into_iter()
        .filter(|n| !n.ends_with(".notes.html"))
        .collect()
}

/// The subject's blocks as its checks read them: a question's pages, a pop-up's paragraphs (`hm_checks.subject_blocks`).
#[must_use]
pub fn subject_blocks(root: &Path, subject: &str) -> Vec<String> {
    if let Some(number) = subject.strip_prefix("q:") {
        let mut out = Vec::new();
        for name in question_pages(root, number) {
            if let Ok(text) = std::fs::read_to_string(root.join("research/questions").join(name)) {
                out.extend(page_blocks(&text));
            }
        }
        return out;
    }
    let file = root
        .join("l7r/diagram/interactive/assets/modals")
        .join(format!("{}.md", subject.get(6..).unwrap_or("")));
    std::fs::read_to_string(file).map_or_else(
        |_| Vec::new(),
        |text| {
            text.split("\n\n")
                .filter(|p| !p.trim().is_empty())
                .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
                .collect()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::{read_page, subject_blocks, words};
    use crate::checks::testkit::dir;

    #[test]
    fn a_page_reads_its_heading_marks_and_intro() {
        let page = read_page(
            "<h2 id=\"a\">The <b>head</b></h2><p class=\"intro\">Why.</p>\
             <p>Claim.<sup class=\"fn\" data-note=\"k\"></sup><sup class=\"fn\" data-note=\"k\"></sup>\
             <sup class=\"fn\" data-note=\"m\"></sup><li>unclosed<!-- no --></li><p></p>",
        );
        assert_eq!(page.heading, "The head");
        assert_eq!(page.intro(), "Why.");
        assert_eq!(page.blocks[1].marks, ["k", "m"]);
        assert_eq!(page.blocks[1].words, "Claim. [^k] [^k] [^m]");
        assert_eq!(page.blocks[2].words, "unclosed");
        assert_eq!(page.blocks.len(), 3);
        assert_eq!(read_page("no heading").intro(), "");
        assert_eq!(words("a\x1fb <br/> c"), "a b c");
        assert_eq!(
            read_page("<p>an unclosed end").blocks[0].words,
            "an unclosed end"
        );
    }

    #[test]
    fn a_question_reads_as_its_blocks_and_a_popup_as_its_paragraphs() {
        let d = dir("pages");
        let q = d.join("research/questions");
        std::fs::create_dir_all(&q).unwrap();
        std::fs::write(q.join("0105-baths.html"), "<!-- gone --><h2>head</h2><p class=\"intro\">One sentence.<sup class=\"fn\" data-note=\"k\"></sup> Two &amp; three.</p>\n<li>item<br/>two</li><p>unclosed<p>next</p><td></td>").unwrap();
        std::fs::write(
            q.join("0105-baths.notes.html"),
            "<p>notes are not read here</p>",
        )
        .unwrap();
        std::fs::write(q.join("0106-other.html"), "<p>other</p>").unwrap();
        assert_eq!(
            subject_blocks(&d, "q:0105"),
            [
                "One sentence. [^k] Two & three.",
                "item two",
                "unclosed",
                "next"
            ]
        );
        let m = d.join("l7r/diagram/interactive/assets/modals/sheet");
        std::fs::create_dir_all(&m).unwrap();
        std::fs::write(
            m.join("bath.md"),
            "first  line\ncontinued\n\n\nsecond\n\n   \n",
        )
        .unwrap();
        assert_eq!(
            subject_blocks(&d, "modal:sheet/bath"),
            ["first line continued", "second"]
        );
        assert!(subject_blocks(&d, "modal:sheet/none").is_empty());
        assert!(subject_blocks(&d, "q:9999").is_empty());
        assert!(subject_blocks(&d, "x").is_empty());
    }

    /// The patterns the scans replaced (462 T566), read as before: the oracle each scan is held to.
    mod oracle {
        use std::sync::LazyLock;

        use fancy_regex::{Captures, Regex};

        use crate::html_text::unescape;
        use crate::py_text::{self, SPACE_CLASS};

        fn re(p: &str) -> Regex {
            crate::regex::build(p).unwrap()
        }
        static COMMENT: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<!--.*?-->"));
        static MARK: LazyLock<Regex> =
            LazyLock::new(|| re(r#"<sup class="fn" data-note="([^"]+)"></sup>"#));
        static TAG: LazyLock<Regex> = LazyLock::new(|| re(r"<[^>]+>"));
        static BREAK: LazyLock<Regex> =
            LazyLock::new(|| re(&format!(r"(?i)<br[{SPACE_CLASS}]*/?>")));
        static SPACE: LazyLock<Regex> = LazyLock::new(|| re(&format!("[{SPACE_CLASS}]+")));
        static OPEN: LazyLock<Regex> = LazyLock::new(|| re(r"<(p|li|blockquote|td|dd)\b([^>]*)>"));
        static OPEN_ANY: LazyLock<Regex> = LazyLock::new(|| re(r"<(?:p|li|blockquote|td|dd)\b"));

        pub fn words(text: &str) -> String {
            let t = COMMENT.replace_all(text, "");
            let t = MARK.replace_all(&t, |c: &Captures| format!(" [^{}]", &c[1]));
            let t = BREAK.replace_all(&t, " ");
            let t = TAG.replace_all(&t, "");
            py_text::strip(&SPACE.replace_all(&unescape(&t), " ")).to_owned()
        }

        /// (tag, attributes, words, marks) of every block, by the old scan.
        pub fn blocks(text: &str) -> Vec<(String, String, String, Vec<String>)> {
            let body = COMMENT.replace_all(text, "");
            let (mut out, mut pos) = (Vec::new(), 0);
            while let Some(m) = OPEN.captures_from_pos(&body, pos).unwrap() {
                let (tag, attrs) = (&m[1], &m[2]);
                let start = m.get(0).unwrap().end();
                let closing = format!("</{tag}>");
                let close = body[start..].find(&closing).map(|i| start + i);
                let next = OPEN_ANY
                    .find_from_pos(&body, start)
                    .unwrap()
                    .map(|n| n.start());
                let (end, resume) = match (close, next) {
                    (Some(c), Some(n)) if c < n => (c, c + closing.len()),
                    (Some(c), None) => (c, c + closing.len()),
                    (_, Some(n)) => (n, n),
                    (None, None) => (body.len(), body.len()),
                };
                let inner = &body[start..end];
                let mut marks: Vec<String> = Vec::new();
                for c in MARK.captures_iter(inner).map_while(Result::ok) {
                    if !marks.iter().any(|k| k == &c[1]) {
                        marks.push(c[1].to_owned());
                    }
                }
                out.push((tag.to_owned(), attrs.to_owned(), words(inner), marks));
                pos = resume;
            }
            out
        }
    }

    /// Each scan reads what its pattern read (462 T566): over the record's 1,705 pages the reader's blocks were the same when it landed.
    #[test]
    fn the_scans_read_what_the_patterns_read() {
        let cases = [
            "<!-- a --><p>one<!-- unclosed <p>two",
            "<p>a<!---->b<!--->c-->d</p>",
            "<p>x<sup class=\"fn\" data-note=\"k\"></sup><sup class=\"fn\" data-note=\"\"></sup><sup class=\"fn\" data-note=\"k\"></sup>\
             <sup class=\"fn\" data-note=\"q\"> <sup class=\"fn\" data-note=\"open",
            "<li>a<BR />b<bR\t\x1f>c<br/ >d<brx>e<br",
            "<td>a<>b<c<d>e<f",
            "<pre>no</pre><p\u{e9}>no<p\u{2192}>yes<p_>no<p",
            "<blockquote class=x>q</blockquote><dd>d<td>t</td><li>l</p>",
            "<p class=\"intro\">i</p><p>no close at all",
            "plain\u{3000}text\u{a0} &amp; more",
            // the one scan's ground (472 T09): a tag holding a mark or a break, a key holding markup, `<>` and a stray `>`
            "<p>a<b <sup class=\"fn\" data-note=\"k\"></sup> x>c</p>",
            "<li>a<i <br> b>c<br>d",
            "<p>x<sup class=\"fn\" data-note=\"a<br>b<i>\"></sup>y",
            "<p>x<sup class=\"fn\" data-note=\"a>b&amp;\"></sup>y<>z> <BR\t/>w",
            "a<>b<br>c<sup class=\"fn\" data-note=\"\">d<sup class=\"fn\" data-note=\"k\">e",
        ];
        for case in cases {
            let body = super::replace_each(case, super::comment_at);
            let got: Vec<(String, String, String, Vec<String>)> = super::blocks_of(&body)
                .into_iter()
                .map(|(t, a, i)| (t.to_owned(), a.to_owned(), words(i), super::marks_of(i)))
                .collect();
            assert_eq!(got, oracle::blocks(case), "{case}");
            assert_eq!(words(case), oracle::words(case), "{case}");
        }
        // the one scan hands back to the passes where a tag holds a `<` or a key does, and reads the rest itself
        assert!(super::markup_gone("a<b <br> x>c").is_none());
        assert!(super::markup_gone("<sup class=\"fn\" data-note=\"a<b\"></sup>").is_none());
        assert_eq!(super::markup_gone("plain").unwrap(), "plain");
        assert_eq!(
            super::markup_gone("a<b>c<br/>d<sup class=\"fn\" data-note=\"k\"></sup>").unwrap(),
            "ac d [^k]"
        );
    }
}
