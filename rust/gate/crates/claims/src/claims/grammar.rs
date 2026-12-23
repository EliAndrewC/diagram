// The grammar of a claim, read from the `Research:` section of a docstring or a doc comment: a claim is one line,
// `<label> - <backing>[: <account>]`.

use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use l7r_base::py_text::{collapse, is_space, strip};

use crate::record::units::re;

// The classes that a backing may open with; some also take question files.
pub const CLASSES: [&str; 6] = [
    "GUESS",
    "UNRESEARCHED",
    "CONVENTION",
    "DEVIATION",
    "CANON",
    "NONE",
];

// Printed with a refusal, so that the reader can mend the line from the message alone.
pub const GRAMMAR: &str = "a claim is one line of a `Research:` docstring section: `<label> - <backing>[: <what the code does>]`, the backing being question files (`research/questions/NNNN-<id>.html` or `.drawing.html`, comma-separated), `GUESS [<drawing page>]` (searched, silent; the `.drawing.html` that records the guess), `UNRESEARCHED` (not yet searched: no search and no absence note owed, a backlog item `make research-backlog` lists), `CONVENTION`, `DEVIATION <question file>`, `CANON` (the GM's setting canon or ruling), or `NONE` (no physical decision); a question file may name the item it rests on, `...html#<item id>`, whose tag on the page then holds the claim's class (`GUESS`, `UNRESEARCHED <file>#<id>`, `CONVENTION <file>#<id>`, `DEVIATION`, or a plain pointer for ATTESTED - feature 451 T187); one claim may sit on the header line (`Research: <label> - <backing>`); a constant's claim is a string literal directly after its assignment; a module's claims are inherited by its units that carry none";

// A question file, as a claim names it.
pub static POINTER: LazyLock<Regex> =
    LazyLock::new(|| re(r"research/questions/(\d{4})-([a-z0-9-]+?)(\.drawing)?\.html"));
static POINTER_WHOLE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\A(?:research/questions/(\d{4})-([a-z0-9-]+?)(\.drawing)?\.html)(?:#[a-z0-9][a-z0-9-]*)?\z",
    )
});
// An item anchor after a question file.
static ANCHOR: LazyLock<Regex> = LazyLock::new(|| re(r"(?<=\.html)#[a-z0-9][a-z0-9-]*"));
// The class word of a claim on tagged items. The items' tags hold that class, so it is left out of the claim's fingerprint.
static ITEM_CLASS: LazyLock<Regex> =
    LazyLock::new(|| re(r" - (?:GUESS|UNRESEARCHED|CONVENTION|DEVIATION) "));
// A class word before an anchored question file, in any text (a doc comment's claim lines).
static ITEM_BACKING: LazyLock<Regex> = LazyLock::new(|| {
    re(r" - (?:GUESS|UNRESEARCHED|CONVENTION|DEVIATION) (research/questions/[a-z0-9.-]+\.html#)")
});

// `text` with the class of every claim on a tagged item left out: each class word before an anchored question file, and each anchor. An
// edit that only flips such a class, or names another item, then reads as no edit. A claim on no item keeps its class.
#[must_use]
pub fn label_free(text: &str) -> String {
    let bare = ITEM_BACKING.replace_all(text, " - $1");
    ANCHOR.replace_all(&bare, "").into_owned()
}

// `text` with its item anchors left out and its class words kept: what a claim read before it named its items.
#[must_use]
pub fn anchors_free(text: &str) -> String {
    anchors_dropped(text)
}

// Does `now` differ from `was` only in the classes of claims on tagged items ([`label_free`]), or only in naming the items of claims that
// keep their class word? The second is asked on its own because [`label_free`] drops a class word only before an anchor, and so reads
// `GUESS <page>` becoming `GUESS <page>#id` as an edit. A class changed along with the naming is an edit.
#[must_use]
pub fn same_but_items(was: &str, now: &str) -> bool {
    label_free(was) == label_free(now) || anchors_free(now) == was
}
static SECTION_HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"\AResearch:(.*)\z"));
// This module's patterns, listed so that the command's start can compile them side by side ([`super::warm`]).
pub(super) static WARM: [&LazyLock<Regex>; 6] = [
    &POINTER,
    &POINTER_WHOLE,
    &SECTION_HEAD,
    &ANCHOR,
    &ITEM_CLASS,
    &ITEM_BACKING,
];

