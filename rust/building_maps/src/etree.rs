// A sheet read into a tree as Python's `xml.etree.ElementTree` reads it, over the expat parser: an entity or a character reference in an
// attribute decoded, a single-quoted attribute taken, a namespaced attribute kept apart from the plain one (keyed `{uri}name`), and a
// sheet that is not well formed refused as a `ParseError`. The sheet's tokenizer ([`crate::sheet`]) reads the same text without a tree.
//
// The parser is the `roxmltree` crate. Of 30 forms tried it accepts and refuses as expat does on all but two, and those are followed
// here:
//
// - expat refuses a prefix undeclared (`xmlns:p=""`, which XML 1.0's namespaces forbid), where roxmltree binds the prefix to nothing;
// - under an external DTD (`SYSTEM` or `PUBLIC`, not `standalone="yes"`) expat skips an entity it was never told of in an attribute, so
//   `x="&e;"` is an empty value, where roxmltree refuses it. In text `ElementTree` refuses it too, so that refusal stands.
//
// A refusal has `ElementTree`'s class and the crate's own words, but for the undeclared prefix, which the crate does not refuse.
//
// Research:
//     the plan's XML reading - NONE: a sheet read as an XML tree, deciding nothing about a building

use std::collections::BTreeMap;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_research::pyre::py;
use l7r_gate_research::Error;

// The class of an XML refusal, by its name in Python.
pub const PARSE_ERROR: &str = "xml.etree.ElementTree.ParseError";

static EXTERNAL_DTD: LazyLock<Regex> =
    LazyLock::new(|| py(r"<!DOCTYPE\s+[^\s>\[]+\s+(?:SYSTEM|PUBLIC)\s"));
