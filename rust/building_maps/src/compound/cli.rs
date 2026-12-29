// `l7r-building-maps compound <spec.compound.json>`: a generated compound sheet drawn whole. The program is read from its spec, composed by the
// generator and written with its captions declared; the captions are placed (`crate::caption_place`), and the placed sheet is written
// beside the spec as `<map>.svg`, its picture rendered unless `DIAGRAM_SKIP_RENDER=1`. Its page is then written and its census judged as
// a hand sheet's are ([`crate::sheet::hand`]).
//
// The reply is one JSON line: the census, the files read (the spec, the type declaration, the map's notes and whatever the page is built
// from), by which the generation cache knows when a sheet is out of date, and the sheet's rolls and reports. A refusal is
// `{"error": ...}`, exit 1.
//
// `--out DIR` writes the sheet, its picture and its page into DIR rather than beside the spec, the map's notes still read beside the spec:
// the generation cache draws a sheet into its staging folder and publishes the entry from there.
//
// `compound-counts <spec>`, in the counting build alone, gives the generator's counted work on its program before any caption is placed:
// by key, by kind (`crate::work_counts::KINDS`) and in total, the total being the figure `make budget-sheets PHASE=compound` compares
// with each sheet's budget (`rust/gate/crates/trials/work-budget.json`).
//
// Research: the compound sheet driver - NONE: the generator's steps in their order, each deciding where it is claimed

use std::path::Path;

use karo_gate_core::Reply;
use l7r_gate_research::Error;
use serde_json::json;

use super::spec::{read, Program};
use crate::raster::Host;
use crate::sheet::hand::{py_list, sheet_registry, Registry};
use crate::types::Band;

pub const USAGE: &str = "usage: l7r-building-maps compound <map.compound.json> [--out DIR]\n";

// The spec's suffix; the sheet is written beside it under the map's name.
pub const SUFFIX: &str = ".compound.json";

// The program and the type's bands its buildings are held to, read from the tree.
//
// # Errors
// The spec or the declaration unreadable or refused.
pub fn load(tree: &Path, spec: &str) -> Result<(Program, Vec<(String, Band)>), Error> {
    let src = karo_gate_core::record::read_text(Path::new(spec))
        .map_err(|e| crate::py::os_error(&e, spec))?;
    crate::reads::note(&std::path::absolute(spec).unwrap_or_default());
    crate::reads::note(&tree.join(crate::types::DECLARATION));
    let program = read(&src)?;
    let bands = crate::types::by_tier("magistracies", tree)?
        .map(|t| {
            t.required
                .into_iter()
                .filter_map(|r| r.kind.map(|k| (k, r.band)))
                .collect()
        })
        .unwrap_or_default();
    Ok((program, bands))
}

// The rolls a sheet took and what it reported.
pub type Rolled = (Vec<(String, String)>, Vec<String>);

// The declared sheet's text and the generator's rolls and reports.
//
// # Errors
// The program refused.
pub fn compose(program: &Program, bands: &[(String, Band)]) -> Result<(String, Rolled), Error> {
    let (l, s) = super::generate(program, bands)?;
    Ok((super::sheet(program, &l, &s), (s.rolls, s.notes)))
}

// The sheet drawn: composed, placed, written, rendered unless the switch is set, its page written.
fn draw(
    tree: &Path,
    host: &Host,
    spec: &str,
    out: Option<&Path>,
    registry: &Registry,
) -> Result<(crate::sheet::page::Census, Rolled), Error> {
    let stem = spec.strip_suffix(SUFFIX).ok_or_else(|| {
        Error::new(
            "ValueError",
            format!("a compound spec is named <map>{SUFFIX}, not {spec:?}"),
        )
    })?;
    let (program, bands) = load(tree, spec)?;
    let (text, rolled) = compose(&program, &bands)?;
    let placed = crate::caption_place::placed(&text)?;
    let svg = format!("{stem}.svg");
    let base = stem.rsplit('/').next().unwrap_or(stem);
    let at = |ext: &str| {
        out.map_or_else(
            || std::path::PathBuf::from(format!("{stem}.{ext}")),
            |dir| dir.join(format!("{base}.{ext}")),
        )
    };
    let written = at("svg");
    std::fs::write(&written, &placed)
        .map_err(|e| crate::py::os_error(&e, &written.to_string_lossy()))?;
    if host.var("DIAGRAM_SKIP_RENDER") != Some("1") {
        crate::labels::hand_sheet::render(&placed, &at("png"))?;
    }
    let registry = registry(tree)?;
    let census = crate::sheet::page::write_sheet_page(
        tree,
        host,
        &svg,
        &registry,
        None,
        Some(&placed),
        out,
    )?;
    Ok((census, rolled))
}

#[must_use]
pub fn main(args: &[String], tree: &Path, host: &Host) -> Reply {
    run(args, tree, host, &sheet_registry)
}

// The command with the registry of kinds passed in, so that a test can give its own.
//
// Research: a sheet with untagged ink or an unknown kind fails - CONVENTION: every drawn element carries a kind the registry knows, else the generator exits 1 naming them (feature 262, FR-006)
pub fn run(args: &[String], tree: &Path, host: &Host, registry: &Registry) -> Reply {
    let (spec, out) = match args {
        [spec] if !spec.starts_with("--") => (spec, None),
        [spec, flag, dir] | [flag, dir, spec] if flag == "--out" && !spec.starts_with("--") => {
            (spec, Some(Path::new(dir)))
        }
        _ => return reply(String::new(), USAGE.to_owned(), 2),
    };
    let _ = crate::reads::take();
    match draw(tree, host, spec, out, registry) {
        Ok((census, (rolls, notes))) => {
            let reads: Vec<String> = crate::reads::take()
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            let line = json!({
                "counts": census.counts, "unclassed": census.unclassed, "unregistered": census.unregistered, "reads": reads,
                "rolls": rolls, "notes": notes,
            });
            let said: String = notes.iter().flat_map(|n| [n.as_str(), "\n"]).collect();
            if census.unclassed.is_empty() && census.unregistered.is_empty() {
                return reply(format!("{line}\n"), said, 0);
            }
            let base = spec.rsplit('/').next().unwrap_or(spec);
            let said = format!(
                "{said}{base}: untagged ink {}; unknown kinds {}\n",
                py_list(&census.unclassed),
                py_list(&census.unregistered)
            );
            reply(format!("{line}\n"), said, 1)
        }
        Err(e) => {
            let line = json!({"error": {"kind": e.kind, "message": e.message}});
            reply(format!("{line}\n"), crate::py::uncaught(&e), 1)
        }
    }
}

// The generator's counted work on one program, by key and by kind, before any caption is placed.
//
// # Errors
// The spec unreadable or the program refused.
#[cfg(feature = "counters")]
pub fn counts(tree: &Path, spec: &str) -> Result<String, Error> {
    use crate::work_counts::{by_kind, ops, reset};
    let (program, bands) = load(tree, spec)?;
    reset();
    let _ = compose(&program, &bands)?;
    let totals = ops();
    let kinds = by_kind(&totals);
    let out = json!({"totals": totals, "by_kind": kinds, "total": kinds.values().sum::<u64>()});
    Ok(format!("{out}\n"))
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}
