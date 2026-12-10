//! An ident's references, a generated `docs/process/<IDENT>/refs.json` (feature 483 T06, T07; spec US5 scenario 8, FR-017, SC-011;
//! plan D10): `check process-idents --refs <IDENT>` (`make process-refs IDENT=`) writes it, and the check assembles it afresh on
//! every run and refuses a new-layout ident whose file is missing or differs, in place of a hand-kept list in why.md.
//!
//! Four lists: `citations`, every `PROCESS:` citation of the ident (`cite.rs`'s reader: its file and the line as written, no line
//! number, so an edit above it leaves the file fresh); `named_by`, every file outside `docs/process/<IDENT>/` naming it as a whole
//! word (`git grep -l -w`), DERIVED AND UNCHECKED - written for its reader, never compared by `stale` (483 T12); and `names`, what the ident's own files name - each path git holds (a file, or a directory holding one),
//! written from the tree's top and outside its own directory, and each feature and task id, `<three digits> T<digits>` - with the
//! file naming it. And `rules` (483 T11, plan D11), each `<IDENT>.<rule>` outside its directory with its file, sorted, no line
//! (`rules.rs`). A file is read where git tracks it or would (untracked, not ignored), as the citations' reader reads one, so a
//! commit of the same files changes nothing; `refs.json` is left out of its own scan. Each list is sorted and nothing dated, so a
//! second run writes the same bytes. An old-layout ident takes none until the rollout (FR-001), and the target exits 2 on one, or
//! on an ident with no directory.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use super::{cite, place, DIR};
use crate::checks::{git_z, Outcome};

/// The generated file's name in an ident's directory (plan D10's choice).
pub(super) const FILE: &str = "refs.json";

/// The four lists, in the file's order.
const LISTS: [&str; 4] = ["citations", "named_by", "names", "rules"];

/// A feature and task id, `461 T148` (plan D10's choice of pattern).
static ID: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(r"\b(\d{3}) T(\d+)\b").unwrap_or_else(|e| unreachable!("{e}"))
});

/// One reference an ident's own file names: a path, or a feature and task id sorted by its numbers, `461 T9` before `461 T10`,
/// and written as it stands.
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

/// The files git tracks or would under `paths` at `root` (untracked, not ignored), sorted.
fn files(root: &Path, paths: &[&str]) -> Vec<String> {
    let mut args = vec![
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
        "--",
    ];
    args.extend(paths);
    let mut all = git_z(root, &args).unwrap_or_default();
    all.sort();
    all.dedup();
    all
}

/// The paths of the tree at `root`: each file `files` lists and each directory holding one.
fn tracked(root: &Path) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for file in files(root, &[]) {
        let mut at = file.as_str();
        while let Some((dir, _)) = at.rsplit_once('/') {
            all.insert(dir.to_owned());
            at = dir;
        }
        all.insert(file);
    }
    all
}

/// What `text` names: each word holding a `/` that is a path outside `own`, a trailing `/` or `.` dropped, and each id.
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

/// `name`'s references in the tree at `root`, the JSON `refs.json` holds.
fn assemble(root: &Path, name: &str) -> Value {
    let own = place(name);
    let mut citations: Vec<(String, String)> = cite::read(root)
        .into_iter()
        .filter(|c| c.names.iter().any(|n| n == name))
        .map(|c| {
            let text = std::fs::read_to_string(root.join(&c.path)).unwrap_or_default();
            let line = text.lines().nth(c.line - 1).unwrap_or("").trim().to_owned();
            (c.path, line)
        })
        .collect();
    citations.sort();
    let exclude = format!(":(exclude){own}");
    let mut named = git_z(
        root,
        &[
            "grep",
            "-l",
            "-z",
            "-w",
            "-F",
            "--untracked",
            "-e",
            name,
            "--",
            ".",
            &exclude,
        ],
    )
    .unwrap_or_default();
    named.sort();
    let paths = tracked(root);
    let mut referenced = Vec::new();
    for file in files(root, &[&own]) {
        if file == format!("{own}{FILE}") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(root.join(&file)) else {
            continue;
        };
        for n in names(&text, &paths, &own) {
            referenced.push(json!({"file": file, "name": n.text()}));
        }
    }
    let mut rules: Vec<(String, String)> = super::rules::references(root, name)
        .into_iter()
        .filter(|r| !r.file.starts_with(&own))
        .map(|r| (r.file, r.rule))
        .collect();
    rules.dedup();
    json!({
        "citations": citations.into_iter().map(|(file, citation)| json!({"file": file, "citation": citation})).collect::<Vec<_>>(),
        "named_by": named,
        "names": referenced,
        "rules": rules.into_iter().map(|(file, rule)| json!({"file": file, "rule": rule})).collect::<Vec<_>>(),
    })
}

