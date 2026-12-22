// PROCESS: SPEC_LINTED_BEFORE_REVIEW
//
// The things a review round kept finding in a spec that a script can find for nothing (feature 236; feature 449 T066, from
// `spec-lint.py`). Twenty `spec-fidelity` rounds over two features cost 91 minutes (observed 2026-09-12, method: the review ledger),
// and at least eight of their findings were mechanical.
//
// Check 1 is a measured figure with no pointer to the research; check 2 a withdrawn figure still standing anywhere in the tree (the reach is the
// tree, feature 236's amendment: *"You should do the tree wide scan instead of leaving this half done"*); check 3 an orphaned
// requirement; check 4 a stale task list; check 5 a measured figure not derived from its record (`spec_figures`); check 6 a feature
// numbered 377 or above with no approval line, in the commit guard's own form; check 7 a task id on two task lines; check 8 an
// archive index entry with no file (477 T381); check 9 a task's plan section standing twice across the plan's
// files (477 T479); check 10 an open task line whose `(waits:` clause no tool reads (494 T60); check 11 a research line carrying
// text past its value, the mark of a sentence appended to every line (500 T17, `appended.rs`).
//
// Checks 1, 3, 4, 7 and 10 need a `tasks.md`: a freshly claimed spec has none, and the protocol requires pushing that shape.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use l7r_base::layout::WORKTREES;
use l7r_hooks::guards::feature_approval_hooks::{
    form_problem, FIRST as APPROVAL_FIRST, FORM as APPROVAL_FORM,
};
use serde_json::Value;

use super::spec_figures::{check_measured_figures, figure_source, is_check5, FIGURE};
use super::{git_text, py_lines, py_repr, scratch, Outcome};

// Each run is recorded for `make tool-yield`, as `usage_log` records a Python tool's.
pub(super) const USAGE_LOG_TOOL: &str = "spec-lint";
const CHECK6_MARK: &str = "the GM's approval line";
// The binary files, which hold no prose; an SVG is text, its labels and titles prose (495 T82).
const BINARY_SUFFIXES: [&str; 14] = [
    "png", "jpg", "jpeg", "webp", "pdf", "gif", "ico", "woff", "woff2", "ttf", "zip", "gz", "prof",
    "pyc",
];
const FIGURE_SECTIONS: [&str; 4] = [
    "summary",
    "functional requirements",
    "success criteria",
    "decisions recorded",
];
const NARRATING_SECTIONS: [&str; 2] = ["decisions recorded", "review history"];

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static POINTER: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bR\d+\b|research\.md|research/[\w.-]+\.md"));
static ID: LazyLock<Regex> = LazyLock::new(|| re(r"\b(FR|SC)-(\d{3}[a-z]?)\b"));
static RANGE: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bFR-(\d{3})[a-z]?\s*(?:-|to)\s*FR-(\d{3})[a-z]?\b"));
static DEF: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^(?:[-*+]\s+)?\*\*(FR|SC)-(\d{3}[a-z]?)(?=\*\*|[ .:])[^*]*\*\*"));
static HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^##+\s+(.*?)\s*$"));
static WITHDRAWN: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\s*(?:[-*+]\s+)?WITHDRAWN:\s*(.+?)\s*$"));
static RECORDS: LazyLock<Regex> =
    LazyLock::new(|| re(r"(^|/)(tests/hooks/fixtures|dev/[\w-]*-log)/"));
