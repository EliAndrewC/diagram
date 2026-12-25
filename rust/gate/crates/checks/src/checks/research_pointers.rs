// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.source_named
//
// Pointers to the research resolve, and none is of a retired form. A pointer names a question's file or a section of
// `research/contents.json`, never a built page. Only a line that can hold a pointer is asked. A run is recorded by `usage_log` under
// `USAGE_LOG_TOOL`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use l7r_base::layout::WORKTREES;
use l7r_records::features::lookup::Unit;
use serde_json::Value;

use super::{git_text, py_lines, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-research-pointers";
const RECORD: &str = "research";
const MAPPING: &str = "moved-303.json";
// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.retired_refused
// `to-download` is the download list's parts folder, never a retired page directory
const CURRENT_DIRS: [&str; 6] = [
    "questions",
    "sources",
    "assets",
    "site",
    "archive",
    "to-download",
];
// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.records_not_asked
const VERBATIM: [&str; 3] = [
    "tests/hooks/fixtures/",
    "research/source-attempts.jsonl",
    // each claim's last verdict, its reviewer's note quoting the pointer it was about
    "docs/process/claims-index.json",
];
// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.test_record_apart
const REFUSAL_DATA: [&str; 8] = [
    "tests/tooling/test_attempts.py",
    "rust/gate/crates/owed/src/record/leaves/tests.rs",
    "tests/hooks/test-record-edit-hooks.sh",
    "tests/hooks/test-check-bundle-hooks.sh",
    "rust/guard/tree_rules/src/guards/check_bundle_hooks/tests.rs",
    "tests/interactive/test_record.py",
    "rust/gate/crates/checks/src/checks/research_pointers/tests.rs",
    "rust/gate/crates/checks/src/checks/research_pointers.rs",
];
const FIXTURES: [&str; 29] = [
    "rust/gate/crates/plan/src/plan/",
    // the claims tools' tests name records of a scratch repository
    "rust/gate/crates/claims_base/src/claims/",
    "rust/gate/crates/claims/src/claims/",
    "tests/",
    // the record tools' tests and fragment-move's self-test, in these six crates, name records of a scratch repository
    "rust/gate/crates/core/src/record/",
    "rust/gate/crates/downloads/src/record/",
    "rust/gate/crates/owed/src/record/",
    "rust/gate/crates/bundle/src/record/",
    "rust/gate/crates/trials/src/record/",
    "rust/gate/crates/record/src/record/",
    // the checks' own tests and self-tests name fixture records, in the checks' crate and the two that hold their shared readers
    "rust/gate/crates/checks/src/checks/",
    "rust/gate/crates/core/src/checks/",
    "rust/gate/crates/tree/src/checks/",
    // the door's tests name fixture records
    "rust/gate/crates/arbiter/src/checks_door/",
    "rust/gate/crates/core/src/checks_door/",
    // the arbiter bundle's tests name records of a scratch repository; its round marks sit in the bundles' crate
    "rust/gate/crates/arbiter/src/arbiter/bundle/",
    "rust/gate/crates/bundle/src/arbiter/bundle/",
    "rust/gate/crates/trials/src/measure/depiction_replay/", // the replay's tests name records of a scratch repository
    "rust/guard/tree_rules/src/guards/check_bundle_hooks/", // a dispatch's fixture prompts name records of a scratch repository
    "rust/guard/tree_rules/src/guards/record_edit_hooks/",
    "rust/guard/shared/check_rounds/src/checks/", // the check state's tests name fixture records
    // the pages tree filing's tests commit a fixture page in a scratch repository
    "rust/gate/crates/land_filing/src/file_staged/tests/pages.rs",
    // the label scan's tests put a question and a modal of their own in a scratch record
    "rust/gate/crates/registry/src/scan/tests.rs",
    // these tests' modals and scratch records name questions by no number, `x.html`
    "rust/gate/crates/registry/src/about/tests.rs",
    "rust/gate/crates/registry/src/choices/tests.rs",
    "rust/gate/crates/registry/src/cli/tests.rs",
    "rust/gate/crates/registry/src/conditions/tests.rs",
    "rust/gate/crates/trials/src/measure/work_budget_bundle/tests.rs",
    "rust/mode_a/src/types/tests.rs",
];
const EXEMPT_EXT: [&str; 5] = [".png", ".webp", ".jpg", ".pdf", ".gz"];

fn pattern(text: &str) -> Regex {
    l7r_base::regex::build(text).unwrap()
}

// The forms every line is asked about. A path may be followed by a full stop, the end of its sentence, but not by one with a word after
// it, a longer name's. A question's name with no number is read too, unless it holds a brace, a `$` or a backslash: a template, no name.
struct Forms {
    question: Regex,
    section: Regex,
    glued: Regex,
    old_fragment: Regex,
    old_directory: Regex,
    old_page: Regex,
    source_block: Regex,
    quoted: Regex,
}

// Built once a process, since a filing asks them of several trees and each is slow to build.
static FORMS: LazyLock<Forms> = LazyLock::new(Forms::new);

impl Forms {
    fn new() -> Self {
        Self {
            question: pattern(
                r#"^research/questions/((?:\d{4}-[^\s"'`)\]<>,;|#*]+?|[^\s"'`)\]<>,;|#*{}$\\]+?)\.html)(?![\w-]|\.\w)"#,
            ),
            section: pattern(r"^research/contents\.json#([a-z0-9-]+)"),
            glued: pattern(
                r"^research/contents\.json#[a-z0-9-]+(?:[A-Z0-9_*{]|<(?!/)|/[^\s)`]|\.md\b|\.html\b)",
            ),
            old_fragment: pattern(
                r#"^research/((?:[a-z][a-z-]*/)+)(\d{3}-[^\s"'`)\]<>,;|#*]+?\.html)(?![\w-]|\.\w)"#,
            ),
            old_directory: pattern(r"^research/((?:[a-z][a-z-]*/)*[a-z][a-z-]*)/(?![\w-]|\.\w)"),
            old_page: pattern(
                r#"^research/(citations/)?((?:[a-z][a-z-]*/)*[A-Za-z][A-Za-z-]*)\.html(?:#[^\s"'`)\]<>,;|]+)?(?![\w/-])"#,
            ),
            source_block: pattern(r"(?s)<!-- SOURCE: GM NOTES.*?<!-- END SOURCE -->"),
            quoted: pattern(r#"(?s)\*"[^"]*?"\*"#),
        }
    }
}

// `[\w.-]`, the character none of the pointer forms may follow.
fn wordish(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '.' || c == '-'
}

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.root_read
// Whether a `research/` that follows `before` is the record's: the path it opens names it from the repository's root.
// A bare `research/` is; one below another directory only where what precedes it is a root - `.` and `..` alone, a shell variable,
// or a path ending in the repository (`.../diagram/`, a worktree's `.../diagram/.worktrees/<name>/`, its GitHub
// `.../diagram/blob/<ref>/` or `.../diagram/tree/<ref>/`). So a crate's `rust/gate/crates/research/src/`, or a site's
// `/papers/research/`, is no pointer, and is not read as the retired page directory `research/src/`.
fn from_root(before: &str) -> bool {
    let Some(path) = before.strip_suffix('/') else {
        return true;
    };
    let start = path
        .rfind(|c: char| c.is_whitespace() || "\"'`()[]<>=,;|*".contains(c))
        .map_or(0, |i| i + 1);
    let segs: Vec<&str> = path[start..].split('/').collect();
    let n = segs.len();
    let at = |back: usize| segs.get(n.wrapping_sub(back)).copied();
    segs.iter().all(|s| matches!(*s, "." | ".."))
        || (n == 1 && segs[0].starts_with('$'))
        || at(1) == Some("diagram")
        || (n >= 3
            && at(3) == Some("diagram")
            && matches!(at(2), Some(WORKTREES | "blob" | "tree")))
}

// Each match of a form anchored at `research/`: every occurrence not glued to what precedes it is tried once, so that a long line costs
// its occurrences rather than a scan per character.
fn at_research<'t>(re: &Regex, line: &'t str) -> Vec<Captures<'t>> {
    let (mut out, mut from) = (Vec::new(), 0);
    while let Some(found) = line[from..].find("research/") {
        let at = from + found;
        from = at + "research/".len();
        if line[..at].chars().next_back().is_some_and(wordish) || !from_root(&line[..at]) {
            continue;
        }
        if let Ok(Some(c)) = re.captures(&line[at..]) {
            from = at + c.get(0).map_or(1, |m| m.end().max(1));
            out.push(c);
        }
    }
    out
}

