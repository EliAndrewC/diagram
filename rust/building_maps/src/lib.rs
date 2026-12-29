// The engine of the building and compound maps, behind the one command `l7r-building-maps` ([`cli_in`]):
//
// - the building types ([`types`]) and `make building-programs` ([`programs`]);
// - what reads a sheet: its tokens ([`sheet`]), its XML tree ([`etree`]), its start tags ([`hand_sheet`]), its tagged marks ([`tagged`]),
//   its sized marks ([`size_marks`]) and the audit's parse ([`parse`]);
// - the tools over a sheet: `make notes-census` ([`census`]), `make size-table` ([`size_table`]), and `make pack-audit` with its checks,
//   registry and report ([`audit`]) and its grid measures ([`grids`]);
// - the page writer: [`page`], [`raster`] (the picture drawn and encoded in process), [`place`], [`notes`], [`tags`], [`dwellings`] and
//   the sheet's own half ([`sheet::page`]), with the files a page read listed for the generation cache ([`reads`]);
// - the drawing of a sheet: a hand-drawn one ([`sheet::hand`]), read by [`labels`], a compound from its spec ([`compound`]), and the
//   captions of both seated by [`caption_place`];
// - the reviewer's two picture measures ([`diagnostics`]);
// - one sheet through its tier's checks ([`sweep`]), and every pool sheet through them as a test ([`pool_sweep`]).
//
// It is a crate and a binary of its own because it pulls `geo` (for the audit's garden sun) and `resvg`, and a gate or guard build that
// compiled those would put minutes in front of every hook and check edit. So `scripts/gates/karo-gate.sh building-maps` builds it alone, as the
// browser is built, and nothing of the gate depends on it.
//
// Research:
//     the building-map engine's command - NONE: dispatch to its tools, deciding nothing about a building

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use l7r_gate_research::Error;

pub mod audit;
pub mod caption_place;
pub mod census;
pub mod compound;
pub mod diagnostics;
pub mod dwellings;
pub mod etree;
pub mod grids;
pub mod hand_sheet;
pub mod labels;
pub mod notes;
pub mod page;
pub mod parse;
pub mod place;
#[cfg(test)]
mod pool_sweep;
pub mod programs;
pub mod py;
pub mod raster;
pub mod reads;
pub mod sheet;
pub mod size_marks;
pub mod size_table;
pub mod sweep;
pub mod tagged;
pub mod tags;
pub mod types;
pub mod work_counts;

const USAGE: &str = "usage: l7r-building-maps building-programs [--check] [--path PATH] | notes-census <manifest.json> [...] | sheet-counts <svg> | stale-sheet-counts <notes> <svg> | stale-counts <notes> <manifest.json> | size-table <plan> [--json JSON] | pack-audit <compound.svg> [...] | sweep <map>... | sheet-page <map.svg> [--with-raster | --no-raster] [--stdin] | hand-sheet <map.svg> [--placed OUT] | compound <map.compound.json> | sheet-render <map.svg> <out.png> | picture-diff a b [--page PAGE] [--svg SVG] [--threshold N] | page-lit <page.html> <key> [--vector] [--out OUT] | --version\n";

// [`cli_in`] with nothing on its standard input.
#[must_use]
pub fn cli(args: &[String], tree: &Path) -> Reply {
    cli_in(args, tree, &mut std::io::empty())
}

