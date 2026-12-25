// Where the answers are kept and how one is written and read back: the store's directory, one record a unit, the links and the
// quotation a record says were read, and whether a unit's answer still stands.

use super::*;

// The field of every link a quote-check note's answers read, each with its words (`units::link_pair`), and that of the moves a round's own
// EDITs made of them before the round was recorded, each by the pair before it.
pub const LINKS: &str = "links";
pub(super) const LINK_SETTLES: &str = "link_settles";

// The unit checks an agent's reply answers: `modal-research` answers three, any other its own.
pub(super) fn agent_checks(check: &str) -> Vec<String> {
    if check == "modal-research" {
        modals::RESEARCH_CHECKS
            .iter()
            .map(|c| (*c).to_owned())
            .collect()
    } else {
        vec![check.to_owned()]
    }
}

// A slug as a file name: percent-encoded, every byte but an ASCII letter, a digit and `_.-~`.
pub(super) fn quoted(slug: &str) -> String {
    let mut out = String::new();
    for b in slug.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~".contains(&b) {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

// The repository's answer records: the directory `RECORD_CHECKS_DIR` names, else one in its git directory.
#[must_use]
pub fn store(root: &Path) -> PathBuf {
    store_given(root, record_checks_dir())
}

// `RECORD_CHECKS_DIR`, the store a caller names, such as a fixture's. In this crate's own tests it is none, so that a store a session
// exports never takes their answers; a test names its store through [`store_given`] and its kin.
#[cfg(not(test))]
pub(crate) fn record_checks_dir() -> Option<std::ffi::OsString> {
    std::env::var_os("RECORD_CHECKS_DIR")
}

// `RECORD_CHECKS_DIR` in this crate's tests: none.
#[cfg(test)]
pub(crate) fn record_checks_dir() -> Option<std::ffi::OsString> {
    None
}

// [`store`] with `RECORD_CHECKS_DIR` read from the environment `root` carries: a dependent crate's test hands its own, so that a store a
// session exports neither takes its answers nor answers for it.
#[must_use]
pub fn store_in(root: &Rooted) -> PathBuf {
    store_given(root, root.opt("RECORD_CHECKS_DIR").map(Into::into))
}

// [`store`] with `RECORD_CHECKS_DIR` given. The git directory is read from the files (`layout::common_dir`), since a worktree's `.git` is
// a file and `<tree>/.git` is then no directory to keep a store in; git is asked only where no `.git` stands above the root.
pub(crate) fn store_given(root: &Path, named: Option<std::ffi::OsString>) -> PathBuf {
    store_named(named, &mut || {
        layout::common_dir(root).unwrap_or_else(|| Delta::new(root).git_dir())
    })
}

// [`store_given`] with the git directory asked for only where no store was named. It takes a `dyn` closure and is not generic, so that it
// is compiled once and every caller's run counts toward its coverage.
pub(crate) fn store_named(
    named: Option<std::ffi::OsString>,
    git_dir: &mut dyn FnMut() -> PathBuf,
) -> PathBuf {
    if let Some(dir) = named.filter(|d| !d.is_empty()) {
        return dir.into();
    }
    git_dir().join("record-checks")
}

pub(super) fn file_of(store_dir: &Path, slug: &str) -> PathBuf {
    store_dir.join(quoted(slug) + ".json")
}

// A unit's record, or `{}` for none or an unreadable one.
#[must_use]
pub fn read_answer(store_dir: &Path, slug: &str) -> Map<String, Value> {
    std::fs::read_to_string(file_of(store_dir, slug))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

pub(super) fn write_record(
    store_dir: &Path,
    slug: &str,
    rec: &Map<String, Value>,
    indent: Option<usize>,
    ascii: bool,
) -> Result<(), Fail> {
    let body = pyjson::dumps(&Value::Object(rec.clone()), indent, ascii) + "\n";
    std::fs::write(file_of(store_dir, slug), body).map_err(fail)
}

pub(super) fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_owned))
        .collect()
}

pub(super) fn holds(rec: &Map<String, Value>, field: &str, text: &str) -> bool {
    rec.get(field)
        .and_then(Value::as_array)
        .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(text)))
}

// The links halves of the quotation keys an answer keeps; empty for one that kept none, or only keys older than the links in them.
fn links_read(rec: &Map<String, Value>) -> Vec<&str> {
    rec.get("qkeys")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|k| ru::links_half(k.as_str()?))
        .collect()
}

// Whether a quote-check note's answer is known to have read other links than those of `key`, the note's quotation key now.
// PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim
#[must_use]
pub fn link_unread(store_dir: &Path, slug: &str, key: &str) -> bool {
    let rec = read_answer(store_dir, slug);
    let read = links_read(&rec);
    !read.is_empty() && !read.iter().any(|l| Some(*l) == ru::links_half(key))
}

