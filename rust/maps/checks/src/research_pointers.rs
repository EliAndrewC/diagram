// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.source_named
//
// Pointers to the research resolve, and none is of a retired form. A pointer names a question's file or a section of
// `research/contents.json`, or a source's own file under `research/sources/`, never a built page. Only a line that can hold a pointer is asked.
//
// `check spec-rows` asks the same of one feature directory of a copy, for the gate's filing of specs (`spec_rows.rs` of its `checks` crate).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::ops::Range;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use karo_records::features::lookup::{self, Unit};
use karo_records::features::rulings;
use karo_text::layout::WORKTREES;
use serde_json::Value;

use karo_gate_tree::checks::{has_ext, py_lines};

use super::{git_text, Outcome};

const RECORD: &str = "research";
const MAPPING: &str = "moved-303.json";
// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.retired_refused
// `to-download` is the download list's parts folder and `citation-rules` the inventory's, neither a retired page directory
const CURRENT_DIRS: &[&str] = &[
    "questions",
    "sources",
    "assets",
    "site",
    "archive",
    "to-download",
    "citation-rules",
];
// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.records_not_asked
const VERBATIM: &[&str] = &[
    // the review ledger's rows and the other logs, each as its writer left it
    ".tooling/logs/",
    "tests/hooks/fixtures/",
    "research/source-attempts.jsonl",
    // each claim's last verdict, its reviewer's note quoting the pointer it was about
    "docs/process/claims-index.json",
    // the lines of code that a count of ties printed, those of tests among them
    "docs/process/BUILDER_STEP_WEIGHED/measurements/2026-12-28/f532-split-ties/",
];
// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.test_record_apart
const REFUSAL_DATA: &[&str] = &[
    "tests/tooling/test_attempts.py",
    "rust/gate/crates/owed/src/record/leaves/tests.rs",
    "tests/hooks/test-record-edit-hooks.sh",
    "tests/hooks/test-check-bundle-hooks.sh",
    "rust/maps/guards/src/guards/check_bundle_hooks/tests.rs",
    "tests/interactive/test_record.py",
    "rust/maps/checks/src/research_pointers/tests.rs",
    "rust/maps/checks/src/research_pointers/selftest.rs",
    "rust/maps/checks/src/research_pointers.rs",
    // these tests' made-up `research/a.html` stands for any page of the record's directory
    "rust/gate/crates/core/src/record/testkit.rs",
    "rust/guard/shared/hooks/src/guards/house_style_hooks/tests.rs",
    "rust/guard/shared/text/src/data_dir/tests.rs",
    "rust/guard/shared/event_log/src/guards/event_log_hooks/tests/verdict.rs",
];
// Where the tests that name a record of their own stand. A directory here allows the tests under it alone (`test_lines`), a file all of
// itself.
const FIXTURES: &[&str] = &[
    "rust/gate/crates/plan/src/plan/",
    // the claims tools' tests name records of a scratch repository
    "rust/maps/landing/src/claims/tests.rs",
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
    "rust/maps/checks/src/",
    // the map project's bundles: their tests name records of a scratch repository
    "rust/maps/bundles/src/",
    // a comment the form check takes out and a compiler's line, each made up by its test
    "rust/gate/crates/comments/src/comment_form/deletes/tests.rs",
    "rust/gate/crates/task_add/src/task_add/tests/compiler.rs",
    "rust/gate/crates/core/src/checks/",
    "rust/gate/crates/tree/src/checks/",
    // the door's tests name fixture records
    "rust/gate/crates/arbiter/src/checks_door/",
    "rust/gate/crates/core/src/checks_door/",
    // the arbiter bundle's tests name records of a scratch repository; its round marks sit in a crate of their own
    "rust/gate/crates/arbiter/src/arbiter/bundle/",
    "rust/gate/crates/round_marks/src/",
    "rust/maps/measures/src/measure/depiction_replay/", // the replay's tests name records of a scratch repository
    "rust/maps/guards/src/guards/check_bundle_hooks/", // a dispatch's fixture prompts name records of a scratch repository
    "rust/maps/guards/src/guards/record_edit_hooks/",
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
    "rust/maps/measures/src/measure/work_budget_bundle/tests.rs",
    "rust/building_maps/src/types/tests.rs",
    // the source registry's tools: their tests name entries of a scratch registry
    "rust/gate/crates/uncited/src/",
    "rust/gate/crates/core/src/kit_tests.rs",
    "rust/gate/crates/comments/src/comment_form/only/tests.rs",
    "rust/maps/record/src/attempts/tests.rs",
    // the site build's tests, their scratch record and the pages they expect
    "rust/gate/crates/research/src/",
    "rust/gate/crates/research/src/fixture.rs",
    "rust/gate/crates/research/src/record/site/cases.json",
    "rust/maps/guards/src/guards/record_edit_gate/tests.rs",
    // the lane's and the tick's tests commit a question of their own in a scratch repository
    "rust/gate/crates/lane_flow/src/flow/tests/shelved.rs",
    // test modules whose names do not say so
    "rust/gate/crates/claims/src/claims/ports/flow.rs",
    "rust/guard/shared/check_rounds/src/checks/handle/hold_writes.rs",
];
// What a refusal of a built page says, by which a file that may name one is passed over.
const SITE_PAGE: &str = "a page of the built site";
// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.source_named
// Where a page of the built site may be named: the build's own code and its tests, and the documents that say where the site is built.
const SITE_NAMED: &[&str] = &[
    "rust/gate/crates/research/src/",
    "scripts/make/maps.mk",
    // the feature that made the site, and the one that wrote its home page's opening
    "specs/closed/features/301-record-site/",
    "specs/closed/features/424-record-intro-maps-money/spec.md",
    // a page the build made, kept as it was, with its links into the site
    "docs/generated/placement-stages-frozen/",
    // this rule's own history, which quotes the page the check once passed
    "docs/process/RESEARCH_POINTER_NAMES_FRAGMENT/history.md",
];
const EXEMPT_EXT: [&str; 5] = [".png", ".webp", ".jpg", ".pdf", ".gz"];

