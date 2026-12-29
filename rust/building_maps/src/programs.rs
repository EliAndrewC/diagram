// `make building-programs`: the required-items table of every declared building type, rendered into
// its program, `map-data/buildings/programs/<tier>.md`, between markers.
//
// A building type is declared ONCE, and the docs render from the declaration. The checks read `map-data/buildings/types.json` and the
// reviewers read the program; written separately, the two drift apart. So the table the reviewer reads is DERIVED, and `--check`
// fails the gate when it is stale.
// PROCESS: BUILDING_TYPE_DECLARED_ONCE.table_written
//
// Each type's block sits between `<!-- types.json:<tier> -->` and `<!-- /types.json:<tier> -->`; the prose around it (knobs, anchors,
// staffing, the composition rules) is hand-written and untouched.
//
// Research:
//     the programs page's tables - NONE: rendered from the declaration, deciding nothing; each program's own claims are in `map-data/buildings/programs/`

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::split_doc;
use karo_gate_core::Reply;
use karo_text::py_text::{fmt_g, repr};
use l7r_gate_research::record::site_links::relpath;
use l7r_gate_research::Error;

use crate::py::{os_error, uncaught};
use crate::types::{classification, load_types, Band, BuildingType, Kinds};

// Where the programs are, from the tree's root.
pub const PROGRAMS: &str = "map-data/buildings/programs";
// The task that the note in each file of a split program names as the one that split it.
const TAG: &str = "503 T65";

// The program of the type `tier`, from the tree's root: named by the tier, so that a new type needs no line here.
#[must_use]
pub fn program_path(tier: &str) -> String {
    format!("{PROGRAMS}/{tier}.md")
}

// One band as the table writes it: `presence`, or its w-by-h and its area, `:g` each.
#[must_use]
pub fn band_text(band: &Band) -> String {
    if band.presence_only() {
        return "presence".to_owned();
    }
    let mut parts = Vec::new();
    if let (Some(w), Some(h)) = (band.w, band.h) {
        parts.push(format!(
            "{}-{} by {}-{} ft",
            fmt_g(w.0),
            fmt_g(w.1),
            fmt_g(h.0),
            fmt_g(h.1)
        ));
    }
    if let Some(a) = band.area {
        parts.push(format!("{}-{} sq ft", fmt_g(a.0), fmt_g(a.1)));
    }
    parts.join("; ")
}

// The Markdown table for one type: item, the label it is found by, its band, its class, its why; then its notes.
//
// # Errors
// What [`classification`] refuses of a kind item.
pub fn render(btype: &BuildingType, kinds: &mut Kinds) -> Result<String, Error> {
    let mut lines = vec![
        "| item | found by the tag or label (or declared by id) | band (feet; either orientation) | class | why |".to_owned(),
        "|---|---|---|---|---|".to_owned(),
    ];
    for it in &btype.required {
        let forms: Vec<String> = it
            .forms
            .iter()
            .map(|(f, b)| {
                format!(
                    "under `{f}`: {}",
                    b.as_ref().map_or_else(|| "absent".to_owned(), band_text)
                )
            })
            .collect();
        let mut band = band_text(&it.band);
        if !forms.is_empty() {
            let _ = write!(band, " ({})", forms.join("; "));
        }
        if it.optional {
            band += " - optional, a knob";
        }
        if let Some(site) = &it.site {
            // a SITE item: drawn where the declared map shows its class, and only there
            let _ = write!(
                band,
                " - a site item: drawn where the sheet's declared map shows a {} inside the frame",
                site.replace('_', " ")
            );
        }
        let found = it.kind.as_ref().map_or_else(
            || format!("`/{}/`", it.label.as_deref().unwrap_or_default()),
            |k| format!("`data-kind=\"{k}\"`"),
        );
        let (cls, why) = classification(it, kinds)?;
        lines.push(format!(
            "| `{}` | {found} | {band} | {cls} | {why} |",
            it.id
        ));
    }
    if !btype.notes.is_empty() {
        lines.push(String::new());
        lines.push(btype.notes.clone());
    }
    Ok(lines.join("\n"))
}

static BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(
        r"(?s)<!-- types\.json:([a-z0-9-]+) -->\n(.*?)\n<!-- /types\.json:\1 -->",
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// Each tier's block body, by byte span; a tier marked twice keeps its last block.
fn blocks(text: &str) -> HashMap<String, (usize, usize)> {
    BLOCK
        .captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|m| {
            Some((
                m.get(1)?.as_str().to_owned(),
                m.get(2).map(|g| (g.start(), g.end()))?,
            ))
        })
        .collect()
}

// The page with every marked block rewritten from its declaration, and the tiers that have no block. The blocks are rewritten last first,
// so that the spans still to come hold.
//
// # Errors
// What [`render`] refuses.
pub fn apply(
    text: &str,
    types: &[BuildingType],
    kinds: &mut Kinds,
) -> Result<(String, Vec<String>), Error> {
    let spans = blocks(text);
    let missing = types
        .iter()
        .filter(|t| !spans.contains_key(&t.tier))
        .map(|t| t.tier.clone())
        .collect();
    let mut order: Vec<&BuildingType> = types.iter().collect();
    order.sort_by(|a, b| {
        let at = |t: &BuildingType| spans.get(&t.tier).map_or(0, |s| s.0);
        at(b).cmp(&at(a))
    });
    let mut out = text.to_owned();
    for t in order {
        if let Some(&(a, b)) = spans.get(&t.tier) {
            out.replace_range(a..b, &render(t, kinds)?);
        }
    }
    Ok((out, missing))
}

const USAGE: &str = "usage: l7r-building-maps building-programs [-h] [--check] [--path PATH]\n";
const PROG: &str = "l7r-building-maps building-programs";

// The help, laid out as Python's argparse lays it out at 80 columns.
const HELP: &str = "
`make building-programs`: the required-items table of every declared building
type, rendered into its program, map-data/buildings/programs/<tier>.md

options:
  -h, --help   show this help message and exit
  --check      exit 1 if the rendered blocks are stale or a declared type has
               no block
  --path PATH
";

// What the command line asked.
#[derive(Debug, PartialEq, Eq)]
enum Ask {
    Run { check: bool, path: Option<String> },
    Help,
    Refused(String),
}

// Whether an argument reads as an option, by argparse's rule: a dash and more, and either one of the known long options or neither a
// negative number nor a phrase with a space.
fn optional(arg: &str) -> bool {
    let negative = arg.strip_prefix('-').is_some_and(|n| {
        let (int, frac) = n.split_once('.').unwrap_or((n, ""));
        let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        digits(int) && digits(frac) && (!frac.is_empty() || (!int.is_empty() && !n.contains('.')))
    });
    let known = arg.starts_with("--")
        && arg.len() > 2
        && long(arg.split('=').next().unwrap_or(arg)).is_some();
    arg.starts_with('-') && arg.len() > 1 && (known || !(negative || arg.contains(' ')))
}

// A long option, in full or by a prefix. The three share no prefix past `--`, so the first that fits is the only one.
fn long(word: &str) -> Option<&'static str> {
    ["--check", "--help", "--path"]
        .into_iter()
        .find(|o| word.len() > 2 && o.starts_with(word))
}

// The command line, read by argparse's rules: an unknown argument is collected and refused at the end, a malformed known one at once, and
// `-h` anywhere before a refusal asks for the help.
fn parse(args: &[String]) -> Ask {
    let (mut check, mut path, mut extras) = (false, None, Vec::new());
    let ignored = |name: &str, v: &str| {
        Ask::Refused(format!(
            "argument {name}: ignored explicit argument {}",
            repr(v)
        ))
    };
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--" {
            extras.extend(std::iter::once(arg).chain(rest.by_ref()).cloned());
            break;
        }
        if !optional(arg) {
            extras.push(arg.clone());
            continue;
        }
        let (name, inline) = if arg.starts_with("--") {
            let (word, inline) = arg
                .split_once('=')
                .map_or((arg.as_str(), None), |(w, v)| (w, Some(v)));
            (long(word), inline)
        } else {
            // one dash: only `-h` is a short option, and a word it opens (`-hx`, `-help`) is short flags run together, whose first, `-h`,
            // prints the help before the rest is read
            (arg.starts_with("-h").then_some("--help"), None)
        };
        match (name, inline) {
            (None, _) => extras.push(arg.clone()),
            (Some("--help"), None) => return Ask::Help,
            (Some("--help"), Some(v)) => return ignored("-h/--help", v),
            (Some("--check"), None) => check = true,
            (Some("--check"), Some(v)) => return ignored("--check", v),
            (_, Some(v)) => path = Some(v.to_owned()),
            (_, None) => match rest.as_slice().first() {
                Some(v) if !optional(v) && v != "--" => {
                    path = Some(v.clone());
                    rest.next();
                }
                _ => return Ask::Refused("argument --path: expected one argument".to_owned()),
            },
        }
    }
    if extras.is_empty() {
        Ask::Run { check, path }
    } else {
        Ask::Refused(format!("unrecognized arguments: {}", extras.join(" ")))
    }
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// The command: render each type's block into its program, or every block into the one page `--path` names; with `--check`, refuse a
// stale page rather than write it.
#[must_use]
pub fn main(args: &[String], tree: &Path) -> Reply {
    let (check, path) = match parse(args) {
        Ask::Help => return reply(format!("{USAGE}{HELP}"), String::new(), 0),
        Ask::Refused(why) => {
            return reply(String::new(), format!("{USAGE}{PROG}: error: {why}\n"), 2)
        }
        Ask::Run { check, path } => (check, path),
    };
    match pages(check, path, tree) {
        Ok(r) => r,
        Err(e) => reply(String::new(), uncaught(&e), 1),
    }
}

