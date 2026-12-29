// `karo-gate measure filing-labels [--labels FILE [--ruled FILE]] [--count N] [--root DIR]`, behind `make filing-labels`: how rightly new
// tasks are typed, by a reader who does not see the types. One look has three asks, in order:
//
// 1. Alone: a sample of the tasks filed since the last look, open and closed, each by its id and the title it was filed with, its tags
//    taken off. No label is printed, and the reader opens no task's file. It writes `<id>: <type>, <type>` lines to a file.
// 2. `--labels`: each task whose filing gave other types than the reader, both sides shown, for the reader to rule on by `types.md`:
//    `<id>: wrong | incomplete | reader - <why>`, `reader` where the filing was right after all.
// 3. `--ruled` too: every difference must be ruled. The rows are written to [`RESULTS`], and a line of shares is added to [`KEPT`].
//
// The labels are those of the commit that added the task's file, and never those it has now, which may have been mended. The last look's
// `base` in [`KEPT`] is where the next one begins. `make tiers` holds how many are read and how often (`filing-look-sample`,
// `filing-look-every`); the promotion's runner files the task of a look that is due (`lane_tier`'s `snapshot/look.rs`).
// PROCESS: TASK_IS_ITS_OWN_FILE.labels_looked_at

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use super::filing_look::{added, base, setting, KEPT, SAMPLE};
use karo_gate_core::record::args::{parse, Spec};
use karo_gate_core::record::bundle::resolve;
use karo_records::features::{task_file, work_type};
use serde_json::{json, Value};

use super::events::git;
use super::reply;
use crate::Reply;

// Where the rows of a look go, a folder of its own for each.
const RESULTS: &str = "docs/process/TASK_IS_ITS_OWN_FILE/measurements/results";

const RULINGS: [&str; 3] = ["wrong", "incomplete", "reader"];

// A task as it was filed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Filed {
    id: String,
    title: String,
    // sorted; none where none was asked yet
    types: Vec<String>,
    by: &'static str,
}

// A task with the types the reader gave it.
type Read<'a> = (&'a Filed, Vec<String>);

// The types of `given`, sorted, or none where a word is no type.
fn types_of(given: &str) -> Vec<String> {
    let named = work_type::named(given).unwrap_or_default();
    let mut all: Vec<String> = named.split(',').map(|t| t.trim().to_owned()).collect();
    all.retain(|t| !t.is_empty());
    all.sort();
    all
}

// Who filed, by the subject of the commit.
fn filer(subject: &str) -> &'static str {
    if subject.contains("from the coordinator's tree") {
        "coordinator"
    } else if subject.contains("from a paperwork tree") {
        "paperwork tree"
    } else {
        "another commit"
    }
}