static CRITERION: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^(?:[-*+]\s+)?\*\*(SC-\d{3}[a-z]?)(?=\*\*|[ .:])[^*]*\*\*(.*)$"));
// Another feature's number standing alone before an id; an FR or SC id's own digits, after its hyphen, are none (495 T82).
static NAMED_ELSEWHERE: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\w-])\d{3}(?:'s)?\s+$"));
// A finding's locations: each `path:N`, and check 7's `(line N)` for a lone tasks.md (495 T82).
static LOCATION: LazyLock<Regex> = LazyLock::new(|| re(r"\S+:\d+:?\s?|(?<=\()line \d+"));

// A file's text through the shared reader (462 T564), so a lint held by its caller reads each file once with the caller's crates.
fn read(path: &Path) -> String {
    l7r_base::held::text(path)
}

// This thread's reads through the shared reader, by path, since the last call; the count is cleared.
#[cfg(test)]
fn reads() -> BTreeMap<PathBuf, usize> {
    l7r_base::held::reads().into_iter().collect()
}

fn line_at(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

fn level_of(heading: &str) -> usize {
    heading.len() - heading.trim_start_matches('#').len()
}

fn def_id(c: &Captures<'_>) -> String {
    format!("{}-{}", &c[1], &c[2])
}

// Each heading's name (a sub-heading carries its parent's in front, so a section reaches its subtree), its line, and its body.
fn sections(text: &str) -> Vec<(String, usize, &str)> {
    let marks: Vec<Captures<'_>> = HEADING.captures_iter(text).map_while(Result::ok).collect();
    let mut top = String::new();
    let mut out = Vec::new();
    for (i, m) in marks.iter().enumerate() {
        let whole = m.get(0).map_or((0, 0), |g| (g.start(), g.end()));
        let name = m[1].to_lowercase();
        let level = level_of(&m[0]);
        if level <= 2 {
            top.clone_from(&name);
        }
        let end = marks
            .get(i + 1)
            .and_then(|n| n.get(0))
            .map_or(text.len(), |g| g.start());
        let shown = if level <= 2 || top.is_empty() {
            name
        } else {
            format!("{top} > {name}")
        };
        out.push((
            shown,
            text[..whole.1].matches('\n').count() + 1,
            &text[whole.1..end],
        ));
    }
    out
}

// Check 1: a measured figure whose method the reader cannot reach; `text` is the spec's.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.figure_pointed
fn check_figures(spec: &Path, text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for (name, start, body) in sections(text) {
        if !FIGURE_SECTIONS.iter().any(|s| name.starts_with(s)) {
            continue;
        }
        let mut line = start;
        for para in body.split("\n\n") {
            if let Ok(Some(found)) = FIGURE.find(para) {
                if !POINTER.is_match(para).unwrap_or(false) {
                    let n = line + para[..found.start()].matches('\n').count();
                    bad.push(format!("{}:{n}: the figure {} states a measurement with no pointer to the research (`R<k>` or `research.md`) in its paragraph", spec.display(), py_repr(&Value::from(found.as_str().trim()))));
                }
            }
            line += para.matches('\n').count() + 2;
        }
    }
    bad
}

// The ranges of the sections that exist to narrate a reversal, each to the next heading of its level or above.
fn exempt_spans(text: &str) -> Vec<(usize, usize)> {
    let marks: Vec<Captures<'_>> = HEADING.captures_iter(text).map_while(Result::ok).collect();
    let mut spans = Vec::new();
    for (i, m) in marks.iter().enumerate() {
        let title = m[1].to_lowercase();
        if !NARRATING_SECTIONS.iter().any(|s| title.starts_with(s)) {
            continue;
        }
        let level = level_of(&m[0]);
        let end = marks[i + 1..]
            .iter()
            .find(|n| level_of(&n[0]) <= level)
            .and_then(|n| n.get(0))
            .map_or(text.len(), |g| g.start());
        spans.push((m.get(0).map_or(0, |g| g.start()), end));
    }
    spans
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() && !path.is_symlink() {
            // another tree's copy of the files (463 T043; the old layout's `.clones` dropped by 476 T28)
            if entry.file_name() != WORKTREES {
                walk(&path, out);
            }
        } else {
            out.push(path);
        }
    }
}

// Every text file a withdrawn figure could be standing in: what git tracks or would keep, or, off a git tree, a walk.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone
fn scanned_files(tree_root: &Path) -> Vec<PathBuf> {
    let listed = git_text(
        tree_root,
        &["ls-files", "--cached", "--others", "--exclude-standard"],
    );
    let mut paths: Vec<PathBuf> = listed
        .lines()
        .filter(|n| !n.is_empty())
        .map(|n| tree_root.join(n))
        .collect();
    if paths.is_empty() {
        walk(tree_root, &mut paths);
        paths.sort();
    }
    paths.retain(|p| scanned(p) && p.is_file());
    paths
}

// Whether check 2 reads a file by its name: no binary file and no verbatim record.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone
fn scanned(p: &Path) -> bool {
    let suffix = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    !BINARY_SUFFIXES.contains(&suffix.as_str())
        && !RECORDS.is_match(&p.to_string_lossy()).unwrap_or(true)
}

// What a marker's own text must be: twelve characters and a letter, so a bare number can never be banned.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone
fn marker_text(raw: &str) -> &str {
    raw.trim().trim_matches(['`', '"', '\''])
}

// Check 2: text this feature withdrew, still standing anywhere in the tree. One read per file, every marker asked of it.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.withdrawn_gone
fn check_withdrawn(spec_dir: &Path, tree: &Tree<'_>) -> Vec<String> {
    let research = spec_dir.join("research.md");
    if !research.is_file() {
        return Vec::new();
    }
    let source = read(&research);
    let (mut bad, mut marked) = (Vec::new(), Vec::new());
    for m in WITHDRAWN.captures_iter(&source).map_while(Result::ok) {
        let text = marker_text(&m[1]);
        let n = line_at(&source, m.get(0).map_or(0, |g| g.start()));
        if text.chars().count() < 12 || !text.chars().any(|c| c.is_ascii_alphabetic()) {
            bad.push(format!("{}:{n}: `WITHDRAWN:` needs at least twelve characters and a letter - {} would ban a bare figure from the whole record", research.display(), py_repr(&Value::from(text))));
        } else {
            marked.push((text.to_owned(), n));
        }
    }
    let files = if marked.is_empty() {
        Vec::new()
    } else {
        tree.files(&research, &marked)
    };
    for (path, data) in &files {
        let body = String::from_utf8_lossy(data);
        if body.chars().take(8192).any(|c| c == '\0') {
            continue;
        }
        let spans = std::cell::OnceCell::new();
        for (text, n) in &marked {
            for (at, _) in body.match_indices(text.as_str()) {
                let narrated: &Vec<(usize, usize)> = spans.get_or_init(|| exempt_spans(&body));
                if !narrated.iter().any(|(a, b)| *a <= at && at < *b) {
                    bad.push(format!(
                        "{}:{}: withdrawn text still standing here - {}:{n} marks {} as superseded",
                        path.display(),
                        line_at(&body, at),
                        research.display(),
                        py_repr(&Value::from(text.as_str()))
                    ));
                }
            }
        }
    }
    bad.sort();
    bad
}

// Check 3: a requirement no criterion covers, or a criterion covering nothing; `text` is the spec's.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.requirements_matched
fn check_orphans(spec: &Path, text: &str) -> Vec<String> {
    let frs: BTreeSet<String> = DEF
        .captures_iter(text)
        .map_while(Result::ok)
        .filter(|c| &c[1] == "FR")
        .map(|c| def_id(&c))
        .collect();
    let mut bad = Vec::new();
    let mut covered: BTreeSet<String> = BTreeSet::new();
    for (name, start, body) in sections(text) {
        if !name.starts_with("success criteria") {
            continue;
        }
        let mut line = start;
        for para in body.split("\n\n") {
            for (sc, said) in criteria(para) {
                let mut named: BTreeSet<String> = ID
                    .captures_iter(said)
                    .map_while(Result::ok)
                    .filter(|c| &c[1] == "FR")
                    .map(|c| def_id(&c))
                    .collect();
                for range in RANGE.captures_iter(said).map_while(Result::ok) {
                    let (lo, hi): (u32, u32) =
                        (range[1].parse().unwrap_or(0), range[2].parse().unwrap_or(0));
                    named.extend(
                        frs.iter()
                            .filter(|fr| (lo..=hi).contains(&fr[3..6].parse().unwrap_or(0)))
                            .cloned(),
                    );
                }
                if named.is_empty() && !said.contains("(spec-wide)") {
                    let n = line
                        + para[..sc.get(0).map_or(0, |g| g.start())]
                            .matches('\n')
                            .count();
                    bad.push(format!(
                        "{}:{n}: {} names no FR and is not marked `(spec-wide)`",
                        spec.display(),
                        &sc[1]
                    ));
                }
                covered.extend(named);
            }
            line += para.matches('\n').count() + 2;
        }
    }
    let defs: BTreeMap<String, usize> = DEF.captures_iter(text).map_while(Result::ok).rev_first();
    for fr in frs.difference(&covered) {
        bad.push(format!(
            "{}:{}: {fr} is named by no success criterion",
            spec.display(),
            line_at(text, defs[fr])
        ));
    }
    bad
}

// Each success criterion of a paragraph with its text: from its bold span to the next criterion or the paragraph's end, so a
// criterion wrapped onto further lines names what they name (495 T82).
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.requirements_matched
fn criteria(para: &str) -> Vec<(Captures<'_>, &str)> {
    let found: Vec<Captures<'_>> = CRITERION
        .captures_iter(para)
        .map_while(Result::ok)
        .collect();
    let ends: Vec<usize> = found
        .iter()
        .skip(1)
        .map(|n| n.get(0).map_or(para.len(), |g| g.start()))
        .chain([para.len()])
        .collect();
    found
        .into_iter()
        .zip(ends)
        .map(|(sc, to)| {
            let from = sc.get(2).map_or(to, |g| g.start());
            (sc, &para[from..to])
        })
        .collect()
}

// The first offset of each id a spec declares.
trait RevFirst {
    fn rev_first(self) -> BTreeMap<String, usize>;
}

impl<'t, I: Iterator<Item = Captures<'t>>> RevFirst for I {
    fn rev_first(self) -> BTreeMap<String, usize> {
        let mut out = BTreeMap::new();
        for c in self {
            out.entry(def_id(&c))
                .or_insert(c.get(0).map_or(0, |g| g.start()));
        }
        out
    }
}

// The sixteen characters before `at`.
fn before(body: &str, at: usize) -> &str {
    let from = body[..at]
        .char_indices()
        .rev()
        .nth(15)
        .map_or(0, |(i, _)| i);
    &body[from..at]
}

// The ids a spec's text defines, for [`check_stale_tasks`].
fn defined(spec_text: &str) -> BTreeSet<String> {
    DEF.captures_iter(spec_text)
        .map_while(Result::ok)
        .map(|c| def_id(&c))
        .collect()
}

// Check 4: a task list citing an id the spec does not have; another feature's requirement, named by its feature, is not this spec's.
// `have` is what the spec defines ([`defined`]), `body` the text of the task file `tasks`.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.task_ids_defined
fn check_stale_tasks(
    spec: &Path,
    have: &BTreeSet<String>,
    tasks: &Path,
    body: &str,
) -> Vec<String> {
    let mut bad = Vec::new();
    for m in ID.find_iter(body).map_while(Result::ok) {
        if !NAMED_ELSEWHERE
            .is_match(before(body, m.start()))
            .unwrap_or(false)
            && !have.contains(m.as_str())
        {
            let spec_name = spec.file_name().unwrap_or_default().to_string_lossy();
            bad.push(format!(
                "{}:{}: cites {}, which {spec_name} does not define",
                tasks.display(),
                line_at(body, m.start()),
                m.as_str()
            ));
        }
    }
    bad
}

// Check 7's fix for a second task under a taken id.
const FILE_ANOTHER: &str =
    "-file a task with `make task-add F=<n> TITLE=...`, which takes the next free id";
// Check 7's fix for one box laid twice, its words the same (477 T183): the source is a carry, which a new task would not mend.
const CARRIED: &str = "- the same box twice: a carry (a pick or merge) laid it again, not a second filing - remove the later copy with the lines under it, and mend the carry that laid it";

// Check 7: a task id on two task lines of one feature's tasks - its `tasks.md` and the ticked tasks archived in `tasks-done.md` (feature
// 449 T142), read as one list: an id archived and filed again is taken as surely as one filed twice. Ids of two widths are one id
// (474 T23: 463 held both `T076` and `T76`), the first line's id named where it is written otherwise. Each file comes with its text.
// PROCESS: GUESS - no process decision owns this check yet (495 T78).
fn check_duplicate_tasks(files: &[(PathBuf, String)]) -> Vec<String> {
    let mut seen: BTreeMap<String, (String, String, String)> = BTreeMap::new();
    let mut bad = Vec::new();
    for (tasks, text) in files {
        for (n, line) in py_lines(text).enumerate() {
            // the one reading of a task line's id, which the filing onto staging and the correctness tier ask too (464 T131)
            let Some(id) = l7r_records::features::tasks::line_id(line) else {
                continue;
            };
            let here = if files.len() > 1 {
                format!(
                    "{}:{}",
                    tasks.file_name().unwrap_or_default().to_string_lossy(),
                    n + 1
                )
            } else {
                format!("line {}", n + 1)
            };
            let key = l7r_records::features::tasks::id_key(id);
            let words = line.split_once(id).map_or("", |(_, w)| w.trim());
            if let Some((first, was, said)) = seen.get(&key) {
                let first = if was == id {
                    first.clone()
                } else {
                    format!("{first}, as {was}")
                };
                // the same box twice is no second filing: a carry laid it again (477 T183, lane-324's 484 T27)
                let fix = if !words.is_empty() && said == words {
                    CARRIED
                } else {
                    FILE_ANOTHER
                };
                bad.push(format!(
                    "{}:{}: task id {id} is taken ({first}) {fix}",
                    tasks.display(),
                    n + 1
                ));
            } else {
                seen.insert(key, (here, id.to_owned(), words.to_owned()));
            }
        }
    }
    bad
}

// Check 10 (494 T60): an open task line whose `(waits: ...)` clause no tool reads (`l7r_records::features::waits`), which holds nothing.
// PROCESS: GUESS - no process decision owns this check yet (495 T78).
fn check_waits(tasks: &Path, text: &str) -> Vec<String> {
    py_lines(text)
        .enumerate()
        .filter_map(|(n, line)| {
            let id = l7r_records::features::tasks::line_id(line)?;
            let title = line.strip_prefix("- [ ] ")?.strip_prefix(id)?.trim_start();
            let clause = l7r_records::features::waits::unread(title)?;
            Some(format!(
                "{}:{}: {id}'s `{clause}` is read by no tool, so it waits on nothing - give {}",
                tasks.display(),
                n + 1,
                l7r_records::features::waits::FORMS
            ))
        })
        .collect()
}

// Check 8's fix for an archive index entry with no file (477 T381).
const NO_PART: &str = "- a merge kept a part one side had renamed or removed (477 T381) - remove the name from the index's `parts` and from every task's list (a task left with none goes too), and its row's count in archive/INDEX.md";

// Check 8 (477 T381): every part a feature's archive index names - among a record's parts or a task's - stands as a file under
// `archive/`. WHY: on 2026-12-10 merges 1c5a609aa4 and b7f5055353 kept four entries of 477's index (`plan-done/097-T343-T343.md`
// among them) for parts one side had renumbered, and a reader of a task's parts met no file; nothing said so until 477 T363's
// repair r450 counted 119 listed against 118 on disk. Each name is said once, at its first line in the index.
// PROCESS: GUESS - no process decision owns this check yet (495 T78).
fn check_archive_parts(spec_dir: &Path) -> Vec<String> {
    let at = spec_dir.join(l7r_records::features::archive::INDEX);
    let text = read(&at);
    let Ok(index) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    let strings_of = |v: &Value| -> Vec<String> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    let mut named: Vec<String> = Vec::new();
    let records = index["parts"].as_object().into_iter().flatten();
    let tasks = index["tasks"].as_object().into_iter().flatten();
    for list in records
        .map(|(_, ps)| ps)
        .chain(tasks.flat_map(|(_, ts)| ts.as_object().into_iter().flatten().map(|(_, ps)| ps)))
    {
        for p in strings_of(list) {
            if !named.contains(&p) {
                named.push(p);
            }
        }
    }
    let dir = spec_dir.join(l7r_records::features::archive::DIR);
    named
        .into_iter()
        .filter(|p| !dir.join(p).is_file())
        .map(|p| {
            let quoted = format!("\"{p}\"");
            let line = text.find(&quoted).map_or(1, |i| line_at(&text, i));
            format!(
                "{}:{line}: the archive index names {p}, which is no file {NO_PART}",
                at.display()
            )
        })
        .collect()
}

// Check 6: a feature numbered 377 or above carries a well-formed approval line.
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.form_at_push
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.new_features_only
fn check_approval(spec_dir: &Path) -> Vec<String> {
    let spec = spec_dir.join("spec.md");
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
    let number = if digits.len() >= 3 && name[digits.len()..].starts_with('-') {
        digits.parse().unwrap_or(0)
    } else {
        0
    };
    if number < APPROVAL_FIRST || !spec.is_file() {
        return Vec::new();
    }
    let bad = form_problem(&read(&spec));
    if bad.is_empty() {
        return Vec::new();
    }
    let why = if bad == "no-line" {
        "has none"
    } else {
        "quotes fewer than three words"
    };
    vec![format!("{}:1: {CHECK6_MARK} {why} - a feature is filed only with the GM's approval; ask the GM, then add, verbatim: {APPROVAL_FORM}", spec.display())]
}

// Every complaint about one `specs/NNN-*/` directory; `tree_root` is what check 2 scans. Each file of the feature its own checks
// ask is read once, here, and its text handed to every check (462 T547: `make decide F=451` read spec.md 15 times a lint, once more
// for each task file, and each of the 10 tasks-done parts twice; `make task-add`'s quick ran the lint four times; observed
// 2026-11-28, an `LD_PRELOAD` read counter on a copy). The lint is HELD (`l7r_base::held`, 462 T564): spec.md, read by the
// figures', the measured figures' and the approval's checks, and research.md, by the withdrawn text's and the measured figures', are
// read once, and a caller holding its own call (`make decide`, `make plan-delta`) shares the reads with the plan crate; the lint
// writes nothing it reads.
fn lint(spec_dir: &Path, tree_root: &Path) -> Vec<String> {
    lint_in(spec_dir, &Tree::Now(tree_root))
}

// [`lint`] with check 2 reading `tree`: the working tree, or the base's at [`at_base`].
fn lint_in(spec_dir: &Path, tree: &Tree<'_>) -> Vec<String> {
    l7r_base::held::held(|| lint_held(spec_dir, tree))
}

fn lint_held(spec_dir: &Path, tree: &Tree<'_>) -> Vec<String> {
    let spec = spec_dir.join("spec.md");
    if !spec.is_file() {
        return Vec::new();
    }
    let tasks = spec_dir.join("tasks.md");
    let mut bad = check_withdrawn(spec_dir, tree);
    if tasks.is_file() {
        // the archived tasks are the feature's tasks as they were in tasks.md (feature 449 T142)
        // a rolled-over tasks.md's parts, each a file of its open tasks (477 T330)
        let mut files = l7r_records::features::archive::tasks_parts::files(spec_dir);
        let done = spec_dir.join("tasks-done.md");
        if done.is_file() {
            files.push(done);
        }
        // a split archive's parts, each a file of the feature's tasks as tasks-done.md was (451 T537)
        let at = l7r_base::held::files(spec_dir);
        files.extend(
            l7r_records::features::archive::paths(&at)
                .into_iter()
                .filter(|p| p.starts_with("archive/tasks-done/"))
                .map(|p| spec_dir.join(p)),
        );
        let spec_text = read(&spec);
        let texts: Vec<(PathBuf, String)> = files
            .into_iter()
            .map(|f| {
                let text = read(&f);
                (f, text)
            })
            .collect();
        bad.extend(check_figures(&spec, &spec_text));
        bad.extend(check_orphans(&spec, &spec_text));
        let have = defined(&spec_text);
        for (f, body) in &texts {
            bad.extend(check_stale_tasks(&spec, &have, f, body));
            bad.extend(check_waits(f, body));
            bad.extend(check_appended(f, body));
        }
        bad.extend(check_duplicate_tasks(&texts));
    }
    bad.extend(check_measured_figures(spec_dir));
    bad.extend(check_approval(spec_dir));
    bad.extend(check_archive_parts(spec_dir));
    bad.extend(check_plan_twice(spec_dir));
    bad
}

// A finding without its locations, so a line that only moved is not a new finding.
fn bare(finding: &str) -> String {
    LOCATION.replace_all(finding, "").trim().to_owned()
}

// The findings in `now` that `before` does not account for, as a multiset.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta
fn introduced(now: Vec<String>, before: &[String]) -> Vec<String> {
    let mut left: BTreeMap<String, usize> = BTreeMap::new();
    for finding in before {
        *left.entry(bare(finding)).or_default() += 1;
    }
    now.into_iter()
        .filter(|finding| {
            let count = left.entry(bare(finding)).or_default();
            let added = *count == 0;
            *count = count.saturating_sub(1);
            added
        })
        .collect()
}

// The findings on a spec directory as it stood at `base`, or None when it did not exist there (feature 301 FR-027: a push that only
// changes a landed spec is judged on what it introduces, not on rules added after that spec landed).
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta
fn at_base(root: &Path, base: &str, spec_dir: &Path) -> Option<Vec<String>> {
    let top = std::fs::canonicalize(root).unwrap_or_default();
    let full = std::fs::canonicalize(spec_dir).unwrap_or_else(|_| spec_dir.to_owned());
    let rel = full
        .strip_prefix(&top)
        .unwrap_or(&full)
        .to_string_lossy()
        .into_owned();
    let listing = git_text(root, &["ls-tree", "-r", "--name-only", base, "--", &rel]);
    if listing.trim().is_empty() {
        return None;
    }
    let dir = scratch("spec-lint-base");
    for name in listing.split_whitespace() {
        let shown = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["show", &format!("{base}:{name}")])
            .output();
        let dest = dir.join(name);
        let _ = std::fs::create_dir_all(dest.parent().unwrap_or(&dir));
        let _ = std::fs::write(dest, shown.map(|o| o.stdout).unwrap_or_default());
    }
    // check 2 reads the base's tree, so withdrawn text the change itself puts back is not counted as held at base (495 T82)
    let own = format!("{}/research.md", rel.trim_end_matches('/'));
    let found = lint_in(&dir.join(&rel), &Tree::At { root, base, own });
    let _ = std::fs::remove_dir_all(&dir);
    Some(found)
}

