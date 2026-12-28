// A new labeled item on a drawing page owes the pop-ups that read the page a look at their Guesses tab. A moved `Drawing:` page alone owes
// only `modal-depiction`, which judges the Depiction tab; but a figure the map draws as a guess belongs on the Guesses tab
// (`map-data/interactive/modals.md`, M11), which `modal-form` judges. Without this, a new guess on a drawing page would reach no check of
// that tab.
//
// An item owes where its tag is new on the page, or its label changed, to one of [`LABELS`], in a block whose words did not stand on the
// page before. A tag added to standing words owes nothing, while a relabel rewrites its block, whose prose carries the label word
// (`items::faults`). It owes `modal-form` of each About-form pop-up whose `Drawing:` names the page, unless the pop-up's Guesses tab
// references the item (`{NNNN#<id>}`), a bullet the registry fills from the tag by itself.
//
// The occasion opens "a page its ", so the unit goes to `make modal-triage` first, as every unit owed by a moved page does, and the
// triage reads the pop-up's drawing pages for it.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use l7r_gate_research::record::items::{blocks, items, Item};

use super::super::delta::Delta;
use super::super::repo::read_universal;
use super::super::units::digest;
use super::{followed, refs, Modal};

// The labels a new or relabeled item owes on: those `modal-form` judges. A GUESS or UNRESEARCHED item is a bullet on the Guesses tab and a
// DEVIATION is told in About (`map-data/interactive/modals.md`, M11 and M13). A CONVENTION is the Depiction tab's, which that check leaves
// to `modal-depiction`, owed by the page's move itself; an ATTESTED item is no guess.
pub const LABELS: [&str; 3] = ["GUESS", "UNRESEARCHED", "DEVIATION"];

// The label `modal-depiction` judges: its unit is owed by the page's move, and the triage is what such an item has to get through.
pub const CONVENTION: &str = "CONVENTION";

// The items each drawing page gained since the base: a tag new on it, or a label changed, to one of [`LABELS`] or [`CONVENTION`].
pub type Gained = BTreeMap<String, Vec<Item>>;

// The items each of `pages` gained against `base` (read through `delta`); none where there is no base.
//
// # Errors
//
// Where a page cannot be read: the error says which and why.
pub fn gained(delta: &mut Delta, base: &str, pages: &[String]) -> Result<Gained, String> {
    let mut out = Gained::new();
    if base.is_empty() || pages.is_empty() {
        return Ok(out);
    }
    let root = delta.root().to_path_buf();
    let before = delta.texts(base, pages);
    for (page, old) in pages.iter().zip(before) {
        let was: HashMap<String, String> =
            items(&old).into_iter().map(|i| (i.id, i.label)).collect();
        let standing = blocks(&old);
        let text = read_universal(&root.join(page))?.unwrap_or_default();
        let new: Vec<Item> = items(&text)
            .into_iter()
            .filter(|i| {
                (LABELS.contains(&i.label.as_str()) || i.label == CONVENTION)
                    && was.get(&i.id) != Some(&i.label)
                    && !standing.contains(&i.block)
            })
            .collect();
        if !new.is_empty() {
            out.insert(page.clone(), new);
        }
    }
    Ok(out)
}

// Every page a pop-up of `modals` names in its `Drawing:`, split pointers followed, sorted, each once.
#[must_use]
pub fn drawing_pages(root: &Path, modals: &[Modal]) -> Vec<String> {
    let mut all: Vec<String> = modals
        .iter()
        .flat_map(|m| followed(root, &m.drawing_files()))
        .collect();
    all.sort();
    all.dedup();
    all
}

// The items of `gained` on the pages `m`'s `Drawing:` names that its Guesses tab does not reference, each with its page, in page order.
#[must_use]
// PROCESS: MODAL_ENTRY_DRIFT_CHECKED.new_label_owes_form
pub fn owed_items(root: &Path, m: &Modal, gained: &Gained) -> Vec<(String, Item)> {
    let referenced = refs::references(m.tag("Guesses"));
    on_its_pages(root, m, gained, |number, i| {
        LABELS.contains(&i.label.as_str())
            && !referenced.contains(&(number.to_owned(), i.id.clone()))
    })
}

// The items of `gained` on the pages `m`'s `Drawing:` names that `keep` takes, each with its page, in page order.
fn on_its_pages(
    root: &Path,
    m: &Modal,
    gained: &Gained,
    keep: impl Fn(&str, &Item) -> bool,
) -> Vec<(String, Item)> {
    followed(root, &m.drawing_files())
        .into_iter()
        .flat_map(|page| {
            let number = super::stem(&page).chars().take(4).collect::<String>();
            gained
                .get(&page)
                .into_iter()
                .flatten()
                .filter(|i| keep(&number, i))
                .map(|i| (page.clone(), i.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

// The occasion: "a page its Drawing: names gained a labeled item (<page>#<id> <LABEL>, ...)".
#[must_use]
pub fn occasion(owed: &[(String, Item)]) -> String {
    let named: Vec<String> = owed
        .iter()
        .map(|(page, i)| {
            format!(
                "{}#{} {}",
                super::name_list(std::slice::from_ref(page)),
                i.id,
                i.label
            )
        })
        .collect();
    format!(
        "a page its Drawing: names gained a labeled item ({})",
        named.join(", ")
    )
}

// The form unit's fingerprint while such items are owed, made of the form fingerprint and the items, so that an answer covers these items
// and a later item owes again. With none it is the form fingerprint itself.
#[must_use]
pub fn fingerprint(fp_form: &str, owed: &[(String, Item)]) -> String {
    if owed.is_empty() {
        return fp_form.to_owned();
    }
    let mut parts = vec![fp_form.to_owned()];
    parts.extend(
        owed.iter()
            .map(|(page, i)| format!("{page}#{} {}", i.id, i.label)),
    );
    digest(&parts.iter().map(String::as_str).collect::<Vec<_>>())
}

// [`owed_items`] for one pop-up against `base`, read afresh: what its form bundle shows and what the triage weighs for it.
//
// # Errors
//
// Where a page cannot be read: the error says which and why.
pub fn of_modal(root: &Path, base: &str, m: &Modal) -> Result<Vec<(String, Item)>, String> {
    Ok(owed_items(root, m, &read_for(root, base, m)?))
}

// The [`CONVENTION`] items new on the pages `m`'s `Drawing:` names: what the triage weighs for its depiction unit.
//
// # Errors
//
// Where a page cannot be read: the error says which and why.
pub fn conventions_of_modal(
    root: &Path,
    base: &str,
    m: &Modal,
) -> Result<Vec<(String, Item)>, String> {
    let gained = read_for(root, base, m)?;
    Ok(on_its_pages(root, m, &gained, |_, i| i.label == CONVENTION))
}

// What `m`'s drawing pages gained against `base`, read afresh.
fn read_for(root: &Path, base: &str, m: &Modal) -> Result<Gained, String> {
    let pages = followed(root, &m.drawing_files());
    gained(&mut Delta::new(root), base, &pages)
}

#[cfg(test)]
mod tests;