/// The JSON's text as the file holds it: indented, a newline last.
fn text(refs: &Value) -> String {
    serde_json::to_string_pretty(refs).unwrap_or_default() + "\n"
}

/// Whether `dir` holds the new layout's decision files (483 plan D2).
fn new_layout(dir: &Path) -> bool {
    use l7r_gate_claims::claims::process::{NEW_LAYOUT, OLD_LAYOUT};
    NEW_LAYOUT.iter().all(|f| dir.join(f).exists())
        && !OLD_LAYOUT.iter().any(|f| dir.join(f).exists())
}

/// `make process-refs IDENT=`: `name`'s `refs.json` written in the tree at `root`, where it differs.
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
    let refs = assemble(root, name);
    let count = |k: &str| refs.get(k).and_then(Value::as_array).map_or(0, Vec::len);
    let counts = format!(
        "{} citation(s), {} file(s) naming it outside {own}, {} reference(s) in its own files, {} rule reference(s) outside it",
        count(LISTS[0]),
        count(LISTS[1]),
        count(LISTS[2]),
        count(LISTS[3])
    );
    let body = text(&refs);
    let path = dir.join(FILE);
    if std::fs::read_to_string(&path).is_ok_and(|t| t == body) {
        return Outcome::out(format!(
            "check-process-idents: {own}{FILE} unchanged - {counts}\n"
        ));
    }
    match std::fs::write(&path, body) {
        Ok(()) => Outcome::out(format!(
            "check-process-idents: wrote {own}{FILE} - {counts}\n"
        )),
        Err(e) => Outcome::refuse(format!(
            "check-process-idents: {own}{FILE} could not be written: {e}\n"
        )),
    }
}

/// A new-layout ident's `refs.json` against its references assembled now: missing, or which lists differ. `named_by` is derived and
/// unchecked (483 T12, the round arbiter's process-fault ruling `ask:refs-json-cascade`): it lists every file in the tree naming the
/// ident, so any change of a batch touching one moved it at the batch's combined tree and refused correct work (lanes 391, 392 and
/// 395, 15 changes held off main). The stored copy's `named_by`, or its absence, is laid over what the files say now before the
/// bytes are compared, so every other list is held as before; whatever needs `named_by` assembles it from the tree.
pub(super) fn stale(root: &Path, name: &str, problems: &mut Vec<String>) {
    let own = place(name);
    let Ok(stored) = std::fs::read_to_string(root.join(&own).join(FILE)) else {
        problems.push(format!("{own} has no {FILE} - write it with make process-refs IDENT={name}: generated from the files, never by hand (483 plan D10)"));
        return;
    };
    let mut now = assemble(root, name);
    let was = serde_json::from_str::<Value>(&stored).unwrap_or(Value::Null);
    if let (Some(at), Value::Object(now)) = (was.get(LISTS[1]), &mut now) {
        now.insert(LISTS[1].to_owned(), at.clone());
    } else if let (Value::Object(_), Value::Object(now)) = (&was, &mut now) {
        now.shift_remove(LISTS[1]);
    }
    if stored == text(&now) {
        return;
    }
    let differ: Vec<&str> = LISTS
        .into_iter()
        .filter(|k| *k != LISTS[1] && was.get(k) != now.get(k))
        .collect();
    let lists = match differ.as_slice() {
        [] => "its text".to_owned(),
        [one] => format!("its {one}"),
        [head @ .., last] => format!("its {} and {last}", head.join(", ")),
    };
    problems.push(format!("{own}{FILE} is stale, {lists} differing from what the files say now - rewrite it with make process-refs IDENT={name}, never by hand (483 plan D10)"));
}