fn group<'t>(c: &Captures<'t>, n: usize) -> &'t str {
    c.get(n).map_or("", |m| m.as_str())
}

// The migration's mapping and the record as it stands.
struct Mapping {
    files: BTreeMap<String, String>,
    pages: BTreeMap<String, String>,
    numbers: BTreeMap<String, String>,
    questions: BTreeSet<String>,
    sections: BTreeSet<String>,
    heads: BTreeSet<String>,
    // The lengths of `heads`, longest first, so that the longest name wins.
    lengths: Vec<usize>,
    old_md: Regex,
    old_dir: Regex,
    command: Regex,
}

fn table(data: &Value, key: &str) -> BTreeMap<String, String> {
    data[key]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_owned()))
        .collect()
}

fn walk_sections(list: &Value, into: &mut BTreeSet<String>) {
    for s in list.as_array().into_iter().flatten() {
        into.insert(s["id"].as_str().unwrap_or_default().to_owned());
        walk_sections(&s["sections"], into);
    }
}

// The alternation, longest first: a shorter name must not win over the longer one it opens. It takes a `Vec` and no generic iterator, so
// there is one instantiation and a unit test covers its sort key. A generic one would be compiled again for its caller, and only the real
// tree, whose test the coverage build leaves out, has the two names that run the key there.
fn alternation(mut sorted: Vec<&str>) -> String {
    sorted.sort_by_key(|n| std::cmp::Reverse(n.len()));
    if sorted.is_empty() {
        return "(?!)".to_owned();
    }
    sorted
        .iter()
        .map(|n| fancy_regex::escape(n).into_owned())
        .collect::<Vec<_>>()
        .join("|")
}

