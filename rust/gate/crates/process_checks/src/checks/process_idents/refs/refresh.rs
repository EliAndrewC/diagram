// The references written again where a change moved them. `refs.json` is stored, and is regenerated only for the idents a change
// touches, so that a change touching none costs no scan of the tree. The hand-in and the filings onto `staging`
// (`rust/gate/crates/land_filing/src/process_refs.rs`) give [`since`] the paths their change holds. It finds the new-layout idents
// those paths touch without reading the whole tree, and writes their `refs.json` from one [`Scan`], as `make process-refs` writes one. The lists
// are written from the tree as it stands, so it must hold nothing its commit will not.
// An old-layout ident has none.
//
// An ident is touched by a changed path that is
// - under its own directory (its `names`; a new ident's first files);
// - a file its stored `refs.json` lists - a citer, a namer or a rule reference's file: one that stopped naming it, or is gone;
// - a file outside `specs/` that names it now, as a whole word: one that began to; a file under `specs/` is never collected, so a
//   filing that changes `specs/` alone writes no `refs.json` but by the next way; or
// - a path, or a directory holding one, that its own files name: a named path added or deleted moves `names`, the compared list. A
//   directory counts only where no other file of the tree stands in it, so that the change made it or emptied it ([`placing`]): counted
//   for every added file, `docs/process` alone touched nearly every ident, and a hand-in assembled them all (S2298).
//
// To find them, each changed file is read once, and each new-layout ident's `refs.json`; their own files only where a path was added or
// deleted, and none of the tree's other files; where nothing is touched there is no `git grep`.
//
// The writing goes on until no list moves ([`settle`]). A `refs.json` is itself a file naming idents, so writing one moves the lists of
// the idents it begins or stops naming. Those are written again, each from the scan brought up to the files just written, still with one
// grep; written once only, a list could lack its line for a `refs.json` written after it. It ends, because an ident just written agrees
// with every other list as it stands: of two lists only one that lacks the other's line is written again, and then both hold it or
// neither does.

use std::collections::BTreeSet;
use std::path::Path;

use karo_gate_comments::test_files;
use serde_json::Value;

use super::super::{cite, place, DIR};
use super::{
    assemble, each, held as words, named_as, named_paths, new_layout, text, Paths, Scan, FILE,
    SPECS,
};

// The tree's new-layout idents, by name.
fn idents(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| standing(root, n))
        .collect();
    found.sort();
    found
}

// Whether `name` is an ident of the new layout whose directory stands.
fn standing(root: &Path, name: &str) -> bool {
    let dir = root.join(DIR).join(name);
    crate::checks::process_coverage::ledger::ident_form(name) && dir.is_dir() && new_layout(&dir)
}

// Every file under `dir` but `refs.json`, at any depth.
fn own_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(own_files(&path));
        } else if entry.file_name() != FILE {
            out.push(path);
        }
    }
    out
}

// The files a stored `refs.json` lists outside its ident's directory: `named_by`'s, and each citation's and rule reference's file.
fn listed(stored: &Value) -> BTreeSet<String> {
    let mut files: BTreeSet<String> = stored
        .get("named_by")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    for list in ["citations", "rules"] {
        let entries = stored.get(list).and_then(Value::as_array);
        files.extend(
            entries
                .into_iter()
                .flatten()
                .filter_map(|e| e.get("file").and_then(Value::as_str))
                .map(str::to_owned),
        );
    }
    files
}

// `change` and every file that a stored `refs.json` of `names` lists; none where one of those is missing or does not parse, a decision new
// to the layout or a half-merged list, since a file that no list holds may then name it.
pub(super) fn listed_in(
    root: &Path,
    names: &[&str],
    change: &[String],
) -> Option<BTreeSet<String>> {
    let mut files: BTreeSet<String> = change.iter().cloned().collect();
    for name in names {
        let text = std::fs::read_to_string(root.join(place(name)).join(FILE)).ok()?;
        files.extend(listed(&serde_json::from_str(&text).ok()?));
    }
    Some(files)
}

