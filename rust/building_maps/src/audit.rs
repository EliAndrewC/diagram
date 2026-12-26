// The audit of a building map's sheet: its checks, their registry and the printed report. A check is a function of [`checks`] (the wall's
// in [`checks::walls`]), [`labels`], [`shared`], [`program_rules`], [`roads`], [`palette`], [`marks_drawn`], [`sun`], [`armory`] or
// [`mapmatch`]. A new check is registered in [`registry`], with the red fixture under `tests/fixtures/` that proves it fires and the fix
// its failure names. [`report`] prints what `make pack-audit` shows.
//
// The modules are layered: the checks may use one another, the registry uses all of them, and the report uses the registry. So a check can
// be read without the registry or the report.
//
// The pool sweep (`crate::pool_sweep`) puts every pool sheet through its tier's checks, and holds every check to firing on its red
// fixtures.
//
// Research:
//     the building-map audit - NONE: the package's modules gathered, deciding nothing about a building

use std::cell::OnceCell;
use std::collections::BTreeMap;

use l7r_gate_research::Error;

use crate::tagged::Mark;

pub mod armory;
pub mod checks;
pub mod labels;
pub mod mapmatch;
pub mod marks_drawn;
pub mod onmap;
pub mod palette;
pub mod program_rules;
pub mod registry;
pub mod report;
pub mod roads;
pub mod shared;
pub mod sun;

// A sheet's source text, with its tagged marks and its element kinds read the first time a check asks for them. Many checks ask, and a
// reading depends on the text alone, so one reading serves them all, and so does one refusal.
pub struct Sheet<'a> {
    pub text: &'a str,
    marks: OnceCell<Result<Vec<Mark>, Error>>,
    kinds: OnceCell<Result<BTreeMap<i64, String>, Error>>,
}

impl<'a> Sheet<'a> {
    #[must_use]
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            marks: OnceCell::new(),
            kinds: OnceCell::new(),
        }
    }

    // The sheet's tagged marks.
    //
    // # Errors
    // The reader's refusal.
    pub fn marks(&self) -> Result<&[Mark], Error> {
        self.marks
            .get_or_init(|| crate::tagged::marks(self.text))
            .as_deref()
            .map_err(Clone::clone)
    }

    // The kind of each element that has or inherits one, keyed by the code-point offset (not the byte offset) of its opening tag.
    //
    // # Errors
    // The reader's refusal.
    pub fn kinds(&self) -> Result<&BTreeMap<i64, String>, Error> {
        self.kinds
            .get_or_init(|| crate::sheet::element_kinds(self.text))
            .as_ref()
            .map_err(Clone::clone)
    }
}

#[cfg(test)]
mod tests {
    use super::Sheet;

    #[test]
    fn a_sheet_is_read_once_and_a_refusal_kept() {
        let s = Sheet::new(r#"<svg><rect x="1" y="1" width="2" height="2" data-kind="k"/></svg>"#);
        assert_eq!(s.marks().unwrap().len(), 1);
        assert_eq!(s.kinds().unwrap().len(), 1);
        let bad = Sheet::new(r#"<svg><g transform="translate(1.2.3)"><rect/></g></svg>"#);
        assert_eq!(bad.marks().unwrap_err().kind, "ValueError");
        assert_eq!(bad.marks().unwrap_err().kind, "ValueError");
        assert!(Sheet::new("<svg>").kinds().is_err());
    }
}
