// An ident's references, `docs/process/<IDENT>/refs.json`. `check process-idents --refs <IDENT>` (`make process-refs IDENT=`) writes it,
// since a list of citers kept by hand would go out of date. The check assembles it afresh on every run and refuses a new-layout ident
// whose file is missing, whose `names` differ or which lacks a list. An old-layout ident has none: the target exits 2 on one, or on an
// ident with no directory.
//
// Its four lists:
// - `citations`: every `PROCESS:` citation of the ident, as `cite.rs` reads them, by file and the line as written. No line number is
//   given, so an edit above a citation leaves the file fresh.
// - `named_by`: every file outside `docs/process/<IDENT>/` naming the ident as a whole word ([`Scan`]).
// - `names`: what the ident's own files name, with the file naming it: each path outside the ident's directory that git holds (a file,
//   or a directory holding one), written from the tree's top, and each feature and task id, `<three digits> T<digits>`.
// - `rules`: each `<IDENT>.<rule>` outside its directory, with its file and no line (`rules.rs`).
//
// No file under `specs/` is read for `citations`, `named_by` or `rules`: the entries from there were many, and a filing that changes
// `specs/` alone would rewrite the lists. `names` keeps a path there, since that is the decision pointing out to it.
//
// Those three are read from files outside the ident's directory, so they are derived and unchecked: written for their reader, and
// never compared by [`stale`]. The file's first key, `derived_unchecked`, says so. `names` alone is compared, and a derived list that is
// missing is refused.
//
// A file is read where git tracks it or would (untracked, not ignored), as the citations' reader reads one, so committing the same
// files changes nothing. `refs.json` is left out of its own scan. Each list is sorted and nothing is dated, so a second run writes the
// same bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_process_claims::process::each::each;
use serde_json::{json, Value};

use super::rules::Reference;
use super::{cite, place, DIR};
use crate::checks::decision_quiz::bundles::code;
use crate::checks::Outcome;

mod kept;
mod refresh;
use refresh::listed_in;
pub(super) use refresh::{
    citers, moves, placed_named, reached, refresh, regenerate, settle, settle_since, shared, since,
    stands, Moves,
};

// The generated file's name in an ident's directory.
pub(super) const FILE: &str = "refs.json";

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.specs_left_out
// The features' directory at the tree's top, whose files' references to an ident are not collected.
pub(super) const SPECS: &str = "specs/";

// The four lists, in the file's order.
const LISTS: [&str; 4] = ["citations", "named_by", "names", "rules"];

// A feature and task id, `461 T148` or `F461.T148`, or a standalone task's, `S12`.
pub(super) static ID: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"\b(?:F?(\d{3})[ .]T|S)(\d+)[a-z]?\b")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// One reference an ident's own file names: a path, or a feature and task id sorted by its numbers, `461 T9` before `461 T10`,
// and written as it stands.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Named {
    Path(String),
    Id(u32, u32, String),
}

impl Named {
    fn text(&self) -> &str {
        match self {
            Self::Path(p) => p,
            Self::Id(.., written) => written,
        }
    }
}

// The tree read once a run for its new-layout idents' references: its citations, its files and paths, and one search for every
// ident's name, from whose lines each ident's `named_by` and `<IDENT>.<rule>` references are told apart in process. A search for each
// list of each ident took many seconds, and its cost would grow with every ident.
pub(super) struct Scan<'a> {
    cited: &'a [cite::Citation],
    // Each ident's citations, file and line as written, where they were told from a base's lists and not read (`kept.rs`).
    kept: Option<BTreeMap<String, Vec<(String, String)>>>,
    // Each ident's `names` as a base's list holds it, where the change moves none of its own files (`kept.rs`).
    still: BTreeMap<String, Value>,
    // Every file git tracks or would (untracked, not ignored), sorted.
    files: Vec<String>,
    // Those files and the directories holding them.
    paths: Paths,
    // Each ident's files naming it as a whole word, its own directory's among them.
    named_by: BTreeMap<String, BTreeSet<String>>,
    // Each ident's `<IDENT>.<rule>` references, in the grep's order.
    rules: BTreeMap<String, Vec<Reference>>,
}

