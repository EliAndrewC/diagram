// The runs behind a landed task's counts, listed in start order under its tables, so that a count can be checked by eye against
// the lines it was made from. They are always printed: behind a flag, the figure would by default go unexplained.

use std::fmt::Write as _;

use super::super::events::fixed;
use super::super::where_time::columns::ran::{Kind, Ran, NOOP_BELOW_S};
use super::book::{Key, Ledger};
use super::iso_of;

fn counted(r: &Ran) -> String {
    match r.kind {
        Kind::UnitTest => "unit-test run".to_owned(),
        Kind::Coverage => "coverage run".to_owned(),
        Kind::LinkHeal => "link heal, inside its build".to_owned(),
        Kind::Compile if r.worked() => "compile".to_owned(),
        Kind::Compile if r.said.is_some() => "compile, nothing compiled (cargo's count)".to_owned(),
        Kind::Compile => format!("compile, under {} s", fixed(NOOP_BELOW_S, 1)),
    }
}

// PROCESS: GATE_TIME_ATTRIBUTED.compile_by_crate
// The listing of `key`'s counted lines, nothing where it has none.
pub fn listing(out: &mut String, whole: &Ledger, key: &Key) {
    let Some(rans) = whole.ran.get(key).filter(|r| !r.is_empty()) else {
        return;
    };
    let mut rows: Vec<&Ran> = rans.iter().map(|r| &**r).collect();
    rows.sort_by(|a, b| {
        a.t0.total_cmp(&b.t0)
            .then(a.tree.as_str().cmp(b.tree.as_str()))
    });
    let _ = write!(
        out,
        "Its counted lines (451 T522), the runs behind its unit-test runs, coverage runs, compiles and link heals, by start, each one's seconds less its waits on a build slot:\n\n\
         | start (UTC) | tree | make target | step | crates | seconds | counted as |\n|---|---|---|---|---|---|---|\n"
    );
    for r in rows {
        let at = iso_of(r.t0);
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} |",
            at.get(5..19).unwrap_or(&at),
            r.tree,
            r.make,
            r.step,
            r.crates,
            fixed(r.secs(), 1),
            counted(r)
        );
    }
    out.push('\n');
}

#[cfg(test)]
#[path = "listed_tests.rs"]
mod tests;
