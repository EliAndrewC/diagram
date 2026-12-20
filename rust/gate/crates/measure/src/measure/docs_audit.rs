// The per-file docs audit (484 T30, 484 T29's `t29-audit.sh` promoted; 461 T211: a repeat analysis is a `measure` subcommand):
// `l7r-gate measure docs-audit`, `make docs-audit` - one keep / delete verdict for every `docs/` path, or every unit of a folder of
// many similar files, as a TSV on stdout (`path`, `files`, `verdict`, `evidence`), read from the tree's top.
//
// LIVE. A path is live where a tracked file names it - code, the Makefile, an agent, a reviewed doc - or an OPEN task's line of a
// `specs/<feature>/tasks.md` (its `- [ ]` line and the lines under it, to the next box or heading). A citation from a closed task's
// files (`archive/`, `plan-done.md`, `tasks-done.md`, `plan-review.json`, `arbiter.jsonl`, `noted.jsonl`, `found.jsonl`,
// `report/`), a feature's `moved.md`, `docs/records/` or the generated make-target page is history and keeps nothing ([`HISTORY`]).
// The citers are named, `(open)` after an open task's file, at most four in byte order.
//
// THE SECTIONS, in the script's order: 1. each session record, by its basename (the open tasks cite some by it alone); 2. each
// `docs/generated` file, always kept; 3. each audit-register entry, by its `kind:`; 4. each measurement unit (a `<date>/<name>/`
// directory or a loose file), by its path under `docs/records/`; 5. `docs/records/work-budget/` as one unit; 6. each process
// ident's folder, by its `ident.json`; 7. every other `docs/` file, by its basename (an audit entry's part, which the register
// never reads, by its `<stem>/part-N.md` as its head links it, 484 T47), or a sibling page's relative link to it.
//
// WHY ONE PASS. The script ran `git grep -F` once a key, about 1,900 of them: 4 min 17 s at 2026-12-08's tree (observed, `time bash
// t29-audit.sh`). Here every tracked file is read once and every key found by one Aho-Corasick automaton, overlapping, as each
// `git grep -F` found its own.
//
// A DEFECT FIXED: `git grep -n` on a binary file prints `Binary file <path> matches`, which the script took for a citer's name -
// three rows of its run named `Binary file docs/records/measurements/2026-11-25/talk-measures/m2.pkl matches`. A binary file is
// searched by its path here, so that `.pkl`, under `docs/records/`, is history like any other record.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use aho_corasick::AhoCorasick;

use super::reply;
use crate::Reply;

// The citers that are history: shell `case` patterns, `*` any run of characters, `/` included (the script's `live`).
const HISTORY: [&str; 11] = [
    "specs/*/archive/*",
    "specs/*/plan-done.md",
    "specs/*/tasks-done.md",
    "specs/*/plan-review.json",
    "specs/*/arbiter.jsonl",
    "specs/*/noted.jsonl",
    "specs/*/found.jsonl",
    "specs/*/report/*",
    "specs/*/moved.md",
    "docs/records/*",
    "docs/generated/make-targets.html",
];

// Section 7's folders, each audited by a section of its own; [`AUDITS`]' top level is section 3's too.
const OWN_SECTION: [&str; 4] = [
    "docs/records/session-records/",
    "docs/records/measurements/",
    "docs/records/work-budget/",
    "docs/generated/",
];

// The audit register's folder: section 3 takes the files directly in it, the register's entries (`l7r-gate check audit-register`
// reads its top level alone, 484 T47); a file in a subfolder - an entry's `<stem>/part-N.md` - is section 7's.
const AUDITS: &str = "docs/process/audits/";

// A register entry: a file directly under [`AUDITS`].
fn entry(path: &str) -> bool {
    path.strip_prefix(AUDITS).is_some_and(|r| !r.contains('/'))
}

// The key section 7 names a file by: its basename, or for an entry's part its path under [`AUDITS`] (`<stem>/part-N.md`), as its
// head links it - a bare `part-N.md` is any entry's part.
fn name(path: &str) -> &str {
    path.strip_prefix(AUDITS).unwrap_or_else(|| base(path))
}