// The files whose citations a judgment of `change` needs, `inside` the idents whose own files it moves: its own, and those the stored
// lists of those idents hold, since a citation in any other file is held to what the change leaves alone. None, for every file of the
// tree, where a name has no list: a decision new or taken away, whose citers no list tells.
pub(in super::super) fn citers(
    root: &Path,
    change: &[String],
    inside: &BTreeSet<String>,
) -> Option<Vec<String>> {
    let form = |n: &&str| crate::checks::process_coverage::ledger::ident_form(n);
    let names: Vec<&str> = inside.iter().map(String::as_str).filter(form).collect();
    Some(listed_in(root, &names, change)?.into_iter().collect())
}

// Whether some new-layout ident is touched both by `work` and by `moved`, another's change laid under it since the lists were written.
// Where none is, each list the work wrote stands as it was written, and no grep is needed to know it.
pub(in super::super) fn shared(
    root: &Path,
    work: &super::super::Change,
    moved: &super::super::Change,
) -> bool {
    let theirs = touched(root, &moved.0, &moved.1);
    !theirs.is_empty()
        && touched(root, &work.0, &work.1)
            .iter()
            .any(|n| theirs.contains(n))
}

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.specs_left_out
// The new-layout idents `changed` touches (the module's four ways), by name; `placed`, those of its paths whose standing it may move,
// is what the fourth way reads.
fn touched(root: &Path, changed: &[String], placed: &[String]) -> Vec<String> {
    let all = touched_how(root, changed, placed).into_iter();
    all.map(|(name, _)| name).collect()
}

// [`touched`], each with whether the change moves what the ident's own files say: the first way, its `refs.json` aside, and the fourth.
fn touched_how(root: &Path, changed: &[String], placed: &[String]) -> Vec<(String, bool)> {
    let paths = &placing(root, placed);
    // each changed file that stands, read once - none under `SPECS`, whose naming no list holds
    let texts: Vec<Vec<u8>> = changed
        .iter()
        .filter(|f| !f.starts_with(SPECS))
        .filter_map(|f| std::fs::read(root.join(f)).ok())
        .collect();
    let all = idents(root);
    let known: BTreeSet<&str> = all.iter().map(String::as_str).collect();
    let named: BTreeSet<&str> = texts.iter().flat_map(|t| words(t, &known)).collect();
    // side by side: some 2,400 small files, most of the time spent waiting on the disk where they are not in memory
    let asked: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
    let reached = each(&all, |name| {
        let own = place(name);
        let mut held = changed.iter().filter_map(|f| f.strip_prefix(&own));
        let inside = held.any(|f| f != FILE) || names_one(root, name, paths);
        let hit = inside
            || asked.contains(format!("{own}{FILE}").as_str())
            || lists_one(root, name, &asked)
            || named.contains(name.as_str());
        (hit, inside)
    });
    all.iter()
        .zip(reached)
        .filter_map(|(name, (hit, inside))| hit.then(|| (name.clone(), inside)))
        .collect()
}

// The files outside its directory that `text`, a stored list, holds ([`listed`]), told by its lines, an entry of it each, as [`text`]
// writes them: every ident's is asked for every change, and parsing them all was the most of finding which it touches. None where it is
// of another form, a hand's, which is parsed.
// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
fn by_line(text: &str) -> Option<impl Iterator<Item = &str>> {
    // `"file": "<path>",`, or the path alone in `named_by`; a `name` is what the ident's own file says, and none of these
    let path = |line| {
        let line: &str = str::trim_start(line).trim_end_matches(',');
        let value = line.strip_prefix("\"file\": ").unwrap_or(line);
        let path = value.strip_prefix('"')?.strip_suffix('"')?;
        // another key's line
        (!path.contains('"')).then_some(path)
    };
    text.starts_with("{\n  \"")
        .then(|| text.lines().filter_map(path))
}