// Each `<page>[ /]<NNN>` of a line: `(whole, page, number)`. Found from the digits outward, since trying the alternation of every old page
// name at each character of a long line is quadratic.
fn old_numbers<'t>(line: &'t str, mapping: &Mapping) -> Vec<(&'t str, &'t str, &'t str)> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut last_end = 0;
    for sep in 0..bytes.len().saturating_sub(3) {
        if !matches!(bytes[sep], b' ' | b'/')
            || !bytes[sep + 1..sep + 4].iter().all(u8::is_ascii_digit)
        {
            continue;
        }
        let tail = &line[sep + 4..];
        if tail.chars().next().is_some_and(char::is_numeric)
            || tail.strip_prefix('-').is_some_and(|r| {
                r.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
            })
            || tail
                .strip_prefix('.')
                .is_some_and(|r| r.starts_with(|c: char| c.is_numeric()))
        {
            continue;
        }
        let name = mapping
            .lengths
            .iter()
            .filter(|n| **n <= sep && sep - **n >= last_end)
            .find_map(|n| {
                let start = sep - n;
                let head = line.get(start..sep)?;
                (mapping.heads.contains(head)
                    && !line[..start]
                        .chars()
                        .next_back()
                        .is_some_and(|c| wordish(c) || c == '/'))
                .then_some(start)
            });
        if let Some(start) = name {
            out.push((
                &line[start..sep + 4],
                &line[start..sep],
                &line[sep + 1..sep + 4],
            ));
            last_end = sep + 4;
        }
    }
    out
}