fn pattern(text: &str) -> Regex {
    karo_text::regex::build(text).unwrap()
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
    site_page: Regex,
    source: Regex,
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
            site_page: pattern(r#"^research/site/[^\s"'`)\]<>,;|#*{}$\\]+?\.html(?![\w-]|\.\w)"#),
            source: pattern(r#"^research/sources/([^\s"'`)\]<>,;|#*{}$\\]+?\.html)(?![\w-]|\.\w)"#),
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
    // every file of the source registry, its path under `research/sources/`
    sources: BTreeSet<String>,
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

// The pages under a directory of the registry, each by its path from the registry's root, which `under` opens.
fn walk_sources(dir: &Path, under: &str, into: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = format!("{under}{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            walk_sources(&entry.path(), &format!("{name}/"), into);
        } else if has_ext(&name, "html") {
            into.insert(name);
        }
    }
}

// A registry file's key: its name without the number before it, which changes where the entry moves to another part.
fn source_key(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.split_once('-').map_or(name, |(_, key)| key)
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
    // The record at `record`, its question files and its sources read from the folders there.
    fn new(record: &Path) -> Self {
        let questions = std::fs::read_dir(record.join("questions"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| has_ext(n, "html"))
            .collect();
        let mut sources = BTreeSet::new();
        walk_sources(&record.join("sources"), "", &mut sources);
        Self::of(record, questions, sources)
    }

    // The record of a copy at `record` that holds none of its pages: `names` are their paths from the root.
    fn named(record: &Path, names: &[&str]) -> Self {
        let under = |folder: &str| {
            let folder = format!("{RECORD}/{folder}/");
            names
                .iter()
                .filter(|n| has_ext(n, "html"))
                .filter_map(|n| Some(n.strip_prefix(&folder)?.to_owned()))
                .collect()
        };
        Self::of(record, under("questions"), under("sources"))
    }

    fn of(record: &Path, questions: BTreeSet<String>, sources: BTreeSet<String>) -> Self {
        let data: Value = serde_json::from_str(
            &std::fs::read_to_string(record.join(MAPPING)).unwrap_or_default(),
        )
        .unwrap_or_default();
        let (files, pages, numbers) = (
            table(&data, "files"),
            table(&data, "pages"),
            table(&data, "numbers"),
        );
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
            sources,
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

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.source_named
// The pages of the built site a line names.
fn site_pages(forms: &Forms, text: &str) -> Vec<String> {
    at_research(&forms.site_page, text)
        .iter()
        .map(|c| format!("`{}` - {SITE_PAGE}, never committed; name its question, `research/questions/NNNN-<slug>.html`, its section, `research/contents.json#<section>`, or its source, `research/sources/`", group(c, 0)))
        .collect()
}

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.pointer_resolves
// The source files a line names that are not in the registry, each with the file that holds its key now.
fn lost_sources(forms: &Forms, text: &str, mapping: &Mapping) -> Vec<String> {
    at_research(&forms.source, text)
        .iter()
        .map(|c| group(c, 1))
        .filter(|s| !mapping.sources.contains(*s))
        .map(|s| {
            let now = mapping
                .sources
                .iter()
                .find(|have| source_key(have) == source_key(s));
            let tail = now.map_or_else(String::new, |n| {
                format!("; it is now `research/sources/{n}`")
            });
            format!("`research/sources/{s}` - no such source file{tail}")
        })
        .collect()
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
        // a plan review's archived parts, its reviewers' own text
        || path.contains("/archive/plan-review/")
        || path == "research/moved-303.json"
        // the migration record that lists the retired forms, wherever its feature's directory stands
        // and, in every feature, the records its sessions write as they work: they truly name a page still in its checks, not yet landed
        || (rulings::is_place(path) && path.ends_with(".jsonl"))
        || lookup::read(path).is_some_and(|r| match r.unit {
            Unit::Feature(name) => {
                r.file.starts_with("briefs/")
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

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.test_record_apart
// Whether a file under a listed directory is a test's by its path; the tools' own code stands beside it there.
fn test_file(path: &str) -> bool {
    path.split('/').any(|part| {
        matches!(part, "tests" | "tests.rs" | "testkit.rs" | "selftest.rs")
            || part.ends_with("_tests.rs")
    })
}

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.test_record_apart
// The lines of a file, counted from 0, that may name a record of their own: every line of a listed file or of a test's file under a
// listed directory, and of any other Rust file there its inline test modules, each from its attribute to the brace that closes it at
// the margin, as rustfmt writes them.
fn test_lines(path: &str, text: &str) -> Vec<Range<usize>> {
    let listed = FIXTURES.iter().any(|f| path.starts_with(f));
    if FIXTURES.contains(&path) || (listed && test_file(path)) {
        return std::iter::once(0..usize::MAX).collect();
    }
    if !listed || !path.ends_with(".rs") {
        return Vec::new();
    }
    let lines: Vec<&str> = py_lines(text).collect();
    let opens =
        |w: &[&str]| w[0] == "#[cfg(test)]" && w[1].starts_with("mod ") && w[1].ends_with('{');
    let close = |at: usize| lines[at..].iter().position(|l| *l == "}");
    (0..lines.len().saturating_sub(1))
        .filter(|at| opens(&lines[*at..*at + 2]))
        .map(|at| at..close(at).map_or(lines.len(), |n| at + n))
        .collect()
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
    let (tests, refusal_data) = (test_lines(path, &text), REFUSAL_DATA.contains(&path));
    let landed_spec = path.starts_with("specs/");
    let site_named = SITE_NAMED.iter().any(|p| path.starts_with(p));
    let mut bad = Vec::new();
    for (at, line) in py_lines(&text).enumerate() {
        if line.contains("research/")
            || line.contains("PAGE=")
            || !old_numbers(line, mapping).is_empty()
        {
            let fixture = tests.iter().any(|t| t.contains(&at));
            let found = line_problems(forms, line, mapping, fixture, refusal_data, landed_spec);
            bad.extend(
                found
                    .into_iter()
                    .filter(|p| !site_named || !p.contains(SITE_PAGE))
                    .map(|p| format!("{path}:{}: {p}", at + 1)),
            );
        }
    }
    bad
}

// The wrong pointers of the files under `dir` of the copy at `root`, read against the record there, whose pages `names` holds; none where
// the copy holds no record.
fn check_copy(root: &Path, dir: &str, names: &[&str]) -> Vec<String> {
    let record = root.join(RECORD);
    if !record.is_dir() && names.is_empty() {
        return Vec::new();
    }
    let mapping = Mapping::named(&record, names);
    let mut paths: Vec<String> = karo_gate_tree::scans::dirs_under(&root.join(dir))
        .iter()
        .flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten())
        .filter(|e| e.path().is_file())
        .filter_map(|e| Some(e.path().strip_prefix(root).ok()?.to_str()?.to_owned()))
        .filter(|p| !exempt(p))
        .collect();
    paths.sort();
    paths
        .iter()
        .flat_map(|p| file_problems(root, p, &FORMS, &mapping))
        .collect()
}

// PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main
// `check spec-rows <copy> <feature directory> <names>`: each finding a line of the output, red where there is one. `<names>` is a file of the
// record's pages, their paths as git prints them with `-z`; one that cannot be read is no answer, since every pointer would look wrong.
pub(super) fn spec_rows(args: &[String]) -> Outcome {
    let [root, dir, names] = args else {
        return Outcome::usage("usage: check spec-rows <copy> <feature directory> <names file>\n");
    };
    let listed = match std::fs::read_to_string(names) {
        Ok(text) => text,
        Err(e) => return Outcome::usage(&format!("spec-rows: {names}: {e}\n")),
    };
    let names: Vec<&str> = listed.split('\0').filter(|n| !n.is_empty()).collect();
    let bad = check_copy(Path::new(root), dir, &names);
    Outcome {
        stdout: bad.iter().map(|l| format!("{l}\n")).collect(),
        stderr: String::new(),
        code: i32::from(!bad.is_empty()),
    }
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
            // a thread that panicked fails the check, since the files it held would go unread
            .flat_map(|t| t.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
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
    let mut found = resolved(&questions, &sections, mapping, fixture);
    if !fixture {
        found.extend(lost_sources(forms, line, mapping));
    }
    if !fixture && !refusal_data {
        found.extend(site_pages(forms, line));
    }
    found.extend(retired(forms, line, mapping, refusal_data, landed_spec));
    found
}

// `check research-pointers [ROOT]`.
pub(super) fn cli(args: &[String]) -> Outcome {
    if args.first().is_some_and(|a| a == "--selftest") {
        return selftest::selftest();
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

mod selftest;
#[cfg(test)]
mod tests;
