// The digest index of plan.md's versions kept on disk: for each commit it covers, which (key, digest) each block and task section
// had, so that a process asking where an earlier text is reads one file and need not fetch and parse every version. Without it each
// process that asks (a landing's tick checks, `plan push`) spends seconds indexing the versions again, and more with every commit.
//
// WHAT IT HOLDS: digests only, never a text. One line a commit (its id is its line's place), then one line a distinct (key,
// digest) with the ids of the commits holding it as runs (`0-24,30`). A 1 MB plan.md of 477 versions has about 79,500 (key, digest)
// entries but only a few thousand distinct ones, so the file stays small where a row a version and key would be about 12 MB.
//
// WHY IT IS NEVER STALE: a commit's plan never changes, so an entry, once true, stays true; the index can only be incomplete, and an
// incomplete one costs a fetch. Two things could break that, and each is closed:
// - A version that could not be read (a failed or truncated `cat-file`, a commit where the path is gone) is never written, so a
//   passing failure is not kept.
// - A parser that digests differently is caught by the file's header, which carries the stamp of the code that computes a digest
//   (`sections/digests.rs`: the hash of that file and of the files it compiles in, the entries of `Cargo.lock` it uses among them; its
//   test holds it to reaching nothing else). A file another digest code wrote is read as nothing, never merged: pool trees share the git directory.
//   Each load also re-parses one commit the file covers (the canary) and drops the file on any difference, which samples what the
//   stamp does not name: the toolchain, a dependency's features.
//
// EACH DIGEST CODE HAS A FILE OF ITS OWN ([`own`]), named by its stamp. Pool trees stand at different commits, so two digest codes are
// in use at once whenever that code changes; sharing one file, each would read the other's as nothing, index every version again and
// write over it, by turns. The file of a code no longer in use is dropped ([`drop_unused`]).
//
// WRITTEN by the reader, through a temporary file and a rename, after merging what is on disk then: of two processes racing, the
// loser's additions are lost at most and indexed again, and no answer is ever wrong.
//
// THE KEPT TEXTS (`texts/`, the answers of earlier questions) are BOUNDED: each write prunes the directory to `TEXTS_CAP`, least
// recently used first - a text's mtime is touched when a question reads it - so a text asked again and again stays. A dropped one costs
// a fetch of that one version.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::super::sections::digest;
use super::Version;

const DIR: &str = "plan-index";
// The 2 is the format: a version is the WHOLE plan at its commit, its rolled-over parts included, and a commit that changed only a
// part is one. A file of format 1, which covers plan.md alone, is read as nothing and indexed again.
const HEADER: &str = "karo plan-index 2";

// The header line: the format and the stamp of the code that computes the digests.
fn header() -> &'static str {
    static LINE: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| header_of(&super::super::sections::digests::stamp()));
    &LINE
}

// The header an index written by the digest code stamped `stamp` carries.
fn header_of(stamp: &str) -> String {
    format!("{HEADER} {stamp}")
}

// (key -> digest -> the ids of the commits holding it, ascending).
type Holders = HashMap<String, HashMap<String, Vec<u32>>>;

// The covered commits and, for blocks and sections apart, which commits held each (key, digest).
#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Index {
    commits: Vec<String>,
    ids: HashMap<String, u32>,
    blocks: Holders,
    sections: Holders,
    // Whether this process added a commit the file on disk may not hold.
    pub(super) dirty: bool,
}

// The name of the index of `rel` (plan.md's path in the repository) in the common git directory `git_dir`: what the list of versions
// and the kept texts, which no digest code changes, are named by, and [`own`] with its stamp.
pub(super) fn file(git_dir: &Path, rel: &str) -> PathBuf {
    let name = rel.replace('%', "%25").replace('/', "%2F");
    git_dir.join(DIR).join(format!("{name}.idx"))
}

// The file the index named `file` is kept in by this build's digest code.
pub(super) fn own(file: &Path) -> PathBuf {
    file.with_extension(format!(
        "{}.idx",
        &super::super::sections::digests::stamp()[..12]
    ))
}

impl Index {
    fn holders(&self, block: bool) -> &Holders {
        if block {
            &self.blocks
        } else {
            &self.sections
        }
    }

    // The id of `rev` where the index covers it.
    pub(super) fn covers(&self, rev: &str) -> Option<u32> {
        self.ids.get(rev).copied()
    }

    // The commit added last.
    pub(super) fn last_added(&self) -> Option<&str> {
        self.commits.last().map(String::as_str)
    }

    // Whether the version `id` held `key` (a block's key when `block`, else a task) at the digest `sha`.
    pub(super) fn holds(&self, block: bool, key: &str, sha: &str, id: u32) -> bool {
        self.holders(block)
            .get(key)
            .and_then(|shas| shas.get(sha))
            .is_some_and(|ids| ids.binary_search(&id).is_ok())
    }