// `l7r-gate measure docs-audit`: the audit of the tree at `root`.
#[must_use]
pub fn cli(args: &[String], root: &Path) -> Reply {
    if !args.is_empty() {
        return reply(
            String::new(),
            "usage: l7r-gate measure docs-audit\n".to_owned(),
            2,
        );
    }
    let Some(tracked) = tracked(root) else {
        return reply(
            String::new(),
            format!(
                "measure docs-audit: {} is no git work tree\n",
                root.display()
            ),
            1,
        );
    };
    reply(audit(root, &tracked), String::new(), 0)
}

// The tracked files, in git's order, or `None` outside a work tree.
fn tracked(root: &Path) -> Option<Vec<String>> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(
        String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

// A shell `case` pattern's match, `*` alone special.
fn glob(pattern: &str, text: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == text,
        Some((head, rest)) => {
            text.starts_with(head)
                && (head.len()..=text.len())
                    .any(|i| text.is_char_boundary(i) && glob(rest, &text[i..]))
        }
    }
}

// A path's last name.
fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

// Whether `file` holds a feature's open boxes: its `specs/<feature>/tasks.md`, or a part it rolled over into (477 T330).
fn open_tasks_file(file: &str) -> bool {
    // in either layout (498 T04)
    let read = l7r_records::features::lookup::read(file);
    read.is_some_and(|r| r.file == "tasks.md")
        || (read.is_some_and(|r| r.file.matches('/').count() == 1)
            && l7r_records::features::archive::tasks_parts::is_part(file))
}

// A pathspec `:!<exclude>`'s reach: the path itself or anything under it.
fn excluded(file: &str, exclude: &str) -> bool {
    file == exclude
        || file
            .strip_prefix(exclude)
            .is_some_and(|r| r.starts_with('/'))
}

// Where each key is found: every tracked file's (path, 1-based line) a key occurs on, and the open task lines.
struct Citations {
    hits: HashMap<String, BTreeSet<(String, usize)>>,
    open: HashSet<(String, usize)>,
}

impl Citations {
    // Every key searched for in every tracked file under `root`.
    fn find(root: &Path, tracked: &[String], keys: &BTreeSet<String>) -> Self {
        let keys: Vec<&String> = keys.iter().collect();
        let automaton = AhoCorasick::new(&keys).expect("fixed strings build an automaton");
        let mut hits: HashMap<String, BTreeSet<(String, usize)>> = HashMap::new();
        let mut open = HashSet::new();
        for file in tracked {
            let Some(bytes) = content(&root.join(file)) else {
                continue;
            };
            let mut found: Vec<(usize, usize)> = automaton
                .find_overlapping_iter(&bytes)
                .map(|m| (m.start(), m.pattern().as_usize()))
                .collect();
            found.sort_unstable();
            let (mut line, mut at) = (1, 0);
            for (start, key) in found {
                line += memchr::memchr_iter(b'\n', &bytes[at..start]).count();
                at = start;
                hits.entry(keys[key].clone())
                    .or_default()
                    .insert((file.clone(), line));
            }
            if open_tasks_file(file) {
                open.extend(
                    open_lines(&String::from_utf8_lossy(&bytes))
                        .into_iter()
                        .map(|n| (file.clone(), n)),
                );
            }
        }
        Self { hits, open }
    }

    // The live files citing `key` outside `exclude`, an open task's file marked `(open)`: at most four, space-separated.
    fn live(&self, key: &str, exclude: &str) -> String {
        let citers: BTreeSet<String> = self
            .hits
            .get(key)
            .into_iter()
            .flatten()
            .filter(|(f, _)| !excluded(f, exclude) && !HISTORY.iter().any(|p| glob(p, f)))
            .filter_map(|(f, n)| {
                if open_tasks_file(f) {
                    self.open
                        .contains(&(f.clone(), *n))
                        .then(|| format!("{f}(open)"))
                } else {
                    Some(f.clone())
                }
            })
            .collect();
        citers.into_iter().take(4).collect::<Vec<_>>().join(" ")
    }

