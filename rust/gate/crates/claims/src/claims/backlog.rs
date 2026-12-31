// The research backlog: every decision recorded UNRESEARCHED - not yet searched, a guess drawn meanwhile - listed by the code
// file it belongs to, so the work on a stage can end with the items that stage touched. An entry is a claim of the code (`<label>
// - UNRESEARCHED[ <file>#<id>]`) or an item tagged on a page (`data-label="UNRESEARCHED"`). A page item belongs to the files of
// the claims that name it; one no claim names is listed under its page. `make claims-report`'s UNRESEARCHED list is this list's
// claims, unscoped.
//
// EACH ENTRY HAS ITS TASK: a standalone one of the type Research, which waits for the research switch, so that a decision drawn on a
// guess never keeps its feature open (the GM, 2026-12-25). The list names it at the entry's end. A hand-in files the entries of the files
// its work changed that no task holds ([`filed`]), one task a code file; `make research-backlog FILE=1` files every one.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::index;
use super::item_labels::{every_tag, tags_of};
use super::own_units::units_in;
use super::units::{rel, rglob, walked};
use crate::record::args::{given_root, parse, Spec};
use crate::reviews::closing::follow_ups::{self, Item, Kind};
use crate::Reply;
use karo_gate_core::split_doc::head_of;

// The work budget, whose stages a `STAGE=` names.
const BUDGET: &str = "rust/gate/crates/trials/work-budget.json";
// The label the backlog lists.
const LABEL: &str = "UNRESEARCHED";
// A stage's function, which marks the crate holding the stages.
static STAGE_FN: LazyLock<Regex> = LazyLock::new(|| crate::record::re(r"\bfn stage_[a-z_]+\b"));

// What `STAGE=` narrows the backlog to: a stage's own module and the stage crate's shared files (its driver), or a path glob over
// the code files and pages.
pub enum Scope {
    All,
    Stage {
        name: String,
        own: Vec<String>,
        shared: Vec<String>,
    },
    Glob(String),
}

impl Scope {
    // Whether a code file or a page is in scope.
    #[must_use]
    pub fn holds(&self, path: &str) -> bool {
        match self {
            Self::All => true,
            Self::Stage { own, shared, .. } => own.iter().chain(shared).any(|f| f == path),
            Self::Glob(g) => glob(g).is_match(path).unwrap_or(false),
        }
    }

    // The heading a code file's entries stand under: a shared file says so.
    fn heading(&self, path: &str) -> String {
        match self {
            Self::Stage { shared, .. } if shared.iter().any(|f| f == path) => {
                format!("{path} (shared: no stage's own module - its stage's entries among them)")
            }
            _ => path.to_owned(),
        }
    }

    fn named(&self) -> String {
        match self {
            Self::All => String::new(),
            Self::Stage { name, .. } => format!(" in stage {name}"),
            Self::Glob(g) => format!(" in {g}"),
        }
    }
}

// A path glob as a pattern: `**` any path, `*` and `?` within one component.
fn glob(g: &str) -> Regex {
    let mut out = String::from("^");
    let mut chars = g.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '*' if chars.peek() == Some(&'*') => {
                chars.next();
                out.push_str(".*");
            }
            '*' => out.push_str("[^/]*"),
            '?' => out.push_str("[^/]"),
            c => out.push_str(&fancy_regex::escape(&c.to_string())),
        }
    }
    out.push('$');
    crate::record::re(&out)
}

// An entry as a task holds it: its key, the file its task is filed for, and the guess drawn meanwhile.
struct Entry {
    path: String,
    item: Item,
}

// Every entry of the backlog, claims before page items. A page item stands with the first file whose claim names it, or its page.
fn entries(root: &Path, cur: &index::Cur) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut named: BTreeMap<String, String> = BTreeMap::new();
    for r in cur.iter() {
        for (page, id) in &r.claim.items {
            named
                .entry(format!("{page}#{id}"))
                .or_insert_with(|| r.unit.path.clone());
        }
        if r.claim.backing == LABEL {
            out.push(Entry {
                path: r.unit.path.clone(),
                item: Item {
                    key: r.key.clone(),
                    said: r.claim.account.clone(),
                },
            });
        }
    }
    for (page, it) in every_tag(root) {
        if it.label != LABEL {
            continue;
        }
        let key = format!("{page}#{}", it.id);
        let path = named.get(&key).cloned().unwrap_or(page);
        let guess = it.guess.trim();
        let said = if guess.is_empty() { &it.block } else { guess };
        out.push(Entry {
            path,
            item: Item {
                key,
                said: said.to_owned(),
            },
        });
    }
    out
}

