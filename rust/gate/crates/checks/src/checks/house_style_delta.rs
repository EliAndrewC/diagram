// PROCESS: HOUSE_STYLE_CORRECTED
// American spellings in what this change wrote: the delta's added lines and its untracked files. A moved line, a quotation, a code span,
// a line the base already held and the middle of a proper name are someone else's words, and are passed over. The word table is the
// guard's own. A run is recorded by `usage_log` under `USAGE_LOG_TOOL`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::layout::WORKTREES;
use l7r_records::features::lookup::PATTERN;

use super::moves::moved_only;
use super::{git_text, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-house-style-delta";
const WORDS: &str =
    include_str!("../../../../../guard/shared/hooks/src/guards/house_style_words.tsv");
const EXEMPT_DIRS: [&str; 2] = ["/host-l7r-repo/", "/tests/hooks/fixtures/"];
// A directory of this name anywhere on a path holds other trees' copies of the files.
const TREE_DIRS: [&str; 1] = [WORKTREES];

// A pattern with no step limit (`l7r_base::regex`). With a limit, a word-boundary pattern's search over a long line gives up with an
// `Err`, which `find_iter` repeats without advancing, so a `.flatten()` over it never ends: a one-line JSON file is enough to hang
// `make quick`. Every scan here therefore also ends at its first `Err`.
fn pattern(text: &str) -> Regex {
    l7r_base::regex::build(text).unwrap()
}

// PROCESS: HOUSE_STYLE_CORRECTED.delta_fails_quick
fn british() -> Vec<&'static str> {
    WORDS
        .lines()
        .filter_map(|l| l.split('\t').next())
        .filter(|w| !w.is_empty())
        .collect()
}

// The files whose words are not this change's.
static EXEMPT_NAMES: LazyLock<[Regex; 3]> = LazyLock::new(|| {
    [
        // `mimetypes.tsv` is CPython's media-type table copied verbatim for the archive crate: a registered name such as
        // `application/vnd.piaccess.application-licence` is a quotation that keeps its own spelling.
        pattern(
            r"(^|/)(CLAUDE\.md|l7r-style\.md|house-style-hooks\.sh|test-house-style-hooks\.sh|house_style_cases\.rs|house_style_delta\.rs|house_style_delta/tests\.rs|test_guard_firing_log\.py|hm_house\.py|house_style_hooks\.rs|house_style_words\.tsv|l7r\.md|gm-request\.md|mimetypes\.tsv)$",
        ),
        // a request split into parts is still the GM's own words
        pattern(&[PATTERN, r"[^/]+/request(?:/[^/]+)?\.md$"].concat()),
        pattern(
            &[
                "(^|/)",
                PATTERN,
                r"[^/]+/measure/[^/]+_(?:cells_by_address|rows_raw)\.txt$",
            ]
            .concat(),
        ),
    ]
});

// PROCESS: HOUSE_STYLE_CORRECTED.rule_files_exempt
fn exempt_path(path: &str) -> bool {
    let slashed = format!("/{path}");
    EXEMPT_NAMES
        .iter()
        .any(|p| p.is_match(path).unwrap_or(false))
        || EXEMPT_DIRS.iter().any(|d| slashed.contains(d))
        || path
            .rsplit_once('/')
            .is_some_and(|(dirs, _)| dirs.split('/').any(|d| TREE_DIRS.contains(&d)))
}

const SPAN_TEXTS: &str = "```.*?```|`[^`]*`|「[^」]*」|『[^』]*』|“[^”]*”|<q(?:[^\\w>][^>]*)?>.*?</q>|<blockquote(?:[^\\w>][^>]*)?>.*?</blockquote>|<!--\\s*SOURCE: GM NOTES.*?<!--\\s*END SOURCE\\s*-->";
static SPANS: LazyLock<Regex> = LazyLock::new(|| pattern(&format!("(?si){SPAN_TEXTS}")));
// In prose a straight quote holds someone's words too.
static SPANS_AND_QUOTES: LazyLock<Regex> =
    LazyLock::new(|| pattern(&format!("(?si){SPAN_TEXTS}|{}", "\"[^\"\n]*\"")));

// The byte ranges of the whole file a house-style rule does not reach.
// PROCESS: HOUSE_STYLE_CORRECTED.quotations_held
fn exempt_spans(text: &str, path: &str) -> Vec<(usize, usize)> {
    let quoting =
        super::has_ext(path, "md") || super::has_ext(path, "html") || super::has_ext(path, "txt");
    let spans: &Regex = if quoting { &SPANS_AND_QUOTES } else { &SPANS };
    spans
        .find_iter(text)
        .map_while(Result::ok)
        .map(|m| (m.start(), m.end()))
        .collect()
}