// The command: the first word names the tool ([`USAGE`]) and the rest are the tool's own. `input` is the process's standard input, from
// which `sheet-page --stdin` reads the sheet's text in place of the file's.
#[must_use]
pub fn cli_in(args: &[String], tree: &Path, input: &mut dyn std::io::Read) -> Reply {
    let rest = args.get(1..).unwrap_or_default();
    match (args.first().map(String::as_str), rest.len()) {
        (Some("sheet-page"), _) => {
            sheet::page::cli::main(rest, tree, &raster::Host::current(), input)
        }
        (Some("hand-sheet"), _) => sheet::hand::main(rest, tree, &raster::Host::current()),
        // a hand sheet's picture with its captions placed, to look at (`make sheet-render`)
        (Some("sheet-render"), 2) => door(|| {
            let text = caption_place::placed(&read(&rest[0])?)?;
            labels::hand_sheet::render(&text, Path::new(&rest[1]))?;
            Ok(String::new())
        }),
        // a generated compound sheet drawn whole from its spec
        (Some("compound"), _) => compound::cli::main(rest, tree, &raster::Host::current()),
        (Some("picture-diff"), _) => {
            diagnostics::picture_diff::main(rest, &raster::Host::current())
        }
        (Some("page-lit"), _) => {
            diagnostics::page_lit::main(rest, &karo_os::kept_build::launcher(tree))
        }
        (Some("building-programs"), _) => programs::main(rest, tree),
        (Some("notes-census"), _) => census::main(rest),
        (Some("size-table"), _) => size_table::cli::main(rest),
        (Some("pack-audit"), _) => audit::report::main(rest, tree),
        // one pool sheet through its tier's checks, `make maps`' reference step for building maps
        (Some("sweep"), _) => sweep::main(rest, tree),
        (Some("sheet-counts"), 1) => door(|| {
            let counts = census::sheet_counts(&read(&rest[0])?)?;
            Ok(counts.iter().fold(String::new(), |mut out, (k, v)| {
                let _ = writeln!(out, "{k} {v}");
                out
            }))
        }),
        (Some("stale-sheet-counts"), 2) => door(|| {
            let notes = notes(&rest[0])?;
            Ok(lines(&census::stale_sheet_counts(
                &notes,
                &read(&rest[1])?,
            )?))
        }),
        (Some("stale-counts"), 2) => door(|| {
            let manifest = read(&rest[1])?;
            let m = karo_text::pyjson::loads(&manifest)
                .map_err(|e| Error::new("json.decoder.JSONDecodeError", e.to_string()))?;
            Ok(lines(&census::stale_counts(&notes(&rest[0])?, &m)?))
        }),
        // the placer's counted work per caption, in the counting build alone; on a generated compound sheet (a `.compound.json`) too, its
        // program composed first and its captions seated as `compound` seats them, so the placer's budget is counted on every sheet it seats
        #[cfg(feature = "counters")]
        (Some("caption-counts"), 1) => door(|| {
            let sheet = if rest[0].ends_with(compound::cli::SUFFIX) {
                let (program, bands) = compound::cli::load(tree, &rest[0])?;
                compound::cli::compose(&program, &bands)?.0
            } else {
                read(&rest[0])?
            };
            labels::hand_sheet::counted::report(&sheet)
        }),
        // the compound generator's counted work on one program, in the counting build alone
        #[cfg(feature = "counters")]
        (Some("compound-counts"), 1) => door(|| compound::cli::counts(tree, &rest[0])),
        (Some("--version"), _) => reply(
            format!("l7r-building-maps {}\n", env!("CARGO_PKG_VERSION")),
            "",
            0,
        ),
        _ => reply(String::new(), USAGE, 2),
    }
}

// The reply of a tool with no driver of its own: its lines, or its error as [`py::uncaught`] words it and exit 1.
fn door(f: impl FnOnce() -> Result<String, Error>) -> Reply {
    match f() {
        Ok(out) => reply(out, "", 0),
        Err(e) => reply(String::new(), &py::uncaught(&e), 1),
    }
}

fn lines(found: &[String]) -> String {
    found.iter().fold(String::new(), |mut out, l| {
        let _ = writeln!(out, "{l}");
        out
    })
}

fn read(path: &str) -> Result<String, Error> {
    karo_gate_core::record::read_text(Path::new(path)).map_err(|e| py::os_error(&e, path))
}

// A sheet's notes: the file's text, or nothing where there is no file.
fn notes(path: &str) -> Result<String, Error> {
    if Path::new(path).is_file() {
        read(path)
    } else {
        Ok(String::new())
    }
}

fn reply(stdout: String, stderr: &str, code: i32) -> Reply {
    Reply {
        stdout,
        stderr: stderr.to_owned(),
        code,
    }
}

#[cfg(test)]
mod tests {
    use super::cli;

    #[test]
    fn the_command_names_its_tools() {
        let tree = std::path::Path::new("/nonexistent");
        // each arm reached, each refusing a bare call with its own usage
        for tool in [
            "sheet-page",
            "picture-diff",
            "page-lit",
            "hand-sheet",
            "compound",
        ] {
            let r = cli(&[tool.to_owned()], tree);
            let own = format!("usage: l7r-building-maps {tool} ");
            assert_eq!((r.code, r.stderr.starts_with(&own)), (2, true));
        }
        let r = cli(&["--version".to_owned()], tree);
        assert_eq!(
            (r.code, r.stdout.starts_with("l7r-building-maps ")),
            (0, true)
        );
        let r = cli(&[], tree);
        assert_eq!(
            (r.code, r.stderr.starts_with("usage: l7r-building-maps")),
            (2, true)
        );
        let r = cli(&["building-programs".to_owned(), "--x".to_owned()], tree);
        assert_eq!(r.code, 2);
    }