    // The files under `dir` but `file` holding `](<file's name>)`, a sibling page's relative link: at most four.
    fn linked(&self, file: &str) -> String {
        let dir = file.rsplit_once('/').map_or("", |(d, _)| d);
        let files: BTreeSet<&String> = self
            .hits
            .get(&link(file))
            .into_iter()
            .flatten()
            .map(|(f, _)| f)
            .filter(|f| *f != file && excluded(f, dir) && *f != dir)
            .collect();
        files
            .into_iter()
            .take(4)
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

// A relative link's key: `](<name>)`.
fn link(file: &str) -> String {
    format!("]({})", base(file))
}

// A tracked file's bytes as git grep reads them: a symbolic link's target text, a regular file's content.
fn content(path: &Path) -> Option<Vec<u8>> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if meta.file_type().is_symlink() {
        return Some(
            std::fs::read_link(path)
                .ok()?
                .into_os_string()
                .into_encoded_bytes(),
        );
    }
    std::fs::read(path).ok()
}

// The 1-based lines of a tasks file that belong to an open task: its `- [ ]` line and the lines under it, to the next box or heading.
fn open_lines(text: &str) -> Vec<usize> {
    let mut open = false;
    let mut lines = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.starts_with("- [ ]") {
            open = true;
        }
        if line.starts_with("- [x]") || line.starts_with("- [X]") || line.starts_with('#') {
            open = false;
        }
        if open {
            lines.push(i + 1);
        }
    }
    lines
}

// A measurement's unit: `docs/records/measurements/<date>/<name>/`, or the file itself where it is loose (the script's awk).
fn unit(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    let mut u = (0..5)
        .map(|i| parts.get(i).copied().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("/");
    if parts.len() > 5 {
        u.push('/');
    }
    u
}

// A process ident's folder name, for a path `docs/process/<IDENT>/...` (the ident upper case and `_`).
fn ident(path: &str) -> Option<&str> {
    let mut parts = path.split('/');
    let (Some("docs"), Some("process"), Some(name), Some(_)) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    (!name.is_empty() && name.bytes().all(|b| b.is_ascii_uppercase() || b == b'_')).then_some(name)
}

// Section 7's files: every `docs/` file no other section audits.
fn rest(path: &str) -> bool {
    path.starts_with("docs/")
        && !OWN_SECTION.iter().any(|d| path.starts_with(d))
        && !entry(path)
        && ident(path).is_none()
}

// The audit's TSV.
fn audit(root: &Path, tracked: &[String]) -> String {
    let docs: Vec<&String> = tracked.iter().filter(|p| p.starts_with("docs/")).collect();
    let under = |dir: &str| -> Vec<&String> {
        docs.iter()
            .copied()
            .filter(|p| p.starts_with(dir))
            .collect()
    };
    let mut units: HashMap<String, usize> = HashMap::new();
    for p in under("docs/records/measurements/") {
        *units.entry(unit(p)).or_default() += 1;
    }
    let mut keys: BTreeSet<String> = docs
        .iter()
        .flat_map(|p| [name(p).to_owned(), base(p).to_owned(), link(p)])
        .collect();
    keys.insert("placement-stages-frozen".to_owned());
    keys.extend(
        units
            .keys()
            .map(|u| u.trim_start_matches("docs/records/").to_owned()),
    );
    let cite = Citations::find(root, tracked, &keys);
    let mut out = String::from("path\tfiles\tverdict\tevidence\n");
    let row = |out: &mut String, path: &str, n: usize, verdict: &str, evidence: &str| {
        let _ = writeln!(out, "{path}\t{n}\t{verdict}\t{evidence}");
    };
    // 1. session records. Two name matches that are not the file: INDEX.md is every feature's archive/INDEX.md, and gap-audit.md
    // is a land test fixture quoting the session's old tmp path as plan text.
    for f in under("docs/records/session-records/") {
        let named = if f.ends_with("/briefs/INDEX.md") || f.ends_with("/gap-audit.md") {
            String::new()
        } else {
            cite.live(base(f), "docs/records/session-records")
        };
        if named.is_empty() {
            row(&mut out, f, 1, "delete", "session c6fd72d1 2026-11-25; cited only by closed tasks, old measurements or the review ledger");
        } else {
            row(&mut out, f, 1, "keep", &format!("named by {named}"));
        }
    }
    // 2. docs/generated, each file kept.
    for f in under("docs/generated/") {
        let frozen = f.strip_prefix("docs/generated/placement-stages-frozen/");
        if frozen.is_some_and(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        }) {
            row(&mut out, f, 1, "keep", "loaded by hamlet-placement.html");
            continue;
        }
        let key = if frozen.is_some() {
            "placement-stages-frozen"
        } else {
            base(f)
        };
        row(
            &mut out,
            f,
            1,
            "keep",
            &format!("named by {}", cite.live(key, f)),
        );
    }
    // 3. the audit register's entries.
    for f in docs.iter().copied().filter(|p| entry(p)) {
        let text = std::fs::read_to_string(root.join(f)).unwrap_or_default();
        let kind = text
            .lines()
            .find_map(|l| l.strip_prefix("kind: "))
            .unwrap_or("");
        row(
            &mut out,
            f,
            1,
            "keep",
            &format!("{kind} entry, read by l7r-gate check audit-register and make audits"),
        );
    }
    // 4. the measurement units, in the byte order of their `<unit>\t<count>` lines (the script's `sort`).
    let mut lines: Vec<(String, usize)> = units.into_iter().collect();
    lines.sort_by_key(|(u, n)| format!("{u}\t{n}"));
    for (u, n) in lines {
        let named = cite.live(
            u.trim_start_matches("docs/records/"),
            "docs/records/measurements",
        );
        if named.is_empty() {
            row(&mut out, &u, n, "delete", "named by no live file");
        } else {
            row(&mut out, &u, n, "keep", &format!("named by {named}"));
        }
    }
    // 5. the work budget's records, one unit.
    let budget = under("docs/records/work-budget/").len();
    row(
        &mut out,
        "docs/records/work-budget/",
        budget,
        "keep",
        "read by rust/gate/crates/cohort/src/open_features/work_budget_view.rs",
    );
    idents_and_rest(root, &docs, &cite, &mut out);
    out
}