impl<'a> Scan<'a> {
    // The tree at `root` read for `names`; nothing asked of git where there are none. With `change`, the files a change is made of, the
    // search leaves out each file the change does not hold and no stored `refs.json` lists ([`listed_in`]): such a file named none of
    // `names` when the lists were written, and stands as it did. This reads a quarter of the text. A stored list may lack a file, as no
    // check compares it, so a judgment over it is a builder's alone, and what lands reads every file.
    pub(super) fn read(
        root: &Path,
        cited: &'a [cite::Citation],
        names: &[&str],
        change: Option<&[String]>,
    ) -> Self {
        let mut scan = Self {
            cited,
            kept: None,
            still: BTreeMap::new(),
            files: Vec::new(),
            paths: Paths::default(),
            named_by: names
                .iter()
                .map(|n| ((*n).to_owned(), BTreeSet::new()))
                .collect(),
            rules: names
                .iter()
                .map(|n| ((*n).to_owned(), Vec::new()))
                .collect(),
        };
        if names.is_empty() {
            return scan;
        }
        scan.files = karo_base::untracked::with_tracked(root, &[]).unwrap_or_default();
        scan.paths = Paths::of(&scan.files);
        let within = change.and_then(|c| listed_in(root, names, c));
        scan.grep(root, names, within.as_ref());
        scan
    }

    // The one search: every line outside `SPECS` naming any of `names` as a whole word ([`held`], git's `-w`), in the files the scan
    // lists, side by side (`each`). A binary file, one with a NUL in its first bytes as git tells it, is read whole for the names and
    // never for a rule. A link and a file gone from the disk are passed over, as `git grep` passes them.
    //
    // It is not `git grep`: that took 5 s for these names over 180 MB on the machine as it stands, by one pattern of all of them, and
    // over ten times that by a pattern each, where reading the files and looking their words up takes a fraction of a second.
    fn grep(&mut self, root: &Path, names: &[&str], within: Option<&BTreeSet<String>>) {
        #[cfg(test)]
        super::asked("grep");
        let known: BTreeSet<&str> = names.iter().copied().collect();
        // a stored list leaves out its ident's own files
        let own = |f: &str| {
            let rest = f.strip_prefix(DIR).and_then(|r| r.strip_prefix('/'));
            rest.and_then(|r| r.split_once('/'))
                .is_some_and(|(name, _)| known.contains(name))
        };
        let files: Vec<String> = self
            .files
            .iter()
            .filter(|f| !f.starts_with(SPECS))
            .filter(|f| within.is_none_or(|w| own(f) || w.contains(*f)))
            .cloned()
            .collect();
        let found = each(&files, |file| naming(&root.join(file), &known));
        for (file, naming) in files.iter().zip(found) {
            self.take(file, naming);
        }
        for refs in self.rules.values_mut() {
            refs.sort_by(|a, b| (&a.file, &a.rule).cmp(&(&b.file, &b.rule)));
        }
    }

    // What `file` names, `naming`, put in its idents' lists, the rules not yet in their order.
    fn take(&mut self, file: &str, naming: Naming<'_>) {
        for (line, name, rules) in naming {
            self.named(name, file);
            if let Some(refs) = self.rules.get_mut(name) {
                refs.extend(rules.into_iter().map(|rule| Reference {
                    file: file.to_owned(),
                    line: line.to_string(),
                    rule,
                }));
            }
        }
    }

    fn named(&mut self, name: &str, file: &str) {
        if let Some(files) = self.named_by.get_mut(name) {
            files.insert(file.to_owned());
        }
    }

    // The scan brought up to `file` as just written, `text` its text, with no second grep: whether the file is new to it, and each
    // ident whose lists that moves, which is one the file begins or stops naming, or names other rules of.
    fn wrote(&mut self, file: &str, text: &str) -> (bool, Vec<String>) {
        let mut moved = Vec::new();
        let known: BTreeSet<&str> = self.rules.keys().map(String::as_str).collect();
        let holds: BTreeSet<String> = held(text.as_bytes(), &known)
            .into_iter()
            .map(str::to_owned)
            .collect();
        for (name, files) in &mut self.named_by {
            let named = holds.contains(name);
            let was = files.contains(file);
            if named {
                files.insert(file.to_owned());
            } else {
                files.remove(file);
            }
            let refs = self.rules.entry(name.clone()).or_default();
            let rules = |refs: &[Reference]| -> BTreeSet<String> {
                let of = refs.iter().filter(|r| r.file == file);
                of.map(|r| r.rule.clone()).collect()
            };
            let before = rules(refs);
            refs.retain(|r| r.file != file);
            // a rule is named only where its ident is
            for (at, line) in text.lines().enumerate().filter(|_| named) {
                let found = super::rules::in_line(name, line);
                refs.extend(found.into_iter().map(|rule| Reference {
                    file: file.to_owned(),
                    line: (at + 1).to_string(),
                    rule,
                }));
            }
            refs.sort_by(|a, b| (&a.file, &a.rule).cmp(&(&b.file, &b.rule)));
            if was != named || before != rules(refs) {
                moved.push(name.clone());
            }
        }
        let at = self.files.binary_search_by(|f| f.as_str().cmp(file));
        if let Err(at) = at {
            self.files.insert(at, file.to_owned());
            self.paths.insert(file);
        }
        (at.is_err(), moved)
    }

