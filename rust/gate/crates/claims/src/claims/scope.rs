// Every unit in scope at a tree: every Rust unit the claims walk reads, then the procedure sections, in the order the form problems
// print in.

use std::path::Path;

use super::units::{all_rust_units, doc_units, procedure_text, Pair, PROCEDURES};
use crate::record::repo::Fail;

// Every unit in scope at `skill` with its module's errors, its paths relative to `skill`; `reads` puts in each Rust unit's core the
// crate constants it reads ([`all_rust_units`]).
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn all_units(skill: &Path, reads: bool) -> Result<Vec<Pair>, Fail> {
    let mut out = all_rust_units(skill, "", reads)?;
    out.extend(procedure_units(skill, &|_| true)?);
    Ok(out)
}

// The units of each procedure document that `of` answers for.
pub(super) fn procedure_units(skill: &Path, of: &dyn Fn(&str) -> bool) -> Result<Vec<Pair>, Fail> {
    let mut out = Vec::new();
    for (doc, tops) in PROCEDURES.into_iter().filter(|(doc, _)| of(doc)) {
        // a document may be split into a head and parts, and is read whole from them
        let Some(text) = procedure_text(skill, doc)? else {
            continue;
        };
        out.extend(
            doc_units(&text, doc, tops)
                .into_iter()
                .map(|u| (u, Vec::new())),
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
