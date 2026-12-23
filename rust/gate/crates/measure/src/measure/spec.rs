// `l7r-gate measure spec <feature> <name> [args...]`: the measurements of past features that still run, one command each.
//
// A recorded `command` in a feature's `measurements.json` names one of these, and `make figures` runs it again from the tree's top.
// Most read `root`, the tree's top; the `261` ones (`pool/hamlets`) and `430 full-reasons` (the run records) read `cwd`, the
// working directory. The recorded figures came from Python scripts, so the arithmetic and the printing here are Python's: another
// rounding would read as a changed figure. Where a script would have raised, the command exits 1 and keeps what was printed up to
// there.

mod counts;
mod hamlets;
mod inventory;
mod runs;

use std::path::Path;

use serde_json::{Map, Value};

use super::events::Raised;
use super::reply;
use crate::Reply;

// The file `file` of the past feature whose directory is named `name`, wherever it stands in the tree at `root`; the plain
// `specs/<name>/` path where it stands nowhere.
fn feature_file(root: &Path, name: &str, file: &str) -> std::path::PathBuf {
    use l7r_records::features::lookup::{dir_named, old_path};
    dir_named(root, name).map_or_else(|| root.join(old_path(name, file)), |d| d.join(file))
}

// What one measurement printed and the exit it chose, or the error it stopped on.
type Ran = Result<i32, Raised>;

const USAGE: &str = "usage: l7r-gate measure spec 238 inventory-shares [--record] | 239 change-size <from> <to> [--record] | 242 inventory-census [--record | --per-page] | 261 board-well|brook-turn|row-spread [--rev <sha>] <map>... | 261 fixtures-and-board | 374 open-rows | 430 full-reasons | 432 triage-price | 449 registered-guards\n";

// `l7r-gate measure spec <feature> <name> [args...]`.
#[must_use]
pub fn cli(args: &[String], root: &Path, cwd: &Path) -> Reply {
    let rest = args.get(2..).unwrap_or(&[]);
    let mut out = String::new();
    let ran = match (
        args.first().map(String::as_str),
        args.get(1).map(String::as_str),
    ) {
        (Some("238"), Some("inventory-shares")) => inventory::shares(rest, root, &mut out),
        (Some("239"), Some("change-size")) => runs::change_size(rest, root, &mut out),
        (Some("242"), Some("inventory-census")) => inventory::census(rest, root, &mut out),
        (Some("261"), Some("board-well")) => hamlets::board_well(rest, cwd, &mut out),
        (Some("261"), Some("brook-turn")) => hamlets::brook_turn(rest, cwd, &mut out),
        (Some("261"), Some("fixtures-and-board")) => hamlets::fixtures_and_board(cwd, &mut out),
        (Some("261"), Some("row-spread")) => hamlets::row_spread(rest, cwd, &mut out),
        (Some("374"), Some("open-rows")) => counts::open_rows(root, &mut out),
        (Some("430"), Some("full-reasons")) => runs::full_reasons(cwd, &mut out),
        (Some("432"), Some("triage-price")) => runs::triage_price(root, &mut out),
        (Some("449"), Some("registered-guards")) => counts::registered_guards(root, &mut out),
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

// The command a measurement writes beside its own figures under `--record`, so that they can be taken again.
fn command(feature: &str, name: &str, args: &str) -> String {
    format!("scripts/gates/l7r-gate.sh measure spec {feature} {name}{args}")
}

// `entries` set in the figures file at `path`, which is made where there is none: indented by one and its keys sorted, so a second
// run's diff shows only the entries that changed.
fn record(path: &Path, entries: Vec<(&str, Value)>) -> Result<(), Raised> {
    let mut rec = if path.exists() {
        let text = super::events::read_text(path)?;
        match serde_json::from_str::<Value>(&text).map_err(|e| format!("JSONDecodeError: {e}"))? {
            Value::Object(map) => map,
            _ => return Err("TypeError: the figures file holds no object".to_owned()),
        }
    } else {
        Map::new()
    };
    for (key, entry) in entries {
        rec.insert(key.to_owned(), entry);
    }
    let text = l7r_base::pyjson::dumps(
        &l7r_base::pyjson::sorted(&Value::Object(rec)),
        Some(1),
        true,
    );
    std::fs::write(path, text + "\n").map_err(|e| format!("OSError: {}: {e}", path.display()))
}

#[cfg(test)]
mod tests;