// The files `name`'s stored list holds that `wanted` takes, each once.
fn lists(root: &Path, name: &str, wanted: impl Fn(&str) -> bool) -> BTreeSet<String> {
    let text = std::fs::read_to_string(root.join(place(name)).join(FILE)).unwrap_or_default();
    if let Some(files) = by_line(&text) {
        return files.filter(|f| wanted(f)).map(str::to_owned).collect();
    }
    let mut files = listed(&serde_json::from_str(&text).unwrap_or(Value::Null));
    files.retain(|f| wanted(f));
    files
}

// Whether `name`'s stored list holds one of `asked` as a file outside its directory.
fn lists_one(root: &Path, name: &str, asked: &BTreeSet<&str>) -> bool {
    !lists(root, name, |f| asked.contains(f)).is_empty()
}

// What a change can move of the decisions, for a builder's check.
pub(in super::super) struct Moves {
    // The idents it judges ([`judged`]).
    pub judged: BTreeSet<String>,
    // Those of them whose own files the change moves, or whose list no base tells: all of such a one is judged. Of any other its own
    // files stand as they passed, and only what a changed file says of it is judged.
    pub inside: BTreeSet<String>,
    // Those the change touches, whose lists it may move.
    touched: BTreeSet<String>,
    // The references of the judged that are not `inside`, told from the base's lists and the changed files.
    pub kept: Option<Scan<'static>>,
}

impl Moves {
    // Those of `unwritten`, idents whose `refs.json` is not as it would be written, that the change touches: the rest stood so without it.
    pub(in super::super) fn moved(&self, unwritten: &[String]) -> Vec<String> {
        let all = unwritten.iter().filter(|n| self.touched.contains(*n));
        all.cloned().collect()
    }
}

// What `changed`, every path the tree holds otherwise than `base` and `placed` those added or deleted, can move.
// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
pub(in super::super) fn moves(
    root: &Path,
    base: &str,
    changed: &[String],
    placed: &[String],
) -> Moves {
    let how = touched_how(root, changed, placed);
    let touched: BTreeSet<String> = how.iter().map(|(n, _)| n.clone()).collect();
    let mut inside: BTreeSet<String> = how.into_iter().filter(|h| h.1).map(|h| h.0).collect();
    // an ident of the old layout, or one whose directory went, is touched by no list
    inside.extend(changed.iter().filter_map(|f| {
        let (name, file) = f.strip_prefix(DIR)?.strip_prefix('/')?.split_once('/')?;
        (file != FILE || !touched.contains(name)).then(|| name.to_owned())
    }));
    let judged = judged(root, changed, touched.union(&inside).cloned().collect());
    let light: Vec<&str> = judged.difference(&inside).map(String::as_str).collect();
    // where a list is gone from the tree none is trusted, and all is read
    let stand = |n: &&str| root.join(place(n)).join(FILE).is_file();
    let all = light.iter().all(stand);
    let kept = all.then(|| super::kept::scan(root, base, &light, changed, true));
    let kept = kept.flatten();
    if kept.is_none() {
        inside.clone_from(&judged);
    }
    Moves {
        judged,
        inside,
        touched,
        kept,
    }
}

// The idents a builder's check judges for `changed`, `out` those it touches or whose directory it changes: these, and each whose code a
// changed test file tests, since a test that states no rule names no ident.
fn judged(root: &Path, changed: &[String], mut out: BTreeSet<String>) -> BTreeSet<String> {
    let tests: BTreeSet<&String> = changed.iter().filter(|f| test_files::may_be(f)).collect();
    if tests.is_empty() {
        return out;
    }
    // told once of all the change's tests: a stored list holds hundreds of files, and each was held to each test
    let crates: BTreeSet<&str> = tests.iter().filter_map(|t| crate_of(t)).collect();
    let suites = tests.iter().any(|t| t.starts_with("tests/hooks/"));
    let left: Vec<String> = idents(root)
        .into_iter()
        .filter(|n| !out.contains(n))
        .collect();
    let tested = each(&left, |name| {
        let code = lists(root, name, |f| near(f, &crates, suites));
        let code: Vec<String> = code.into_iter().collect();
        test_files::of(root, &code)
            .iter()
            .any(|t| tests.contains(t))
    });
    out.extend(
        left.into_iter()
            .zip(tested)
            .filter_map(|(n, hit)| hit.then_some(n)),
    );
    out
}

