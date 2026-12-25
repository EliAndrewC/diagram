// `check process-idents --cite <IDENT>` and `--cite-all` (`make process-cite [IDENT=]`): every citation of one ident, or of every
// ident with a summary, rewritten to the bare `PROCESS: <IDENT>[.<rule>]`. A summary copied into a citation goes out of step with the
// ident's own, so `summary.rs` refuses it and this takes it out.
//
// The citations are those the check reads, `cite.rs`'s and the checklists' outside `CITED` (`checklist.rs`), so it reaches every line
// the check refuses. Where the words after a citation's names are its ident's summary word for word, they are cut at the names' end.
// The list of names is kept as written (backticks, a rule's `<IDENT>.<rule>`, several idents), and so is, in HTML, what follows the
// comment. Other words, a reason and not the summary, are left, and so is a bare line, so a second run changes nothing. Each line
// keeps its ending. An `ident.json` that cannot be read, or a malformed summary, exits 2 and writes nothing. So does `--cite` on an
// ident with no summary, which `--cite-all` passes over.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::cite::{self, Citation};
use super::{checklist, summary, DIR};
use crate::checks::Outcome;

// What a rewrite came to.
#[derive(Default)]
struct Count {
    stripped: usize,
    right: usize,
    files: BTreeSet<String>,
}

// PROCESS: PROCESS_CITATION_FORM.citation_bare
// One citation's line with the summary `said` cut from it, or None where it does not carry it.
fn edit(line: &str, c: &Citation, said: &str) -> Option<String> {
    if c.summary.as_deref() != Some(said) {
        return None;
    }
    let p = &c.place;
    let close = if p.marker == "<!--" { " -->" } else { "" };
    let after = if close.is_empty() {
        p.words.end
    } else {
        p.words.end + 3
    };
    Some(format!(
        "{}{close}{}",
        line.get(..p.list.end)?,
        line.get(after..)?
    ))
}

// One file's citations each stripped of its summary, its text written back where it changed.
fn file(root: &Path, path: &str, cited: &[(&Citation, &str)], count: &mut Count) {
    let full = root.join(path);
    let text = std::fs::read_to_string(&full).unwrap_or_default();
    let mut lines: Vec<(String, &str)> = text
        .split_inclusive('\n')
        .map(|l| {
            let body = l
                .strip_suffix('\n')
                .map_or(l, |b| b.strip_suffix('\r').unwrap_or(b));
            (body.to_owned(), &l[body.len()..])
        })
        .collect();
    let mut ordered: Vec<&(&Citation, &str)> = cited.iter().collect();
    // right to left along a line, so each edit's spans still stand
    ordered.sort_by_key(|(c, _)| (c.line, std::cmp::Reverse(c.place.words.start)));
    for (c, said) in ordered {
        let at = c.line - 1;
        match edit(&lines[at].0, c, said) {
            None => count.right += 1,
            Some(kept) => {
                count.stripped += 1;
                lines[at].0 = kept;
            }
        }
    }
    let mut out = String::with_capacity(text.len());
    for (b, e) in &lines {
        out.push_str(b);
        out.push_str(e);
    }
    if out != text && std::fs::write(&full, out).is_ok() {
        count.files.insert(path.to_owned());
    }
}

// `name`'s summary from its `ident.json`, or why there is none: `Err(None)` where the file has no summary, which a sweep skips, else
// the refusal to print.
fn said(root: &Path, name: &str) -> Result<String, Option<String>> {
    let at = format!("{DIR}/{name}/ident.json");
    let parsed = std::fs::read_to_string(root.join(&at))
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok());
    let Some(v) = parsed else {
        return Err(Some(format!(
            "{at} cannot be read - name an ident with a directory"
        )));
    };
    if v.get("summary").is_none() {
        return Err(None);
    }
    let mut problems = Vec::new();
    summary::field(name, &v, &mut problems).ok_or_else(|| Some(problems.join("; ")))
}

// Every citation the check reads: `cite.rs`'s and the checklists'.
fn every(root: &Path) -> Vec<Citation> {
    let mut cited = cite::read(root);
    cited.extend(checklist::judge(root, &mut Vec::new()).cited);
    cited
}

// Each citation in `cited` of an ident in `sums` stripped of that ident's summary, each file read and written once, so the edits of
// several idents on one line still stand.
fn strip(root: &Path, cited: &[Citation], sums: &[(String, String)]) -> Count {
    let mut files: BTreeMap<&str, Vec<(&Citation, &str)>> = BTreeMap::new();
    for (name, said) in sums {
        for c in cited.iter().filter(|c| c.names.contains(name)) {
            files.entry(c.path.as_str()).or_default().push((c, said));
        }
    }
    let mut count = Count::default();
    for (path, of) in &files {
        file(root, path, of, &mut count);
    }
    count
}

fn told(head: &str, count: &Count) -> Outcome {
    Outcome::out(format!(
        "{head} {} citation(s) stripped to the bare ident in {} file(s); {} already bare or carrying other words\n",
        count.stripped,
        count.files.len(),
        count.right
    ))
}

// `--cite <name>` over the tree at `root`.
pub(super) fn run(root: &Path, name: &str) -> Outcome {
    let head = format!("check-process-idents: --cite {name}:");
    let summary = match said(root, name) {
        Ok(s) => s,
        Err(why) => {
            let why = why.unwrap_or_else(|| {
                format!("{DIR}/{name}/ident.json has no summary, so no citation copies one - nothing to strip")
            });
            return Outcome::usage(&format!("{head} {why}\n"));
        }
    };
    told(
        &head,
        &strip(root, &every(root), &[(name.to_owned(), summary)]),
    )
}

// `--cite-all` over the tree at `root`: every ident with a summary, each directory under `DIR` holding an `ident.json`; an unreadable
// file or a malformed summary exits 2 and writes nothing.
pub(super) fn run_all(root: &Path) -> Outcome {
    let head = "check-process-idents: --cite-all:";
    let mut names: Vec<String> = std::fs::read_dir(root.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("ident.json").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut sums = Vec::new();
    for name in names {
        match said(root, &name) {
            Ok(s) => sums.push((name, s)),
            Err(None) => {}
            Err(Some(why)) => return Outcome::usage(&format!("{head} {why}\n")),
        }
    }
    told(head, &strip(root, &every(root), &sums))
}