// Every page the command covers, each with the types whose blocks it holds, one reply for them all: the worst code, every line.
fn pages(check: bool, path: Option<String>, tree: &Path) -> Result<Reply, Error> {
    let types = load_types(tree)?;
    let covered: Vec<(String, &[BuildingType])> = match path {
        Some(path) => vec![(path, &types[..])],
        None => types
            .chunks(1)
            .map(|one| {
                (
                    format!("{}/{}", tree.display(), program_path(&one[0].tier)),
                    one,
                )
            })
            .collect(),
    };
    let mut all = reply(String::new(), String::new(), 0);
    for (path, held) in covered {
        let one = run(check, &path, held, tree)?;
        all.stdout += &one.stdout;
        all.stderr += &one.stderr;
        all.code = all.code.max(one.code);
    }
    Ok(all)
}

fn run(check: bool, path: &str, types: &[BuildingType], tree: &Path) -> Result<Reply, Error> {
    // read whole, from its head and the parts a split left beside it, and written back split within the size bar
    let head =
        karo_gate_core::record::read_text(Path::new(path)).map_err(|e| os_error(&e, path))?;
    let text = split_doc::whole(head, path, |p| {
        match karo_gate_core::record::read_text(Path::new(p)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            read => read.map(Some),
        }
    })
    .map_err(|e| os_error(&e, path))?;
    let (new, missing) = apply(&text, types, &mut Kinds::new(tree))?;
    let shown = relpath(path, "");
    if !missing.is_empty() {
        let why = format!(
            "building-programs: no `<!-- types.json:<tier> -->` block in {path} for: {}\n",
            missing.join(", ")
        );
        return Ok(reply(String::new(), why, 1));
    }
    let files = split_doc::split(&new, path, TAG);
    // a check asks only whether the words are current; a write asks too whether the files are laid as the split lays them, so that it
    // splits a page grown past the bar
    let laid = || {
        files
            .iter()
            .all(|(f, t)| std::fs::read_to_string(f).is_ok_and(|x| x == *t))
            && !Path::new(&split_doc::part_path(path, files.len())).exists()
    };
    if new == text && (check || laid()) {
        return Ok(reply(
            format!("building-programs: {shown} is current\n"),
            String::new(),
            0,
        ));
    }
    if check {
        let why = format!("building-programs: {shown} is STALE - run `make building-programs`\n");
        return Ok(reply(String::new(), why, 1));
    }
    for (file, text) in &files {
        if let Some(dir) = Path::new(file).parent().filter(|_| file != path) {
            std::fs::create_dir_all(dir).map_err(|e| os_error(&e, file))?;
        }
        std::fs::write(file, text).map_err(|e| os_error(&e, file))?;
    }
    // a part the page no longer needs goes, so the page is not read on past its end
    let mut n = files.len();
    while std::fs::remove_file(split_doc::part_path(path, n)).is_ok() {
        n += 1;
    }
    Ok(reply(
        format!("building-programs: wrote {shown}\n"),
        String::new(),
        0,
    ))
}

#[cfg(test)]
mod tests;
