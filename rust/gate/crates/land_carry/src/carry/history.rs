// A decision's history, `docs/process/<IDENT>/history.md` and its rolled-over parts `history/<nn>.md`, merged by whole entry over the
// file and its parts together. An entry is a `## ` heading with the lines under it, and stands alone, so where it stands is no choice.
//
// Text alone is not enough once one side has rolled its oldest entries over (`archive/history_parts.rs` of `karo_records`): the entries it
// moved stand beside those the other side added, which git reads as one passage both changed, and two sides that each rolled over have
// each written a part of the same number.
//
// - a part both sides added ([`part`]): the clone's is taken where its history holds every entry of the other's, so nothing is lost;
// - the file ([`merged`]): an entry one side added, changed or moved out is as that side has it. One that only the part not taken holds
//   stays in the file, to be rolled over again at the hand-in. An entry both sides changed stops, as does one changed on one side and
//   moved out on the other.

use std::collections::HashMap;
use std::path::Path;

use super::super::unfinished::{git, lines};
use super::keyed::laid;
use super::{ident_file, text_at, Form};

// The rule's name, as the carry's last line gives it.
pub const BY_ENTRY: &str = "both sides' entries";

// The decision's directory, `/` at its end, that `path` is a rolled-over part of the history of.
fn part_dir(path: &str) -> Option<&str> {
    let (dir, name) = path.rsplit_once("history/")?;
    let part = Path::new(name).extension().is_some_and(|e| e == "md") && !name.contains('/');
    let file = format!("{dir}history.md");
    (part && ident_file(&file, "history.md").is_some()).then_some(dir)
}

// The same of `path`, the file itself or a part.
pub fn dir(path: &str) -> Option<&str> {
    let file = ident_file(path, "history.md").and_then(|_| path.strip_suffix("history.md"));
    file.or_else(|| part_dir(path))
}

// `text` as what stands above its first entry and its entries, each with no blank line at its end.
fn entries(text: &str) -> (String, Vec<String>) {
    let mut out = vec![String::new()];
    for line in text.split_inclusive('\n') {
        if line.starts_with("## ") {
            out.push(String::new());
        }
        if let Some(last) = out.last_mut() {
            last.push_str(line);
        }
    }
    let mut out = out.into_iter().map(|e| e.trim_end().to_owned());
    (out.next().unwrap_or_default(), out.collect())
}

fn heading(entry: &str) -> &str {
    entry.lines().next().unwrap_or_default()
}

// The parts of the history of `dir` at `rev`, each path with its text.
fn parts(root: &Path, rev: &str, dir: &str) -> Result<Vec<(String, String)>, String> {
    let at = format!("{dir}history/");
    let named = git(root, &["ls-tree", "-r", "--name-only", rev, "--", &at])?.1;
    lines(&named)
        .into_iter()
        .map(|p| text_at(root, rev, &p).map(|text| (p, text)))
        .collect()
}

// Every entry of `parts`.
fn held(parts: &[(String, String)]) -> Vec<String> {
    parts.iter().flat_map(|(_, text)| entries(text).1).collect()
}

// Stops where both sides rolled one entry over into parts of two numbers: a part of `yours` that `mine` lacks comes in whole beside
// them, and the entry would stand twice.
fn once(mine: &[(String, String)], yours: &[(String, String)]) -> Result<(), String> {
    let rolled = held(mine);
    let beside = yours
        .iter()
        .filter(|(p, _)| !mine.iter().any(|m| m.0 == *p));
    let mut coming = beside.flat_map(|(_, text)| entries(text).1);
    match coming.find(|e| rolled.contains(e)) {
        Some(entry) => Err(format!(
            "both sides rolled one entry over, into parts of two numbers: {}",
            heading(&entry)
        )),
        None => Ok(()),
    }
}

// The part `path` that both sides added, the clone's at HEAD and the other's at `sha`: the clone's text, where that loses nothing; `None`
// where `path` is no part, or one that a side did not add.
pub fn part(root: &Path, path: &str, sha: &str) -> Result<Option<(String, &'static str)>, String> {
    let Some(dir) = part_dir(path) else {
        return Ok(None);
    };
    let (mine, yours) = (parts(root, "HEAD", dir)?, parts(root, sha, dir)?);
    let (ours, theirs) = (text_at(root, "HEAD", path)?, text_at(root, sha, path)?);
    if ours.is_empty() || theirs.is_empty() {
        return Ok(None);
    }
    let rolled = held(&mine);
    once(&mine, &yours)?;
    // the file as it is merged, or as ours has it where it is yet to be ([`merged`] keeps what stands there)
    let file = format!("{dir}history.md");
    let merged = git(root, &["show", &format!(":0:{file}")])?;
    let file = if merged.0 == 0 {
        merged.1
    } else {
        text_at(root, "HEAD", &file)?
    };
    let stand = [rolled, entries(&file).1].concat();
    match entries(&theirs).1.iter().find(|e| !stand.contains(e)) {
        Some(lost) => Err(format!(
            "both sides rolled the history over, and only one holds the entry as it is in: {}",
            heading(lost)
        )),
        None => Ok(Some((ours, BY_ENTRY))),
    }
}