    // The files citing `name` as the tree stands, each once: each file with a `PROCESS:` citation of it, then each code file naming a
    // rule of it. They are not taken from the stored `refs.json`: the hand-in writes that, so in a builder's tree it lacks a citation
    // the work has just added.
    pub(super) fn code(&self, name: &str) -> Vec<String> {
        let cited = self
            .cited
            .iter()
            .filter(|c| c.names.iter().any(|n| n == name))
            .map(|c| &c.path);
        let kept = self.kept.iter().filter_map(|k| k.get(name)).flatten();
        let cited = cited.chain(kept.map(|(file, _)| file));
        let ruled = self.rules(name).iter().map(|r| &r.file).filter(|f| code(f));
        let mut files: Vec<String> = Vec::new();
        for f in cited.chain(ruled) {
            if !files.contains(f) {
                files.push(f.clone());
            }
        }
        files
    }

    // Every `name.<rule>` in the tree outside `SPECS`, its own directory's among them, sorted by file and rule.
    pub(super) fn rules(&self, name: &str) -> &[Reference] {
        self.rules.get(name).map_or(&[], Vec::as_slice)
    }
}

// Files, by every name each stands by, sorted: the paths `names` tells a named word against. Git lists a moved folder's files by the new
// name alone, and an ident's words may still say an old one, so each such path stands by both. A list that left the folder is opened by
// its home alone. A directory is told by the files under it, which stand side by side, and is never listed: a set holding each directory
// of the tree's 44,000 files, made twice a check, was a fifth of the check's work (S2391).
#[derive(Default)]
struct Paths(Vec<String>);

impl Paths {
    fn of(files: &[String]) -> Self {
        let mut all: Vec<String> = files.iter().flat_map(|f| named_as(f)).collect();
        all.sort_unstable();
        all.dedup();
        Self(all)
    }

    // Whether `path` is one of the files or a directory holding one.
    fn holds(&self, path: &str) -> bool {
        let under = format!("{path}/");
        let first = self.0.partition_point(|f| *f < under);
        self.0.get(first).is_some_and(|f| f.starts_with(&under))
            || self.0.binary_search_by(|f| f.as_str().cmp(path)).is_ok()
    }

    fn insert(&mut self, file: &str) {
        if let Err(at) = self.0.binary_search_by(|f| f.as_str().cmp(file)) {
            self.0.insert(at, file.to_owned());
        }
    }
}

// Every name `file` stands by.
fn named_as(file: &str) -> Vec<String> {
    if karo_text::settings_dir::holds(file) {
        karo_text::settings_dir::names(file)
    } else {
        vec![file.to_owned()]
    }
}

// What a file names: each line's number, a name it holds and the rules of that name it writes.
type Naming<'n> = Vec<(usize, &'n str, Vec<String>)>;

// How many of a file's first bytes tell a binary one, as git reads it (`buffer_is_binary`).
// PROCESS: NONE (git's own number, no process decision)
const FIRST: usize = 8000;

// What the file at `path` names of `known`.
fn naming<'n>(path: &Path, known: &BTreeSet<&'n str>) -> Naming<'n> {
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Vec::new();
    }
    let bytes = std::fs::read(path).unwrap_or_default();
    // most files name none, which one look over the whole text tells
    let whole = held(&bytes, known);
    if bytes[..bytes.len().min(FIRST)].contains(&0) {
        return whole.into_iter().map(|n| (0, n, Vec::new())).collect();
    }
    let mut out = Vec::new();
    let lines = bytes.split(|b| *b == b'\n').enumerate();
    for (at, line) in lines.filter(|_| !whole.is_empty()) {
        for name in held(line, &whole) {
            let rules = super::rules::in_line(name, &String::from_utf8_lossy(line));
            out.push((at + 1, name, rules));
        }
    }
    out
}

