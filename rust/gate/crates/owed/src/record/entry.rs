// PROCESS: `MODAL_ENTRY_DRIFT_CHECKED`
//
// Which kinds' modal prose may have gone stale: a kind is named when a research question its `Entry:` names had its findings changed in
// this delta and the kind's own explanation prose did not change.
//
// Without this report nobody would notice: the prose and the record each stay sound by themselves, and only the two together are wrong.
// The push refuses until each named pair is answered (`scripts/gates/entry-gate.sh`, through `record record-owed`'s entry-drift family).
//
// The explanation prose is every tag the registry does not class as data (`l7r_gate_registry::about::TAGS` less `DATA_TAGS`), so
// re-pointing an `Entry:` cannot silence the check while the words stand. A page's findings are its heading and the words of every
// block but its intro. A page renumbered by `make fragment-move` is compared with the one it was.
//
// A modal in the About form owes the modal checks (`modals.rs`) instead, and `record-owed` leaves out every key named here that is one.
// So this report matters only to a kind whose modal is still written in the older form, with no About.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use l7r_gate_registry::about::{
    classes, compound_classes, get, modal_rel, parse_explanation, FeatureClass, DATA_TAGS, TAGS,
};
use l7r_gate_registry::kinds::{Registry, HAMLET_REGISTRY, SHEET_REGISTRY};

use super::delta::Delta;
use super::leaves::fragments_for;
use super::modals::{read_in, MODAL_DIRS};
use super::repo::{git, read_universal, Fail};
use super::units::{page_kept, re};
use crate::Reply;

const RESEARCH: &str = "research";

// A question's page, relative to the record: `questions/NNNN-<slug>[.drawing].html`.
static QUESTION: LazyLock<Regex> =
    LazyLock::new(|| re(r"^questions/(\d{4}-([^.]+)(\.drawing)?\.html)$"));
static NUMBERED: LazyLock<Regex> = LazyLock::new(|| re(r"^\d{4}-[^.]+(\.drawing)?\.html$"));

// The base a delta is judged against and its description: the merge base of HEAD with origin/main, else HEAD. At a hand-in it is the
// base the hand-in names (`l7r_gate_core::delta_base`), so that the work applied on it is judged and not every staged batch below it.
#[must_use]
pub fn base_of(root: &Path) -> (String, String) {
    if let Some(base) = l7r_gate_core::delta_base::named(root) {
        let short: String = base.chars().take(8).collect();
        return (base, format!("the hand-in base ({short})"));
    }
    let head = git(root, &["rev-parse", "--verify", "-q", "HEAD"])
        .trim()
        .to_owned();
    if head.is_empty() {
        return (String::new(), "no commits yet".to_owned());
    }
    if !git(root, &["rev-parse", "--verify", "-q", "origin/main"])
        .trim()
        .is_empty()
    {
        let mb = git(root, &["merge-base", "HEAD", "origin/main"])
            .trim()
            .to_owned();
        if !mb.is_empty() {
            let short: String = mb.chars().take(8).collect();
            return (mb, format!("origin/main (merge base {short})"));
        }
    }
    let short: String = head.chars().take(8).collect();
    (head.clone(), format!("HEAD ({short}; no origin/main)"))
}

// What a modal is written FROM: the page's heading and the words of every block but its intro.
// PROCESS: MODAL_ENTRY_DRIFT_CHECKED.findings_compared
fn findings(page: &str) -> Vec<String> {
    let p = page_kept(page);
    std::iter::once(p.heading)
        .chain(p.blocks.into_iter().filter(|b| !b.intro).map(|b| b.words))
        .collect()
}

// The path a question's page had under another number (`make fragment-move`): the page of `listing`, the questions' files at the base,
// with the same slug, where exactly one has it.
fn renamed_from(listing: &str, slug: &str, drawing: &str) -> Option<String> {
    let tail = format!("-{slug}{drawing}.html");
    let was: Vec<&str> = listing
        .lines()
        .filter(|n| {
            let name = n.rsplit_once('/').map_or(*n, |p| p.1);
            name.ends_with(&tail) && NUMBERED.is_match(name).unwrap_or(false)
        })
        .collect();
    match was.as_slice() {
        [one] => Some((*one).to_owned()),
        _ => None,
    }
}