    // `sheet-render`: a hand sheet's picture with its captions placed (`make sheet-render`), and its refusal.
    #[test]
    fn a_hand_sheet_renders_with_its_captions_placed() {
        let dir = karo_os::tempdir::TempDir::new("building-maps-sheet-render");
        let at = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20"><rect x="0" y="0" width="40" height="20" fill="#EFE3C2" data-kind="-"/><rect x="5" y="5" width="30" height="10" fill="#DDB87A" data-kind="well" data-id="w"/><text font-size="3" data-kind="well" data-names="w">well</text></svg>"##;
        std::fs::write(at("s.svg"), svg).unwrap();
        let tree = std::path::Path::new("/nonexistent");
        let r = cli(&["sheet-render".to_owned(), at("s.svg"), at("s.png")], tree);
        assert_eq!((r.code, dir.path().join("s.png").exists()), (0, true));
        let r = cli(
            &["sheet-render".to_owned(), at("none.svg"), at("n.png")],
            tree,
        );
        assert_eq!(
            (r.code, r.stderr.starts_with("FileNotFoundError: ")),
            (1, true)
        );
    }

    #[test]
    fn the_doors_answer_as_the_python_drivers_did() {
        let dir = karo_os::tempdir::TempDir::new("building-maps-doors");
        let at = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
        let svg = r##"<svg><rect id="precinct" x="0" y="0" width="9" height="9" fill="#fff"/><g fill="#8FB0C6"><circle cx="1" cy="1" r="1"/></g></svg>"##;
        std::fs::write(at("s.svg"), svg).unwrap();
        std::fs::write(at("s.notes.md"), "3 tubs and 2 wells").unwrap();
        std::fs::write(at("m.json"), r#"{"byres": [1]}"#).unwrap();
        std::fs::write(at("bad.json"), "{").unwrap();
        let tree = std::path::Path::new("/nonexistent");
        let run = |words: &[&str]| {
            cli(
                &words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>(),
                tree,
            )
        };
        assert_eq!(
            run(&["sheet-counts", &at("s.svg")]).stdout,
            "tubs 1\nprivies 0\nwells 0\n"
        );
        assert_eq!(
            run(&["stale-sheet-counts", &at("s.notes.md"), &at("s.svg")]).stdout,
            "'3 tubs' - the sheet draws 1 tubs\n'2 wells' - the sheet draws 0 wells\n"
        );
        assert_eq!(
            run(&["stale-sheet-counts", &at("none.md"), &at("s.svg")]).stdout,
            ""
        );
        assert_eq!(
            run(&["stale-counts", &at("s.notes.md"), &at("m.json")]).stdout,
            "'2 wells' - the map ships 0 wells\n"
        );
        let r = run(&["stale-counts", &at("s.notes.md"), &at("bad.json")]);
        assert_eq!(
            (
                r.code,
                r.stderr.starts_with("json.decoder.JSONDecodeError: ")
            ),
            (1, true)
        );
        let r = run(&["stale-sheet-counts", &at("s.notes.md"), &at("m.json")]);
        assert_eq!(
            (r.code, r.stderr.starts_with("ValueError: no rect marked")),
            (1, true)
        );
        let r = run(&["sheet-counts", &at("none.svg")]);
        assert_eq!(
            (r.code, r.stderr.starts_with("FileNotFoundError: ")),
            (1, true)
        );
        assert_eq!(run(&["sheet-counts"]).code, 2);
        assert_eq!(run(&["notes-census"]).code, 2);
        // the audit's own usage line, not the command's, so a missing arm reads red here
        let r = run(&["pack-audit"]);
        assert_eq!(
            (r.code, r.stderr.as_str()),
            (2, "usage: make pack-audit ARGS=<compound.svg>\n")
        );
        let r = run(&["pack-audit", &at("none.svg")]);
        assert_eq!(
            (r.code, r.stderr.starts_with("FileNotFoundError: ")),
            (1, true)
        );
    }
}