// One claim: what is decided, what backs it, and an optional account of what the code does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub label: String,
    // One of [`CLASSES`], or `POINTER`.
    pub backing: String,
    pub pointers: Vec<String>,
    // (question file, item id) of each pointer that names an item; `pointers` holds the file alone.
    pub items: Vec<(String, String)>,
    pub account: String,
    pub line: String,
}

impl Claim {
    // The claim line as it enters a fingerprint: whitespace collapsed, each pointer reduced to its heading id.
    //
    // A claim on tagged items leaves out its anchors and its class word. The tag holds its class, so when a page's item is relabeled and
    // the claim's class is changed to match, no fingerprint moves and no impl-drift is owed.
    pub fn normalized(&self) -> String {
        let line = collapse(&self.line);
        let line = if self.items.is_empty() {
            line
        } else {
            item_class_dropped(&anchors_dropped(&line))
        };
        short_pointers(&line)
    }

    // [`Self::normalized`] with the anchors left out but the class word kept. A claim was stored in this form before it named its
    // items, so one that names them and keeps its class reads as unedited.
    pub fn unanchored(&self) -> String {
        short_pointers(&anchors_free(&collapse(&self.line)))
    }
}

// `short_pointers`, `anchors_dropped` and `item_class_dropped` scan the line by hand for what `POINTER`, `ANCHOR` and `ITEM_CLASS` match,
// because replacing with the patterns took most of the time of [`Claim::normalized`], which runs over thousands of claims. The tests hold
// the scans to the patterns.
const QUESTIONS_AT: &str = "research/questions/";

// Each question file of `line` reduced to its heading id: `POINTER`'s `research/questions/NNNN-<id>[.drawing].html` becomes
// `<id>[.drawing]`. The pattern's `\d` also takes digits outside ASCII, so a line with one is given to the pattern itself.
fn short_pointers(line: &str) -> String {
    let (mut out, mut done, mut from) = (String::with_capacity(line.len()), 0, 0);
    while let Some(k) = line[from..].find(QUESTIONS_AT) {
        let at = from + k;
        let rest = &line.as_bytes()[at + QUESTIONS_AT.len()..];
        let digits = rest
            .iter()
            .take(4)
            .take_while(|b| b.is_ascii_digit())
            .count();
        if digits < 4 && rest.get(digits).is_some_and(|b| !b.is_ascii()) {
            return short_pointers_by_pattern(line);
        }
        from = at + 1;
        if digits < 4 || rest.get(4) != Some(&b'-') {
            continue;
        }
        let slug = rest[5..]
            .iter()
            .take_while(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || **b == b'-')
            .count();
        let tail = &rest[5 + slug..];
        let drawing = tail.starts_with(b".drawing.html");
        if slug == 0 || !(drawing || tail.starts_with(b".html")) {
            continue;
        }
        let id_at = at + QUESTIONS_AT.len() + 5;
        out.push_str(&line[done..at]);
        out.push_str(&line[id_at..id_at + slug]);
        if drawing {
            out.push_str(".drawing");
        }
        done = id_at + slug + if drawing { 13 } else { 5 };
        from = done;
    }
    out.push_str(&line[done..]);
    out
}

// [`short_pointers`] done with `POINTER` itself.
fn short_pointers_by_pattern(line: &str) -> String {
    POINTER
        .replace_all(line, |c: &Captures| {
            format!("{}{}", &c[2], c.get(3).map_or("", |m| m.as_str()))
        })
        .into_owned()
}

