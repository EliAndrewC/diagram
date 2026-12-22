// An ident's references, a generated `docs/process/<IDENT>/refs.json` (feature 483 T06, T07; spec US5 scenario 8, FR-017, SC-011;
// plan D10): `check process-idents --refs <IDENT>` (`make process-refs IDENT=`) writes it, and the check assembles it afresh on
// every run and refuses a new-layout ident whose file is missing or differs, in place of a hand-kept list in why.md.
//
// Four lists: `citations`, every `PROCESS:` citation of the ident (`cite.rs`'s reader: its file and the line as written, no line
// number, so an edit above it leaves the file fresh); `named_by`, every file outside `docs/process/<IDENT>/` naming it as a whole
// word (`git grep -w`, one a run for every new-layout ident, `Scan`); and `names`, what the ident's own files name - each path git
// holds (a file, or a directory holding one), written from the tree's top and outside its own directory, and each feature and task
// id, `<three digits> T<digits>` - with the file naming it. And `rules` (483 T11, plan D11), each `<IDENT>.<rule>` outside its
// directory with its file, sorted, no line (`rules.rs`). NO FILE UNDER `specs/` IS READ FOR THESE THREE (495 T45; the GM, 2026-12-19:
// "exclude the specs directory"): 666 of 1,581 `named_by` entries and 129 of 1,095 `rules` came from there, rewritten by filings
// that changed `specs/` alone (`cite.rs` never read it); `names` keeps a path there, the decision pointing out to it. `citations`, `named_by` and `rules`, read from files outside the
// ident's directory, are DERIVED AND UNCHECKED - written for their reader, their contents never compared by `stale` (483 T12,
// T17), the file's first key `derived_unchecked` saying so; `names` alone is compared, and a derived list missing is refused. A file is read where git tracks it or would (untracked, not ignored), as the citations' reader reads one, so a
// commit of the same files changes nothing; `refs.json` is left out of its own scan. Each list is sorted and nothing dated, so a
// second run writes the same bytes. An old-layout ident takes none until the rollout (FR-001), and the target exits 2 on one, or
// on an ident with no directory.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use super::rules::Reference;
use super::{cite, place, DIR};
use crate::checks::decision_quiz::bundles::code;
use crate::checks::{git_z, Outcome};

mod refresh;
use refresh::settle;
pub use refresh::Refreshed;
pub(super) use refresh::{refresh, regenerate, shared, stands};

// The generated file's name in an ident's directory (plan D10's choice).
pub(super) const FILE: &str = "refs.json";

// The features' directory at the tree's top, whose files' references to an ident are not collected (495 T45).
const SPECS: &str = "specs/";

// The four lists, in the file's order.
const LISTS: [&str; 4] = ["citations", "named_by", "names", "rules"];

// A feature and task id, `461 T148` (plan D10's choice of pattern).
pub(super) static ID: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"\b(\d{3}) T(\d+)\b").unwrap_or_else(|e| unreachable!("{e}"))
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

// The tree read once a run for its new-layout idents' references (477 T363): its citations, its files and paths, and ONE `git grep`
// for every ident's name, from whose lines each ident's `named_by` and `<IDENT>.<rule>` references are told apart in process. WHY:
// a grep per list per ident (and `rules.rs`'s check a third) made `check process-idents` `make quick`'s longest check, 3.5 to 20.1
// s alone at load 26 to 37 (477 T359, 2026-12-10), its cost growing with every ident 483 moves to the new layout.
pub(super) struct Scan<'a> {
    cited: &'a [cite::Citation],
    // Every file git tracks or would (untracked, not ignored), sorted.
    files: Vec<String>,
    // Each of those files and each directory holding one.
    paths: BTreeSet<String>,
    // Each ident's files naming it as a whole word, its own directory's among them.
    named_by: BTreeMap<String, BTreeSet<String>>,
    // Each ident's `<IDENT>.<rule>` references, in the grep's order.
    rules: BTreeMap<String, Vec<Reference>>,
}