// Whether a changed test file can be one of `code`'s, told by their paths: both of one of `crates`, or a guard where a suite changed. It
// only spares most idents the reading `test_files::of` needs to tell.
fn near(code: &str, crates: &BTreeSet<&str>, suites: bool) -> bool {
    crate_of(code).is_some_and(|k| crates.contains(k)) || (suites && code.contains("/src/guards/"))
}

// The crate the path `file` stands in.
fn crate_of(file: &str) -> Option<&str> {
    file.split_once("/src/").map(|(k, _)| k)
}

// Whether some new-layout ident's own files name one of `placed`, paths added or deleted, or a directory they made or emptied: the fourth
// way alone, for a change that no other way reaches.
pub(in super::super) fn placed_named(root: &Path, placed: &[String]) -> bool {
    let paths = placing(root, placed);
    !paths.is_empty() && idents(root).iter().any(|n| names_one(root, n, &paths))
}

// The paths `names` may tell otherwise for `placed`: each of them, and each directory that no other file of the tree stands in. No git is
// asked where none is placed.
fn placing(root: &Path, placed: &[String]) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    for file in placed.iter().flat_map(|f| named_as(f)) {
        let over = std::iter::successors(Some(file.as_str()), |f| Some(f.rsplit_once('/')?.0));
        paths.extend(over.map(str::to_owned));
    }
    if paths.is_empty() {
        return paths;
    }
    let new: BTreeSet<&String> = placed.iter().collect();
    let mut rest = karo_base::untracked::with_tracked(root, &[]).unwrap_or_default();
    rest.retain(|f| !new.contains(f));
    let standing = Paths::of(&rest);
    paths.retain(|p| !standing.holds(p));
    paths
}

// Whether `name`'s own files name one of `paths`, none of them read where there is no path.
fn names_one(root: &Path, name: &str, paths: &BTreeSet<String>) -> bool {
    // most changes add and delete no file, and there are thousands of these to read
    if paths.is_empty() {
        return false;
    }
    #[cfg(test)]
    super::super::asked("own files");
    let own = place(name);
    let sought: Vec<memchr::memmem::Finder> = paths
        .iter()
        .map(|p| memchr::memmem::Finder::new(p.as_bytes()))
        .collect();
    own_files(&root.join(&own)).iter().any(|f| {
        let text = std::fs::read_to_string(f).unwrap_or_default();
        // most files hold none of the paths in any form, which costs far less to tell than each path they name
        if !sought.iter().any(|p| p.find(text.as_bytes()).is_some()) {
            return false;
        }
        let mut found = named_paths(&text, |w| paths.contains(w), &own);
        found.next().is_some()
    })
}

// The `refs.json` of each new-layout ident `changed` touches, and of each those move in turn ([`settle`]), written where it differs, from
// the whole tree. The files written.
pub(in super::super) fn refresh(root: &Path, changed: &[String]) -> Result<Vec<String>, String> {
    settle(root, touched(root, changed, changed))
}

// Whether `changed` touches any new-layout ident, `placed` those of its paths added or deleted.
pub(in super::super) fn reached(root: &Path, changed: &[String], placed: &[String]) -> bool {
    !touched(root, changed, placed).is_empty()
}

