// The index built, searched and committed.
//
// It is stored in the archive, the private repository that holds the research corpus: `semantic-index/<model>/<shard>.npz` in the archive's
// working copy, one shard for each folder of the archive and one for each hundred questions of the record. A passage is keyed by a
// fingerprint of the model and its text, so an update embeds only the passages that are new or changed and rewrites only their shards. A
// change of model is a new folder, built whole.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use l7r_gate_archive::store::Archive;

use crate::corpus::{archived, files, groups, text_of, File};
use crate::embed::Embed;
use crate::npz::{f32_to_half, read, write, Shard};
use crate::text::{fingerprint, first, passages, read_lossy, slice, squeeze, strip_html};
use crate::{
    head, index_dir, rank, Error, Result, DIM, INDEX_DIR, MODEL, MODEL_DIR, PASSAGE_CHARS,
    QUESTIONS,
};

// One passage: its file, its text, its span.
struct Item {
    rel: String,
    text: String,
    span: [i64; 2],
}

fn int(v: usize) -> i64 {
    i64::try_from(v).unwrap_or(i64::MAX)
}

// Bring every shard up to date: each passage's vector kept where its fingerprint is already in the shard, embedded where it is new; a shard
// written only where its passages changed, or a passage's file or place in it (a file renamed embeds nothing). `only` names the shards to
// do, all where it is empty. `limit` stops after that many shards written, 0 for no limit; a run stopped early resumes where it left off,
// since each shard is written as it is done. Each shard written is told to `say`; returns them.
//
// # Errors
// A file cannot be read, a shard cannot be read or written or has no passage, a record page's number does not parse, or the embedder
// failed.
pub fn build(
    archive_dir: &Path,
    root: &Path,
    embed: &mut dyn Embed,
    only: &[String],
    limit: i64,
    when: (u16, u16),
    say: &mut dyn FnMut(&str),
) -> Result<Vec<String>> {
    let out_dir = index_dir(archive_dir);
    let mut written = Vec::new();
    // one shard's text in memory at a time: the whole corpus, over a hundred million characters, is never held at once
    for (shard, group) in groups(files(archive_dir, root)?) {
        if !only.is_empty() && !only.contains(&shard) {
            continue;
        }
        let Some(line) = refresh(&out_dir, &shard, group, None, embed, when)? else {
            continue;
        };
        say(&line);
        written.push(shard);
        if limit != 0 && int(written.len()) >= limit {
            break;
        }
    }
    Ok(written)
}

