// The research record: a module for each kind of file or markup it holds, and those that build the site from them.

pub mod absence;
pub mod archive;
pub mod blocked;
pub mod confusables;
pub mod contents;
pub mod fragments;
pub mod items;
pub mod money;
pub mod notes;
pub mod originals;
pub mod passages;
pub mod questions;
pub mod rules;
pub mod site;
pub mod site_links;
pub mod site_notes;
pub mod site_pages;
pub mod source_tags;
pub mod split;
pub mod store;
pub mod xref;

// The page as a reader opens it: front, the sections in order with their entries, tail. They are joined byte for byte and nothing is
// reformatted, so the record's bytes stay what a session wrote.
#[must_use]
pub fn assemble(page: &split::Page) -> String {
    let mut out = page.front.clone();
    for section in &page.sections {
        out.push_str(&section.text);
        for entry in &section.entries {
            out.push_str(&entry.text);
        }
    }
    out.push_str(&page.tail);
    out
}