static HUNK: LazyLock<Regex> = LazyLock::new(|| pattern(r"\+(\d+)"));
type Added = BTreeMap<String, Vec<(usize, String)>>;

// Each path's added lines with their numbers, and every removed line's text, for the delta and untracked files.
fn delta_lines(root: &Path, base: &str) -> (Added, BTreeSet<String>) {
    let (mut added, mut removed): (Added, BTreeSet<String>) = (BTreeMap::new(), BTreeSet::new());
    let (mut path, mut line_no) = (String::new(), 0_usize);
    for raw in git_text(root, &["diff", "-U0", base]).split('\n') {
        if let Some(rest) = raw.strip_prefix("+++ b/") {
            rest.clone_into(&mut path);
        } else if raw.starts_with("@@") {
            line_no = HUNK
                .captures(raw)
                .ok()
                .flatten()
                .and_then(|c| c.get(1).and_then(|m| m.as_str().parse().ok()))
                .unwrap_or(0);
        } else if let Some(text) = raw.strip_prefix('+').filter(|_| !raw.starts_with("+++")) {
            added
                .entry(path.clone())
                .or_default()
                .push((line_no, text.to_owned()));
            line_no += 1;
        } else if let Some(text) = raw.strip_prefix('-').filter(|_| !raw.starts_with("---")) {
            removed.insert(text.trim().to_owned());
        }
    }
    let names: Vec<String> = added.keys().cloned().collect();
    for moved in moved_only(root, base, &names) {
        added.remove(&moved);
    }
    for name in l7r_base::untracked::under(root, &[]) {
        let p = root.join(&name);
        if p.is_file() && p.metadata().is_ok_and(|m| m.len() < 2_000_000) {
            let body = String::from_utf8_lossy(&std::fs::read(&p).unwrap_or_default()).into_owned();
            added.entry(name).or_default().extend(
                body.split('\n')
                    .enumerate()
                    .map(|(i, t)| (i + 1, t.to_owned())),
            );
        }
    }
    (added, removed)
}

// Does this exact line already stand in the tree the change began from? A copy leaves the original in place, so the moved exemption
// misses it. The whole line is compared, its indent aside: a text standing only inside a longer base line is not a line the base held.
// PROCESS: HOUSE_STYLE_CORRECTED.delta_fails_quick
fn already_in_base(root: &Path, line: &str, base: &str) -> bool {
    let stripped = line.trim();
    l7r_base::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["grep", "-h", "-F", "--", stripped, base]),
    )
    .is_ok_and(|o| {
        String::from_utf8_lossy(&o.stdout)
            .lines()
            .any(|held| held.trim() == stripped)
    })
}

static NAME_BEFORE: LazyLock<Regex> = LazyLock::new(|| pattern(r"^[A-Z][\w'-]*$"));
static NAME_AFTER: LazyLock<Regex> = LazyLock::new(|| pattern(r"^[A-Z][\w'-]*"));

// A capitalized word with a capitalized word on each side: the middle of a proper name.
// PROCESS: HOUSE_STYLE_CORRECTED.delta_fails_quick
fn inside_a_name(text: &str, start: usize, end: usize) -> bool {
    if !text[start..end]
        .chars()
        .next()
        .is_some_and(char::is_uppercase)
    {
        return false;
    }
    let before = text[..start].strip_suffix(' ').map_or("", |h| {
        h.trim_end_matches(' ')
            .rsplit(' ')
            .next()
            .unwrap_or_default()
    });
    let after = text[end..].strip_prefix(' ').map_or("", |t| {
        t.trim_start_matches(' ')
            .split(' ')
            .next()
            .unwrap_or_default()
    });
    NAME_BEFORE.is_match(before).unwrap_or(false) && NAME_AFTER.is_match(after).unwrap_or(false)
}

static BRITISH: LazyLock<Vec<&'static str>> = LazyLock::new(british);

// Where any British spelling of the guard's table stands in `text`, as a whole word in any case. Looked up word by word: the table as one
// pattern took about 200 of the engine's steps for each character of a line.
fn british_in(text: &str) -> Vec<(usize, usize)> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| BRITISH.iter().any(|b| w.eq_ignore_ascii_case(b)))
        .map(|w| {
            let at = w.as_ptr() as usize - text.as_ptr() as usize;
            (at, at + w.len())
        })
        .collect()
}