    fn push(&mut self, rev: &str) -> u32 {
        let id = u32::try_from(self.commits.len()).unwrap_or(u32::MAX);
        self.commits.push(rev.to_owned());
        self.ids.insert(rev.to_owned(), id);
        id
    }

    // Cover `rev`, read as `version`; a key that could not be written on its line leaves the commit out (an incomplete index).
    pub(super) fn add(&mut self, rev: &str, version: &Version) {
        let keys = version.blocks.keys().chain(version.sections.keys());
        if self.ids.contains_key(rev) || keys.into_iter().any(|k| k.contains('\n')) {
            return;
        }
        let id = self.push(rev);
        for (holders, entries) in [
            (&mut self.blocks, &version.blocks),
            (&mut self.sections, &version.sections),
        ] {
            for (key, (sha, _)) in entries {
                let shas = holders.entry(key.to_string()).or_default();
                shas.entry(sha.to_string()).or_default().push(id);
            }
        }
        self.dirty = true;
    }

    // Take in every commit `other` covers that this does not; the new ids follow every id held, so each list stays ascending.
    pub(super) fn absorb(&mut self, other: Self) {
        let map: Vec<Option<u32>> = other
            .commits
            .iter()
            .map(|c| (!self.ids.contains_key(c)).then(|| self.push(c)))
            .collect();
        for (holders, theirs) in [
            (&mut self.blocks, other.blocks),
            (&mut self.sections, other.sections),
        ] {
            for (key, shas) in theirs {
                for (sha, ids) in shas {
                    let new: Vec<u32> = ids.iter().filter_map(|i| map[*i as usize]).collect();
                    if !new.is_empty() {
                        let mine = holders.entry(key.clone()).or_default();
                        mine.entry(sha).or_default().extend(new);
                    }
                }
            }
        }
    }

    // Every (block?, key, digest) the version `id` held, sorted: what the canary compares.
    pub(super) fn entries_of(&self, id: u32) -> Vec<(bool, String, String)> {
        let mut out = Vec::new();
        for block in [true, false] {
            for (key, shas) in self.holders(block) {
                for (sha, ids) in shas {
                    if ids.binary_search(&id).is_ok() {
                        out.push((block, key.clone(), sha.clone()));
                    }
                }
            }
        }
        out.sort();
        out
    }

    pub(super) fn encode(&self) -> String {
        let mut out = format!("{}\n", header());
        for commit in &self.commits {
            let _ = writeln!(out, "c {commit}");
        }
        for (tag, block) in [("b", true), ("s", false)] {
            for (key, shas) in self.holders(block) {
                for (sha, ids) in shas {
                    let _ = writeln!(out, "{tag} {sha} {} {key}", runs(ids));
                }
            }
        }
        out
    }

    // The index a file holds, or None for anything but what [`Index::encode`] writes.
    pub(super) fn decode(text: &str) -> Option<Self> {
        let mut lines = text.split('\n');
        if lines.next()? != header() {
            return None;
        }
        let mut index = Self::default();
        for line in lines.filter(|l| !l.is_empty()) {
            let (tag, rest) = line.split_once(' ')?;
            if tag == "c" {
                if index.ids.contains_key(rest) {
                    return None;
                }
                index.push(rest);
                continue;
            }
            let block = match tag {
                "b" => true,
                "s" => false,
                _ => return None,
            };
            let mut parts = rest.splitn(3, ' ');
            let (sha, runs, key) = (parts.next()?, parts.next()?, parts.next()?);
            let ids = unruns(runs, index.commits.len())?;
            let holders = if block {
                &mut index.blocks
            } else {
                &mut index.sections
            };
            let shas = holders.entry(key.to_owned()).or_default();
            if shas.insert(sha.to_owned(), ids).is_some() {
                return None;
            }
        }
        Some(index)
    }
}

// Ascending ids as runs: `0-24,30`.
fn runs(ids: &[u32]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < ids.len() {
        let mut j = i;
        while j + 1 < ids.len() && ids[j + 1] == ids[j] + 1 {
            j += 1;
        }
        let sep = if out.is_empty() { "" } else { "," };
        let _ = if i == j {
            write!(out, "{sep}{}", ids[i])
        } else {
            write!(out, "{sep}{}-{}", ids[i], ids[j])
        };
        i = j + 1;
    }
    out
}

// The ids of `runs`, each below `count` and ascending, or None.
fn unruns(runs: &str, count: usize) -> Option<Vec<u32>> {
    let mut ids: Vec<u32> = Vec::new();
    for run in runs.split(',') {
        let (from, to) = run.split_once('-').unwrap_or((run, run));
        let (from, to): (u32, u32) = (from.parse().ok()?, to.parse().ok()?);
        if from > to || ids.last().is_some_and(|l| *l >= from) || to as usize >= count {
            return None;
        }
        ids.extend(from..=to);
    }
    Some(ids)
}

// The index on disk named `file`; an empty one where none is, or none readable.
pub(super) fn read(file: &Path) -> Index {
    std::fs::read_to_string(own(file))
        .ok()
        .and_then(|text| Index::decode(&text))
        .unwrap_or_default()
}