// One shard brought up to date from `group`, its files, and written where its passages, their files or their places changed: the
// line that says so, or none. With `new`, only the files the shard holds already and those named are taken, so that adding a capture
// embeds none of the others still lacking.
//
// THE WRITERS' LOCK is held from its reading to its writing: two commands that archive at once would each write the shard without the
// other's passages. It is not the archive's own lock, which a capture needs and an embedding of minutes would keep from it.
fn refresh(
    out_dir: &Path,
    shard: &str,
    mut group: Vec<File>,
    new: Option<&BTreeSet<String>>,
    embed: &mut dyn Embed,
    when: (u16, u16),
) -> Result<Option<String>> {
    let path = out_dir.join(format!("{shard}.npz"));
    let _lock = writers_lock(out_dir, LOCK_WAIT)?;
    let old = read(&path)?;
    if let Some(new) = new {
        let held: BTreeSet<&String> = old.iter().flat_map(|o| &o.paths).collect();
        group.retain(|f| new.contains(&f.rel) || held.contains(&f.rel));
    }
    let mut items = Vec::new();
    for f in &group {
        let chars: Vec<char> = text_of(f)?.chars().collect();
        for (s, e) in passages(&chars, PASSAGE_CHARS) {
            items.push(Item {
                rel: f.rel.clone(),
                text: chars[s..e].iter().collect(),
                span: [int(s), int(e)],
            });
        }
    }
    let fps: Vec<String> = items.iter().map(|i| fingerprint(&i.text)).collect();
    let paths: Vec<String> = items.iter().map(|i| i.rel.clone()).collect();
    let spans: Vec<[i64; 2]> = items.iter().map(|i| i.span).collect();
    let mut have: HashMap<&str, &[u16]> = HashMap::new();
    if let Some(o) = &old {
        if o.fps == fps && o.paths == paths && o.spans == spans {
            return Ok(None);
        }
        for (i, f) in o.fps.iter().enumerate() {
            have.insert(
                f,
                o.vecs.get(i * o.dim..(i + 1) * o.dim).unwrap_or_default(),
            );
        }
    }
    let todo: Vec<usize> = (0..fps.len())
        .filter(|&i| !have.contains_key(fps[i].as_str()))
        .collect();
    let texts: Vec<String> = todo.iter().map(|&i| items[i].text.clone()).collect();
    let embedded = embed.embed(&texts)?;
    // a passage twice in the shard takes the vector of its last embedding, so that both copies have one vector
    let got: HashMap<&str, &Vec<f32>> = todo
        .iter()
        .map(|&i| fps[i].as_str())
        .zip(&embedded)
        .collect();
    if fps.is_empty() {
        return Err(Error("need at least one array to stack".to_owned()));
    }
    let mut vecs = Vec::with_capacity(fps.len() * DIM);
    for f in &fps {
        match (have.get(f.as_str()), got.get(f.as_str())) {
            (Some(kept), _) => vecs.extend_from_slice(kept),
            (None, Some(v)) if v.len() == DIM => vecs.extend(v.iter().map(|x| f32_to_half(*x))),
            _ => {
                return Err(Error(format!(
                    "the embedder gave no {DIM}-long vector for a passage of {shard}"
                )))
            }
        }
    }
    let shard_data = Shard {
        fps,
        vecs,
        dim: DIM,
        paths,
        spans,
    };
    write(&path, &shard_data, when)?;
    Ok(Some(format!(
        "semantic-index: {shard} - {} passages, {} embedded",
        items.len(),
        todo.len()
    )))
}

// How long a shard's writer waits for another, in seconds.
// PROCESS: GUESS
const LOCK_WAIT: f64 = 600.0;

// The lock of the index's writers, beside the archive's working copy, held while the file is open.
fn writers_lock(out_dir: &Path, wait: f64) -> Result<std::fs::File> {
    let copy = out_dir.ancestors().nth(2).unwrap_or(out_dir);
    let at = copy.with_file_name("semantic-index.lock");
    karo_os::tool::flock_within(&at, wait)
        .map_err(|e| Error(format!("{}: {e}", at.display())))?
        .ok_or_else(|| Error(format!("{} is held by another build", at.display())))
}

// The archived texts named in `new` added to the index, the rest of what it lacks left out. The shards are written in the working copy,
// where every search reads them, and not committed: a commit for each capture would grow the archive's history by a whole shard, about
// 1 MB, each time. The next `make semantic-index` commits them.
//
// # Errors
// As [`build`].
pub fn add(
    archive_dir: &Path,
    new: &BTreeSet<String>,
    embed: &mut dyn Embed,
    when: (u16, u16),
    say: &mut dyn FnMut(&str),
) -> Result<()> {
    for (shard, group) in groups(archived(archive_dir)) {
        if group.iter().any(|f| new.contains(&f.rel)) {
            let done = refresh(
                &index_dir(archive_dir),
                &shard,
                group,
                Some(new),
                embed,
                when,
            )?;
            done.iter().for_each(|line| say(line));
        }
    }
    Ok(())
}