impl Mapping {
    fn new(record: &Path) -> Self {
        let data: Value = serde_json::from_str(
            &std::fs::read_to_string(record.join(MAPPING)).unwrap_or_default(),
        )
        .unwrap_or_default();
        let (files, pages, numbers) = (
            table(&data, "files"),
            table(&data, "pages"),
            table(&data, "numbers"),
        );
        let questions = std::fs::read_dir(record.join("questions"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| super::has_ext(n, "html"))
            .collect();
        let contents: Value = serde_json::from_str(
            &std::fs::read_to_string(record.join("contents.json")).unwrap_or_default(),
        )
        .unwrap_or_default();
        let mut sections = BTreeSet::new();
        walk_sections(&contents["sections"], &mut sections);
        let heads: BTreeSet<String> = numbers
            .keys()
            .map(|k| k.split(' ').next().unwrap_or_default().to_owned())
            .collect();
        let dirs = alternation(pages.keys().map(String::as_str).collect());
        Self {
            lengths: heads
                .iter()
                .map(String::len)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .rev()
                .collect(),
            heads,
            old_md: pattern(&format!(r"^research/({dirs})\.md\b")),
            old_dir: pattern(&format!(r#"^research/({dirs})(?=["'`)\s,;:]|\.(?!\w)|$)"#)),
            command: pattern(&format!(
                r"PAGE=({dirs})\b(?!/)(?:(?:\s+|,\s*)SECTION=(\d{{3}})\b)?"
            )),
            files,
            pages,
            numbers,
            questions,
            sections,
        }
    }

    fn section_of(&self, page: &str) -> String {
        let bare = page.strip_prefix("rendering/").unwrap_or(page);
        self.pages
            .get(bare)
            .or_else(|| self.pages.get(page))
            .map_or_else(
                || "a section of research/contents.json".to_owned(),
                |s| format!("research/contents.json#{s}"),
            )
    }

    fn number_of(&self, key: &str) -> Option<&String> {
        self.numbers
            .get(key)
            .or_else(|| self.numbers.get(&format!("rendering/{key}")))
    }
}

// The question files and sections one line names; whether each exists is asked of the record as it stands.
fn refs(forms: &Forms, text: &str) -> (Vec<String>, Vec<String>) {
    let of = |re: &Regex| {
        at_research(re, text)
            .iter()
            .map(|c| group(c, 1).to_owned())
            .collect()
    };
    (of(&forms.question), of(&forms.section))
}

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.pointer_resolves
// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.test_record_apart
fn resolved(
    questions: &[String],
    sections: &[String],
    mapping: &Mapping,
    fixture: bool,
) -> Vec<String> {
    if fixture {
        return Vec::new();
    }
    let q = questions
        .iter()
        .filter(|q| !mapping.questions.contains(*q))
        .map(|q| format!("`research/questions/{q}` - no such question file"));
    let s = sections
        .iter()
        .filter(|s| !mapping.sections.contains(*s))
        .map(|s| format!("`research/contents.json#{s}` - no such section"));
    q.chain(s).collect()
}

fn retired_commands(text: &str, mapping: &Mapping, landed_spec: bool, out: &mut Vec<String>) {
    for c in mapping.command.captures_iter(text).map_while(Result::ok) {
        let whole = group(&c, 0);
        let (page, number) = (group(&c, 1), c.get(2));
        let Some(number) = number else {
            out.push(format!(
                "`{whole}` - a retired page argument; name `IN={}` (or `Q=<NNNN>`)",
                mapping
                    .pages
                    .get(page)
                    .map_or("<section or tag>", String::as_str)
            ));
            continue;
        };
        if let Some(new) = mapping.number_of(&format!("{page} {}", number.as_str())) {
            out.push(format!(
                "`{whole}` - a retired page argument; name `Q={new}`"
            ));
        } else if !landed_spec {
            out.push(format!("`{whole}` - a retired page argument; name `Q=<NNNN>` (its number names no question: in a landed spec only, as history, it may stand)"));
        }
    }
    for (whole, page, number) in old_numbers(text, mapping) {
        if let Some(new) = mapping.number_of(&format!("{page} {number}")) {
            out.push(format!(
                "`{whole}` - a question's old page and number; it is now {new}"
            ));
        }
    }
}

fn head(path: &str) -> &str {
    path.split('/').next().unwrap_or_default()
}

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.retired_refused
// The retired forms in one line, read from the migration's mapping alone.
fn retired(
    forms: &Forms,
    text: &str,
    mapping: &Mapping,
    refusal_data: bool,
    landed_spec: bool,
) -> Vec<String> {
    let mut out = Vec::new();
    if refusal_data {
        return out;
    }
    for c in at_research(&forms.glued, text) {
        out.push(format!("`{}` - path text glued after a section id; name the section alone or the question's file", group(&c, 0)));
    }
    for c in at_research(&mapping.old_md, text) {
        out.push(format!(
            "`{}` - a retired page (feature 303); name {}",
            group(&c, 0),
            mapping.section_of(group(&c, 1))
        ));
    }
    for c in at_research(&mapping.old_dir, text) {
        out.push(format!(
            "`{}` - the page directories are retired (feature 303); name {}",
            group(&c, 0),
            mapping.section_of(group(&c, 1))
        ));
    }
    for c in at_research(&forms.old_fragment, text)
        .into_iter()
        .filter(|c| !CURRENT_DIRS.contains(&head(group(c, 1))))
    {
        let old = format!("{}{}", group(&c, 1), group(&c, 2));
        let tail = mapping.files.get(&old).map_or_else(
            || "name its question, `research/questions/NNNN-<slug>.html`".to_owned(),
            |new| format!("it is now `research/{new}`"),
        );
        out.push(format!(
            "`research/{old}` - the page directories are retired (feature 303); {tail}"
        ));
    }
    for c in at_research(&forms.old_directory, text)
        .into_iter()
        .filter(|c| !CURRENT_DIRS.contains(&head(group(c, 1))) && group(c, 1) != "contents.json")
    {
        out.push(format!(
            "`research/{}/` - the page directories are retired (feature 303); name {}",
            group(&c, 1),
            mapping.section_of(group(&c, 1))
        ));
    }
    for c in at_research(&forms.old_page, text)
        .into_iter()
        .filter(|c| !CURRENT_DIRS.contains(&head(group(c, 2))))
    {
        let page = group(&c, 2);
        let place = if page == "SOURCES" {
            "the registry's fragments, `research/sources/`".to_owned()
        } else {
            mapping.section_of(page)
        };
        out.push(format!("`{}` - a built page; name {place}", group(&c, 0)));
    }
    retired_commands(text, mapping, landed_spec, &mut out);
    out
}

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.records_not_asked
fn exempt(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    VERBATIM.iter().any(|v| path.starts_with(v))
        || path.ends_with("/plan-review.json")
        // its closed entries' parts, the same reviewers' text
        || path.contains("/archive/plan-review/")
        || path == "research/moved-303.json"
        // the migration record that lists the retired forms, wherever its feature's directory stands
        // and, in every feature, the records its sessions write as they work: they truly name a page still in its checks, not yet landed
        || l7r_records::features::lookup::read(path).is_some_and(|r| match r.unit {
            Unit::Feature(name) => {
                r.file == "arbiter.jsonl"
                    || r.file.starts_with("briefs/")
                    || (name == "303-research-organization" && r.file == "migration.md")
            }
            _ => false,
        })
        || name == "request.md"
        // a split request's parts, the GM's words as request.md is
        || (path.starts_with("specs/") && path.contains("/request/"))
        || name == "README.md"
        || EXEMPT_EXT.iter().any(|e| path.ends_with(e))
}

// A span of text replaced by as many newlines as it held, so that line numbers stand.
fn blanked(re: &Regex, text: &str) -> String {
    re.replace_all(text, |c: &Captures<'_>| {
        "\n".repeat(group(c, 0).matches('\n').count())
    })
    .into_owned()
}

// What one tracked file says wrongly.
fn file_problems(root: &Path, path: &str, forms: &Forms, mapping: &Mapping) -> Vec<String> {
    let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
    // the two blanking patterns only where they can match: most files hold neither
    let text = if text.contains("*\"") || text.contains("<!-- SOURCE") {
        blanked(&forms.quoted, &blanked(&forms.source_block, &text))
    } else {
        text
    };
    let (fixture, refusal_data, landed_spec) = (
        FIXTURES.iter().any(|f| path.starts_with(f)),
        REFUSAL_DATA.contains(&path),
        path.starts_with("specs/"),
    );
    let mut bad = Vec::new();
    for (at, line) in py_lines(&text).enumerate() {
        if line.contains("research/")
            || line.contains("PAGE=")
            || !old_numbers(line, mapping).is_empty()
        {
            let found = line_problems(forms, line, mapping, fixture, refusal_data, landed_spec);
            bad.extend(found.into_iter().map(|p| format!("{path}:{}: {p}", at + 1)));
        }
    }
    bad
}

// The wrong pointers of `paths` alone, files under `root` read against the record there; none where `root` holds none.
pub(super) fn check_files(root: &Path, paths: &[String]) -> Vec<String> {
    let record = root.join(RECORD);
    if !record.is_dir() {
        return Vec::new();
    }
    let (forms, mapping) = (&*FORMS, Mapping::new(&record));
    let asked = paths.iter().filter(|p| !exempt(p));
    asked
        .flat_map(|p| file_problems(root, p, forms, &mapping))
        .collect()
}

// Every wrong pointer, in the order `git ls-files` names the files. On several threads, because this reads every tracked file on every
// push and preflight.
fn check(root: &Path) -> Vec<String> {
    let record = root.join(RECORD);
    if !record.is_dir() {
        return Vec::new();
    }
    let (forms, mapping) = (&*FORMS, Mapping::new(&record));
    let listed = git_text(root, &["ls-files"]);
    let paths: Vec<&str> = listed
        .lines()
        .filter(|p| !exempt(p) && !p.contains("/research/site/"))
        .collect();
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let scan = |part: &[&str]| -> Vec<String> {
        part.iter()
            .flat_map(|p| file_problems(root, p, forms, &mapping))
            .collect()
    };
    std::thread::scope(|s| {
        let scan = &scan;
        let running: Vec<_> = paths
            .chunks(paths.len().div_ceil(threads).max(1))
            .map(|part| s.spawn(move || scan(part)))
            .collect();
        running
            .into_iter()
            .flat_map(|t| t.join().unwrap_or_default())
            .collect()
    })
}

fn line_problems(
    forms: &Forms,
    line: &str,
    mapping: &Mapping,
    fixture: bool,
    refusal_data: bool,
    landed_spec: bool,
) -> Vec<String> {
    let (questions, sections) = refs(forms, line);
    resolved(&questions, &sections, mapping, fixture)
        .into_iter()
        .chain(retired(forms, line, mapping, refusal_data, landed_spec))
        .collect()
}

// A self-test row: (the line, fixture, refusal data, landed spec, what the first finding must contain, or "" for none).
type Row = (&'static str, bool, bool, bool, &'static str);

const SELFTEST: [Row; 40] = [
    ("see research/questions/0412-reservoir-ponds-tameike.html, research/contents.json#water and research/sources/ and research/site/q/x.html", false, false, false, ""),
    ("research/questions/0499-gone.html", false, false, false, "no such question file"),
    ("it was research/questions/0499-gone.html.", false, false, false, "`research/questions/0499-gone.html` - no such question file"),
    ("see research/questions/0412-reservoir-ponds-tameike.html. Then research/questions/0499-gone.html.bak", false, false, false, ""),
    ("research/questions/gone.html", false, false, false, "`research/questions/gone.html` - no such question file"),
    ("research/questions/{page}.html, research/questions/NNNN-<slug>.html and research/questions/*.html", false, false, false, ""),
    ("it was research/water/120-reservoir-ponds-tameike.html.", false, false, false, "it is now `research/questions/0412-reservoir-ponds-tameike.html`"),
    ("kept in research/water/.", false, false, false, "name research/contents.json#water"),
    ("kept in research/sources/.", false, false, false, ""),
    ("research/contents.json#nowhere", false, false, false, "no such section"),
    ("research/water/120-reservoir-ponds-tameike.html", false, false, false, "it is now `research/questions/0412-reservoir-ponds-tameike.html`"),
    ("research/towns/030-gone.html", false, false, false, "name its question"),
    ("research/water/ and", false, false, false, "name research/contents.json#water"),
    ("research/rendering/water/", false, false, false, "name research/contents.json#water"),
    ("research/water.html#x", false, false, false, "a built page; name research/contents.json#water"),
    ("research/SOURCES.html", false, false, false, "research/sources/"),
    ("water 120 and water/120", false, false, false, "it is now 0412"),
    ("water 015", false, false, false, "now 0413"),
    ("water 121, water 120-130, 120 water", false, false, false, ""),
    ("water 120.5 monme", false, false, false, ""),
    ("make check-bundle PAGE=water SECTION=120", false, false, false, "name `Q=0412`"),
    ("make record-prepass PAGE=water", false, false, false, "name `IN=water`"),
    ("PAGE=water SECTION=121", false, false, true, ""),
    ("PAGE=water SECTION=121", false, false, false, "name `Q=<NNNN>`"),
    (concat!("see research/water", ".md for it"), false, false, false, "name research/contents.json#water"),
    ("research/contents.json#water*.html", false, false, false, "glued after a section id"),
    ("<code>research/contents.json#water</code>", false, false, false, ""),
    ("research/contents.json#water<NNN>-<id>.html", false, false, false, "glued after a section id"),
    ("research/contents.json#water.", false, false, false, ""),
    ("glob(REPO / \"research/water\")", false, false, false, "name research/contents.json#water"),
    ("research/questions/0499-made-up.html", true, false, false, ""),
    ("research/water/120-reservoir-ponds-tameike.html", true, false, false, "it is now"),
    ("research/water/120-reservoir-ponds-tameike.html", false, true, false, ""),
    ("specs/229-rule-files-into-research/audit/x.md", false, false, false, ""),
    // a directory named research below another is no pointer into the record: only a path from the repository's root is
    ("the crate rust/gate/crates/research/src/ and https://example.org/papers/research/water/", false, false, false, ""),
    // a worktree is a root too: a pointer written from one is still read
    ("/diagram/.worktrees/x/research/water/", false, false, false, "name research/contents.json#water"),
    ("/diagram/research/questions/0499-gone.html", false, false, false, "no such question file"),
    ("../../research/water/", false, false, false, "name research/contents.json#water"),
    ("$R/research/water/", false, false, false, "name research/contents.json#water"),
    ("https://github.com/EliAndrewC/diagram/blob/main/research/water/", false, false, false, "name research/contents.json#water"),
];

fn own_record() -> (Forms, Mapping) {
    let record = super::scratch("research-pointers");
    let _ = std::fs::create_dir_all(record.join("questions"));
    let _ = std::fs::write(
        record.join("questions/0412-reservoir-ponds-tameike.html"),
        "x",
    );
    let _ = std::fs::write(
        record.join("contents.json"),
        r#"{"sections": [{"id": "countryside", "sections": [{"id": "water"}]}]}"#,
    );
    let _ = std::fs::write(
        record.join(MAPPING),
        r#"{"files": {"water/120-reservoir-ponds-tameike.html": "questions/0412-reservoir-ponds-tameike.html"}, "pages": {"water": "water"}, "numbers": {"water 120": "0412", "rendering/water 015": "0413"}}"#,
    );
    let built = (Forms::new(), Mapping::new(&record));
    let _ = std::fs::remove_dir_all(&record);
    built
}

// The rows whose verdict is not what they say.
fn wrong_rows<'a>(rows: &'a [Row], forms: &Forms, mapping: &Mapping) -> Vec<&'a str> {
    rows.iter()
        .filter(|(line, fixture, data, landed, want)| {
            let found = line_problems(forms, line, mapping, *fixture, *data, *landed);
            if want.is_empty() {
                !found.is_empty()
            } else {
                !found.first().is_some_and(|f| f.contains(want))
            }
        })
        .map(|(line, ..)| *line)
        .collect()
}

