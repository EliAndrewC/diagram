// The ties of a whole tree ([`crate::ties`]), as `make split-count` prints them: a row a kind, or one kind's own lines.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use crate::sides::{Lists, Matter, Side};
use crate::ties::place::Place;
use crate::ties::{single, Kind, Reader, Tie};

// Every tie, each with its file, and how many files on either side hold no text to read.
pub struct Ties<'t> {
    all: Vec<(&'t str, Tie)>,
    unread: usize,
}

impl<'t> Ties<'t> {
    // The ties of the files `paths`, or of those among them that can hold the one kind `only`.
    pub fn of(
        reader: &mut Reader,
        root: &Path,
        paths: &'t [String],
        lists: &Lists,
        only: Option<Kind>,
    ) -> Self {
        let mut out = Self {
            all: Vec::new(),
            unread: 0,
        };
        let sided = |p: &&String| match lists.side(p) {
            None | Some(Side::Settings) => false,
            side => only.is_none_or(|kind| side == Some(kind.of()) && kind.may_hold(p)),
        };
        for path in paths.iter().filter(sided) {
            match std::fs::read_to_string(root.join(path)) {
                Ok(text) => {
                    let ties = reader.ties(path, &text);
                    out.all.extend(ties.into_iter().map(|t| (path.as_str(), t)));
                }
                Err(_) => out.unread += 1,
            }
        }
        out
    }

    fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &(&'t str, Tie)> {
        self.all.iter().filter(move |t| t.1.kind == kind)
    }

    fn files(&self, kind: Kind) -> BTreeSet<&'t str> {
        self.of_kind(kind).map(|t| t.0).collect()
    }

    // The ties of `kind`, a line each, with where in its file it stands but for plain code or text.
    pub fn lines(&self, kind: Kind) -> String {
        let mut out = String::new();
        for (path, tie) in self.of_kind(kind) {
            let place = match tie.place {
                Place::Code => "",
                Place::Comment => " (comment)",
                Place::Test => " (test)",
                Place::Record => " (record)",
            };
            let _ = writeln!(out, "{path}:{}: {}{place}", tie.line, tie.name);
        }
        out
    }

    // A row a kind, the four places apart, then how far the candidates are marked.
    pub fn table(&self, lists: &Lists) -> String {
        let mut out = String::from(
            "the ties, one a name on a line (each: TIES=<kind>); in comments, in tests and in records of work done apart:\n",
        );
        out.push_str("   ties  files  plain comment   test record\n");
        for kind in Kind::ALL {
            let at = |place| self.of_kind(*kind).filter(|t| t.1.place == place).count();
            let _ = writeln!(
                out,
                "{:>7} {:>6} {:>6} {:>7} {:>6} {:>6}  {}: {}",
                self.of_kind(*kind).count(),
                self.files(*kind).len(),
                at(Place::Code),
                at(Place::Comment),
                at(Place::Test),
                at(Place::Record),
                kind.name(),
                kind.what()
            );
        }
        out.push_str("one-project by sort, a path being one of `paths` too:\n");
        for sort in single::SORTS {
            let of = |t: &&(&str, Tie)| {
                t.1.name
                    .strip_prefix(sort)
                    .is_some_and(|n| n.starts_with(' '))
            };
            let all = self.of_kind(Kind::OneProject).filter(of);
            let (tests, code): (Vec<_>, Vec<_>) = all.partition(|t| t.1.place == Place::Test);
            let _ = writeln!(
                out,
                "{:>7} {sort}, and {} in tests",
                code.len(),
                tests.len()
            );
        }
        let files = self.files(Kind::Candidates);
        let marked = files
            .iter()
            .filter(|p| lists.matter(p) == Some(Matter::Held));
        let held = marked.count();
        let _ = writeln!(
            out,
            "the candidates' files marked as holding factory matter: {held}; not marked: {}",
            files.len() - held
        );
        let _ = writeln!(
            out,
            "files of either side that hold no text, not read for ties: {}",
            self.unread
        );
        out
    }
}
