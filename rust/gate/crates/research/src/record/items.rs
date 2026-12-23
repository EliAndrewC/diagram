// An item's label as data: whether a finding of a page is attested or a guess is said once, and what reads it follows mechanically, with no
// review. The finding carries a TAG, an empty token inside its block, that names the item and its label:
//
// `<span class="item" data-item="<id>" data-label="<ATTESTED|GUESS|UNRESEARCHED|CONVENTION|DEVIATION>" data-guess="<the Guesses bullet>"></span>`
//
// What reads the label reads it from here: a pop-up's Guesses bullet `{NNNN#<id>}` is filled from the tag at build
// (`l7r_gate_registry::items`), and an engine claim naming `research/questions/NNNN-<slug>.drawing.html#<id>` is held to it
// (`l7r_gate_claims`, `item_labels`). So a relabel is one edit on the page.
//
// The token sits INSIDE the block, never as an attribute of its `<li>`: the style prepass (`style.rs`) and the triage's findings
// (`owed::record::triage::change`) match a bare `<li>\s*<strong>`, and would silently pass over one with an attribute. It is EMPTY, so it
// adds no word to the block (`pages::words` drops markup), and tagging a page changes nothing a page check reads.
//
// `data-guess` is the bullet a pop-up shows while the item is a `GUESS` or `UNRESEARCHED` ([`GUESSED`]). It is owed only once a pop-up
// refers to the item: the registry refuses a reference to such an item whose tag has none. The block's own prose must carry the label word
// the tag names, or for `ATTESTED` neither `GUESS` nor `UNRESEARCHED` ([`faults`]), so the page never says one label and its tag another.

use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::html_text::unescape;
use l7r_check_rounds::checks::pages::words;

use crate::re;

// The labels a tag takes. Four are the claim grammar's classes for a decision: `GUESS` (searched and silent), `UNRESEARCHED` (not yet
// searched), `CONVENTION` and `DEVIATION`. `ATTESTED` is what the research found to be historically accurate; a claim in the code says that
// by pointing at the page alone. An untagged item is UNKNOWN, never attested.
pub const LABELS: [&str; 5] = [
    "ATTESTED",
    "GUESS",
    "UNRESEARCHED",
    "CONVENTION",
    "DEVIATION",
];

// The labels a pop-up shows on its Guesses tab, never as a fact: to the map's reader both are our own best guess, whether a search was
// silent or none has run.
pub const GUESSED: [&str; 2] = ["GUESS", "UNRESEARCHED"];