// The audit's sections 6 (the process idents' folders) and 7 (the rest), written to `out`.
fn idents_and_rest(root: &Path, docs: &[&String], cite: &Citations, out: &mut String) {
    let row = |out: &mut String, path: &str, n: usize, verdict: &str, evidence: &str| {
        let _ = writeln!(out, "{path}\t{n}\t{verdict}\t{evidence}");
    };
    // 6. the process idents' folders (a retired ident keeps its record).
    let idents: BTreeSet<&str> = docs.iter().filter_map(|p| ident(p)).collect();
    for d in idents {
        let dir = format!("docs/process/{d}/");
        let n = docs.iter().filter(|p| p.starts_with(&dir)).count();
        let json = std::fs::read_to_string(root.join(format!("docs/process/{d}/ident.json")))
            .unwrap_or_default();
        let retired = serde_json::from_str::<serde_json::Value>(&json).is_ok_and(|v| {
            !matches!(
                v.get("retired"),
                None | Some(serde_json::Value::Null | serde_json::Value::Bool(false))
            )
        });
        let kind = if retired { "retired ident" } else { "ident" };
        row(
            out,
            &dir,
            n,
            "keep",
            &format!("{kind}, read by l7r-gate check process-idents"),
        );
    }
    // 7. the rest. 449's FR-010 asks each phase's close recorded (by folder, not by name), and 449's GM review is still open; a
    // sibling page's relative link is a live citation (the md-links test refuses it dangling).
    for f in docs.iter().copied().filter(|p| rest(p)) {
        let mut named =
            if f == "docs/records/phase-1-close.md" || f == "docs/records/phase-2-close.md" {
                "specs/449-rust-codebase/spec.md FR-010 (449 GM review open)".to_owned()
            } else {
                cite.live(name(f), f)
            };
        if named.is_empty() {
            named = cite.linked(f);
        }
        if named.is_empty() {
            row(out, f, 1, "delete", "named by no live file");
        } else {
            row(out, f, 1, "keep", &format!("named by {named}"));
        }
    }
}

#[cfg(test)]
mod tests;