// The shards in the index folder, in name order.
#[must_use]
pub fn shard_paths(out_dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out: Vec<std::path::PathBuf> = std::fs::read_dir(out_dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().ends_with(".npz"))
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

// A shard that must be there.
//
// # Errors
// It is not there, or cannot be read.
pub fn must_read(path: &Path) -> Result<Shard> {
    read(path)?.ok_or_else(|| Error(format!("AssertionError: {} is not a shard", path.display())))
}

// One hit: its similarity, its file and span.
pub type Found = (f32, String, i64, i64);

// The `k` passages nearest `question`, the nearest first.
//
// # Errors
// A shard cannot be read, or the embedder failed.
pub fn find(
    archive_dir: &Path,
    question: &str,
    embed: &mut dyn Embed,
    k: i64,
) -> Result<Vec<Found>> {
    let shards = shard_paths(&index_dir(archive_dir));
    if shards.is_empty() {
        return Ok(Vec::new());
    }
    let q = embed
        .embed(&[question.to_owned()])?
        .into_iter()
        .next()
        .unwrap_or_default();
    let mut best: Vec<Found> = Vec::new();
    for p in shards {
        let z = must_read(&p)?;
        let sims = rank::sims(&z.vecs, z.dim, &q);
        let order = rank::order(&sims);
        for &i in &order[..head(order.len(), k)] {
            let span = z.spans.get(i).copied().unwrap_or_default();
            best.push((
                sims[i],
                z.paths.get(i).cloned().unwrap_or_default(),
                span[0],
                span[1],
            ));
        }
    }
    // the similarity, then the path and the span, all descending, so that the order never varies
    best.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.1.cmp(&a.1))
            .then(b.2.cmp(&a.2))
            .then(b.3.cmp(&a.3))
    });
    best.truncate(head(best.len(), k));
    Ok(best)
}

// A record page's or an archived text's text, as it was indexed.
//
// # Errors
// It cannot be read.
pub fn text_at(archive_dir: &Path, root: &Path, rel: &str) -> Result<String> {
    if rel.starts_with(QUESTIONS) {
        return Ok(strip_html(&read_lossy(&root.join(rel))?));
    }
    read_lossy(&archive_dir.join(rel))
}

// The passage's opening words, read again from its file: the index holds no text.
//
// # Errors
// It cannot be read.
pub fn preview(
    archive_dir: &Path,
    root: &Path,
    rel: &str,
    start: i64,
    end: i64,
    width: usize,
) -> Result<String> {
    let chars: Vec<char> = text_at(archive_dir, root, rel)?.chars().collect();
    Ok(first(&squeeze(&slice(&chars, start, end)), width))
}

// Commit every shard that differs from its last commit, those [`add`] wrote among them, and push, under the archive's lock: empty on
// success or where nothing changed, else git's complaint about the push.
//
// # Errors
// The lock, a git step, or the push could not run.
pub fn commit(store: &Archive, say: &mut dyn FnMut(&str)) -> Result<String> {
    if !index_dir(&store.dir).is_dir() {
        return Ok(String::new());
    }
    let failed = |e: l7r_gate_archive::Error| Error(e.to_string());
    let folder = format!("{INDEX_DIR}/{MODEL_DIR}");
    let why = {
        let _lock = store.locked(600.0).map_err(failed)?;
        store.git(&["add", "--", &folder], true).map_err(failed)?;
        let staged = store
            .git(&["diff", "--cached", "--name-only", "--", &folder], true)
            .map_err(failed)?
            .stdout;
        let staged = String::from_utf8_lossy(&staged).into_owned();
        let shards: Vec<&str> = staged
            .lines()
            .filter_map(|l| l.rsplit('/').next()?.strip_suffix(".npz"))
            .collect();
        if shards.is_empty() {
            return Ok(String::new());
        }
        let more = if shards.len() > 8 { " ..." } else { "" };
        let message = format!(
            "the semantic index ({MODEL}): {} shard(s) - {}{more}",
            shards.len(),
            shards[..shards.len().min(8)].join(", ")
        );
        store
            .git(&["commit", "-q", "-m", &message], true)
            .map_err(failed)?;
        store.push().map_err(failed)?
    };
    say(&if why.is_empty() {
        "semantic-index: committed and pushed".to_owned()
    } else {
        format!("semantic-index: the push failed - {why}")
    });
    Ok(why)
}

#[cfg(test)]
mod tests;