// Every file under `specs/` the delta against the merge base touches, untracked ones too, relative to the tree's top; at a hand-in,
// the delta against the base it names (`l7r_gate_core::delta_base`, 461 T37).
fn touched_spec_files(root: &Path) -> (PathBuf, Vec<String>) {
    let top = std::fs::canonicalize(root).unwrap_or_default();
    let base = l7r_gate_core::delta_base::named(&top)
        .unwrap_or_else(|| git_text(&top, &["merge-base", "HEAD", "origin/main"]));
    let base = if base.trim().is_empty() {
        "HEAD"
    } else {
        base.trim()
    };
    let mut names = git_text(&top, &["diff", "--name-only", base]);
    names += &git_text(&top, &["ls-files", "--others", "--exclude-standard"]);
    let files = names
        .split_whitespace()
        .filter(|n| n.starts_with("specs/"))
        .map(str::to_owned)
        .collect();
    (top, files)
}

// The feature directories `files` lie in, in either layout (498 T04), each once.
fn dirs_of(top: &Path, files: &[String]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for name in files {
        let dir = l7r_records::features::lookup::read(name)
            .filter(|r| matches!(r.unit, l7r_records::features::lookup::Unit::Feature(_)))
            .map_or_else(PathBuf::new, |r| top.join(r.home));
        if dir.is_dir() && !out.contains(&dir) {
            out.push(dir);
        }
    }
    out
}