// Each of `known` that `hay` holds as a whole word: no letter, digit or `_` either side, git's `-w`. An ident is two words or more
// joined by `_` (`ident_form`), so only a word around a `_` is looked up.
fn held<'n>(hay: &[u8], known: &BTreeSet<&'n str>) -> BTreeSet<&'n str> {
    around(hay, b'_', |b| b.is_ascii_alphanumeric() || b == b'_')
        .filter_map(|w| known.get(w).copied())
        .collect()
}

// Each word of `hay` that holds a `mark`, in order: a run of the bytes, ASCII alone, that `part` takes, `mark` one of them. The
// library's search finds the marks and passes over all other text: cutting the whole tree into words was the dearest step of the check.
fn around(hay: &[u8], mark: u8, part: fn(u8) -> bool) -> impl Iterator<Item = &str> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let found = at + memchr::memchr(mark, &hay[at..])?;
        let before = hay[at..found].iter().rev();
        let start = found - before.take_while(|b| part(**b)).count();
        at = found + hay[found..].iter().take_while(|b| part(**b)).count();
        Some(std::str::from_utf8(&hay[start..at]).unwrap_or_default())
    })
}

// Each path outside `own` that `text` names, `stands` saying which words are paths: a word holding a `/`, a trailing `/` or `.` dropped.
fn named_paths<'t>(
    text: &'t str,
    stands: impl Fn(&str) -> bool + 't,
    own: &'t str,
) -> impl Iterator<Item = &'t str> {
    let part = |b: u8| b.is_ascii_alphanumeric() || b"_./-".contains(&b);
    around(text.as_bytes(), b'/', part)
        .map(|w| w.trim_end_matches(['.', '/']))
        .filter(move |w| {
            w.contains('/') && stands(w) && !w.starts_with(own) && *w != own.trim_end_matches('/')
        })
}

// What `text` names: each word holding a `/` that is a path outside `own`, a trailing `/` or `.` dropped, and each id.
fn names(text: &str, paths: &Paths, own: &str) -> BTreeSet<Named> {
    let mut out: BTreeSet<Named> = named_paths(text, |w| paths.holds(w), own)
        .map(|w| Named::Path(w.to_owned()))
        .collect();
    // an id stands on one line and holds a `T` or an `S` before a digit, which most lines do not: those are not asked of the pattern
    let may = |line: &&str| {
        let pairs = &mut line.as_bytes().windows(2);
        pairs.any(|w| matches!(w[0], b'S' | b'T') && w[1].is_ascii_digit())
    };
    let ids = text
        .lines()
        .filter(may)
        .flat_map(|l| ID.captures_iter(l).map_while(Result::ok));
    for caps in ids {
        let num = |i: usize| caps.get(i).and_then(|m| m.as_str().parse().ok());
        // a standalone task is of no feature, and stands before them all
        if let (Some(task), Some(all)) = (num(2), caps.get(0)) {
            out.insert(Named::Id(
                num(1).unwrap_or(0),
                task,
                // one task once, whichever way it is named
                all.as_str().trim_start_matches('F').replace('.', " "),
            ));
        }
    }
    out
}

// A citation as `refs.json` holds it: line `at` of `text`, trimmed.
fn cited_line(text: &str, at: usize) -> String {
    text.lines().nth(at - 1).unwrap_or("").trim().to_owned()
}