// A place in the sample's order, the same for the same id at each run, and no order of filing (FNV-1a).
fn place(id: &str) -> u64 {
    id.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

// `title` without the tags it opens with, some of which tell its kind.
fn untagged(title: &str) -> &str {
    let mut rest = title.trim();
    while let Some((_, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
        rest = after.trim_start();
    }
    rest
}

// `count` of the tasks filed since the last look, by id.
fn sample(root: &Path, count: usize) -> Result<Vec<Filed>, String> {
    let kept = std::fs::read_to_string(root.join(KEPT)).unwrap_or_default();
    let since = base(&kept).ok_or_else(|| format!("{KEPT} holds no look with a `base`"))?;
    let mut all = added(&|args| git(root, args).ok(), &since, "HEAD");
    all.sort_by_key(|a| place(&a.id));
    let mut out = Vec::new();
    for a in all {
        if out.len() == count {
            break;
        }
        let text = git(root, &["show", &format!("{}:{}", a.commit, a.path)])?;
        let Ok((fields, _)) = task_file::split(&text) else {
            continue;
        };
        let field = |key: &str| {
            let found = fields.iter().find(|(k, _)| *k == key);
            found.map_or("", |(_, v)| *v)
        };
        // a task given a new home was filed long before
        let title = field("title");
        if title.contains("(moved from ") || title.contains("(was feature ") {
            continue;
        }
        out.push(Filed {
            types: types_of(field("type")),
            title: untagged(title).to_owned(),
            by: filer(&a.subject),
            id: a.id,
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

// The `<id>: <words>` lines of `text`.
fn lines_of(text: &str) -> BTreeMap<&str, &str> {
    let pairs = text.lines().filter_map(|l| l.split_once(':'));
    pairs.map(|(id, w)| (id.trim(), w.trim())).collect()
}

// Each task of `all` with the reader's types.
//
// # Errors
// The tasks with none, or with a word that is no type.
fn read<'a>(all: &'a [Filed], given: &str) -> Result<Vec<Read<'a>>, String> {
    let said = lines_of(given);
    let types = |f: &'a Filed| (f, types_of(said.get(f.id.as_str()).unwrap_or(&"")));
    let out: Vec<Read<'a>> = all.iter().map(types).collect();
    let lacks = out.iter().filter(|(_, t)| t.is_empty());
    let lacks: Vec<&str> = lacks.map(|(f, _)| f.id.as_str()).collect();
    if lacks.is_empty() {
        return Ok(out);
    }
    Err(format!(
        "no types read, or a word that is none, for {}: a line each, `<id>: <type>, <type>`, of {}",
        lacks.join(", "),
        work_type::all()
    ))
}

// What the reader is handed.
fn blind(all: &[Filed]) -> String {
    let mut out = format!(
        "{} tasks as they were filed. Open none of their files. Read {}, write `<id>: <type>, <type>` for each to a file, then make filing-labels LABELS=<file>\n\n",
        all.len(),
        work_type::PAGE
    );
    for f in all {
        let _ = writeln!(out, "{}: {}\n", f.id, f.title);
    }
    out
}

// The differences, for the reader to rule on.
fn differences(read: &[Read]) -> String {
    let mut out = String::new();
    for (f, types) in read.iter().filter(|(f, t)| f.types != *t) {
        let (filed, types) = (f.types.join(", "), types.join(", "));
        let _ = writeln!(
            out,
            "{}: filed `{filed}`, read `{types}`\n  {}",
            f.id, f.title
        );
    }
    format!(
        "{out}\nRule on each by the words of {}, a line each in a file: `<id>: wrong | incomplete | reader - <why>` (`reader`: the filing was right). Then make filing-labels LABELS=<file> RULED=<file>\n",
        work_type::PAGE
    )
}

// The ruling of each task: `right` where both sides agree.
//
// # Errors
// The differences with no ruling and reason.
fn ruled(read: &[Read], given: &str) -> Result<Vec<&'static str>, String> {
    let said = lines_of(given);
    let ruling = |(f, types): &Read| {
        if f.types == *types {
            return Ok("right");
        }
        let words = said.get(f.id.as_str()).unwrap_or(&"");
        let (word, why) = words.split_once('-').unwrap_or((words, ""));
        let known = RULINGS.iter().find(|r| **r == word.trim());
        let known = known.filter(|_| !why.trim().is_empty());
        known.copied().ok_or_else(|| f.id.clone())
    };
    let all: Vec<Result<&'static str, String>> = read.iter().map(ruling).collect();
    let lacks: Vec<String> = all.iter().filter_map(|r| r.clone().err()).collect();
    if lacks.is_empty() {
        return Ok(all.into_iter().flatten().collect());
    }
    Err(format!(
        "no ruling with its reason for {}: a line each, `<id>: {} - <why>`",
        lacks.join(", "),
        RULINGS.join(" | ")
    ))
}

// The counts of the rulings under each key.
fn counted<'a>(each: impl Iterator<Item = (&'a str, &'static str)>) -> Value {
    let mut by: BTreeMap<&str, BTreeMap<&str, usize>> = BTreeMap::new();
    for (key, ruling) in each {
        *by.entry(key).or_default().entry(ruling).or_default() += 1;
    }
    json!(by)
}

// Writes the look down, and says where.
fn record(root: &Path, read: &[Read], rulings: &[&'static str]) -> Result<String, String> {
    let head = git(root, &["log", "-1", "--format=%H %cs %ct"])?;
    let mut head = head.split_whitespace();
    let mut next = || head.next().unwrap_or_default().to_owned();
    let (base, day, at) = (next(), next(), next());
    let each = || read.iter().zip(rulings.iter().copied());
    let mut rows = String::from("id\tfiled by\ttypes filed\ttypes read blind\truled\n");
    for ((f, types), r) in each() {
        let (filed, types) = (f.types.join(", "), types.join(", "));
        let _ = writeln!(rows, "{}\t{}\t{filed}\t{types}\t{r}", f.id, f.by);
    }
    let dir = format!("{RESULTS}/{day}-look-{at}");
    let types = each().flat_map(|((f, _), r)| f.types.iter().map(move |t| (t.as_str(), r)));
    let line = json!({
        "date": day, "command": "make filing-labels", "base": base, "read": read.len(),
        "ruled": counted(rulings.iter().map(|r| ("all", *r)))["all"],
        "by_type": counted(types),
        "by_filer": counted(each().map(|((f, _), r)| (f.by, r))),
        "rows": format!("{dir}/rows.tsv"),
    });
    let kept = std::fs::read_to_string(root.join(KEPT)).unwrap_or_default();
    std::fs::create_dir_all(root.join(&dir))
        .and_then(|()| std::fs::write(root.join(&dir).join("rows.tsv"), rows))
        .and_then(|()| std::fs::write(root.join(KEPT), format!("{kept}{line}\n")))
        .map_err(|e| format!("{dir}: {e}"))?;
    Ok(format!(
        "{line}\nwritten to {dir} and {KEPT}. A cause seen twice changes what a filing is asked, or {}\n",
        work_type::PAGE
    ))
}

// What one ask prints.
fn look(root: &Path, count: usize, labels: &str, ruling: &str) -> Result<String, String> {
    let file = |at: &str| std::fs::read_to_string(at).map_err(|e| format!("{at}: {e}"));
    let all = sample(root, count)?;
    if labels.is_empty() {
        return Ok(blind(&all));
    }
    let given = file(labels)?;
    let read = read(&all, &given)?;
    if ruling.is_empty() {
        return Ok(differences(&read));
    }
    record(root, &read, &ruled(&read, &file(ruling)?)?)
}

pub fn cli(args: &[String]) -> Reply {
    let specs = [
        Spec::value("--labels"),
        Spec::value("--ruled"),
        Spec::value("--count"),
        Spec::value("--root"),
    ];
    let p = match parse(args, &specs) {
        Ok(p) => p,
        Err(why) => return reply(String::new(), format!("filing-labels: {why}\n"), 2),
    };
    let root = resolve(p.text("--root", "."));
    let count = p.text("--count", "").parse();
    let count = count.unwrap_or_else(|_| setting(&root, SAMPLE));
    match look(&root, count, p.text("--labels", ""), p.text("--ruled", "")) {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(String::new(), format!("filing-labels: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