// Every `specs/NNN-*/` the delta touches ([`touched_spec_files`]).
fn touched_spec_dirs(root: &Path) -> Vec<PathBuf> {
    let (top, files) = touched_spec_files(root);
    dirs_of(&top, &files)
}

// `--touched ROOT` (462 T629, a builder's checks and its hand-in onto `staging`): EVERY finding in each spec file the delta touches,
// not only those the delta introduced. WHY: a builder's tree starts at `develop` or `staging`, which may already hold another
// builder's red in the same file - 358 T03's tree ran `--delta` clean while its research.md held 11 unlabeled figures that the lane's
// push-checks, judging against `origin/main`, then refused (observed 2026-12-01, method: the full lint and the push-check's output
// in that tree). A file the hand-in touches is the hand-in's to leave clean; a file it does not touch is not. What MAIN already holds
// in a touched file is subtracted - read at `git merge-base HEAD origin/main`, the push-checks' own base (Makefile `--delta .`), never
// the hand-in's named base, which is the develop or staging this check exists to see past - so a builder is refused exactly what the
// push-checks would refuse, and not for main's own figures (the tier review's f100, lane-64: main held 3,767 findings, 3 in
// 461's spec.md).
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.touched_files_whole
fn touched(root: &Path) -> Vec<String> {
    let (top, files) = touched_spec_files(root);
    let names_touched = |finding: &String| {
        let at = finding.split(':').next().unwrap_or_default();
        files.iter().any(|n| Path::new(at).ends_with(n))
    };
    let main = git_text(&top, &["merge-base", "HEAD", "origin/main"]);
    let main = main.trim();
    let mut bad = Vec::new();
    for dir in dirs_of(&top, &files) {
        let found: Vec<String> = lint(&dir, &top).into_iter().filter(names_touched).collect();
        let held = if main.is_empty() || found.is_empty() {
            None
        } else {
            at_base(&top, main, &dir)
        };
        bad.extend(match held {
            Some(old) => {
                let old: Vec<String> = old.into_iter().filter(names_touched).collect();
                introduced(found, &old)
            }
            None => found,
        });
    }
    bad
}