// `name`'s references in the tree at `root`, as `scan` read it: the JSON `refs.json` holds.
fn assemble(root: &Path, name: &str, scan: &Scan<'_>) -> Value {
    let own = place(name);
    let (mut of, mut text) = (String::new(), String::new());
    let read = scan
        .cited
        .iter()
        .filter(|c| c.names.iter().any(|n| n == name))
        .map(|c| {
            // a file's citations stand together, so it is read once for them all
            if of != c.path {
                text = std::fs::read_to_string(root.join(&c.path)).unwrap_or_default();
                of.clone_from(&c.path);
            }
            (c.path.clone(), cited_line(&text, c.line))
        });
    let kept = scan.kept.iter().filter_map(|k| k.get(name)).flatten();
    let mut citations: Vec<(String, String)> = read.chain(kept.cloned()).collect();
    citations.sort();
    let named: Vec<&String> = scan
        .named_by
        .get(name)
        .into_iter()
        .flatten()
        .filter(|f| !f.starts_with(&own))
        .collect();
    let mut referenced = Vec::new();
    let still = scan.still.get(name);
    let files = scan.files.iter().filter(|f| f.starts_with(&own));
    for file in files.filter(|_| still.is_none()) {
        if *file == format!("{own}{FILE}") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(root.join(file)) else {
            continue;
        };
        for n in names(&text, &scan.paths, &own) {
            referenced.push(json!({"file": file, "name": n.text()}));
        }
    }
    let mut rules: Vec<(&str, &str)> = scan
        .rules(name)
        .iter()
        .filter(|r| !r.file.starts_with(&own))
        .map(|r| (r.file.as_str(), r.rule.as_str()))
        .collect();
    rules.dedup();
    json!({
        MARK: MARKED,
        "citations": citations.into_iter().map(|(file, citation)| json!({"file": file, "citation": citation})).collect::<Vec<_>>(),
        "named_by": named,
        "names": still.cloned().unwrap_or(Value::Array(referenced)),
        "rules": rules.into_iter().map(|(file, rule)| json!({"file": file, "rule": rule})).collect::<Vec<_>>(),
    })
}

// The JSON's text as the file holds it: indented, a newline last.
fn text(refs: &Value) -> String {
    serde_json::to_string_pretty(refs).unwrap_or_default() + "\n"
}

// Whether `dir` holds the new layout's decision files, and none of the old.
fn new_layout(dir: &Path) -> bool {
    use karo_gate_process_claims::process::{NEW_LAYOUT, OLD_LAYOUT};
    NEW_LAYOUT.iter().all(|f| dir.join(f).exists())
        && !OLD_LAYOUT.iter().any(|f| dir.join(f).exists())
}

// `make process-refs IDENT=`: `name`'s `refs.json` written in the tree at `root`, where it differs, and that of each other ident whose
// lists its new references move ([`settle`]).
pub(super) fn run(root: &Path, name: &str) -> Outcome {
    let own = place(name);
    let dir = root.join(&own);
    if !super::super::process_coverage::ledger::ident_form(name) || !dir.is_dir() {
        return Outcome::usage(&format!(
            "check-process-idents: {name} has no directory {own} - name an ident that stands (ls {DIR}/)\n"
        ));
    }
    if !new_layout(&dir) {
        return Outcome::usage(&format!(
            "check-process-idents: {name} is of the old layout - {FILE} is written for a new-layout ident alone until the rollout (483 plan D10, spec FR-001)\n"
        ));
    }
    let path = format!("{own}{FILE}");
    let mut written = match settle(root, vec![name.to_owned()]) {
        Ok(done) => done,
        Err(e) => return Outcome::refuse(format!("check-process-idents: {e}\n")),
    };
    let body = std::fs::read_to_string(root.join(&path)).unwrap_or_default();
    let refs: Value = serde_json::from_str(&body).unwrap_or_default();
    let count = |k: &str| refs.get(k).and_then(Value::as_array).map_or(0, Vec::len);
    let counts = format!(
        "{} citation(s), {} file(s) naming it outside {own}, {} reference(s) in its own files, {} rule reference(s) outside it",
        count(LISTS[0]),
        count(LISTS[1]),
        count(LISTS[2]),
        count(LISTS[3])
    );
    if !written.contains(&path) {
        return Outcome::out(format!(
            "check-process-idents: {path} unchanged - {counts}\n"
        ));
    }
    written.retain(|w| *w != path);
    let also = if written.is_empty() {
        String::new()
    } else {
        format!(
            "check-process-idents: wrote {} too, which its references moved - commit them with it\n",
            written.join(", ")
        )
    };
    Outcome::out(format!(
        "check-process-idents: wrote {path} - {counts}\n{also}"
    ))
}

// The lists computed from files outside the ident's directory, written for their reader and never compared by [`stale`]:
// `citations` (the citing files), `named_by` (every file naming it) and `rules` (every `<IDENT>.<rule>` outside it).
const DERIVED: [&str; 3] = ["citations", "named_by", "rules"];

// The key marking the file's derived lists, written first so that a reader meets it before the lists.
const MARK: &str = "derived_unchecked";

