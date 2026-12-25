// Cross-links between a research page and the drawing page about it. A link is never typed by hand: two pages are paired by their STEM,
// or by the `about:` of a drawing page that has no research page beside it, and the build writes a small link into both headings, so
// that neither page can link to the other without being linked back.

use crate::record::questions::{Page, Record};
use crate::{Error, Result};

pub const TO_RENDERING: &str = "How it's drawn";
pub const TO_RESEARCH: &str = "The history behind it";

// A drawing page and the research page it is about, by file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    pub drawing: String,
    pub research: String,
}

// Every drawing page with the research page it is about, in number order.
#[must_use]
pub fn pairs(record: &Record) -> Vec<Pair> {
    let mut out = Vec::new();
    for q in &record.questions {
        let Some(drawing) = &q.drawing else { continue };
        let about = if q.research.is_some() {
            Some(q)
        } else {
            q.about.as_deref().and_then(|a| record.by_stem(a))
        };
        if let Some(research) = about.and_then(|a| a.research.as_ref()) {
            out.push(Pair {
                drawing: drawing.file.clone(),
                research: research.file.clone(),
            });
        }
    }
    out
}

// The page with a `<span class="xref">` written at the start of its heading, linking each page it is paired with.
//
// # Errors
// A page whose heading is not in its text; none is expected, since [`crate::record::questions::load`] read the heading from that text.
pub fn link(page_html: &str, page: &Page, all_pairs: &[Pair]) -> Result<String> {
    let mut anchors: Vec<String> = all_pairs
        .iter()
        .filter(|p| p.research == page.file)
        .map(|p| format!(r#"<a href="{}">{TO_RENDERING}</a>"#, p.drawing))
        .collect();
    anchors.extend(
        all_pairs
            .iter()
            .filter(|p| p.drawing == page.file)
            .map(|p| format!(r#"<a href="{}">{TO_RESEARCH}</a>"#, p.research)),
    );
    if anchors.is_empty() {
        return Ok(page_html.to_owned());
    }
    // found as text: a pattern of the page's own id would be compiled for each page of each build
    let opened = |level: u8| {
        let tag = format!(r#"<h{level} id="{}">"#, page.heading_id);
        page_html.find(&tag).map(|at| at + tag.len())
    };
    let end = [2, 3]
        .into_iter()
        .filter_map(opened)
        .min()
        .ok_or_else(|| Error::new("AssertionError", page.file.clone()))?;
    Ok(format!(
        r#"{}<span class="xref">{}</span>{}"#,
        &page_html[..end],
        anchors.join(" - "),
        &page_html[end..]
    ))
}

#[cfg(test)]
mod tests;