const GOOD: &str = "# x\n\n## Summary\n\nIt took 91 min, measured in `research.md` R1.\n\n## Functional requirements\n\n**FR-001** A thing.\n\n**FR-001a** Another.\n\n## Success criteria\n\n**SC-001** (FR-001, FR-001a) Both hold.\n**SC-002** (spec-wide) The gate is green.\n\n## Decisions recorded\n\n**D1** We kept the 22 ft figure out of the rule (`research.md` R2).\n\n## Review history\n\nRound 1 said 6.7 m and we withdrew it.\n";
const FIGURE_LINE: &str = "It took 91 min, measured in `research.md` R1.";
const SC1: &str = "**SC-001** (FR-001, FR-001a) Both hold.";
const SC2: &str = "**SC-002** (spec-wide) The gate is green.";
const TITLED: &str = "**FR-001 A thing.** With a title in the bold span.";
const FR1: &str = "**FR-001** A thing.";
const TASK: &str = "- [ ] T01 do the thing (FR-001)\n";

// (the text replaced in GOOD, what replaces it, research.md's text, tasks.md's text, what the first finding must hold, or "" for none).
type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);
const SELFTEST: [Row; 13] = [
    ("", "", "", TASK, ""),
    (FR1, TITLED, "", TASK, ""),
    (
        SC1,
        "- **SC-001 Both hold.** (FR-001, FR-001a)",
        "",
        TASK,
        "",
    ),
    (
        "**FR-001a** Another.",
        "**FR-001a A title that\nwraps a line.** Another.",
        "",
        TASK,
        "",
    ),
    (FIGURE_LINE, "It took 91 min.", "", TASK, "no pointer"),
    (FIGURE_LINE, "It took 20 rounds.", "", TASK, ""),
    (
        SC1,
        "**SC-001** (FR-001) One holds.",
        "",
        TASK,
        "FR-001a is named by no success criterion",
    ),
    (
        SC2,
        "**SC-002** The gate is green.",
        "",
        TASK,
        "names no FR",
    ),
    ("", "", "", "- [ ] T01 do the thing (FR-404)\n", "FR-404"),
    ("", "", "WITHDRAWN: the 22 ft figure\n", TASK, ""),
    (
        FR1,
        "**FR-001** Keep the 22 ft figure.",
        "WITHDRAWN: the 22 ft figure\n",
        TASK,
        "withdrawn text still standing",
    ),
    ("", "", "WITHDRAWN: 22 ft\n", TASK, "twelve characters"),
    (FIGURE_LINE, "It took 91 min.", "", "", ""),
];