// The task that holds each of `entries`, by key. One whose file or page moved is held still by the task that names its old path: the
// part of the key after it is the same, and no entry has the old key.
fn holders(root: &Path, entries: &[Entry]) -> Result<BTreeMap<String, String>, String> {
    let held = follow_ups::held(root)?;
    let gone: BTreeMap<&str, &String> = held
        .iter()
        .filter(|(key, _)| !entries.iter().any(|e| e.item.key == **key))
        .map(|(key, id)| (within(key), id))
        .collect();
    let of = |key: &str| held.get(key).or_else(|| gone.get(within(key)).copied());
    Ok(entries
        .iter()
        .filter_map(|e| Some((e.item.key.clone(), of(&e.item.key)?.clone())))
        .collect())
}

// An entry's `key` less the path of its file: the unit and the label, or the page item's id.
fn within(key: &str) -> &str {
    key.split_once("::")
        .or_else(|| key.split_once('#'))
        .map_or(key, |(_, rest)| rest)
}

// The key of every entry the files `asked` could bring: the claims of their own units, the items those claims name, and the items of the
// pages among them. It may name one that is another file's to bring, never leave one out, and it reads those files' crates and pages
// alone, where [`entries`] reads every source and every page.
fn keys_in(root: &Path, asked: &BTreeSet<String>) -> Result<BTreeSet<String>, String> {
    let mut keys = BTreeSet::new();
    let mut named: BTreeSet<String> = BTreeSet::new();
    let mut pages = asked.clone();
    for (unit, _) in units_in(root, asked)? {
        for claim in &unit.claims {
            if claim.backing == LABEL {
                keys.insert(unit.key(claim));
            }
            for (page, id) in &claim.items {
                named.insert(format!("{page}#{id}"));
                pages.insert(page.clone());
            }
        }
    }
    for page in &pages {
        for (_, it) in tags_of(root, page).iter().filter(|(_, i)| i.label == LABEL) {
            let key = format!("{page}#{}", it.id);
            if asked.contains(page) || named.contains(&key) {
                keys.insert(key);
            }
        }
    }
    Ok(keys)
}

// Files the entries that no task holds, one task a file: those of the files `only` names, or with none every one. `from` says whose work
// made the calls ("" where that is not known). A line for each task filed.
//
// # Errors
// The claims, or the standalone tasks, cannot be read, or a task cannot be written.
// PROCESS: RESEARCH_WAITS_ON_SWITCH.follow_up_filed
pub fn filed(root: &Path, only: Option<&[String]>, from: &str) -> Result<Vec<String>, String> {
    // a split document's claims stand under its head, so a changed part asks for its head's
    let asked: Option<BTreeSet<String>> = only.map(|files| {
        let heads = files.iter().filter_map(|p| head_of(p));
        files.iter().cloned().chain(heads).collect()
    });
    // most changes bring no decision that wants a task, and the whole walk is asked only of one that may
    if let Some(asked) = &asked {
        let keys = keys_in(root, asked)?;
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let held = follow_ups::held(root)?;
        if keys.iter().all(|k| held.contains_key(k)) {
            return Ok(Vec::new());
        }
    }
    let cur = index::current(root, &root.join(index::QUESTIONS))?;
    let entries = entries(root, &cur);
    let holders = holders(root, &entries)?;
    let named = |p: &String| asked.as_ref().is_none_or(|a| a.contains(p));
    let mut left: BTreeMap<String, Vec<Item>> = BTreeMap::new();
    for e in entries {
        // a page item is the change's where its page is, too
        let page = e.item.key.split('#').next().unwrap_or_default().to_owned();
        let asked = named(&e.path) || named(&page);
        if asked && !holders.contains_key(&e.item.key) {
            left.entry(e.path).or_default().push(e.item);
        }
    }
    let mut out = Vec::new();
    for (path, items) in left {
        let n = items.len();
        let title = format!("research: {n} decision(s) of {path} drawn on a best guess, UNRESEARCHED, looked up in the sources");
        let about = "Each was drawn on a best guess so that the work could go on; its page gets what a search finds, and the drawing is mended where it was wrong.";
        let whose = if from.is_empty() {
            String::new()
        } else {
            format!(" by {from}")
        };
        let call = format!("Decided{whose} without a search, so that the work could go on. The call made on each is in its own words below, and stands on our maps until this is done. A source that gives another size, place or use, for the settings the page is about, shows it wrong. For each: search (`docs/process/RESEARCH_BEFORE_GUESS/`), write what is found on its page, and relabel the decision ATTESTED or GUESS, the drawing changed where it was wrong.");
        let id = follow_ups::file(root, Kind::Research, (&title, about), &call, &items)?;
        out.push(format!(
            "{id} filed: it holds {n} UNRESEARCHED decision(s) of {path}"
        ));
    }
    Ok(out)
}

