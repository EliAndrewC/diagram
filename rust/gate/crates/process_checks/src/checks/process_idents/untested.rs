// An ident's `untested_by_design` list as text: what an entry covers, the list folded (`check process-idents --fold-untested
// <IDENT>`, `make process-untested-fold IDENT=`) and two sides' lists merged (the `land_carry` crate's carry rules).
//
// An entry names a test (`<file>::<test>`), a file or a directory, and covers every test under it ([`covers`]).
//
// THE FOLD ([`run`]): two or more entries of one why become one naming their file, where every test of it that cites no rule of the
// ident is listed for that why, or their `tests/` directory of a Rust crate, where no test under it cites a rule and all are listed
// for that why - the outermost such directory, never one above a `tests/`, so no entry comes to cover a crate. A file holding a test
// that cites a rule is folded too, since many entries stand in such files, one reason a file. The cost: a later test of a folded
// place that states nothing passes under its reason. A lone entry is never widened, and a second run changes nothing.
//
// THE MERGE ([`merged`]): by whole entry, keyed by the `tests` it names, as a set - one either side added kept, one either side took
// out gone, one both changed differently stopped - and an added entry left out where another kept one covers it for the same why.
//
// The merge takes the file's `triggers` the same way, each keyed by its kind, task and rule, since every process change adds its own
// look to that list, and two that landed side by side stopped the later one's hand-in. A merged list is laid an entry a line.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use super::tested::{stated, Listed, DESIGN};
use super::{place, refs, rules};
use crate::checks::Outcome;

// Whether the entry naming `entry` covers the test `name` of `file`: it names the test, its file or a directory above it.
pub(super) fn covers(entry: &str, file: &str, name: &str) -> bool {
    let under = |dir: &str| {
        file.strip_prefix(dir.trim_end_matches('/'))
            .is_some_and(|rest| rest.starts_with('/'))
    };
    entry == file
        || entry
            .strip_prefix(file)
            .and_then(|rest| rest.strip_prefix("::"))
            == Some(name)
        || under(entry)
}

// Whether the entry naming `wide` covers everything the one naming `narrow` does, and is not the same.
fn wider(wide: &str, narrow: &str) -> bool {
    let (file, name) = narrow.split_once("::").unwrap_or((narrow, ""));
    wide != narrow && covers(wide, file, name)
}

// The key of an ident's list of triggers.
const TRIGGERS: &str = "triggers";

// One entry: its text as the file holds it, and its value.
#[derive(Clone)]
struct Entry {
    raw: String,
    value: Value,
}

impl Entry {
    fn field(&self, key: &str) -> &str {
        self.value[key].as_str().unwrap_or_default()
    }

    // What tells it from the others: the tests it names, or a trigger's kind, task and rule, or the whole of one that has neither.
    fn key(&self) -> String {
        let named = |key: &str| self.value[key].as_str();
        match (named("tests"), named("task"), named("rule")) {
            (Some(tests), _, _) => tests.to_owned(),
            (None, Some(task), Some(rule)) => format!("{} {task} {rule}", self.field("kind")),
            _ => self.value.to_string(),
        }
    }
}

// An `ident.json`'s text cut in two: the file with its list `name` empty (`[]`), and the list's entries; no entries where it has no
// such list.
fn cut(text: &str, name: &str) -> Result<(String, Vec<Entry>), String> {
    let Some(at) = opening(text, name) else {
        return Ok((text.to_owned(), Vec::new()));
    };
    let mut entries = Vec::new();
    let mut rest = text[at..].trim_start();
    while !rest.starts_with(']') {
        let mut values = serde_json::Deserializer::from_str(rest).into_iter::<Value>();
        let value = match values.next() {
            Some(Ok(value)) => value,
            Some(Err(e)) => return Err(format!("its {name} list does not parse: {e}")),
            None => return Err(format!("its {name} list has no end")),
        };
        let end = values.byte_offset();
        entries.push(Entry {
            raw: rest[..end].to_owned(),
            value,
        });
        rest = rest[end..].trim_start();
        rest = rest.strip_prefix(',').unwrap_or(rest).trim_start();
    }
    Ok((format!("{}{rest}", &text[..at]), entries))
}