fn checks_one_to_four(dir: &Path) -> Vec<String> {
    let tree = dir.parent().and_then(Path::parent).unwrap_or(dir);
    lint(dir, tree)
        .into_iter()
        .filter(|x| !is_check5(x) && !x.contains(CHECK6_MARK))
        .collect()
}

// The rows whose verdict is not what they say.
fn wrong_rows(rows: &[Row]) -> Vec<usize> {
    let root = scratch("spec-lint");
    let dir = root.join("specs/999-a-feature");
    let _ = std::fs::create_dir_all(&dir);
    let wrong = rows
        .iter()
        .enumerate()
        .filter(|(_, (from, to, research, tasks, want))| {
            let spec = if from.is_empty() {
                GOOD.to_owned()
            } else {
                GOOD.replace(from, to)
            };
            let _ = std::fs::write(dir.join("spec.md"), spec);
            let _ = std::fs::remove_file(dir.join("research.md"));
            let _ = std::fs::remove_file(dir.join("tasks.md"));
            if !research.is_empty() {
                let _ = std::fs::write(dir.join("research.md"), research);
            }
            if !tasks.is_empty() {
                let _ = std::fs::write(dir.join("tasks.md"), tasks);
            }
            let found = checks_one_to_four(&dir);
            if want.is_empty() {
                !found.is_empty()
            } else {
                !found.iter().any(|f| f.contains(want))
            }
        })
        .map(|(i, _)| i)
        .collect();
    let _ = std::fs::remove_dir_all(&root);
    wrong
}