// The file of the text `key` (a block's key when `block`, else a task) had at `commit`, beside the index `file`: a question's
// answer, kept so that a later process reads no version for it. Its commit makes it immutable as the index is.
pub(super) fn text_file(file: &Path, commit: &str, block: bool, key: &str) -> PathBuf {
    let kind = if block { "b" } else { "s" };
    let plan = file.file_name().unwrap_or_default().to_string_lossy();
    let name = digest(format!("{plan}\0{commit}\0{kind}\0{key}").as_bytes());
    file.with_file_name("texts").join(format!("{name}.txt"))
}

// The kept texts' most bytes, every plan's together: a GUESS knob. One landing check of 35 tasks with its plan push kept 728 KB of
// texts, so 4 MiB holds about five such passes; a text past it costs one version's fetch when it is asked again, never a wrong answer.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
pub(super) const TEXTS_CAP: u64 = 4 << 20;

// Keep `text` at `path` where it is not kept already, the directory then pruned to [`TEXTS_CAP`]; where it is, a read (touched).
pub(super) fn keep_text(path: &Path, text: &str) {
    if std::fs::read_to_string(path).ok().as_deref() == Some(text) {
        touch(path);
    } else {
        put(path, text);
        prune(path.parent().unwrap_or(path), path, TEXTS_CAP);
    }
}

// Mark the kept text at `path` read now (its mtime, which [`prune`] orders by); a failure, or a text gone, marks nothing.
pub(super) fn touch(path: &Path) {
    let file = std::fs::File::options().write(true).open(path);
    let _ = file.and_then(|f| f.set_modified(std::time::SystemTime::now()));
}

// Drop the files of `dir` read least recently until what is left is at most `cap` bytes; `kept`, the text just written, is counted
// first and never dropped. Every file counts, a temporary one left by a killed process too. Where another process removes a file
// first, or reads one as it goes, that costs a later fetch of its version, never a wrong answer (`kept_text` checks a text's digest).
fn prune(dir: &Path, kept: &Path, cap: u64) {
    let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path() != kept)
        .filter_map(|e| {
            e.metadata().ok().map(|m| {
                (
                    m.modified().unwrap_or(std::time::UNIX_EPOCH),
                    m.len(),
                    e.path(),
                )
            })
        })
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    let mut total = std::fs::metadata(kept).map_or(0, |m| m.len());
    for (_, len, path) in files {
        total += len;
        if total > cap {
            let _ = std::fs::remove_file(path);
        }
    }
}

// Write `index`, named `file`, merged with `on_disk`, what the file holds now, which the caller has checked by its canary; through a
// temporary file and a rename, and a failure to write leaves the index incomplete.
pub(super) fn save(file: &Path, index: &mut Index, on_disk: Index) {
    index.absorb(on_disk);
    index.dirty = false;
    let path = own(file);
    put(&path, &index.encode());
    drop_unused(file, &path);
}

// How long another digest code's index is kept after it was last written: a GUESS knob. A pool tree is behind by hours, seldom a day;
// one dropped too soon costs its reader one indexing.
// PROCESS: GUESS
const UNUSED: std::time::Duration = std::time::Duration::from_secs(3 * 86_400);

// Drop each other index of the plan named `file`, `mine` apart, that was last written longer ago than [`UNUSED`].
fn drop_unused(file: &Path, mine: &Path) {
    let plan = format!(
        "{}.",
        file.file_stem().unwrap_or_default().to_string_lossy()
    );
    let all = std::fs::read_dir(file.parent().unwrap_or(file));
    for other in all.into_iter().flatten().flatten() {
        let name = other.file_name().to_string_lossy().into_owned();
        let written = other.metadata().and_then(|m| m.modified()).ok();
        let unused = written
            .and_then(|w| w.elapsed().ok())
            .is_some_and(|age| age > UNUSED);
        if unused && other.path() != mine && name.starts_with(&plan) && name.ends_with(".idx") {
            let _ = std::fs::remove_file(other.path());
        }
    }
}

// Write `contents` at `path` through a temporary file and a rename; a failure writes nothing.
pub(super) fn put(path: &Path, contents: &str) {
    let Some(dir) = path.parent() else { return };
    let _ = std::fs::create_dir_all(dir);
    let tmp = dir.join(format!(
        ".{}.{}.{}.tmp",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id(),
        unique()
    ));
    if std::fs::write(&tmp, contents).is_ok() && std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

// A number no other temporary file of this process has had.
fn unique() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

// The version's (block?, key, digest) entries, sorted, for the canary.
pub(super) fn entries(version: &Version) -> Vec<(bool, String, String)> {
    let mut out: Vec<(bool, String, String)> =
        [(true, &version.blocks), (false, &version.sections)]
            .into_iter()
            .flat_map(|(block, map)| {
                map.iter()
                    .map(move |(key, (sha, _))| (block, key.to_string(), sha.to_string()))
            })
            .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests;