// Where the list's first entry may stand: past the `[` of the line opening with its key, none where the file has no list.
fn opening(text: &str, name: &str) -> Option<usize> {
    let key = format!("\"{name}\"");
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with(&key) {
            return line.find('[').map(|n| at + n + 1);
        }
        at += line.len();
    }
    None
}

// [`cut`]'s two parts put together again, one entry after another; a file holding no list, one side having taken it out whole, given
// it back as its last key.
fn joined(rest: &str, entries: &[Entry], name: &str) -> String {
    if entries.is_empty() {
        return rest.to_owned();
    }
    let list: Vec<&str> = entries.iter().map(|e| e.raw.as_str()).collect();
    let list = format!("\n    {}\n  ", list.join(",\n    "));
    if let Some(at) = opening(rest, name) {
        return format!("{}{list}{}", &rest[..at], &rest[at..]);
    }
    let (body, end) = rest.split_at(rest.rfind('}').unwrap_or(rest.len()));
    format!("{},\n  \"{name}\": [{list}]\n{end}", body.trim_end())
}

// The three sides' entries merged as a set (the module's doc): ours in their order, then the ones theirs added.
fn by_entry([base, ours, theirs]: [&[Entry]; 3], name: &str) -> Result<Vec<Entry>, String> {
    // two entries of one key in one side cannot be told apart, and the later would be dropped
    for side in [base, ours, theirs] {
        for (n, e) in side.iter().enumerate() {
            let twin = |x: &Entry| x.key() == e.key() && x.value != e.value;
            if side[..n].iter().any(twin) {
                return Err(format!(
                    "its {name} list holds {} twice, differently",
                    e.key()
                ));
            }
        }
    }
    let find = |side: &[Entry], key: &str| side.iter().find(|e| e.key() == key).cloned();
    let mut seen = BTreeSet::new();
    let mut kept = Vec::new();
    for e in ours.iter().chain(theirs) {
        let key = e.key();
        if !seen.insert(key.clone()) {
            continue;
        }
        let [b, o, t] = [base, ours, theirs].map(|side| find(side, &key));
        let same = |x: &Option<Entry>, y: &Option<Entry>| {
            x.as_ref().map(|e| &e.value) == y.as_ref().map(|e| &e.value)
        };
        let taken = if same(&o, &t) || same(&t, &b) {
            o
        } else if same(&o, &b) {
            t
        } else {
            return Err(format!(
                "both sides changed the {name} entry {key}, differently"
            ));
        };
        kept.extend(taken);
    }
    let stands = kept.clone();
    kept.retain(|e| {
        find(base, &e.key()).is_some()
            || !stands.iter().any(|w| {
                wider(w.field("tests"), e.field("tests")) && w.field("why") == e.field("why")
            })
    });
    Ok(kept)
}

// The `ident.json` two sides changed, from its three `sides` - base, ours, theirs: its two lists by whole entry, the rest by `text`,
// a merge of three texts.
//
// # Errors
// Why it is left to a hand: an entry both sides changed differently, a list that does not parse, `text`'s own stop, or a merge that
// is no JSON.
pub fn merged(
    sides: [&str; 3],
    text: &dyn Fn(&[String; 3]) -> Result<String, String>,
) -> Result<String, String> {
    let mut rest = sides.map(str::to_owned);
    let mut lists = Vec::new();
    for name in [DESIGN, TRIGGERS] {
        let mut of = Vec::new();
        for side in &mut rest {
            let (left, entries) = cut(side, name)?;
            *side = left;
            of.push(entries);
        }
        lists.push((name, by_entry([&of[0], &of[1], &of[2]], name)?));
    }
    let whole = lists
        .iter()
        .fold(text(&rest)?, |all, (name, list)| joined(&all, list, name));
    serde_json::from_str::<Value>(&whole)
        .map_err(|e| format!("the two sides' merge is no JSON: {e}"))?;
    Ok(whole)
}

// The directories a fold may name that hold `file`, outermost first: each at or under a `tests/` of a crate's `src/`.
fn directories(file: &str) -> Vec<String> {
    let Some((krate, under)) = file.split_once("/src/") else {
        return Vec::new();
    };
    let parts: Vec<&str> = under.split('/').collect();
    let dirs = &parts[..parts.len() - 1];
    let Some(first) = dirs.iter().position(|d| *d == "tests") else {
        return Vec::new();
    };
    (first..dirs.len())
        .map(|n| format!("{krate}/src/{}/", dirs[..=n].join("/")))
        .collect()
}