static STANDALONE: LazyLock<Regex> =
    LazyLock::new(|| py(r#"^﻿?<\?xml[^>]*\sstandalone\s*=\s*["']yes["']"#));

// One element: its tag's local name (`ElementTree` holds `{uri}name`; the URI is kept apart in `ns`), its attributes keyed as
// `ElementTree` keys them, and its child elements in document order (comments, text and processing instructions are not elements).
#[derive(Debug, Default, PartialEq)]
pub struct Element {
    pub tag: String,
    pub attrib: BTreeMap<String, String>,
    pub children: Vec<Element>,
    // Every text node within it, entities decoded, in document order; a comment is no text. The audit's ink bounds read a caption's
    // length by it.
    pub itertext: String,
    // The tag's namespace URI, empty for none. The hand sheet's reader finds a caption's `<tspan>`s by it.
    pub ns: String,
    // The text before its first child element, entities decoded, a comment's two sides joined: a caption's line.
    pub text: String,
}

impl Element {
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&str> {
        self.attrib.get(name).map(String::as_str)
    }

    // This element and every element below it, in document order.
    #[must_use]
    pub fn elements(&self) -> Vec<&Element> {
        let mut out = vec![self];
        for c in &self.children {
            out.extend(c.elements());
        }
        out
    }
}

fn refused(message: impl Into<String>) -> Error {
    Error::new(PARSE_ERROR, message)
}

// The root element of the sheet `text`.
//
// # Errors
// A [`PARSE_ERROR`] for a sheet expat refuses.
pub fn fromstring(text: &str) -> Result<Element, Error> {
    let skips =
        EXTERNAL_DTD.is_match(text).unwrap_or(false) && !STANDALONE.is_match(text).unwrap_or(false);
    let mut owned = text.to_owned();
    let options = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..roxmltree::ParsingOptions::default()
    };
    loop {
        match roxmltree::Document::parse_with_options(&owned, options) {
            Ok(doc) => return element(doc.root_element()),
            Err(roxmltree::Error::UnknownEntityReference(name, pos)) if skips => {
                let at = byte_at(&owned, pos.row, pos.col);
                if !in_attribute(&owned, at) {
                    return Err(refused(
                        roxmltree::Error::UnknownEntityReference(name, pos).to_string(),
                    ));
                }
                // the reference is dropped as expat skips it, and the sheet read again
                owned.replace_range(at..at + name.len() + 2, "");
            }
            Err(e) => return Err(refused(e.to_string())),
        }
    }
}

// The element and what is below it, owned; an undeclared prefix (`xmlns:p=""`) refused as expat refuses it.
fn element(node: roxmltree::Node<'_, '_>) -> Result<Element, Error> {
    if node
        .namespaces()
        .any(|ns| ns.name().is_some() && ns.uri().is_empty())
    {
        return Err(refused("must not undeclare prefix"));
    }
    let attrib = node
        .attributes()
        .map(|a| {
            let key = a
                .namespace()
                .map_or_else(|| a.name().to_owned(), |ns| format!("{{{ns}}}{}", a.name()));
            (key, a.value().to_owned())
        })
        .collect();
    let children = node
        .children()
        .filter(roxmltree::Node::is_element)
        .map(element)
        .collect::<Result<_, _>>()?;
    let itertext = node
        .descendants()
        .filter(roxmltree::Node::is_text)
        .filter_map(|t| t.text())
        .collect();
    let text = node
        .children()
        .take_while(|c| !c.is_element())
        .filter(roxmltree::Node::is_text)
        .filter_map(|t| t.text())
        .collect();
    Ok(Element {
        tag: node.tag_name().name().to_owned(),
        attrib,
        children,
        itertext,
        ns: node.tag_name().namespace().unwrap_or_default().to_owned(),
        text,
    })
}

// The byte offset of roxmltree's 1-based row and column (a column counts characters).
fn byte_at(text: &str, row: u32, col: u32) -> usize {
    let mut start = 0;
    for _ in 1..row {
        start += text[start..].find('\n').map_or(0, |i| i + 1);
    }
    let skip = usize::try_from(col.saturating_sub(1)).unwrap_or(usize::MAX);
    text[start..]
        .char_indices()
        .nth(skip)
        .map_or(text.len(), |(i, _)| start + i)
}

// Whether byte `at` lies inside a quoted attribute value of a start tag: the sheet is read forward from its start - comments,
// character data, processing instructions and the document type skipped whole - since roxmltree parsed it well formed up to `at`.
fn in_attribute(text: &str, at: usize) -> bool {
    let b = text.as_bytes();
    let mut i = 0;
    let skip_to = |from: usize, end: &str| {
        text[from..]
            .find(end)
            .map_or(b.len(), |j| from + j + end.len())
    };
    while i < at {
        if b[i] != b'<' {
            i += 1;
        } else if text[i..].starts_with("<!--") {
            i = skip_to(i, "-->");
        } else if text[i..].starts_with("<![CDATA[") {
            i = skip_to(i, "]]>");
        } else if text[i..].starts_with("<?") {
            i = skip_to(i, "?>");
        } else if text[i..].starts_with("<!") {
            i = past_markup(b, i);
        } else {
            let (end, inside) = start_tag(b, i, at);
            if inside {
                return true;
            }
            i = end;
        }
    }
    false
}

// Past a declaration's closing `>`: quoted strings and an internal subset in `[...]` read through.
fn past_markup(b: &[u8], mut i: usize) -> usize {
    let (mut quote, mut depth) = (None, 0_usize);
    while i < b.len() {
        match (quote, b[i]) {
            (Some(q), c) if c == q => quote = None,
            (None, c @ (b'"' | b'\'')) => quote = Some(c),
            (None, b'[') => depth += 1,
            (None, b']') => depth = depth.saturating_sub(1),
            (None, b'>') if depth == 0 => return i + 1,
            _ => {}
        }
        i += 1;
    }
    i
}

// A tag from `i`: where it ends, and whether `at` lies inside one of its quoted values.
fn start_tag(b: &[u8], mut i: usize, at: usize) -> (usize, bool) {
    let mut quote = None;
    while i < b.len() {
        match (quote, b[i]) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) if i == at => return (i, true),
            (None, c @ (b'"' | b'\'')) => quote = Some(c),
            (None, b'>') => return (i + 1, false),
            _ => {}
        }
        i += 1;
    }
    (i, false)
}

#[cfg(test)]
mod tests;