// The `refs.json` of each ident of `start` written where it differs, and of each ident a written one moves, until none moves; nothing
// is read where `start` is empty. The scan is of every new-layout ident, any of which may move.
pub(in super::super) fn settle(root: &Path, start: Vec<String>) -> Result<Vec<String>, String> {
    if start.is_empty() {
        return Ok(Vec::new());
    }
    let all = idents(root);
    let cited = cite::read(root);
    let each: Vec<&str> = all.iter().map(String::as_str).collect();
    settled(root, start, &all, Scan::read(root, &cited, &each, None))
}

// [`refresh`] at a hand-in or a filing, `changed` every path the tree holds otherwise than `base` and `placed` those added or deleted: each list told
// from the base's and the changed files (`kept.rs`), the tree read whole only where a list is missing at the base. The files written.
pub(in super::super) fn since(
    root: &Path,
    base: &str,
    changed: &[String],
    placed: &[String],
) -> Result<Vec<String>, String> {
    settle_since(root, base, touched(root, changed, placed), changed)
}

// [`since`] for the idents `start`, found already.
pub(in super::super) fn settle_since(
    root: &Path,
    base: &str,
    start: Vec<String>,
    changed: &[String],
) -> Result<Vec<String>, String> {
    if start.is_empty() {
        return Ok(Vec::new());
    }
    let all = idents(root);
    let each: Vec<&str> = all.iter().map(String::as_str).collect();
    match super::kept::scan(root, base, &each, changed, false) {
        Some(scan) => settled(root, start, &all, scan),
        None => settle(root, start),
    }
}

// [`settle`]'s writing, from `scan`: `all` the tree's new-layout idents.
fn settled(
    root: &Path,
    start: Vec<String>,
    all: &[String],
    mut scan: Scan<'_>,
) -> Result<Vec<String>, String> {
    let mut owed: BTreeSet<String> = start.into_iter().collect();
    let mut written = BTreeSet::new();
    while let Some(name) = owed.pop_first() {
        let Some((rel, body)) = write(root, &name, &scan)? else {
            continue;
        };
        let (new, moved) = scan.wrote(&rel, &body);
        owed.extend(moved);
        if new {
            let paths = BTreeSet::from([rel.clone()]);
            owed.extend(all.iter().filter(|n| names_one(root, n, &paths)).cloned());
        }
        written.insert(rel);
    }
    Ok(written.into_iter().collect())
}

// Whether the file at `rel` holds `body`.
fn current(root: &Path, rel: &str, body: &str) -> bool {
    std::fs::read_to_string(root.join(rel)).is_ok_and(|t| t == body)
}

// Whether `name` is a new-layout ident whose `refs.json` is what one scan of the tree would write; nothing is written.
pub(in super::super) fn stands(root: &Path, name: &str) -> bool {
    standing(root, name) && {
        let cited = cite::read(root);
        let body = text(&assemble(
            root,
            name,
            &Scan::read(root, &cited, &[name], None),
        ));
        current(root, &format!("{}{FILE}", place(name)), &body)
    }
}

// `name`'s `refs.json` as `scan` tells it, written where it differs: its path and text, none where it stood so.
fn write(root: &Path, name: &str, scan: &Scan<'_>) -> Result<Option<(String, String)>, String> {
    let rel = format!("{}{FILE}", place(name));
    let body = text(&assemble(root, name, scan));
    if current(root, &rel, &body) {
        return Ok(None);
    }
    std::fs::write(root.join(&rel), &body)
        .map_err(|e| format!("{rel} could not be written: {e}"))?;
    Ok(Some((rel, body)))
}

// The `refs.json` of each of `names` that is a new-layout ident, written where it differs, from one scan of the tree for them all;
// another name passed over, and no list those move written ([`settle`] writes them). Each file written, from the tree's top.
pub(in super::super) fn regenerate(root: &Path, names: &[&str]) -> Result<Vec<String>, String> {
    let names: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| standing(root, n))
        .collect();
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let cited = cite::read(root);
    let scan = Scan::read(root, &cited, &names, None);
    let mut written = Vec::new();
    for name in names {
        written.extend(write(root, name, &scan)?.map(|(rel, _)| rel));
    }
    Ok(written)
}