// Every British spelling this change wrote, as `path:line: word`.
// PROCESS: HOUSE_STYLE_CORRECTED.delta_fails_quick
fn findings(root: &Path) -> Vec<String> {
    let base_text = l7r_gate_core::delta_base::of(root);
    let base = if base_text.is_empty() {
        "HEAD"
    } else {
        &base_text
    };
    let (added, removed) = delta_lines(root, base);
    let mut out = Vec::new();
    let mut known: BTreeMap<String, bool> = BTreeMap::new();
    for (path, lines) in added.iter().filter(|(p, _)| !exempt_path(p)) {
        let data = std::fs::read(root.join(path)).unwrap_or_default();
        let body = String::from_utf8_lossy(&data)
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        // asked only when a word is found: on a Unicode file this pattern is the scan's whole cost
        let spans = std::cell::OnceCell::new();
        let mut offsets = Vec::new();
        let mut at = 0;
        for text in body.split('\n') {
            offsets.push(at);
            at += text.len() + 1;
        }
        for (n, text) in lines.iter().filter(|(_, t)| !removed.contains(t.trim())) {
            for (from, to) in british_in(text) {
                let start = offsets.get(n.wrapping_sub(1)).copied().unwrap_or(0) + from;
                let exempt: &Vec<(usize, usize)> = spans.get_or_init(|| exempt_spans(&body, path));
                if exempt.iter().any(|(a, b)| *a <= start && start < *b) {
                    continue;
                }
                let copied = *known
                    .entry(text.clone())
                    .or_insert_with(|| already_in_base(root, text, base));
                if !copied && !inside_a_name(text, from, to) {
                    out.push(format!(
                        "{path}:{n}: '{}' - CLAUDE.md: American spellings, project-wide",
                        &text[from..to]
                    ));
                }
            }
        }
    }
    out
}

// The whole thing over a real git tree: a word this change wrote fires, a pre-existing line and a copied line do not.
fn selftest() -> Outcome {
    let root = super::scratch("house-style");
    let git = |args: &[&str]| {
        let _ = l7r_base::spawn::output(Command::new("git").arg("-C").arg(&root).args(args));
    };
    let write = |name: &str, text: &str| {
        let _ = std::fs::write(root.join(name), text);
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.email", "x@y"]);
    git(&["config", "user.name", "x"]);
    write("base.md", "the pre-existing colour stays\n");
    git(&["add", "-A"]);
    git(&["commit", "-qm", "base"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    write("new.md", "a fresh centre here\n");
    write(
        "base.md",
        "the pre-existing colour stays\nan added behaviour line\n",
    );
    write("copied.md", "the pre-existing colour stays\n");
    let found = findings(&root);
    let _ = std::fs::remove_dir_all(&root);
    let has = |s: &str| found.iter().any(|x| x.contains(s));
    let spans = exempt_spans(
        "a `colour` span\n<blockquote>\nthe colour there\n</blockquote>\nplain colour\n",
        "docs/a.md",
    );
    Outcome::selftest(
        has("new.md:1")
            && has("base.md:2")
            && !has("base.md:1")
            && !has("copied.md")
            && british().len() > 40
            && spans.len() == 2
            && exempt_path("CLAUDE.md")
            // cut, so that the move of `specs/` leaves the paths it is asked of
            && exempt_path(concat!("specs", "/236-x/request.md"))
            && exempt_path(concat!("specs", "/483-x/request/01-x.md"))
            && !exempt_path("docs/a.md"),
        "check-house-style-delta selftest ok\n",
        format!("check-house-style-delta SELFTEST FAILED: {found:?}\n"),
    )
}

// `l7r-gate check house-style-delta [ROOT]`.
pub(super) fn cli(args: &[String]) -> Outcome {
    if args.iter().any(|a| a == "--selftest") {
        return selftest();
    }
    let root = std::fs::canonicalize(
        args.first()
            .filter(|a| !a.starts_with("--"))
            .map_or(".", String::as_str),
    )
    .unwrap_or_default();
    let bad = findings(&root);
    if bad.is_empty() {
        return Outcome::out(String::new());
    }
    Outcome { stdout: format!("{}\n\nhouse style: {} British spelling(s) in what this change wrote. CLAUDE.md is project-wide - American spellings, hyphens only. A quotation of someone else's text keeps its own characters (GM 2026-09-06): put it inside 「」, “”, <q> or <blockquote>, or in a backtick span if the word is being NAMED rather than used.\n", bad.join("\n"), bad.len()), stderr: String::new(), code: 1 }
}

#[cfg(test)]
mod tests;
