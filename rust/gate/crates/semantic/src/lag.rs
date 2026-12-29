// What the archive holds and the index does not: said in each search's answer, and kept from growing by the commands that archive.
//
// A capture made after the index was built is found by no search by meaning, and the search looks complete. So [`note`] counts the pages
// lacking, and [`after`] adds what a command archived as that command ends.

use std::collections::BTreeSet;
use std::io::Read as _;
use std::path::Path;

use crate::cli::Reach;
use crate::corpus::{archived, record_pages, text_of, File};
use crate::index::{add, shard_paths};
use crate::search::source_of;
use crate::text::passages;
use crate::{index_dir, npz, Reply, Result, PASSAGE_CHARS, QUESTIONS};

// The bytes of a text read first to see whether it has words: the archive lacks thousands at times, 184 MB of them on 2026-12-26, and
// nearly every one has a word in its first line.
// PROCESS: GUESS
const HEAD: u64 = 4096;

// Whether the index can hold the file: a text of whitespace alone has no passage. One that cannot be read counts as lacking.
fn has_words(f: &File) -> bool {
    let words = |t: &str| !passages(&t.chars().collect::<Vec<_>>(), PASSAGE_CHARS).is_empty();
    let mut head = Vec::new();
    let read = std::fs::File::open(&f.path).and_then(|o| o.take(HEAD).read_to_end(&mut head));
    read.is_err()
        || words(&String::from_utf8_lossy(&head))
        || (head.len() as u64 == HEAD && text_of(f).map_or(true, |t| words(&t)))
}

// What the index lacks of the archive's pages and of the record's: how many, and of how many.
#[derive(Debug, PartialEq, Eq)]
pub struct Lacking {
    pub archived: (usize, usize),
    pub record: (usize, usize),
}

// The pages the index holds no text of. An archived page captured again counts while its new text is lacking; a record page whose words
// changed since does not, its older passages being found.
//
// # Errors
// A shard cannot be read.
pub fn lacking(archive_dir: &Path, root: &Path) -> Result<Lacking> {
    let mut held = BTreeSet::new();
    for p in shard_paths(&index_dir(archive_dir)) {
        held.extend(npz::paths(&p)?);
    }
    let files = archived(archive_dir);
    let all: BTreeSet<String> = files.iter().map(|f| source_of(&f.rel)).collect();
    let mut lacks = BTreeSet::new();
    for f in files.iter().filter(|f| !held.contains(&f.rel)) {
        let page = source_of(&f.rel);
        // one text of a page is enough, so its others are not opened
        if !lacks.contains(&page) && has_words(f) {
            lacks.insert(page);
        }
    }
    let pages = record_pages(root);
    let unread = pages
        .iter()
        .filter(|name| !held.contains(&format!("{QUESTIONS}/{name}")))
        .count();
    Ok(Lacking {
        archived: (lacks.len(), all.len()),
        record: (unread, pages.len()),
    })
}

// The line a search by meaning says of the pages the index lacks; empty where it lacks none.
//
// # Errors
// As [`lacking`].
pub fn note(archive_dir: &Path, root: &Path) -> Result<String> {
    let Lacking { archived, record } = lacking(archive_dir, root)?;
    Ok(if archived.0 + record.0 == 0 {
        String::new()
    } else {
        format!(
            "NOT SEARCHED BY MEANING, the index lacks them: {} of the archive's {} pages, {} of the record's {} - \
             `make research-search TERMS=` reads them by their words; `make semantic-index` adds them\n",
            archived.0, archived.1, record.0, record.1
        )
    })
}

// `search`'s answer with [`note`]'s line, empty where the search is not `asked` by meaning. THE COUNT RUNS BESIDE THE SEARCH: it waits on the
// disk for seconds while the search waits on the model, and one after the other a search would take half as long again.
pub fn beside<T>(
    archive_dir: &Path,
    root: &Path,
    asked: bool,
    search: impl FnOnce() -> T,
) -> (Result<String>, T) {
    std::thread::scope(|s| {
        let counted = asked.then(|| s.spawn(|| note(archive_dir, root)));
        let found = search();
        let said = counted.map_or(Ok(String::new()), |c| {
            c.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
        });
        (said, found)
    })
}

// Runs `step`, a command that may archive pages, then adds the texts it archived to the index. Its output is said first, because
// embedding a book takes minutes and the capture is already kept. A failure to add is said and changes no exit code: [`note`] counts
// the page until a build adds it. Where there is no index, none is begun.
pub fn after(step: &dyn Fn() -> Reply, cwd: &Path, reach: &Reach<'_>) -> Reply {
    let root = karo_maps_record::consulted::repo_root(Some(cwd));
    let dir = (reach.store)(&root, false).dir;
    let before: BTreeSet<String> = archived(&dir).into_iter().map(|f| f.rel).collect();
    let mut reply = step();
    let new: BTreeSet<String> = archived(&dir)
        .into_iter()
        .filter(|f| !before.contains(&f.rel) && has_words(f))
        .map(|f| f.rel)
        .collect();
    if new.is_empty() || !index_dir(&dir).is_dir() {
        return reply;
    }
    let told = std::mem::take(&mut reply.stdout);
    if !told.is_empty() {
        (reach.say)(told.strip_suffix('\n').unwrap_or(&told));
    }
    let mut embed = (reach.embed)(&root, &karo_maps_record::consulted::home(&root));
    let mut say = |line: &str| (reach.say)(line);
    if let Err(e) = add(&dir, &new, embed.as_mut(), (reach.when)(), &mut say) {
        say(&format!(
            "semantic-index: archived, but not all added to the search by meaning: {e} - `make semantic-index` adds it"
        ));
    }
    reply
}

#[cfg(test)]
mod tests;