// What `MARK` says.
pub(super) const MARKED: &str = "citations, named_by and rules are derived from files outside this directory and never compared by check process-idents (a missing one is refused); names is compared - make process-refs writes them all";

// The ident whose `refs.json` a problem of [`stale`] says to write, none for any other problem.
pub(super) fn rewritten(problem: &str) -> Option<&str> {
    let (_, name) = problem.split_once(REWRITE)?;
    name.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .next()
}

// The command a problem of [`stale`] names, the ident after it.
const REWRITE: &str = " it with make process-refs IDENT=";

// A new-layout ident's `refs.json` against its references assembled now: missing, or which lists differ. The contents of a `DERIVED`
// list are not compared as a problem. Each is read from files outside the ident's directory, so any change touching one of those moves it: two
// changes that are each correct alone would leave it stale once laid together in a batch, and correct work would be refused.
//
// So the stored copy's derived lists are laid over what the files say now before the bytes are compared. That still holds `names`, which
// is what the ident's own files name, the `MARK` and the file's layout. A derived list that is missing is refused by name, since a
// batch's other changes move a list's contents and never its key. Whatever needs a derived list assembles it from the tree
// (`assemble`, `Scan::rules`), never from the stored copy.
//
// The answer is whether the stored text is another than the generator's, a derived list counted: what `--delta` then writes.
pub(super) fn stale(root: &Path, name: &str, scan: &Scan<'_>, problems: &mut Vec<String>) -> bool {
    let own = place(name);
    let Ok(stored) = std::fs::read_to_string(root.join(&own).join(FILE)) else {
        problems.push(format!("{own} has no {FILE} - write{REWRITE}{name}: generated from the files, never by hand (483 plan D10)"));
        return true;
    };
    let mut now = assemble(root, name, scan);
    let moved = stored != text(&now);
    let was = serde_json::from_str::<Value>(&stored).unwrap_or(Value::Null);
    if let (Value::Object(was), Value::Object(now)) = (&was, &mut now) {
        for list in DERIVED {
            if let Some(at) = was.get(list) {
                now.insert(list.to_owned(), at.clone());
            }
        }
    }
    if stored == text(&now) {
        return moved;
    }
    let differ: Vec<&str> = LISTS
        .into_iter()
        .filter(|k| {
            if DERIVED.contains(k) {
                was.get(k).is_none()
            } else {
                was.get(k) != now.get(k)
            }
        })
        .collect();
    let lists = match differ.as_slice() {
        [] => "its text".to_owned(),
        [one] => format!("its {one}"),
        [head @ .., last] => format!("its {} and {last}", head.join(", ")),
    };
    problems.push(format!("{own}{FILE} is stale, {lists} differing from what the files say now - rewrite{REWRITE}{name}, never by hand (483 plan D10)"));
    moved
}

#[cfg(test)]
mod tests {
    use super::Paths;

    // Catches a directory missed since none is listed, a name taken for one it only begins, a neighbor sorted between a directory's name
    // and its files (`a-b`, `a.md` before `a/`), and a file put in later left unknown.
    // Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
    #[test]
    fn a_path_is_a_file_or_a_directory_holding_one() {
        let owned = |files: &[&str]| files.iter().map(|f| (*f).to_owned()).collect::<Vec<_>>();
        let mut paths = Paths::of(&owned(&["x/a/b/c.rs", "x/a-b/d.rs", "x/a.md", "z.md"]));
        for there in ["x", "x/a", "x/a/b", "x/a/b/c.rs", "x/a-b", "x/a.md", "z.md"] {
            assert!(paths.holds(there), "{there}");
        }
        for not in ["x/a/b/c", "x/a-", "x/b", "z", "y/new.md", "y"] {
            assert!(!paths.holds(not), "{not}");
        }
        paths.insert("y/new.md");
        paths.insert("y/new.md");
        assert!(paths.holds("y/new.md") && paths.holds("y"));
        assert_eq!(paths.0.len(), 5);
        assert!(!Paths::default().holds("x"));
    }

    // Catches a settings file known by its new name alone, where a decision's words still say the old one.
    // Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
    #[test]
    fn a_moved_settings_file_stands_by_both_its_names() {
        let paths = Paths::of(&[".settings/pace.json".to_owned()]);
        assert!(paths.holds(".settings/pace.json") && paths.holds("docs/settings/pace.json"));
        assert!(paths.holds("docs/settings") && paths.holds(".settings"));
    }
}
