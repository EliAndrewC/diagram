// `karo-gate measure spec <feature> <name> [args...]`: the measurements of past features that still run, one command each.
//
// A recorded `command` in a feature's `measurements.json` names one of these, and `make figures` runs it again from the tree's top.
// Most read `root`, the tree's top; `430 full-reasons` (the run records) reads `cwd`, the working directory. The recorded figures came
// from Python scripts, so the arithmetic and the printing here are Python's: another rounding would read as a changed figure. Where a
// script would have raised, the command exits 1 and keeps what was printed up to there. Those of the project's own features are its
// listed `spec`'s, which `measure` starts for a name that is none of these.

mod counts;
mod runs;

use std::path::Path;

use super::reply;
use super::spec_figures::{command, feature_file, record, Ran};
use crate::Reply;

pub const USAGE: &str = "usage: karo-gate measure spec 239 change-size <from> <to> [--record] | 374 open-rows | 430 full-reasons | 432 triage-price | 449 registered-guards\n";

// `karo-gate measure spec <feature> <name> [args...]`; None for a measurement that is none of these.
#[must_use]
pub fn cli(args: &[String], root: &Path, cwd: &Path) -> Option<Reply> {
    let rest = args.get(2..).unwrap_or(&[]);
    let mut out = String::new();
    let ran = match (
        args.first().map(String::as_str),
        args.get(1).map(String::as_str),
    ) {
        (Some("239"), Some("change-size")) => runs::change_size(rest, root, &mut out),
        (Some("374"), Some("open-rows")) => counts::open_rows(root, &mut out),
        (Some("430"), Some("full-reasons")) => runs::full_reasons(cwd, &mut out),
        (Some("432"), Some("triage-price")) => runs::triage_price(root, &mut out),
        (Some("449"), Some("registered-guards")) => counts::registered_guards(root, &mut out),
        _ => return None,
    };
    Some(match ran {
        Ok(code) => reply(out, String::new(), code),
        Err(raised) => reply(
            out,
            format!("measure spec {} {}: {raised}\n", args[0], args[1]),
            1,
        ),
    })
}

#[cfg(test)]
mod tests;