// Each file or directory of `tests` that one entry can name, with its why: every test of a file that cites no rule (`cites`) is
// covered for that one why, and a directory's every test, none of which cites one.
fn units(
    tests: &[Listed],
    cites: &dyn Fn(&Listed) -> bool,
    entries: &[Entry],
) -> Vec<(String, String)> {
    // each place's why while one covers every test read under it, none once one does not, and the files under it
    let mut places: BTreeMap<String, (Option<String>, BTreeSet<&str>)> = BTreeMap::new();
    for t in tests {
        let why = entries
            .iter()
            .find(|e| covers(e.field("tests"), &t.file, &t.name))
            .map(|e| e.field("why").to_owned())
            .filter(|w| !w.trim().is_empty() && !cites(t));
        let mut at = directories(&t.file);
        // a test that cites a rule stops its directories being folded into one entry, but not its file
        if !cites(t) {
            at.push(t.file.clone());
        }
        for p in at {
            let (stands, files) = places
                .entry(p)
                .or_insert_with(|| (why.clone(), BTreeSet::new()));
            if *stands != why {
                *stands = None;
            }
            files.insert(&t.file);
        }
    }
    // a directory of one file is that file's entry
    let whole: Vec<(String, String)> = places
        .into_iter()
        .filter(|(p, (_, files))| !p.ends_with('/') || files.len() > 1)
        .filter_map(|(p, (why, _))| Some((p, why?)))
        .collect();
    whole
        .iter()
        .filter(|(p, _)| !whole.iter().any(|(w, _)| wider(w, p)))
        .cloned()
        .collect()
}

// `entries` with two or more that one of `units` covers for its why put as that one entry, where the first stood.
fn folded(entries: &[Entry], units: &[(String, String)]) -> Vec<Entry> {
    let of = |(p, why): &(String, String), e: &Entry| {
        wider(p, e.field("tests")) && why == e.field("why")
    };
    let units: Vec<&(String, String)> = units
        .iter()
        .filter(|u| entries.iter().filter(|e| of(u, e)).count() > 1)
        .collect();
    let mut put = BTreeSet::new();
    let mut out = Vec::new();
    for e in entries {
        match units.iter().find(|u| of(u, e)) {
            None => out.push(e.clone()),
            Some((p, why)) => {
                if put.insert(p) {
                    let value = serde_json::json!({"tests": p, "why": why});
                    let raw = format!(
                        "{{\"tests\": {}, \"why\": {}}}",
                        value["tests"], value["why"]
                    );
                    out.push(Entry { raw, value });
                }
            }
        }
    }
    out
}

// `--fold-untested <name>` over the tree at `root`: the ident's list folded (the module's doc), its `refs.json` written again after.
pub(super) fn run(root: &Path, name: &str) -> Outcome {
    let at = format!("{}ident.json", place(name));
    let head = format!("check-process-idents: --fold-untested {name}:");
    let read = std::fs::read_to_string(root.join(&at))
        .map_err(|e| e.to_string())
        .and_then(|text| Ok((cut(&text, DESIGN)?, text)));
    let ((rest, entries), text) = match read {
        Ok(read) => read,
        Err(why) => return Outcome::usage(&format!("{head} {at} cannot be read: {why}\n")),
    };
    let cited = super::cite::read(root);
    let tests = super::tested::listed(
        root,
        &refs::Scan::read(root, &cited, &[name], None).code(name),
    );
    let card = rules::card(root, name, &mut Vec::new());
    let units = units(&tests, &|t| stated(name, &card, t), &entries);
    let list = folded(&entries, &units);
    let counts = format!("{} entries, {} after the fold", entries.len(), list.len());
    if list.len() == entries.len() {
        return Outcome::out(format!("{head} nothing to fold - {counts}\n"));
    }
    let new = joined(&rest, &list, DESIGN);
    match std::fs::write(root.join(&at), &new) {
        Ok(()) => {
            let refs = refs::run(root, name);
            Outcome {
                stdout: format!(
                    "{head} {at} written - {counts}, {} bytes to {}\n{}",
                    text.len(),
                    new.len(),
                    refs.stdout
                ),
                ..refs
            }
        }
        Err(why) => Outcome::refuse(format!("{head} {at} was not written: {why}\n")),
    }
}
