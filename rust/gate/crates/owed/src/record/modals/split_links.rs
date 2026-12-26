// A split of a drawing page extends the `Drawing:` line of the pop-ups that need the new page. Where a split's `<a class="moved">` pointer,
// on a drawing page a pop-up's `Drawing:` names, leads to a drawing page the line does not name, and the pop-up's Depiction states what
// that page holds, `make modal-triage` adds the page to the line. The Depiction tab links the pages it rests on
// (`map-data/interactive/modals/depiction.md`), so without this the next `modal-depiction` check would report the new page missing. The
// addition states no fact, so it owes no check: the pop-up's `modal-depiction` answer is carried to the new line (`answers::settle`). The
// `Entry:` line is left alone by a split (`map-data/interactive/modals/references.md`, M14).
//
// A Depiction "states" what a page holds where the two share at least [`LINK_PHRASES`] phrases, each three words in a row of which
// [`LINK_WORDS`] name a thing ([`shared_phrases`]). The page's blocks are read whole but for a pointer back, so one it gained after the
// split counts too. The added entry carries the condition of the listed page it was reached from (`[settlement_form=dispersed]`), or none
// where a page listed with no condition reaches it.

use std::path::Path;

use l7r_check_rounds::checks::pages::read_page;

use super::super::owed::answers;
use super::super::repo::{fail, read_text, Fail};
use super::super::triage::change::{follow, is_pointer_block, shared_phrases};
use super::{depiction_fingerprint, followed, modals_now, parse_tags, Modal, DEPICTION_CHECK, TAG};

#[cfg(test)]
mod tests;

// How many of a shared phrase's three words must name a thing; the triage asks all three of its own phrases (`change::SUBJECT_WORDS`). A
// knob, set with [`LINK_PHRASES`] by measuring every pop-up against the split pages it does not list: at 3, a pop-up whose Depiction does
// state such a page (`hamlet/paddy`, the rice inside a paddy) shares no phrase with it and is missed.
pub const LINK_WORDS: usize = 2;

// How many distinct phrases a Depiction and a split's target must share for the Depiction to state the target. A knob, measured with
// [`LINK_WORDS`]: at 3, only the two pop-ups whose Depictions do state the page pass; at 2, two more pass on phrases that say nothing of
// it ("a scattered farm", "the gap between"), and at 1 four more on a single common phrase ("the field edge").
pub const LINK_PHRASES: usize = 3;

// The `Drawing:` entries a split's pointers owe `m`: each drawing page reached from its `Drawing:` pages that the line does not name
// and whose blocks its Depiction states, in the order the pointers are followed, with the condition of the listed page reaching it.
#[must_use]
pub fn owed_links(root: &Path, m: &Modal) -> Vec<String> {
    let said = m.tag("Depiction");
    if said.is_empty() {
        return Vec::new();
    }
    let listed = m.drawing_files();
    let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap_or_default();
    let entries: Vec<(String, String)> = m
        .tag("Drawing")
        .split(',')
        .map(|e| {
            let e = e.trim();
            let (path, cond) = e.split_once(char::is_whitespace).unwrap_or((e, ""));
            (path.to_owned(), cond.trim().to_owned())
        })
        .collect();
    followed(root, &listed)
        .into_iter()
        .filter(|t| !listed.contains(t) && t.ends_with(".drawing.html"))
        .filter(|t| {
            let html = read(t);
            let blocks: Vec<String> = read_page(&html)
                .blocks
                .into_iter()
                .map(|b| b.words)
                .filter(|w| !is_pointer_block(w, &html))
                .collect();
            shared_phrases(&blocks.join("\n"), said, LINK_WORDS).len() >= LINK_PHRASES
        })
        .map(|t| {
            let conds: Vec<&str> = entries
                .iter()
                .filter(|(p, _)| follow(std::slice::from_ref(p), read, str::to_owned).contains(&t))
                .map(|(_, c)| c.as_str())
                .collect();
            match conds.iter().find(|c| !c.is_empty()) {
                Some(c) if !conds.contains(&"") => format!("{t} {c}"),
                _ => t,
            }
        })
        .collect()
}

// `text`, a modal file, with `added` put at the end of its `Drawing:` tag, or in a `Drawing:` line of their own at its end where it
// has none.
#[must_use]
pub fn with_links(text: &str, added: &[String]) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let Some(at) = lines.iter().position(|l| l.starts_with("Drawing:")) else {
        let sep = if text.is_empty() || text.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        return format!("{text}{sep}Drawing: {}\n", added.join(", "));
    };
    let mut last = at;
    for (i, l) in lines.iter().enumerate().skip(at + 1) {
        if l.trim().is_empty() || TAG.is_match(l.trim_end()).unwrap_or(false) {
            break;
        }
        last = i;
    }
    let line = lines[last];
    let body = line.trim_end();
    format!(
        "{}{body}, {}{}{}",
        lines[..last].concat(),
        added.join(", "),
        &line[body.len()..],
        lines[last + 1..].concat()
    )
}

// Adds each pop-up's owed links to its `Drawing:` line and carries its `modal-depiction` answer in `store` to the line's new fingerprint;
// returns a line for each pop-up it changed or left. A pop-up whose `modal-depiction` is not answered as it stands is left alone and
// named: the edit would turn a triage it is owed into a full check, and the check it is owed reads the pointer and asks for the link
// itself. It runs after the triage's own clears (`run_bundle`), so a pop-up the triage has just cleared counts as answered here.
//
// # Errors
//
// Where a modal or a page cannot be read or written: the error says which and why.
pub fn apply(root: &Path, store: &Path) -> Result<Vec<String>, Fail> {
    let mut said = Vec::new();
    for m in modals_now(root, true)? {
        let links = owed_links(root, &m);
        if links.is_empty() {
            continue;
        }
        let names: Vec<&str> = links
            .iter()
            .map(|l| l.rsplit('/').next().unwrap_or(l))
            .collect();
        let slug = format!("{DEPICTION_CHECK}:{}", m.uid());
        let before = depiction_fingerprint(root, &m)?;
        if !answers::answered(store, &slug, &before, "") {
            said.push(format!(
                "{}: Drawing: lacks {} (a split's target its Depiction states) - left: its {DEPICTION_CHECK} is owed, and adds it as a LINKS fix (D5, 451 T234)",
                m.uid(),
                names.join(", ")
            ));
            continue;
        }
        let path = root.join(&m.origin);
        let fresh = with_links(&read_text(&path)?, &links);
        std::fs::write(&path, &fresh).map_err(fail)?;
        let now = Modal {
            tags: parse_tags(&fresh),
            doc: fresh,
            ..m.clone()
        };
        answers::settle(store, &slug, &before, &depiction_fingerprint(root, &now)?)?;
        said.push(format!(
            "{}: Drawing: gained {} (a split's target its Depiction states; D5, 451 T234)",
            m.uid(),
            names.join(", ")
        ));
    }
    Ok(said)
}