// A comment inside the token is read as part of it and adds no word: were it not, no reader would see an item so tagged. The comment,
// `<!--` to its first `-->`, is spelled without a lookahead, so that the whole pattern runs in the linear engine, which skips to each
// `<span`; the backtracking engine would step through every byte of every page.
static TAG: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"<span class="item"((?:\s+data-[a-z]+="[^"]*")*)\s*>(?:\s*<!--(?:[^-]|-[^-]|--+[^->])*--+>)*\s*</span>"#,
    )
});
// How every tag opens.
const TOKEN: &str = r#"<span class="item""#;
static ATTR: LazyLock<Regex> = LazyLock::new(|| re(r#"data-([a-z]+)="([^"]*)""#));
static OPEN: LazyLock<Regex> = LazyLock::new(|| re(r"<(?:li|p)\b[^>]*>"));
static CLOSE: LazyLock<Regex> = LazyLock::new(|| re(r"</(?:li|p)>"));
static ID: LazyLock<Regex> = LazyLock::new(|| re(r"^[a-z0-9][a-z0-9-]*\z"));
static CONVENTION_WORD: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bconvention"));
static DEVIATION_WORD: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bdeviation"));

// One tagged item: its id, label and Guesses bullet, and the words of the block it sits in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub label: String,
    pub guess: String,
    pub block: String,
}

fn attr(attrs: &str, name: &str) -> String {
    ATTR.captures_iter(attrs)
        .map_while(Result::ok)
        .find(|c| &c[1] == name)
        .map_or_else(String::new, |c| unescape(&c[2]))
}

// Every `<li>` and `<p>` opening of a page, `(start, end)` in page order. They are read once a page: to search for each item's own from the
// page's top would make a page's cost grow with the square of its blocks.
fn openings(html: &str) -> Vec<(usize, usize)> {
    OPEN.find_iter(html)
        .map_while(Result::ok)
        .map(|m| (m.start(), m.end()))
        .collect()
}

// The words of the `<li>` or `<p>` that holds the byte at `at`: from the last of the page's `openings` closed by then, else its top.
fn block_at(html: &str, openings: &[(usize, usize)], at: usize) -> String {
    let before = openings.partition_point(|(_, end)| *end <= at);
    let start = before.checked_sub(1).map_or(0, |i| openings[i].0);
    let end = CLOSE
        .find_from_pos(html, at)
        .ok()
        .flatten()
        .map_or(html.len(), |m| m.end());
    words(&html[start..end])
}

// Every tagged item of a page, in page order.
#[must_use]
pub fn items(html: &str) -> Vec<Item> {
    if !html.contains(TOKEN) {
        return Vec::new();
    }
    let openings = openings(html);
    TAG.captures_iter(html)
        .map_while(Result::ok)
        .map(|c| {
            let attrs = c.get(1).map_or("", |m| m.as_str());
            Item {
                id: attr(attrs, "item"),
                label: attr(attrs, "label"),
                guess: attr(attrs, "guess"),
                block: block_at(html, &openings, c.get(0).map_or(0, |m| m.start())),
            }
        })
        .collect()
}

// The words of every `<li>` or `<p>` block of a page, as [`Item::block`] reads its own. They tell whether a tagged item's block stood on an
// earlier page word for word: a tag added to standing words owes no pop-up, new or reworded words do.
#[must_use]
pub fn blocks(html: &str) -> std::collections::HashSet<String> {
    let openings = openings(html);
    openings
        .iter()
        .map(|(_, end)| block_at(html, &openings, *end))
        .collect()
}

// The page with every well-formed tag taken out: what a pop-up's fingerprint reads of a page, so that tagging an item moves no pop-up that
// cites the page. A tag's `data-guess` is read where a pop-up shows it, by reference (`owed`'s `modals::refs`); a malformed tag is left in,
// so it stays visible.
#[must_use]
pub fn strip(html: &str) -> String {
    TAG.replace_all(html, "").into_owned()
}

// Whether the block's own words carry the label its tag names.
fn says(item: &Item) -> bool {
    let guess = item.block.contains("GUESS");
    let unresearched = item.block.contains("UNRESEARCHED");
    let found = |w: &Regex| w.is_match(&item.block).unwrap_or(false);
    match item.label.as_str() {
        "GUESS" => guess,
        "UNRESEARCHED" => unresearched,
        // a block may hold a guess beside a convention or a deviation, each with its own tag, so the label's own word is what is asked for
        "CONVENTION" => found(&CONVENTION_WORD),
        "DEVIATION" => found(&DEVIATION_WORD),
        _ => !guess && !unresearched,
    }
}

// What is wrong with a page's tags, each fault with its fix; `name` is the page's file name.
#[must_use]
pub fn faults(name: &str, html: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let read = items(html);
    let opened = html.matches(TOKEN).count();
    if opened > read.len() {
        out.push(format!(
            "{name}: {} item tag(s) the tag reader cannot read, so no reader sees the item - write each as `<span class=\"item\" data-item=\"<id>\" data-label=\"<LABEL>\" data-guess=\"...\"></span>`, nothing inside but a comment",
            opened - read.len()
        ));
    }
    for it in read {
        let who = format!("{name}: item `{}`", it.id);
        if !ID.is_match(&it.id).unwrap_or(false) {
            out.push(format!(
                "{who} - data-item must be a lowercase slug (`a-z`, `0-9`, `-`)"
            ));
        } else if !seen.insert(it.id.clone()) {
            out.push(format!(
                "{who} - tagged twice: an item id is unique on its page"
            ));
        }
        if !LABELS.contains(&it.label.as_str()) {
            out.push(format!(
                "{who} - data-label `{}` is not one of {}",
                it.label,
                LABELS.join(", ")
            ));
            continue;
        }
        // a `GUESS` or `UNRESEARCHED` tag with no `data-guess` is no fault here: the bullet is owed from the item's first reference, and
        // the registry refuses that reference
        if !says(&it) {
            out.push(format!(
                "{who} - its tag says {} but its block's words do not: write the label in the block (GUESS as `a GUESS`, UNRESEARCHED by that word, a convention or a deviation by name, an ATTESTED block with neither), or retag it - the two are one label"
            , it.label));
        }
    }
    out
}

#[cfg(test)]
mod tests;