// The file name of every question page whose findings changed against `base`. A page with no older file, under its own number or another,
// is new and a deleted one is gone, so neither is named. Only the questions' pages are read: a delta's archived sources are many times
// their bytes and hold no finding.
fn moved_anchors(delta: &mut Delta, base: &str) -> Result<BTreeSet<String>, Fail> {
    let root = delta.root().to_path_buf();
    let dir = format!("{RESEARCH}/questions");
    let touched = delta.touched(base, &[&dir])?;
    let pages: Vec<(&String, Captures)> = touched
        .iter()
        .filter_map(|n| {
            let inside = n.strip_prefix(&format!("{RESEARCH}/")).unwrap_or(n);
            Some((n, QUESTION.captures(inside).ok()??))
        })
        .collect();
    let names: Vec<String> = pages.iter().map(|(n, _)| (*n).clone()).collect();
    let olds = delta.texts(base, &names);
    let listing = delta.listing(base, &[&dir]);
    let mut moved = BTreeSet::new();
    for ((rel, m), old) in pages.iter().zip(olds) {
        let Some(new) = read_universal(&root.join(rel))? else {
            continue;
        };
        let old = if old.is_empty() {
            let drawing = m.get(3).map_or("", |g| g.as_str());
            let Some(name) = renamed_from(&listing, &m[2], drawing) else {
                continue;
            };
            delta.texts(base, &[name]).concat()
        } else {
            old
        };
        if findings(&old) != findings(&new) {
            moved.insert(m[1].to_owned());
        }
    }
    Ok(moved)
}

// A modal's explanation prose: every tag the registry does not class as data, joined; None where the text does not parse.
// PROCESS: MODAL_ENTRY_DRIFT_CHECKED.explanation_compared
fn prose_of(text: &str, class: &str) -> Option<String> {
    let parts = parse_explanation(Some(text), class).ok()?;
    let prose: Vec<&str> = TAGS
        .iter()
        .filter(|t| !DATA_TAGS.contains(t))
        .map(|t| get(&parts, t))
        .collect();
    Some(prose.join("\u{241f}"))
}

// Each kind's explanation prose by its key, for every kind of `registry` whose file `read` gives; `at` collects the file by key.
fn prose_by_key(
    registry: &Registry,
    read: &mut dyn FnMut(&str) -> Result<Option<String>, Fail>,
    mut at: Option<&mut HashMap<String, String>>,
) -> Result<HashMap<String, String>, Fail> {
    let mut out = HashMap::new();
    for (_, kind) in registry.kinds() {
        let file = modal_rel(registry, kind.key);
        let Some(text) = read(&file)? else {
            continue;
        };
        if let Some(prose) = prose_of(&text, kind.class) {
            out.insert(kind.key.to_owned(), prose);
            if let Some(at) = at.as_deref_mut() {
                at.insert(kind.key.to_owned(), file);
            }
        }
    }
    Ok(out)
}

// The fragments an `entry-drift` check should read for the moved pages `hit`, named in the line that asks for it. A page's listing is
// kept in `known` for the whole run, since many kinds may name one page.
fn fragments_line(hit: &[&String], cwd: &Path, known: &mut HashMap<String, Vec<String>>) -> String {
    let mut out: Vec<String> = Vec::new();
    for file in hit {
        let listed = known
            .entry((*file).clone())
            .or_insert_with(|| fragments_for(file, cwd));
        for f in listed.iter() {
            if !f.ends_with(".notes.html") && !f.ends_with(".originals.html") && !out.contains(f) {
                out.push(f.clone());
            }
        }
    }
    if out.is_empty() {
        String::new()
    } else {
        format!("\n      read: {}", out.join(", "))
    }
}

// The decision: a kind is named when a page its entry names moved and its own prose did not; a kind new in this delta is never named.
// PROCESS: MODAL_ENTRY_DRIFT_CHECKED.moved_modal_named
fn named_pairs(
    moved: &BTreeSet<String>,
    anchors: &BTreeMap<String, BTreeSet<String>>,
    now: &HashMap<String, String>,
    was: &HashMap<String, String>,
    at: &HashMap<String, String>,
    cwd: &Path,
    known: &mut HashMap<String, Vec<String>>,
) -> Vec<String> {
    let mut out = Vec::new();
    for (key, named) in anchors {
        let hit: Vec<&String> = named.intersection(moved).collect();
        if !hit.is_empty() && was.get(key).is_some_and(|w| Some(w) == now.get(key)) {
            let names: Vec<&str> = hit.iter().map(|h| h.as_str()).collect();
            out.push(format!(
                "{key} - {} - prose at {}{}",
                names.join(" "),
                at.get(key).map_or(MODAL_DIRS[0], String::as_str),
                fragments_line(&hit, cwd, known)
            ));
        }
    }
    out
}

// The base's description, and one `key - what moved - where the prose lives` line for each named kind.
//
// # Errors
// A registry that does not load, or a file that cannot be read.
pub fn owed(root: &Path) -> Result<(String, Vec<String>), Fail> {
    owed_from(
        root,
        &std::env::current_dir().unwrap_or_default(),
        &registries,
    )
}

// The two registries, each with its kinds: a kind that is refused or has no file fails the whole report.
type Loaded = Vec<(Registry, Vec<FeatureClass>)>;