// Prove the check still bites, over a record of its own.
fn selftest() -> Outcome {
    let (forms, mapping) = own_record();
    let wrong = wrong_rows(&SELFTEST, &forms, &mapping);
    let exempt_right = exempt("specs/180-x/request.md")
        && exempt("specs/483-x/request/01-x.md")
        && exempt("research/moved-303.json")
        && !exempt("CLAUDE.md")
        && !exempt("research/CLAUDE.md")
        && exempt("tests/hooks/fixtures/x.json")
        && !exempt("tests/x.py")
        && !exempt("scripts/x.py");
    Outcome::selftest(
        wrong.is_empty() && exempt_right,
        "check-research-pointers selftest ok\n",
        format!("check-research-pointers SELFTEST FAILED: {wrong:?}\n"),
    )
}

// `l7r-gate check research-pointers [ROOT]`.
pub(super) fn cli(args: &[String]) -> Outcome {
    if args.first().is_some_and(|a| a == "--selftest") {
        return selftest();
    }
    let root = std::fs::canonicalize(args.first().map_or(".", String::as_str)).unwrap_or_default();
    let bad = check(&root);
    if bad.is_empty() {
        return Outcome::out(String::new());
    }
    let mut err = "pointers to the research that do not resolve, or are of a retired form (features 301, 303):\n".to_owned();
    err.extend(bad.iter().take(60).map(|l| format!("  {l}\n")));
    if bad.len() > 60 {
        let _ = writeln!(err, "  ... and {} more", bad.len() - 60);
    }
    Outcome::refuse(err)
}

#[cfg(test)]
mod tests;
