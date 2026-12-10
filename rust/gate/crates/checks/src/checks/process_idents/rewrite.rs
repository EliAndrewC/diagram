//! `check process-idents --cite <IDENT>`, `make process-cite IDENT=` (feature 483 T02; spec US2 scenarios 3 and 4, FR-008, SC-005;
//! plan D6): every citation of one ident rewritten from its `ident.json` to carry its summary (`summary.rs`).
//!
//! The citations are the check's own: `cite.rs`'s reader and the checklists' outside `CITED` (`checklist.rs`), so it reaches every
//! line the check refuses. A line naming the ident alone has its words after `PROCESS:` replaced by the ident, bare or backticked as
//! found, ` - ` and the summary (in HTML, then ` -->`, what followed the comment kept). A line naming several has a new line inserted
//! above it, its indent and marker, carrying the ident and the summary, and the ident taken out of the old line's list, the rest of
//! that line as it was (US2 scenario 4). A line already right is left, so a second run changes nothing. Each line keeps its ending.
//! An ident with no summary, a malformed one or no readable `ident.json` exits 2 and writes nothing.

use std::collections::BTreeMap;
use std::path::Path;

use super::cite::{self, Citation};
use super::{checklist, summary, DIR};
use crate::checks::Outcome;

/// What one file's rewrite came to.
#[derive(Default)]
struct Count {
    rewritten: usize,
    split: usize,
    right: usize,
}

/// One citation's line rewritten (a rule's `<IDENT>.<rule>` kept as written, 483 T11, plan D11): the lines to insert above it and the line itself, or None where it already carries the summary.
fn edit(line: &str, c: &Citation, name: &str, said: &str) -> Option<(Option<String>, String)> {
    let p = &c.place;
    let html = p.marker == "<!--";
    let raw: Vec<&str> = line[p.list.clone()].split(',').map(str::trim).collect();
    let mine = raw
        .iter()
        .position(|r| r.trim_matches('`').split('.').next() == Some(name))
        .unwrap_or(0);
    if c.names.len() > 1 {
        let indent = &line[..line.len() - line.trim_start().len()];
        let above = format!("{indent}{}", summary::line(&p.marker, raw[mine], said));
        let rest: Vec<&str> = raw
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != mine)
            .map(|(_, r)| *r)
            .collect();
        let kept = format!(
            "{}{}{}",
            &line[..p.list.start],
            rest.join(", "),
            &line[p.list.end..]
        );
        return Some((Some(above), kept));
    }
    if c.summary.as_deref() == Some(said) {
        return None;
    }
    let (end, close) = if html {
        (p.words.end + 3, " -->")
    } else {
        (p.words.end, "")
    };
    let kept = format!(
        "{} {} - {said}{close}{}",
        &line[..p.words.start],
        raw[mine],
        &line[end..]
    );
    Some((None, kept))
}

/// One file's citations of `name` rewritten, its text written back where it changed.
fn file(
    root: &Path,
    path: &str,
    cited: &[&Citation],
    name: &str,
    said: &str,
    count: &mut Count,
) -> bool {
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
    let mut above: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut ordered: Vec<&&Citation> = cited.iter().collect();
    // right to left along a line, so each edit's spans still stand
    ordered.sort_by_key(|c| (c.line, std::cmp::Reverse(c.place.words.start)));
    for c in ordered {
        let at = c.line - 1;
        match edit(&lines[at].0, c, name, said) {
            None => count.right += 1,
            Some((new, kept)) => {
                count.rewritten += 1;
                lines[at].0 = kept;
                if let Some(new) = new {
                    count.split += 1;
                    above.entry(at).or_default().insert(0, new);
                }
            }
        }
    }
    let mut out = String::new();
    for (n, (body, end)) in lines.iter().enumerate() {
        for new in above.get(&n).into_iter().flatten() {
            out.push_str(new);
            out.push('\n');
        }
        out.push_str(body);
        out.push_str(end);
    }
    if out == text {
        return false;
    }
    std::fs::write(&full, out).is_ok()
}

/// `--cite <name>` over the tree at `root`.
pub(super) fn run(root: &Path, name: &str) -> Outcome {
    let said = format!("check-process-idents: --cite {name}:");
    let at = format!("{DIR}/{name}/ident.json");
    let parsed = std::fs::read_to_string(root.join(&at))
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok());
    let Some(v) = parsed else {
        return Outcome::usage(&format!(
            "{said} {at} cannot be read - name an ident with a directory\n"
        ));
    };
    if v.get("summary").is_none() {
        return Outcome::usage(&format!("{said} {at} has no summary - write \"summary\": the rule in one line of about 80 characters, then run it again (483 plan D5)\n"));
    }
    let mut problems = Vec::new();
    let Some(summary) = summary::field(name, &v, &mut problems) else {
        return Outcome::usage(&format!("{said} {}\n", problems.join("; ")));
    };
    let mut cited = cite::read(root);
    cited.extend(checklist::judge(root, &mut Vec::new()).cited);
    let mut files: BTreeMap<&str, Vec<&Citation>> = BTreeMap::new();
    for c in cited.iter().filter(|c| c.names.iter().any(|n| n == name)) {
        files.entry(c.path.as_str()).or_default().push(c);
    }
    let mut count = Count::default();
    let mut changed = 0;
    for (path, of) in &files {
        changed += usize::from(file(root, path, of, name, &summary, &mut count));
    }
    Outcome::out(format!(
        "{said} {} citation(s) rewritten in {changed} file(s), {} of them split onto a line of their own; {} already carried the summary\n",
        count.rewritten, count.split, count.right
    ))
}