impl<'a> Scan<'a> {
    // The tree at `root` read for `names`; nothing asked of git where there are none.
    pub(super) fn read(root: &Path, cited: &'a [cite::Citation], names: &[&str]) -> Self {
        let mut scan = Self {
            cited,
            files: Vec::new(),
            paths: BTreeSet::new(),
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
        scan.files = git_z(
            root,
            &[
                "ls-files",
                "-z",
                "--cached",
                "--others",
                "--exclude-standard",
            ],
        )
        .unwrap_or_default();
        scan.files.sort();
        scan.files.dedup();
        scan.paths = paths_of(&scan.files);
        scan.grep(root, names);
        scan
    }

    // The one grep: every line outside `SPECS` naming any of `names` as a whole word (`-w`, git's own test of a word), each read
    // for the names it holds; a binary file, which git names but does not print, read whole for the names and never for a rule (`-I` before).
    //
    // ONE PATTERN, THE NAMES ITS ALTERNATIVES (501 T75): git tries each `-e` over every file in turn, so its cost grew with the
    // idents - over 32 new-layout idents 5.7 to 7.3 s of processor a run, over all 111 idents 29 to 34 s, the one pattern 1.5 and 2.2 s, the
    // same bytes (observed 2026-12-22, method: `git grep` both ways on this tree, `user` of bash's `time`, each output's sha1). An
    // ident is letters, digits and `_` alone (`ident_form`), so none needs an escape.
    fn grep(&mut self, root: &Path, names: &[&str]) {
        #[cfg(test)]
        super::asked("grep");
        let any = format!("({})", names.join("|"));
        let mut args = vec!["grep", "-n", "-z", "-w", "-E", "--untracked", "-e", &any];
        let but = format!(":(exclude){SPECS}");
        args.extend(["--", ".", &but]);
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(&args)
            .output()
            .map(|o| o.stdout)
            .unwrap_or_default();
        for record in String::from_utf8_lossy(&out).lines() {
            let mut parts = record.splitn(3, '\0');
            let (Some(file), Some(line), Some(text)) = (parts.next(), parts.next(), parts.next())
            else {
                // git's `Binary file <name> matches`; a record of neither form (a piece of a file name holding a newline) names none
                let binary = record
                    .strip_prefix("Binary file ")
                    .and_then(|r| r.strip_suffix(" matches"));
                for file in binary.iter().copied() {
                    let bytes = std::fs::read(root.join(file)).unwrap_or_default();
                    for name in names {
                        if whole(&bytes, name) {
                            self.named(name, file);
                        }
                    }
                }
                continue;
            };
            for name in names {
                if whole(text.as_bytes(), name) {
                    self.named(name, file);
                }
                let found = super::rules::in_line(name, text);
                if let Some(refs) = self.rules.get_mut(*name) {
                    refs.extend(found.into_iter().map(|rule| Reference {
                        file: file.to_owned(),
                        line: line.to_owned(),
                        rule,
                    }));
                }
            }
        }
        for refs in self.rules.values_mut() {
            refs.sort_by(|a, b| (&a.file, &a.rule).cmp(&(&b.file, &b.rule)));
        }
    }

    fn named(&mut self, name: &str, file: &str) {
        if let Some(files) = self.named_by.get_mut(name) {
            files.insert(file.to_owned());
        }
    }

    // The scan brought up to `file` as just written, `text` its text, with no second grep (495 T50): whether the file is new to it,
    // and each ident whose lists that moves - one the file begins or stops naming, or names another rule of.
    fn wrote(&mut self, file: &str, text: &str) -> (bool, Vec<String>) {
        let mut moved = Vec::new();
        for (name, files) in &mut self.named_by {
            let named = whole(text.as_bytes(), name);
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
            for (at, line) in text.lines().enumerate() {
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
            self.paths.insert(file.to_owned());
        }
        (at.is_err(), moved)
    }

    // The code files citing `name` as the tree stands, each once: each `PROCESS:` citation's file, then each code file naming a rule
    // of it - what `refs.json`'s `citations` and `rules` hold once written again (489 T85: the stored lists are the hand-in's to
    // write, so a check reading them in a builder's tree missed the citation the work had just added).
    pub(super) fn code(&self, name: &str) -> Vec<String> {
        let cited = self
            .cited
            .iter()
            .filter(|c| c.names.iter().any(|n| n == name))
            .map(|c| &c.path);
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

// Each of `files` and each directory holding one: the paths `names` tells a named word against.
fn paths_of(files: &[String]) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    for file in files {
        let mut at = file.as_str();
        while let Some((dir, _)) = at.rsplit_once('/') {
            paths.insert(dir.to_owned());
            at = dir;
        }
        paths.insert(file.clone());
    }
    paths
}

// Whether `hay` holds `word` as a whole word: no letter, digit or `_` either side, git's `-w`.
fn whole(hay: &[u8], word: &str) -> bool {
    let w = word.as_bytes();
    let part = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_';
    !w.is_empty()
        && hay.windows(w.len()).enumerate().any(|(at, s)| {
            s == w && (at == 0 || !part(&hay[at - 1])) && !hay.get(at + w.len()).is_some_and(part)
        })
}

// What `text` names: each word holding a `/` that is a path outside `own`, a trailing `/` or `.` dropped, and each id.
fn names(text: &str, paths: &BTreeSet<String>, own: &str) -> BTreeSet<Named> {
    let mut out = BTreeSet::new();
    let word = |c: char| c.is_ascii_alphanumeric() || "_./-".contains(c);
    for w in text.split(|c: char| !word(c)) {
        let w = w.trim_end_matches(['.', '/']);
        if w.contains('/')
            && paths.contains(w)
            && !w.starts_with(own)
            && w != own.trim_end_matches('/')
        {
            out.insert(Named::Path(w.to_owned()));
        }
    }
    for caps in ID.captures_iter(text).map_while(Result::ok) {
        let num = |i: usize| caps.get(i).and_then(|m| m.as_str().parse().ok());
        if let (Some(feature), Some(task), Some(all)) = (num(1), num(2), caps.get(0)) {
            out.insert(Named::Id(feature, task, all.as_str().to_owned()));
        }
    }
    out
}

// `name`'s references in the tree at `root`, as `scan` read it: the JSON `refs.json` holds.
fn assemble(root: &Path, name: &str, scan: &Scan<'_>) -> Value {
    let own = place(name);
    let mut citations: Vec<(String, String)> = scan
        .cited
        .iter()
        .filter(|c| c.names.iter().any(|n| n == name))
        .map(|c| {
            let text = std::fs::read_to_string(root.join(&c.path)).unwrap_or_default();
            let line = text.lines().nth(c.line - 1).unwrap_or("").trim().to_owned();
            (c.path.clone(), line)
        })
        .collect();
    citations.sort();
    let named: Vec<&String> = scan
        .named_by
        .get(name)
        .into_iter()
        .flatten()
        .filter(|f| !f.starts_with(&own))
        .collect();
    let mut referenced = Vec::new();
    for file in scan.files.iter().filter(|f| f.starts_with(&own)) {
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
        "names": referenced,
        "rules": rules.into_iter().map(|(file, rule)| json!({"file": file, "rule": rule})).collect::<Vec<_>>(),
    })
}

// The JSON's text as the file holds it: indented, a newline last.
fn text(refs: &Value) -> String {
    serde_json::to_string_pretty(refs).unwrap_or_default() + "\n"
}

// Whether `dir` holds the new layout's decision files (483 plan D2).
fn new_layout(dir: &Path) -> bool {
    use l7r_gate_claims::claims::process::{NEW_LAYOUT, OLD_LAYOUT};
    NEW_LAYOUT.iter().all(|f| dir.join(f).exists())
        && !OLD_LAYOUT.iter().any(|f| dir.join(f).exists())
}

// `make process-refs IDENT=`: `name`'s `refs.json` written in the tree at `root`, where it differs, and each other ident's its new
// references move ([`settle`], 495 T50).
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
    let mut written = match settle(root, vec![name.to_owned()], false) {
        Ok(done) => done.written,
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

// The lists computed from files outside the ident's directory, written for their reader and never compared by `stale` (483 T12,
// T17): `citations` (the citing files), `named_by` (every file naming it) and `rules` (every `<IDENT>.<rule>` outside it).
const DERIVED: [&str; 3] = ["citations", "named_by", "rules"];

// The key marking the file's derived lists plainly, the ruling `ask:refs-json-cascade`'s term ("plainly marked derived and
// unchecked"), written first so a reader meets it before the lists.
const MARK: &str = "derived_unchecked";

// What `MARK` says.
pub(super) const MARKED: &str = "citations, named_by and rules are derived from files outside this directory and never compared by check process-idents (a missing one is refused); names is compared - make process-refs writes them all";

// A new-layout ident's `refs.json` against its references assembled now: missing, or which lists differ. Every `DERIVED` list's
// contents are unchecked (483 T12, the round arbiter's process-fault ruling `ask:refs-json-cascade`; 483 T17): each is read from
// files outside the ident's directory, so any change of a batch touching one moved it at the batch's combined tree and refused
// correct work (`named_by`: lanes 391, 392 and 395, 15 changes held off main; `rules`: lane-400, 483 T15 ejected as r456). The
// stored copy's derived lists are laid over what the files say now before the bytes are compared, so `names`, what the ident's own
// files name, the `MARK` and the file's layout are held as before, and a derived list missing is refused by name: a batch's other
// changes move a list's contents, never its key. Whatever needs a derived list assembles it from the tree (`assemble`,
// `Scan::rules`), never from the stored copy.
pub(super) fn stale(root: &Path, name: &str, scan: &Scan<'_>, problems: &mut Vec<String>) {
    let own = place(name);
    let Ok(stored) = std::fs::read_to_string(root.join(&own).join(FILE)) else {
        problems.push(format!("{own} has no {FILE} - write it with make process-refs IDENT={name}: generated from the files, never by hand (483 plan D10)"));
        return;
    };
    let mut now = assemble(root, name, scan);
    let was = serde_json::from_str::<Value>(&stored).unwrap_or(Value::Null);
    if let (Value::Object(was), Value::Object(now)) = (&was, &mut now) {
        for list in DERIVED {
            if let Some(at) = was.get(list) {
                now.insert(list.to_owned(), at.clone());
            }
        }
    }
    if stored == text(&now) {
        return;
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
    problems.push(format!("{own}{FILE} is stale, {lists} differing from what the files say now - rewrite it with make process-refs IDENT={name}, never by hand (483 plan D10)"));
}