// The backlog's text: its head line, then each code file (or page no claim names) with its claims and items, each with the task that
// holds it.
fn render(root: &Path, cur: &index::Cur, scope: &Scope) -> Result<String, String> {
    let holders = holders(root, &entries(root, cur))?;
    let by = |key: &str| {
        let id = holders.get(key);
        id.map_or(" [no task]".to_owned(), |id| format!(" [{id}]"))
    };
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut claims = 0;
    // (page, id) -> the files of the claims naming it
    let mut named: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for r in cur.iter() {
        for item in &r.claim.items {
            named
                .entry(item.clone())
                .or_default()
                .push(r.unit.path.clone());
        }
        if r.claim.backing == LABEL && scope.holds(&r.unit.path) {
            claims += 1;
            groups
                .entry(scope.heading(&r.unit.path))
                .or_default()
                .push(format!(
                    "  claim  {} - {}{}",
                    r.key,
                    r.claim.account,
                    by(&r.key)
                ));
        }
    }
    let mut items = 0;
    for (page, it) in every_tag(root)
        .into_iter()
        .filter(|(_, i)| i.label == LABEL)
    {
        let shown = if it.guess.trim().is_empty() {
            &it.block
        } else {
            &it.guess
        };
        let key = format!("{page}#{}", it.id);
        let line = format!("  item   {key} - {shown}{}", by(&key));
        let mut files = named
            .get(&(page.clone(), it.id.clone()))
            .cloned()
            .unwrap_or_default();
        files.sort();
        files.dedup();
        let mut homes: Vec<String> = files
            .iter()
            .filter(|f| scope.holds(f))
            .map(|f| scope.heading(f))
            .collect();
        // an item no claim names, or one whose page alone a glob holds, is listed under its page
        if homes.is_empty() && scope.holds(&page) {
            homes.push(if files.is_empty() {
                format!("{page} (no claim names the item)")
            } else {
                page.clone()
            });
        }
        if !homes.is_empty() {
            items += 1;
        }
        for h in homes {
            groups.entry(h).or_default().push(line.clone());
        }
    }
    let mut lines = vec![format!(
        "research-backlog: {claims} UNRESEARCHED claim(s), {items} UNRESEARCHED page item(s){} - not yet searched, a guess drawn meanwhile: work a stage's own at its end (feature 451 T236; make research-backlog STAGE=<stage or path glob>)",
        scope.named()
    )];
    for (home, entries) in groups {
        lines.push(home);
        lines.extend(entries);
    }
    Ok(lines.join("\n") + "\n")
}

// The work budget's stages, read from `rust/gate/crates/trials/work-budget.json`; none where it does not read.
fn stages(root: &Path) -> Vec<String> {
    std::fs::read_to_string(karo_text::settings_dir::at(root, BUDGET))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| {
            v.get("stages")?
                .as_object()
                .map(|m| m.keys().cloned().collect())
        })
        .unwrap_or_default()
}

// The Rust files the claims walk reads, relative to `root`, with their text.
fn sources(root: &Path) -> Vec<(String, String)> {
    let base = root.join("rust");
    let mut out: Vec<(String, String)> = rglob(&base, ".rs")
        .iter()
        .filter(|p| walked(&rel(p, &base)))
        .map(|p| (rel(p, root), std::fs::read_to_string(p).unwrap_or_default()))
        .collect();
    out.sort();
    out
}