fn registries(root: &Path) -> Result<Loaded, Fail> {
    let loaded = |r: l7r_gate_research::Result<Vec<FeatureClass>>| {
        r.map_err(|e| format!("{}: {}", e.kind, e.message))
    };
    Ok(vec![
        (HAMLET_REGISTRY, loaded(classes(root))?),
        (SHEET_REGISTRY, loaded(compound_classes(root))?),
    ])
}

// [`owed`], with the directory the fragments are looked for under (`cwd`) and the registries (`load`) given: a test gives a few kinds,
// where the whole registry would need a file of every kind in its fixture.
fn owed_from(
    root: &Path,
    cwd: &Path,
    load: &dyn Fn(&Path) -> Result<Loaded, Fail>,
) -> Result<(String, Vec<String>), Fail> {
    let (base, desc) = base_of(root);
    if base.is_empty() {
        return Ok((desc, Vec::new()));
    }
    let lines = lines_in(&mut Delta::new(root), &base, cwd, load)?;
    Ok((desc, lines))
}

// The lines [`owed`] reports, on the reads of a computation already under way, so that what other families read at the base is not read
// again.
//
// # Errors
// As [`owed`].
pub fn owed_in(delta: &mut Delta) -> Result<Vec<String>, Fail> {
    let base = delta.entry_base();
    let cwd = std::env::current_dir().unwrap_or_default();
    lines_in(delta, &base, &cwd, &registries)
}

// One line for each named class against `base`.
fn lines_in(
    delta: &mut Delta,
    base: &str,
    cwd: &Path,
    load: &dyn Fn(&Path) -> Result<Loaded, Fail>,
) -> Result<Vec<String>, Fail> {
    let root = delta.root().to_path_buf();
    let moved = moved_anchors(delta, base)?;
    if moved.is_empty() {
        return Ok(Vec::new());
    }
    let registries = load(&root)?;
    let mut then = read_in(delta, base);
    let mut known = HashMap::new();
    let mut pairs = Vec::new();
    // Each registry is held against its own files: a compound's `well` and a hamlet's `well` are two modals under one key.
    for (registry, defs) in &registries {
        let mut at = HashMap::new();
        let now = prose_by_key(
            registry,
            &mut |f| read_universal(&root.join(f)),
            Some(&mut at),
        )?;
        let was = prose_by_key(registry, &mut |f| Ok(then.read(f)), None)?;
        let anchors: BTreeMap<String, BTreeSet<String>> = defs
            .iter()
            .map(|fc| {
                (
                    fc.key.clone(),
                    l7r_gate_research::sources::entry_fragments(&fc.entry)
                        .into_iter()
                        .collect(),
                )
            })
            .collect();
        pairs.extend(named_pairs(
            &moved, &anchors, &now, &was, &at, cwd, &mut known,
        ));
    }
    Ok(pairs)
}

// The one-line summary `--why` prints.
fn ruling(desc: &str, lines: &[String]) -> String {
    if lines.is_empty() {
        return format!("no modal's research section moved against {desc}");
    }
    format!("research moved under {} unchanged modal(s) against {desc} - dispatch `entry-drift` at each, then rewrite the prose or record why not in the bypass records", lines.len())
}

// `record entry-owed [--root DIR] [--why]`: one line for each named kind, or with `--why` the summary. It exits 0 either way, 1 where
// DIR is not a git repository or the report fails, and 2 on an argument it cannot read.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let reply = |stdout: String, stderr: String, code: i32| Reply {
        stdout,
        stderr,
        code,
    };
    let (mut root, mut why) = (".".to_owned(), false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--why" => why = true,
            "--root" => match it.next() {
                Some(r) => r.clone_into(&mut root),
                None => return reply(
                    String::new(),
                    "usage: l7r-gate record entry-owed: argument --root: expected one argument\n"
                        .to_owned(),
                    2,
                ),
            },
            other => match other.strip_prefix("--root=") {
                Some(r) => r.clone_into(&mut root),
                None => {
                    return reply(
                        String::new(),
                        format!(
                            "usage: l7r-gate record entry-owed: unrecognized arguments: {other}\n"
                        ),
                        2,
                    )
                }
            },
        }
    }
    let top = git(Path::new(&root), &["rev-parse", "--show-toplevel"])
        .trim()
        .to_owned();
    if top.is_empty() {
        return reply(
            String::new(),
            format!("_entry_owed: {root} is not a git repository\n"),
            1,
        );
    }
    match owed(Path::new(&top)) {
        Ok((desc, lines)) => {
            let body = if why {
                ruling(&desc, &lines)
            } else {
                lines.join("\n")
            };
            let end = if why || !lines.is_empty() { "\n" } else { "" };
            reply(body + end, String::new(), 0)
        }
        Err(e) => reply(String::new(), e + "\n", 1),
    }
}

#[cfg(test)]
mod tests;