// `line` with each item anchor (`ANCHOR`: a `#<id>` just after `.html`) left out.
fn anchors_dropped(line: &str) -> String {
    let b = line.as_bytes();
    let (mut out, mut done, mut from) = (String::with_capacity(line.len()), 0, 0);
    while let Some(k) = line[from..].find(".html#") {
        let hash = from + k + 5;
        from = hash;
        if !b
            .get(hash + 1)
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            continue;
        }
        let id = b[hash + 1..]
            .iter()
            .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || **c == b'-')
            .count();
        out.push_str(&line[done..hash]);
        done = hash + 1 + id;
        from = done;
    }
    out.push_str(&line[done..]);
    out
}

// `line` with its first class word (`ITEM_CLASS`) left out, the ` - ` before it kept.
fn item_class_dropped(line: &str) -> String {
    let mut from = 0;
    while let Some(k) = line[from..].find(" - ") {
        let at = from + k;
        let rest = &line[at + 3..];
        if let Some(word) = ["GUESS ", "UNRESEARCHED ", "CONVENTION ", "DEVIATION "]
            .into_iter()
            .find(|w| rest.starts_with(w))
        {
            return format!("{} - {}", &line[..at], &rest[word.len()..]);
        }
        from = at + 1;
    }
    line.to_owned()
}

// `text` split at the first `sep`: (before, whether it was found, after).
pub fn partition<'a>(text: &'a str, sep: &str) -> (&'a str, bool, &'a str) {
    text.split_once(sep)
        .map_or((text, false, ""), |(a, b)| (a, true, b))
}

fn whole(p: &str) -> Option<bool> {
    POINTER_WHOLE
        .captures(p)
        .ok()
        .flatten()
        .map(|c| c.get(3).is_some())
}

// The claim of one line, or an error that says what is wrong with it.
pub fn parse_claim(line: &str) -> Result<Claim, String> {
    let text = collapse(line);
    let (label, sep, rest) = partition(&text, " - ");
    if !sep || strip(label).is_empty() || strip(rest).is_empty() {
        return Err(format!("`{text}` has no `<label> - <backing>`"));
    }
    let (backing, _, account) = partition(rest, ": ");
    let backing = strip(backing);
    let head = backing.split(' ').next().unwrap_or_default();
    let claim = |backing: &str, parts: Vec<String>| Claim {
        label: strip(label).to_owned(),
        backing: backing.to_owned(),
        items: parts
            .iter()
            .filter_map(|p| p.split_once('#'))
            .map(|(f, i)| (f.to_owned(), i.to_owned()))
            .collect(),
        pointers: parts
            .iter()
            .map(|p| p.split('#').next().unwrap_or_default().to_owned())
            .collect(),
        account: strip(account).to_owned(),
        line: text.clone(),
    };
    if head == "GUESS" && backing != head {
        let parts: Vec<String> = backing["GUESS".len()..]
            .split(',')
            .map(|p| strip(p).to_owned())
            .collect();
        if !parts.iter().all(|p| whole(p) == Some(true)) {
            return Err(format!("`{text}`: `GUESS` names the drawing page that records it (`...drawing.html`), or nothing"));
        }
        return Ok(claim("GUESS", parts));
    }
    // a CONVENTION or UNRESEARCHED claim may name items, whose tags then hold the class
    if (head == "CONVENTION" || head == "UNRESEARCHED") && backing != head {
        let parts: Vec<String> = backing[head.len()..]
            .split(',')
            .map(|p| strip(p).to_owned())
            .collect();
        if !parts.iter().all(|p| whole(p).is_some() && p.contains('#')) {
            return Err(format!("`{text}`: `{head}` takes no pointer, or only items (`...html#<item id>`) whose tags say so"));
        }
        return Ok(claim(head, parts));
    }
    if CLASSES.contains(&head) && head != "DEVIATION" {
        if backing != head {
            return Err(format!("`{text}`: `{head}` takes no pointer"));
        }
        return Ok(claim(head, Vec::new()));
    }
    let (kind, tail) = if head == "DEVIATION" {
        ("DEVIATION", strip(&backing["DEVIATION".len()..]))
    } else {
        ("POINTER", backing)
    };
    let parts: Vec<String> = tail.split(',').map(|p| strip(p).to_owned()).collect();
    if tail.is_empty() || !parts.iter().all(|p| whole(p).is_some()) {
        return Err(format!(
            "`{text}`: the backing `{backing}` is not question files or a class"
        ));
    }
    Ok(claim(kind, parts))
}