// A file's crate: its path up to `/src/`.
fn crate_of(path: &str) -> &str {
    path.find("/src/").map_or(path, |i| &path[..i])
}

// Whether a file is in a stage's own module: `<stage>.rs` or a file under `<stage>/`, a form's stage (`field.polder`) its stage's.
fn in_module(path: &str, stage: &str) -> bool {
    let stage = stage.split_once('.').map_or(stage, |(s, _)| s);
    let parts: Vec<&str> = path.split('/').collect();
    parts[..parts.len() - 1].contains(&stage)
        || parts.last() == Some(&format!("{stage}.rs").as_str())
}

// A stage's scope: its own module and the shared files, in the crates that define a `stage_<name>` function. Those crates alone,
// because another crate can have a module of a stage's name: `rust/building_maps`'s `labels/` is building-map code, not the stage
// `labels`. The shared files are those no stage's module holds, the driver among them: it defines every `stage_<name>` and draws
// for several (`driver.rs::draw_field`), so a stage's end sees the shared code it touched. The work budget's `stage_files` would
// not do: it can name the driver alone and leave out a stage's own module.
fn stage_scope(root: &Path, stage: &str, stages: &[String]) -> Scope {
    let files = sources(root);
    let crates: Vec<&str> = files
        .iter()
        .filter(|(_, text)| STAGE_FN.is_match(text).unwrap_or(false))
        .map(|(p, _)| crate_of(p))
        .collect();
    let ours: Vec<&String> = files
        .iter()
        .map(|(p, _)| p)
        .filter(|p| crates.contains(&crate_of(p)))
        .collect();
    let own = ours
        .iter()
        .filter(|p| in_module(p, stage))
        .map(|p| (*p).clone())
        .collect();
    let shared = ours
        .iter()
        .filter(|p| !stages.iter().any(|s| in_module(p, s)))
        .map(|p| (*p).clone())
        .collect();
    Scope::Stage {
        name: stage.to_owned(),
        own,
        shared,
    }
}

// `karo-gate research-backlog --root <root> [--stage <stage or path glob>] [--file]`.
#[must_use]
pub fn backlog_cli(args: &[String]) -> Reply {
    let reply = |stdout: String, stderr: String, code: i32| Reply {
        stdout,
        stderr,
        code,
    };
    let file = args.iter().any(|a| a == "--file");
    let args: Vec<String> = args.iter().filter(|a| *a != "--file").cloned().collect();
    let p = match parse(&args, &[Spec::value("--root"), Spec::value("--stage")]) {
        Ok(p) => p,
        Err(why) => return super::usage("karo-gate research-backlog", &why),
    };
    let root = match given_root(p.text("--root", ".")) {
        Ok(root) => root,
        Err(said) => return said,
    };
    let scope = match p.text("--stage", "") {
        "" => Scope::All,
        s => {
            let known = stages(&root);
            if known.iter().any(|n| n == s) {
                stage_scope(&root, s, &known)
            } else if s.contains(['/', '*', '?']) {
                Scope::Glob(s.to_owned())
            } else {
                return reply(String::new(), format!("research-backlog: STAGE={s} names no stage of rust/gate/crates/trials/work-budget.json's and is no path glob: give a stage (`STAGE=seat`) or a path glob (`STAGE='rust/phases/src/seat*'`)\n"), 2);
            }
        }
    };
    if file {
        return match filed(&root, None, "") {
            Ok(said) if said.is_empty() => reply(
                "research-backlog: nothing to file, each entry has its task\n".to_owned(),
                String::new(),
                0,
            ),
            Ok(said) => reply(said.join("\n") + "\n", String::new(), 0),
            Err(why) => reply(String::new(), format!("research-backlog: {why}\n"), 1),
        };
    }
    let said = index::current(&root, &root.join(index::QUESTIONS))
        .and_then(|cur| render(&root, &cur, &scope));
    match said {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(
            String::new(),
            format!("research-backlog: the claims could not be read\n{why}\n"),
            1,
        ),
    }
}

#[cfg(test)]
mod tests;