// Whether `pair` (`units::link_pair`) is known unread: at the same words the note's answers read other links and not this one. A record that
// kept no link at these words cannot say. One from before the pairs were kept is asked by its last answer's quotation keys.
pub(super) fn pair_unread(rec: &Map<String, Value>, pair: &str) -> bool {
    let (words, links) = pair.split_once('@').unwrap_or((pair, ""));
    let kept = links_kept(rec);
    if kept.is_empty() {
        let read = links_read(rec);
        return !read.is_empty() && !read.contains(&links);
    }
    let mut beside = kept
        .iter()
        .filter(|p| p.split_once('@').is_some_and(|(w, _)| w == words))
        .peekable();
    beside.peek().is_some() && !beside.any(|p| p == pair)
}

// Every link pair a record's answers read.
#[must_use]
pub fn links_kept(rec: &Map<String, Value>) -> Vec<String> {
    strings(rec.get(LINKS))
}

pub(super) fn unit_link_unread(store_dir: &Path, u: &Unit) -> bool {
    u.links
        .as_ref()
        .is_some_and(|pair| pair_unread(&read_answer(store_dir, &u.slug), pair))
}

// Whether `u` is answered as it stands: at its words, and, for a quote-check note, at a link its answers are not known to have missed.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.moved_link_owes
#[must_use]
pub fn stands(store_dir: &Path, u: &Unit) -> bool {
    answered(store_dir, &u.slug, &u.fingerprint, &u.reading) && !unit_link_unread(store_dir, u)
}

// Whether quote-check has read a note as its quotation key `now` has it: its answer `rec` keeps that key, or main's words (`base`) have
// it. A key kept before the links were in it cannot say which page was read. It counts where the answer keeps no newer key and main's
// note, if there is one, links the same pages.
// PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim
pub(super) fn quotation_read(rec: &Map<String, Value>, now: &str, base: Option<&String>) -> bool {
    if holds(rec, "qkeys", now) || base.is_some_and(|b| b == now) {
        return true;
    }
    let (quotation, links) = now.split_once('@').unwrap_or((now, ""));
    let on_main = base.and_then(|b| ru::links_half(b)).unwrap_or("");
    holds(rec, "qkeys", quotation)
        && links_read(rec).is_empty()
        && (on_main.is_empty() || on_main == links)
}

// Records an answer; every fingerprint ever answered is kept.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn write_answer(
    store_dir: &Path,
    slug: &str,
    fp: &str,
    result: &str,
    pages: Option<&Value>,
) -> Result<(), Fail> {
    write_judged(
        store_dir,
        slug,
        fp,
        result,
        pages,
        build::current().as_ref(),
    )
}

// The field a re-run's answer carries: `{"fingerprint", "was"}`, the text it judged and the result the unit already held at that text. A
// re-run's new finding is one on text an earlier answer let stand, so a wording one is listed by `make apply-edits` and not applied; a
// factual one is applied.
pub const RERUN: &str = "rerun";
// The field an answer from a bundle carries: its manifest's digest, by which the same bundle recorded again is told from a re-run, whose
// manifest differs because its bundle holds one more earlier round.
pub const MANIFEST: &str = "manifest";

// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.rerun_wording_held
// [`write_answer`] for a check's reply, marking the record a re-run where `fp` was answered before: the earlier result stands beside the
// new one, and `make apply-edits` holds the re-run's wording EDITs on that unit while its fingerprint stands.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn answer_unit(
    store_dir: &Path,
    slug: &str,
    fp: &str,
    result: &str,
    pages: Option<&Value>,
    manifest: &str,
) -> Result<(), Fail> {
    let old = read_answer(store_dir, slug);
    // The same bundle recorded again (after a refused line or a hold) is the same round and no re-run: its mark, if any, stays.
    let same = !manifest.is_empty() && old.get(MANIFEST).and_then(Value::as_str) == Some(manifest);
    let mark = if same {
        old.get(RERUN).cloned()
    } else if answered(store_dir, slug, fp, "") {
        let was = old.get("result").and_then(Value::as_str).unwrap_or("");
        Some(json!({"fingerprint": fp, "was": was}))
    } else {
        None
    };
    write_answer(store_dir, slug, fp, result, pages)?;
    if manifest.is_empty() && mark.is_none() {
        return Ok(());
    }
    let mut rec = read_answer(store_dir, slug);
    if !manifest.is_empty() {
        rec.insert(MANIFEST.to_owned(), json!(manifest));
    }
    if let Some(m) = mark {
        rec.insert(RERUN.to_owned(), m);
    }
    write_record(store_dir, slug, &rec, Some(1), true)
}

// The result a unit held before a re-run on the text it holds now, or None where no re-run judged it or its text moved since.
#[must_use]
pub fn rerun_at(store_dir: &Path, slug: &str) -> Option<String> {
    let rec = read_answer(store_dir, slug);
    let mark = rec.get(RERUN)?;
    (mark.get("fingerprint") == rec.get("fingerprint")).then(|| {
        mark.get("was")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    })
}

// What `make record-checked` says of the units of `done` that it recorded as a re-run, one line each.
#[must_use]
pub fn rerun_said(store_dir: &Path, done: &[String]) -> String {
    let mut out = String::new();
    for slug in done {
        if let Some(was) = rerun_at(store_dir, slug) {
            let _ = writeln!(out, "record-checked: {slug} - a re-run on text answered before (was: {was}); its wording EDITs are held by make apply-edits and listed in noted.jsonl, not applied (451 T232)");
        }
    }
    out
}
