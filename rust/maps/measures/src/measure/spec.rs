// `measure spec <feature> <name> [args...]`: the measurements of the map project's past features that still run, one command each. The
// gate's `measure` starts this for a name that is none of its own, so a recorded `command` runs as it is written.
//
// The `261` ones (`pool/hamlets`) read `cwd`, the working directory, the others `root`, the tree's top. The recorded figures came from
// Python scripts, so the arithmetic and the printing here are Python's: another rounding would read as a changed figure. Where a script
// would have raised, the command exits 1 and keeps what was printed up to there.

mod hamlets;
mod inventory;

use std::path::Path;

use karo_gate_measure_where::measure::spec_figures::{command, feature_file, record, Ran};

use super::reply;
use crate::Reply;

const USAGE: &str = "usage: karo-gate measure spec, the map project's: 238 inventory-shares [--record] | 242 inventory-census [--record | --per-page] | 261 board-well|brook-turn|row-spread [--rev <sha>] <map>... | 261 fixtures-and-board\n";

// `round(x, n)`: the exact binary value rounded half to even at `n` places, as Python's `round` and Rust's fixed formatting both do.
fn py_round(x: f64, n: usize) -> f64 {
    format!("{x:.n$}").parse().unwrap_or(x)
}

// `measure spec <feature> <name> [args...]`.
#[must_use]
pub fn cli(args: &[String], root: &Path, cwd: &Path) -> Reply {
    let rest = args.get(2..).unwrap_or(&[]);
    let mut out = String::new();
    let ran = match (
        args.first().map(String::as_str),
        args.get(1).map(String::as_str),
    ) {
        (Some("238"), Some("inventory-shares")) => inventory::shares(rest, root, &mut out),
        (Some("242"), Some("inventory-census")) => inventory::census(rest, root, &mut out),
        (Some("261"), Some("board-well")) => hamlets::board_well(rest, cwd, &mut out),
        (Some("261"), Some("brook-turn")) => hamlets::brook_turn(rest, cwd, &mut out),
        (Some("261"), Some("fixtures-and-board")) => hamlets::fixtures_and_board(cwd, &mut out),
        (Some("261"), Some("row-spread")) => hamlets::row_spread(rest, cwd, &mut out),
        _ => return reply(String::new(), USAGE.to_owned(), 2),
    };
    match ran {
        Ok(code) => reply(out, String::new(), code),
        Err(raised) => reply(
            out,
            format!("measure spec {} {}: {raised}\n", args[0], args[1]),
            1,
        ),
    }
}

#[cfg(test)]
mod tests;