fn selftest() -> Outcome {
    let wrong = wrong_rows(&SELFTEST);
    let moved = introduced(
        vec!["a.md:3: same".to_owned(), "a.md:4: same".to_owned()],
        &["a.md:1: same".to_owned()],
    );
    Outcome::selftest(
        wrong.is_empty() && moved == ["a.md:4: same"],
        "spec-lint selftest ok\n",
        format!("spec-lint SELFTEST FAILED: rows {wrong:?}, the multiset {moved:?}\n"),
    )
}

// `l7r-gate check spec-lint --delta ROOT [DIR...] | --touched ROOT | DIR... | --selftest | --figure-pattern`.
pub(super) fn cli(args: &[String]) -> Outcome {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--selftest") {
        return selftest();
    }
    if has("--figure-pattern") {
        return Outcome::out(figure_source() + "\n");
    }
    let named: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let root = Path::new(named.first().map_or(".", |a| a.as_str()));
    if has("--touched") {
        return said(&touched(root));
    }
    let delta = has("--delta");
    // `--delta ROOT DIR...` narrows the delta to the features named: `make plan-delta` and `make decide` judge their own (451 T527)
    let dirs = if delta && named.len() > 1 {
        named[1..].iter().map(PathBuf::from).collect()
    } else if delta {
        touched_spec_dirs(root)
    } else {
        named.iter().map(PathBuf::from).collect()
    };
    let Some(first) = dirs.first() else {
        return Outcome::out(String::new());
    };
    let tree = std::fs::canonicalize(first)
        .ok()
        .and_then(|p| p.parent()?.parent().map(Path::to_owned))
        .unwrap_or_default();
    // what the delta introduced, against the base it was read from (461 T37)
    let merged = if delta {
        l7r_gate_core::delta_base::named(root)
            .unwrap_or_else(|| git_text(root, &["merge-base", "HEAD", "origin/main"]))
    } else {
        String::new()
    };
    let mut bad = Vec::new();
    for dir in &dirs {
        let found = lint(dir, &tree);
        let earlier = if merged.trim().is_empty() || found.is_empty() {
            None
        } else {
            at_base(root, merged.trim(), dir)
        };
        bad.extend(match earlier {
            Some(old) => introduced(found, &old),
            None => found,
        });
    }
    said(&bad)
}

// The findings as the lint says them: nothing and exit 0 where there are none.
fn said(bad: &[String]) -> Outcome {
    if bad.is_empty() {
        return Outcome::out(String::new());
    }
    Outcome {
        stdout: format!("{}\n\nspec-lint: {} finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply).\n", bad.join("\n"), bad.len()),
        stderr: String::new(),
        code: 1,
    }
}

mod appended;
use appended::check_appended;
mod plan_twice;
use plan_twice::check_plan_twice;
mod tree;
use tree::Tree;

#[cfg(test)]
mod tests;