// Each tab widened to the next multiple of eight columns, a line break restarting the count.
pub fn expandtabs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut col = 0usize;
    for c in text.chars() {
        match c {
            '\t' => {
                let n = 8 - col % 8;
                out.extend(std::iter::repeat_n(' ', n));
                col += n;
            }
            '\n' | '\r' => {
                out.push(c);
                col = 0;
            }
            _ => {
                out.push(c);
                col += 1;
            }
        }
    }
    out
}

// `text` without its leading whitespace.
pub fn lstrip(text: &str) -> &str {
    text.trim_start_matches(is_space)
}

fn indent_of(line: &str) -> usize {
    line.chars().count() - lstrip(line).chars().count()
}

fn head_of(line: &str) -> Option<String> {
    SECTION_HEAD
        .captures(line)
        .ok()
        .flatten()
        .map(|c| c[1].to_owned())
}

// (header index, end index, flat) of the `Research:` section in docstring lines, or None.
fn section_span(lines: &[&str]) -> Option<(usize, usize, bool)> {
    for (i, raw) in lines.iter().enumerate() {
        let Some(own) = head_of(raw) else {
            continue;
        };
        let flat =
            i == 0 && lines.len() > 1 && !strip(lines[1]).is_empty() && !lines[1].starts_with(' ');
        let mut end = i + 1;
        let carried = !strip(&own).is_empty() && !flat;
        while end < lines.len()
            && !strip(lines[end]).is_empty()
            && (flat || lines[end].starts_with(' ') || (carried && !lines[end].contains(" - ")))
        {
            end += 1;
        }
        return Some((i, end, flat));
    }
    None
}

// The raw claim lines of a docstring's `Research:` section (continuations joined), or None when it has none.
pub fn section_lines(doc: Option<&str>) -> Option<Vec<String>> {
    let doc = doc.filter(|d| !d.is_empty())?;
    let text = expandtabs(doc);
    let lines: Vec<&str> = text.split('\n').collect();
    let (i, end, flat) = section_span(&lines)?;
    let own = head_of(lines[i]).unwrap_or_default();
    let mut out: Vec<String> = if strip(&own).is_empty() {
        Vec::new()
    } else {
        vec![strip(&own).to_owned()]
    };
    let mut base: Option<usize> = None;
    for nxt in &lines[i + 1..end] {
        let indent = indent_of(nxt);
        let joined = |out: &mut Vec<String>| {
            if let Some(last) = out.last_mut() {
                last.push(' ');
                last.push_str(strip(nxt));
            }
        };
        if flat {
            if nxt.contains(" - ") || out.is_empty() {
                out.push(strip(nxt).to_owned());
            } else {
                joined(&mut out);
            }
        } else if !out.is_empty() && !nxt.contains(" - ") {
            joined(&mut out);
        } else if base.is_none_or(|b| indent <= b) {
            base = base.or(Some(indent));
            out.push(strip(nxt).to_owned());
        } else {
            joined(&mut out);
        }
    }
    Some(out)
}

// (claims, errors) of one docstring; an error is a line that does not parse.
pub fn claims_of(doc: Option<&str>) -> (Vec<Claim>, Vec<String>) {
    let lines = section_lines(doc);
    let (mut claims, mut errors) = (Vec::new(), Vec::new());
    for line in lines.iter().flatten() {
        match parse_claim(line) {
            Ok(c) => claims.push(c),
            Err(e) => errors.push(e),
        }
    }
    if lines.as_ref().is_some_and(Vec::is_empty) {
        errors.push("an empty `Research:` section".to_owned());
    }
    (claims, errors)
}

#[cfg(test)]
mod tests;