// The history's file at `path` from its base, ours and theirs, by entry.
pub fn merged(
    root: &Path,
    path: &str,
    sha: &str,
    [base, ours, theirs]: [&str; 3],
) -> Result<String, String> {
    let dir = dir(path).unwrap_or_default();
    let (mine, yours) = (parts(root, "HEAD", dir)?, parts(root, sha, dir)?);
    once(&mine, &yours)?;
    // what the other side moved into a part of a number that ours has too, which is not taken
    let untaken: Vec<_> = yours
        .into_iter()
        .filter(|(p, text)| mine.iter().any(|(m, own)| m == p && own != text))
        .collect();
    by_entry([base, ours, theirs], &held(&mine), &held(&untaken))
}

// [`merged`], `rolled` the entries of ours' parts and `untaken` those of theirs' parts that are not taken.
fn by_entry(
    [base, ours, theirs]: [&str; 3],
    rolled: &[String],
    untaken: &[String],
) -> Result<String, String> {
    let [(b_head, base), (o_head, ours), (t_head, theirs)] = [base, ours, theirs].map(entries);
    let head = if t_head == b_head || t_head == o_head {
        o_head
    } else if o_head == b_head {
        t_head
    } else {
        return Err("both sides changed the lines above the entries".to_owned());
    };
    let [was, mine, yours] = [&base, &ours, &theirs].map(|side| {
        side.iter()
            .map(|e| (heading(e), e))
            .collect::<HashMap<_, _>>()
    });
    if was.len() + mine.len() + yours.len() != base.len() + ours.len() + theirs.len() {
        return Err("two entries under one heading".to_owned());
    }
    let mut kept: HashMap<&str, &String> = HashMap::new();
    for key in ours.iter().chain(&theirs).map(|e| heading(e)) {
        let [b, o, t] = [&was, &mine, &yours].map(|side| side.get(key).copied());
        let one = if o == t || t == b {
            o
        } else if t.is_none() && o.is_some_and(|o| untaken.contains(o)) {
            o
        } else if o == b {
            // the clone rolled over the entry the other side added too
            t.filter(|t| b.is_some() || !rolled.contains(t))
        } else {
            return Err(format!("both sides changed the entry: {key}"));
        };
        if let Some(one) = one {
            kept.insert(key, one);
        }
    }
    let keys = |side: &'_ [String]| -> Vec<String> {
        let stand = side
            .iter()
            .map(|e| heading(e))
            .filter(|k| kept.contains_key(k));
        stand.map(str::to_owned).collect()
    };
    let (first, other) = (keys(&ours), keys(&theirs));
    let order = laid(
        first.iter().map(String::as_str).collect(),
        &other.iter().map(String::as_str).collect::<Vec<_>>(),
        |k| !mine.contains_key(k),
        |k| !was.contains_key(k),
    );
    let head = Some(&head).filter(|h| !h.is_empty());
    let all = head
        .into_iter()
        .chain(order.iter().filter_map(|k| kept.get(k).copied()));
    Ok(all.map(|e| format!("{e}\n")).collect::<Vec<_>>().join("\n"))
}

// Whether the change of `sha` to `path`, a history's file or part, stands in the decision's history as the end reads it: each entry it
// wrote or changed there word for word, in whichever part, and none that it took out of the history. An entry moved into another part is
// no loss: `staging` may have rolled the same history over meanwhile.
pub fn kept(root: &Path, sha: &str, path: &str, form: Form) -> Result<bool, String> {
    let Some(dir) = dir(path) else {
        return Ok(false);
    };
    let whole = |rev: &str| -> Result<Vec<String>, String> {
        let file = entries(&text_at(root, rev, &format!("{dir}history.md"))?).1;
        Ok([file, held(&parts(root, rev, dir)?)].concat())
    };
    let stands = match form {
        Form::Commit => whole("HEAD")?,
        Form::NoCommit => on_disk(&root.join(dir)),
    };
    let was = entries(&text_at(root, &format!("{sha}^"), path)?);
    let is = entries(&text_at(root, sha, path)?);
    let wrote: Vec<&String> = is.1.iter().filter(|e| !was.1.contains(e)).collect();
    let took: Vec<&String> = was.1.iter().filter(|e| !is.1.contains(e)).collect();
    if was.0 != is.0 || (wrote.is_empty() && took.is_empty()) {
        return Ok(false);
    }
    let commit = whole(sha)?;
    Ok(wrote.iter().all(|e| stands.contains(e))
        && took
            .iter()
            .all(|e| commit.contains(e) || !stands.contains(e)))
}

// Every entry of the history in the directory `dir` of the working tree.
fn on_disk(dir: &Path) -> Vec<String> {
    let parts = std::fs::read_dir(dir.join("history")).into_iter().flatten();
    let files = parts.flatten().map(|e| e.path());
    files
        .chain([dir.join("history.md")])
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .flat_map(|text| entries(&text).1)
        .collect()
}

#[cfg(test)]
mod tests;
