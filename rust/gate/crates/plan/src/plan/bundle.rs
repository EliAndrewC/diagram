// The lean bundle a plan review reads, so that a feature grown large does not cost each review its whole plan in tokens. A section's
// decisions answer to the requirements they cite, so the bundle carries those in full, a one-line index of the rest, the GM's own words
// whole, the blocks under review and their earlier text - built out of the repository, where no `CLAUDE.md` rides along.

#![expect(
    clippy::format_collect,
    reason = "a bundle's strings are short, and each map reads as the text it writes"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use karo_records::features::review_record::{ALONE_ASKED, PLAN_REVIEW, RULE_CHECK};
use serde_json::{json, Map, Value};

use super::history::History;
use super::questions::should;
use super::rule_first::{
    self,
    alone::{mended, Alone},
    LAST,
};
use super::sections::{block_digest, blocks, digest, in_lines, re};
use super::status::{reviewed_blocks, text_of, REMOVED};

static IDS: LazyLock<Regex> = LazyLock::new(|| re(r"\b((?:FR|SC)-\d{3}[a-z]?|D\d+[a-z]?)\b"));
// A requirement or decision id, and a list of them run on with commas, "and" or "or", which one qualifier names whole ("feature 204's D5
// and D6", "feature 204 spec D5, D6").
const ID: &str = r"(?:(?:FR|SC)-\d{3}[a-z]?|D\d+[a-z]?)";
// Each id of a run may carry a gloss in parentheses that names no id, `D3 (the pid file names the sampler), D13 (...), D5`: a run that
// ended at its first gloss would leave the later ids to be read bare.
const RUN_ON: &str = r"(?:(?:\s*\((?:(?!(?:FR|SC)-\d|\bD\d)[^()])*\))?(?:,\s*|,?\s+(?:and|or)\s+)(?:(?:FR|SC)-\d{3}[a-z]?|D\d+[a-z]?)\b)*";
// Another feature's requirements or decisions, named with its number (a `spec` form, a run-on list and a task's possessive after the
// number, "444 T20's FR-043", among them): the number group 1, its run group 2. Or, group 3, a run no number names, followed by a clause
// naming a feature by its number ("FR-010 of feature 134", "D1 and D3 in 999's sections"), all of it that feature's: read bare, it would
// carry the reviewed feature's same-named id.
static QUALIFIED: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?<![-\w])(?:[Ff]eature\s+|F)?(\d{{3}})(?:(?:'s|,)?\s+|\.(?=[ST]\d))(?:amendment\s+\d+,?\s+)?(?:[ST]\d+[a-z]?'s\s+)?\(?(?:(?:plan|spec)\s+)?({ID}\b{RUN_ON})|(?<![-\w])({ID}\b{RUN_ON})(?=\s+(?:in|of|from)\s+(?:[Ff]eature\s+|F)?\d{{3}}\b)"
    ))
});
// An id named with a possessive that is no feature number ("house style's D11", "the spec's FR-002"): the name before `'s` says whose it
// is, and only `OWN_NAMES` say this feature's.
static NAMED: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?<![\w.-])(?:([A-Za-z][\w-]*)\s+)?([A-Za-z][\w.-]*)'s\s+({ID}\b{RUN_ON})"
    ))
});
static ITEM: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \*\*((?:FR|SC)-\d{3}[a-z]?)\b"));
// A requirement in any form the specs write it: the list item `ITEM` reads, a bold paragraph with no list dash, `**FR-007** ...` or
// `**FR-004 - title.** ...`, or an indented sub-item with its own id, `  - **FR-005a**`. `spec_amendments` keeps `ITEM`, since no spec
// writes a dashless id under an amendment heading.
static ANY_ITEM: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^(?:[ \t]*- )?\*\*((?:FR|SC)-\d{3}[a-z]?)\b"));
static RANGE: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(FR|SC)-(\d{3})\s*(?:-|to|through)\s*(?:(?:FR|SC)-)?(\d{3})\b"));
static DRANGE: LazyLock<Regex> = LazyLock::new(|| re(r"\bD(\d+)\s*(?:-|to|through)\s*D(\d+)\b"));
// Every form the plans write a decision in, an unbolded list item and a heading, `### D7 - title`, among them.
static DECISION: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?m)^(?:#{2,4} |- \*\*|\*\*|- (?=D\d+[a-z]? - ))(D\d+[a-z]?)(?: - |\*\*|\.| |$)")
});
static HEAD_ITEM: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{2,4} ((?:FR|SC)-\d{3}[a-z]?)\b"));
static AMEND: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^## Amendment (\d+)\b"));
static SPEC_AMEND: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^### Amendment (\d+)\b"));
static KEY_AMEND: LazyLock<Regex> = LazyLock::new(|| re(r"\bAmendment (\d+)\b"));
static BODY_AMEND: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*#+ Amendment (\d+)\b"));
static NEXT_TOP: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{1,4} "));
// A heading of any level, where a cited decision or requirement ends.
static HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{1,6} "));
static NEXT_TWO: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^##"));
static MKEY: LazyLock<Regex> = LazyLock::new(|| re(r"\bm:([a-z0-9][a-z0-9-]*)"));
static BLOCK_TASK: LazyLock<Regex> = LazyLock::new(|| re(r"^#+ ([ST]\d+[a-z]?)\b"));

const TOO_LONG: usize = 40;

// A task section's own decision label, `T256-D1`, is not the spec's D1, which `IDS` would read in it, the `-` being a word boundary: the
// label is dropped before the ids are read.
static TASK_LABEL: LazyLock<Regex> = LazyLock::new(|| re(r"\b[ST]\d+[a-z]?-D\d+[a-z]?\b"));

// `text` with each cited requirement or decision range written out id by id; a range whose ends are more than 40 apart is left as it is.
fn expand_ranges(text: &str) -> String {
    let text = &TASK_LABEL.replace_all(text, "");
    let first = RANGE.replace_all(text, |c: &Captures<'_>| {
        let (a, b): (usize, usize) = (c[2].parse().unwrap_or(0), c[3].parse().unwrap_or(0));
        if b > a && b - a <= TOO_LONG {
            (a..=b)
                .map(|n| format!("{}-{n:03}", &c[1]))
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            c[0].to_owned()
        }
    });
    DRANGE
        .replace_all(&first, |c: &Captures<'_>| {
            let (a, b): (usize, usize) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
            if b > a && b - a <= TOO_LONG {
                (a..=b)
                    .map(|n| format!("D{n}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                c[0].to_owned()
            }
        })
        .into_owned()
}

// Where a list item's text ends inside `window` (which starts at the item): at the first blank line whose next line is not indented,
// so an item runs on into its own indented lines, a nested list or table among them, and stops before its siblings' text.
fn item_end(window: &str) -> usize {
    let mut from = 0;
    while let Some(p) = window[from..].find("\n\n") {
        let blank = from + p;
        let rest = window[blank..].trim_start_matches('\n');
        if !rest.starts_with([' ', '\t']) {
            return blank;
        }
        from = window.len() - rest.len();
    }
    window.len()
}

// `{id: its text}`, each carried whole: a cut at the first blank line would stop a decision at the colon before its list, and a reviewer
// would judge it without its bullets. Each match runs to the next match or the next heading; one written as a list item (`- **FR-NNN**`,
// `- **D7**`, an indented `  - **FR-005a**`) stops sooner, at a blank line its own indented lines do not follow.
fn paragraphs(text: &str, pattern: &Regex) -> Map<String, Value> {
    // a decision's, a requirement's or a numbered item's id, after its mark or a task's label
    let opens = |line: &str| {
        let own = line.trim_start_matches([' ', '\t', '#', '-', '*']);
        own.starts_with(|c: char| c == 'D' || c.is_ascii_digit())
            || own.starts_with("FR-")
            || own.starts_with("SC-")
            || own.contains("-D")
    };
    let starts: Vec<(usize, String)> = in_lines(text, opens, pattern)
        .map(|(at, c)| (at, c[1].to_owned()))
        .collect();
    let mut out = Map::new();
    for (i, (at, id)) in starts.iter().enumerate() {
        let next = starts.get(i + 1).map_or(text.len(), |(a, _)| *a);
        // The next heading is sought after the match's first line, since a match may itself be a heading (`### D7 - title`).
        let line_end = text[*at..next].find('\n').map_or(next, |p| at + p);
        let mut end = HEADING
            .find(&text[line_end..next])
            .ok()
            .flatten()
            .map_or(next, |h| line_end + h.start());
        if text[*at..]
            .trim_start_matches([' ', '\t'])
            .starts_with("- ")
        {
            end = at + item_end(&text[*at..end]);
        }
        out.entry(id.clone())
            .or_insert_with(|| Value::from(format!("{}\n", text[*at..end].trim_end())));
    }
    out
}

// `{FR or SC id: its text}`: a `- **FR-NNN**` item as `paragraphs` carries it, a `### FR-NNN` heading to the next heading, a `**FR-NNN**`
// paragraph with no list dash to the next requirement of any form or the next heading, as a dashless decision runs, and an indented
// sub-item as a list item. An id the first two forms give keeps their text, since a dashless line restating it is commentary.
fn requirements(spec: &str) -> Map<String, Value> {
    let mut out = paragraphs(spec, &ITEM);
    for c in HEAD_ITEM.captures_iter(spec).map_while(Result::ok) {
        let whole = c.get(0).map_or((0, 0), |g| (g.start(), g.end()));
        let rest = &spec[whole.1..];
        let end = NEXT_TOP
            .find(rest)
            .ok()
            .flatten()
            .map_or(spec.len(), |n| whole.1 + n.start());
        out.entry(c[1].to_owned())
            .or_insert_with(|| Value::from(format!("{}\n", spec[whole.0..end].trim_end())));
    }
    for (id, text) in paragraphs(spec, &ANY_ITEM) {
        out.entry(id).or_insert(text);
    }
    out
}

// `request.md` as (the original request, [(amendment number, its section)]).
fn request_sections(text: &str) -> (&str, Vec<(u32, &str)>) {
    let starts: Vec<(usize, u32)> = AMEND
        .captures_iter(text)
        .map_while(Result::ok)
        .map(|c| (c.get(0).map_or(0, |g| g.start()), c[1].parse().unwrap_or(0)))
        .collect();
    let Some(first) = starts.first() else {
        return (text, Vec::new());
    };
    let parts = starts
        .iter()
        .enumerate()
        .map(|(i, (at, n))| {
            (
                *n,
                &text[*at..starts.get(i + 1).map_or(text.len(), |s| s.0)],
            )
        })
        .collect();
    (&text[..first.0], parts)
}

// `{FR or SC id: the amendment whose spec section holds it}`.
fn spec_amendments(spec: &str) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    for c in SPEC_AMEND.captures_iter(spec).map_while(Result::ok) {
        let start = c.get(0).map_or(0, |g| g.end());
        let rest = &spec[start..];
        let body = NEXT_TWO
            .find(rest)
            .ok()
            .flatten()
            .map_or(rest, |n| &rest[..n.start()]);
        for item in ITEM.captures_iter(body).map_while(Result::ok) {
            out.entry(item[1].to_owned())
                .or_insert(c[1].parse().unwrap_or(0));
        }
    }
    out
}

// [`requirements`] over the files of one spec (`specs_of`). An id in two of them has its longer text: a split `spec.md` keeps a line of its
// own for a requirement whose whole text is in a part (529's FR-011), and that line alone would be judged as the requirement.
fn all_requirements(specs: &[String]) -> Map<String, Value> {
    let size = |v: &Value| v.as_str().map_or(0, str::len);
    let mut out = Map::new();
    for (id, text) in specs.iter().flat_map(|s| requirements(s)) {
        if out.get(&id).is_none_or(|had| size(had) < size(&text)) {
            out.insert(id, text);
        }
    }
    out
}

// The earliest amendment the blocks answer; None when any block answers none (the original plan, judged against the whole request).
fn answered(under: &[(String, String)], specs: &[String]) -> Option<u32> {
    // Each file alone, since an amendment's section ends with its file.
    let mut of = BTreeMap::new();
    for (id, n) in specs.iter().flat_map(|s| spec_amendments(s)) {
        of.entry(id).or_insert(n);
    }
    let mut found = Vec::new();
    for (key, body) in under {
        let named = KEY_AMEND
            .captures(key)
            .ok()
            .flatten()
            .or(BODY_AMEND.captures(body).ok().flatten())
            .map(|c| c[1].parse().unwrap_or(0));
        let joined = TASK_LABEL
            .replace_all(&format!("{key}\n{body}"), "")
            .into_owned();
        let ns: Vec<u32> = named
            .into_iter()
            .chain(
                IDS.captures_iter(&joined)
                    .map_while(Result::ok)
                    .filter_map(|i| of.get(&i[1]).copied()),
            )
            .collect();
        found.push(*ns.iter().min()?);
    }
    found.into_iter().min()
}

// (the request a review of amendment `n` reads, the index of what it leaves out). Every amendment from `n` on is kept.
fn trimmed_request(text: &str, n: Option<u32>) -> (String, String) {
    let (head, parts) = request_sections(text);
    let Some(n) = n.filter(|_| !parts.is_empty()) else {
        return (text.to_owned(), String::new());
    };
    let kept: String = parts
        .iter()
        .filter(|(k, _)| *k >= n)
        .map(|(_, b)| *b)
        .collect();
    let index: String = parts
        .iter()
        .filter(|(k, _)| *k < n)
        .map(|(_, body)| {
            let mut lines = body.lines();
            let first = lines.next().unwrap_or("");
            let next: String = lines
                .find(|l| !l.trim().is_empty())
                .unwrap_or("")
                .trim()
                .chars()
                .take(160)
                .collect();
            format!("{first} - {next}\n")
        })
        .collect();
    (format!("{head}{kept}"), index)
}

fn read(path: &Path) -> String {
    super::once::text(path)
}

// The spec's files' texts, `spec.md` and then each part of its `spec/` folder.
fn specs_of(dir: &Path) -> Vec<String> {
    let files = karo_records::features::archive::spec_parts::files(dir);
    files.iter().map(|f| read(f)).collect()
}

fn plans_of(dir: &Path) -> String {
    read(&dir.join("plan.md")) + &super::once::plan_done(dir)
}

// Each `m:` figure the blocks cite, in full from the feature's `measurements.json`.
fn measured(spec_dir: &Path, bodies: &[&str]) -> String {
    let mut keys: Vec<String> = Vec::new();
    for body in bodies {
        for c in MKEY.captures_iter(body).map_while(Result::ok) {
            if !keys.iter().any(|k| *k == c[1]) {
                keys.push(c[1].to_owned());
            }
        }
    }
    let figures: Value =
        serde_json::from_str(&read(&spec_dir.join("measurements.json"))).unwrap_or(json!({}));
    let found: Vec<String> = keys
        .iter()
        .filter_map(|k| {
            let entry = figures.get(k)?.as_object()?;
            let lines: String = entry
                .iter()
                .map(|(f, v)| {
                    format!(
                        "- **{f}**: {}\n",
                        v.as_str()
                            .map_or_else(|| crate::checks::py_repr(v), str::to_owned)
                    )
                })
                .collect();
            Some(format!("### m:{k}\n\n{lines}"))
        })
        .collect();
    if found.is_empty() {
        String::new()
    } else {
        format!(
            "\n\n## The measurements the blocks cite (`measurements.json`)\n\n{}",
            found.join("\n")
        )
    }
}

fn json_str(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_default()
}

// A Python `json.dumps` of a text: non-ASCII escaped.
fn ascii_json(text: &str) -> String {
    json_str(text)
        .chars()
        .flat_map(|c| {
            if c.is_ascii() {
                vec![c.to_string()]
            } else {
                c.encode_utf16(&mut [0; 2])
                    .iter()
                    .map(|u| format!("\\u{u:04x}"))
                    .collect()
            }
        })
        .collect()
}

// The longest index line, in characters, before it is cut at a word and marked ` [...]`. The index is for grepping, so a cut does no harm
// as long as it is marked. The value is a convention, "about 400", set a little over it so that the longest line it was set for, 418
// characters, stays whole.
const INDEX_CAP: usize = 420;

// Whether the `.` before `after` ends no sentence: its next word starts lowercase. A real sentence starts with a capital, a digit, a
// backtick or a bold mark, so "(e.g. a well)", "... of things" and a plain word's ". then" run on.
fn runs_on(after: &str) -> bool {
    after
        .trim_start()
        .chars()
        .next()
        .is_some_and(char::is_lowercase)
}

// A requirement's index line: its first sentence, ending at a `.` before a space or the end, outside a code span and not before a lowercase
// word (`runs_on`), its hard-wrapped lines joined, since the first line alone would end in mid-sentence; past `INDEX_CAP` it is cut at a
// word and marked ` [...]`.
fn lead(text: &str) -> String {
    let joined = paragraph(text);
    let mut code = false;
    let mut end = joined.len();
    for (i, c) in joined.char_indices() {
        if c == '`' {
            code = !code;
        } else if c == '.'
            && !code
            && joined[i + 1..].chars().next().is_none_or(|n| n == ' ')
            && !runs_on(&joined[i + 1..])
        {
            end = i + 1;
            break;
        }
    }
    let sentence = &joined[..end];
    // A line shorter than its lead paragraph always ends marked, whatever ended it, so that no cut is silent.
    let short = sentence.trim_end().len() < joined.trim_end().len();
    let line = if sentence.chars().count() <= INDEX_CAP {
        sentence.to_owned()
    } else {
        let cut: String = sentence.chars().take(INDEX_CAP).collect();
        let at = cut.rfind(' ').unwrap_or(cut.len());
        return format!("{} [...]", &cut[..at]);
    };
    if short {
        format!("{line} [...]")
    } else {
        line
    }
}

// A requirement's lead paragraph on one line, its wrapped lines joined; a nested list, table or fence under it is the requirement's own
// text, not its index line; a heading requirement is its heading. A wrapped line opening with `#` is prose, since no item's text holds a
// heading line.
fn paragraph(text: &str) -> String {
    let mut lines = text.lines();
    let mut out = lines.next().unwrap_or("").trim_end().to_owned();
    if out.starts_with('#') {
        return out;
    }
    for line in lines {
        let t = line.trim();
        let numbered = t
            .split_once(". ")
            .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if t.is_empty()
            || numbered
            || ["- ", "* ", "+ ", "|", "```"]
                .iter()
                .any(|m| t.starts_with(m))
        {
            break;
        }
        out.push(' ');
        out.push_str(t);
    }
    out
}

// `earlier.md`'s text: each changed block's text when last judged (`earlier`, `(key, text, verdict)`), with that verdict.
fn earlier_md(earlier: &[(String, String, String)]) -> String {
    let before: String = earlier
        .iter()
        .map(|(k, t, v)| {
            format!(
                "<!-- block \"{k}\" verdict {} -->\n{t}\n",
                if v.is_empty() {
                    "no verdict recorded"
                } else {
                    v
                }
            )
        })
        .collect();
    let before = if before.is_empty() {
        "(none - every block here is new)\n".to_owned()
    } else {
        before
    };
    format!("# Each changed block's text when last judged, with that verdict\n\n{before}")
}

// What opens a standalone task's `request.md` in its bundle, since the MANIFEST calls that file the GM's words.
const ALONE: &str = "# A standalone task has no feature and no request of its own\n\nWhat was asked is the task's own file, here: its title and the words before its section. They are the session's filing, and the GM's words only where they quote him.\n\n";

// Write the bundle for the blocks `under` and return its MANIFEST; `earlier` is `{key: (its text when last judged, the verdict it got)}`.
pub(super) fn build(
    spec_dir: &Path,
    out_root: &Path,
    name: &str,
    under: &[(String, String)],
    earlier: &[(String, String, String)],
    how: &str,
) -> Result<PathBuf, String> {
    build_for((spec_dir, out_root), name, under, earlier, (how, None))
}

// [`build`], for a review of the process rule `alone` too.
fn build_for(
    (spec_dir, out_root): (&Path, &Path),
    name: &str,
    under: &[(String, String)],
    earlier: &[(String, String, String)],
    (how, alone): (&str, Option<&Alone>),
) -> Result<PathBuf, String> {
    let rule_alone = alone;
    let feature = spec_dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    // No request, no bundle: a review against the spec alone tests the plan for self-consistency only.
    let alone = karo_records::features::lookup::is_home_dir(spec_dir);
    if !alone && !spec_dir.join("request.md").is_file() {
        return Err(format!("plan bundle: feature {feature}'s request.md is missing - write the GM's words there verbatim (the request and every amendment, as the spec's 'The request' quotes them), commit it, and build again"));
    }
    // A name past 120 characters is cut to 80 and a hash of the whole name added, so that it fits the file system and stays distinct.
    let name = if name.chars().count() > 120 {
        format!(
            "{}-{}",
            name.chars().take(80).collect::<String>(),
            &digest(name.as_bytes())[..12]
        )
    } else {
        name.to_owned()
    };
    let out = out_root.join(format!("plan-{feature}-{name}"));
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::create_dir_all(&out);
    let specs = specs_of(spec_dir);
    let (items, decisions) = (
        all_requirements(&specs),
        paragraphs(&plans_of(spec_dir), &DECISION),
    );
    let owners = owners_of(spec_dir, under, &SECTION_DECISION);
    let (parts, cited) = cited_text(spec_dir, &feature, under, &owners, &items, &decisions);
    let bodies: Vec<&str> = under.iter().map(|(_, b)| b.as_str()).collect();
    let write = |file: &str, text: String| {
        let _ = std::fs::write(out.join(file), text);
    };
    write(
        "spec-cited.md",
        format!(
            "# The requirements and decisions the blocks name, in full\n\n{}{}",
            parts.join("\n"),
            measured(spec_dir, &bodies)
        ),
    );
    let index: String = items
        .iter()
        .filter(|(i, _)| !cited.contains(*i))
        .map(|(_, p)| format!("{}\n", lead(p.as_str().unwrap_or(""))))
        .collect();
    // Every ruling a block cites, its record's ruling, why, what and tooling fix: the reviewer reads nothing in the repository.
    write("rulings.md", rulings::rulings(spec_dir, &bodies));
    // `task-lines.md` is written, and named in the MANIFEST, only where a block is a task's, so a plan-wide block's bundle stays lean.
    let lines = task_lines::task_lines(spec_dir, under);
    // Another feature's request a block or task line cites, whole.
    let mut texts = bodies.clone();
    texts.extend(lines.as_deref());
    let others = other_requests::other_requests(spec_dir, &texts);
    let judged = judged(spec_dir, under);
    let first = |text: &str| {
        if judged.is_empty() {
            (text.to_owned(), String::new())
        } else {
            let (kept, taken) = rule_first::split(text);
            (rule_first::hidden(&kept), taken)
        }
    };
    let lines_named = lines.map_or("", |text| {
        write("task-lines.md", first(&text).0);
        "`task-lines.md` each reviewed task's title, as a line - the session's build of the GM's words, not his words verbatim\n(474 T16); "
    });
    let others_named: String = others
        .into_iter()
        .map(|(n, file)| match file {
            Some((name, text)) => {
                write(&name, text);
                format!("`{name}` feature {n}'s whole request, the GM's words verbatim, which the blocks or a task line cite (477 T414); ")
            }
            None => format!("(feature {n}'s request is cited but no feature {n} holds one); "),
        })
        .collect();
    write(
        "spec-index.md",
        format!("# Every other requirement, its first sentence on one line (past {INDEX_CAP} characters cut at a word and marked [...])\n\n{index}"),
    );
    let ours = ours(&feature, under, &owners);
    let mut whole = super::request::of(spec_dir, &bodies);
    if alone {
        whole.insert_str(0, ALONE);
    }
    let (req, left) = trimmed_request(&whole, answered(&ours, &specs));
    write("request.md", first(&req).0);
    let shown = if left.is_empty() {
        "(none - the whole request is in request.md)\n".to_owned()
    } else {
        left
    };
    write("request-index.md", format!("# The request's sections left out - each earlier amendment, its heading and first line\n\n{shown}"));
    let top = karo_records::features::lookup::place_of(spec_dir).0;
    write(
        "blocks.md",
        under
            .iter()
            .map(|(k, b)| {
                // The key as plan.md holds it, since the reviewer copies it into `make plan-verdict BLOCKS=1`: JSON-escaped, a heading's
                // `"` would read `\"` and the record be refused. The plan hold's reader anchors on the digest's tail.
                let shown = super::questions::shown(&top, &first(b).0);
                format!(
                    "<!-- block \"{k}\" sha256 {} -->\n{shown}\n",
                    block_digest(b)
                )
            })
            .collect(),
    );
    let (before, was): (Vec<_>, Vec<String>) = earlier
        .iter()
        .map(|(k, t, v)| {
            let (kept, taken) = first(t);
            ((k.clone(), kept, v.clone()), taken)
        })
        .unzip();
    write("earlier.md", earlier_md(&before));
    let but = but_named(&bodies, rule_alone.is_some());
    let look = if rule_alone.is_some() {
        String::new()
    } else {
        mended::second_look(spec_dir, &keys_in(under))
    };
    let order = if judged.is_empty() {
        String::new()
    } else if rule_alone.is_none() {
        let ids: Vec<&str> = judged.iter().map(|(t, _)| t.as_str()).collect();
        format!("THE PROCESS RULE OF {} AND ITS EARLIER ATTEMPTS ARE NOT YOURS: `{RULE_CHECK}` judges them, and their answers, called `{LAST}`, are in no file here. Rule on neither, and block for neither.\n\n", ids.join(", "))
    } else {
        let said: String = under.iter().map(|(_, b)| first(b).1).collect();
        let marks = rule_first::marked(&bodies.join("\n"));
        let tree = tree_of(spec_dir);
        let subject = rule_first::bundle::Subject {
            tree: Path::new(&tree),
            tasks: &judged,
            answers: super::questions::shown(&top, &said),
            marks,
            earlier: rule_alone.map_or_else(|| was.concat(), |a| a.before.clone()),
            later: rule_alone.is_some_and(|a| a.later),
            own: rule_first::cut::Own::of_tasks(&number_of(spec_dir), &judged),
        };
        rule_first::bundle::write(&out, &subject)
    };
    // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
    let answers = match super::small::held(&top, "") {
        Some(small) => {
            write("change.diff", small.diff);
            format!("{AIMED}{}", small_asked(small.lines))
        }
        None => format!("{AIMED}{}", if but.is_empty() { "" } else { ANSWERS }),
    };
    let summed = rule_alone.is_none() && bodies.iter().any(|b| should::holds_sum(b));
    let answers = answers + if summed { should::JUDGED } else { "" };
    let figures =
        super::lint::lines_elsewhere(&super::once::read(spec_dir).unwrap_or_default(), &bodies);
    let manifest = out.join("MANIFEST.md");
    let _ = std::fs::write(&manifest, format!("# Plan review bundle - {feature}, {name}\n\nA MODE 4 plan review of the blocks in `blocks.md` and nothing else of the plan (feature 375 amendment 11). Read the files beside\nthis MANIFEST and nothing in the repository{but}: `request.md` is the GM's words verbatim - the original request and every amendment\nfrom the one these blocks answer on, the earlier ones indexed in `request-index.md`; `spec-cited.md` holds every requirement,\ndecision and `m:` measurement the blocks name, in full; `rulings.md` the round arbiter's ruling, why, what and tooling fix, verbatim, for every `ask:`\nruling the blocks cite; {lines_named}{others_named}`spec-index.md` every other requirement's first sentence on one line, a long one cut and marked `[...]` - grep it for one the blocks\nshould have named; `earlier.md` what a changed block said when last judged, and the verdict it got.\n\n{look}{order}{answers}{figures}Built from the tree `{tree}`: record the verdict there, by the command below (451 T257).\n\nFind each decision in the blocks, class it `within` or `narrowing`, and rule on each narrowing (LEGITIMATE / NOT LEGITIMATE).\n{refused}\n\n{how}\n", tree = tree_of(spec_dir), refused = mended::ASKED));
    Ok(manifest)
}

// What a bundle's MANIFEST asks of the reviewer of every block, whether or not its task was filed with the aim's questions.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aim_asked_first
const AIMED: &str = "Before its decisions, rule on each task's aim, by these three names. `Aim 1`: work begun by a complaint of degree (too slow, too many, too\nchatty), the GM's own included, shows by a figure that the complaint is right. `Aim 2`: the thing it counts, speeds up or softens is\nitself right, or its largest cause is what the task mends. `Aim 3`: the change takes the cause away and does not hide the fault - a\nmessage silenced or put off, a limit raised, a retry, a check that goes on unanswered, a wait added, load lowered. An aim that hides a\nfault in place of mending it is `narrowing` and NOT LEGITIMATE: the task is turned to the cause. One that does not arise is LEGITIMATE.\n\n";

// What a bundle's MANIFEST asks of the reviewer where a block holds a question list.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.reviewer_judges
const ANSWERS: &str = "The blocks answer question lists: judge each answer as a decision, against what its question asks and says it is settled by. Open, in the\ntree below and nowhere else, what ONE OR TWO of the answers name - those that matter most - and check that it says what the answer\nclaims. An answer that does not answer, or that what it names does not bear out, is `narrowing` and NOT LEGITIMATE, its id the list and the number\n(`Hook 3`). `not settled` with what is missing is an answer: rule whether the work can go on without it. A place marked for after the\nwork is not yet due; a trial note or a list's cost, in a task filed before 2026-12-29, is asked no more. Start no agent for an answer.\n\n";

// What a bundle's MANIFEST asks of the reviewer in place of [`ANSWERS`], after [`AIMED`], where the tree's work is a small change of `lines`
// code lines.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
fn small_asked(lines: usize) -> String {
    format!("A SMALL CHANGE, {lines} code line(s): `change.diff` is the whole of it, tests and documents with it. Its section owes only what changed and\nwhy: no answers to question lists, no labels on figures, no approach checklist, so block for none of these. Rule on the three aims yourself,\nfrom the task's line, the section and the diff, and on whether the diff does what the line asks and the section says.\n\n")
}

// What a reviewer may read in the repository beside the bundle of `bodies`: what the answers of a question list name, and, where it judges
// the process `rule`, the decisions' cards and histories. "" where it is neither.
fn but_named(bodies: &[&str], rule: bool) -> &'static str {
    let answers = bodies.iter().any(|b| super::questions::held(b));
    match (answers, !rule) {
        (true, true) => " but what an answer names",
        (true, false) => {
            " but what an answer names and the process rules' histories, as its MANIFEST says"
        }
        (false, false) => " but the process rules' histories, as its MANIFEST says",
        (false, true) => "",
    }
}

// How the block of `make decide`'s bundle is named, its task after it.
const SECTION_OF: &str = "the section of ";

// The keys of the blocks `under` holds, those of a whole section each by its own.
fn keys_in(under: &[(String, String)]) -> Vec<(String, Option<String>)> {
    let of = |(key, body): &(String, String)| match key.strip_prefix(SECTION_OF) {
        None => vec![(key.clone(), None)],
        Some(task) => {
            let own = blocks(body)
                .into_iter()
                .filter(|(_, b, _)| !b.trim().is_empty());
            own.map(|(k, ..)| (k, Some(task.to_owned()))).collect()
        }
    };
    under.iter().flat_map(of).collect()
}

// The tasks of the blocks `under` whose process rule is judged, each with its line.
fn judged(spec_dir: &Path, under: &[(String, String)]) -> Vec<(String, String)> {
    let boxes = super::once::text(&spec_dir.join("tasks.md"));
    let headings = under
        .iter()
        .flat_map(|(k, b)| [k.strip_prefix(SECTION_OF), b.lines().next()])
        .flatten();
    rule_first::tasks(&boxes, headings)
}

// The tree a bundle is built from: the spec directory's, absolute, where the reviewed text is and where its verdict records.
pub(super) fn tree_of(spec_dir: &Path) -> String {
    let root = karo_records::features::lookup::place_of(spec_dir).0;
    std::path::absolute(root)
        .unwrap_or_default()
        .display()
        .to_string()
}

fn review_of(spec_dir: &Path) -> std::rc::Rc<Value> {
    super::once::record(spec_dir)
}

fn number_of(spec_dir: &Path) -> String {
    spec_dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .split('-')
        .next()
        .unwrap_or("")
        .to_owned()
}

// `make decide`'s dispatch on the bundle of one task's section, or, with `second`, the one that Opus reads beside it.
pub(super) fn task_prompt(
    spec_dir: &Path,
    out_root: &Path,
    task: &str,
    second: bool,
) -> Result<String, String> {
    prompt_of(spec_dir, out_root, task, (None, second))
}

// [`task_prompt`], or, with `alone`, the dispatch that judges the process rule of a task that owes no plan review, and nothing else: what
// its MANIFEST says in place of how a plan review is recorded.
pub(super) fn prompt_of(
    spec_dir: &Path,
    out_root: &Path,
    task: &str,
    (alone, second): (Option<&Alone>, bool),
) -> Result<String, String> {
    let plan = spec_dir.join("plan.md");
    let own = || super::once::sections(spec_dir).get(task).cloned();
    let section = if alone.is_some() {
        rule_first::alone::answered_in(spec_dir, task)
    } else {
        own().unwrap_or_default()
    };
    let review = review_of(spec_dir);
    let entry = review
        .get("tasks")
        .and_then(|t| t.get(task))
        .cloned()
        .unwrap_or(json!({}));
    let was = text_of(&entry, "section_sha256")
        .filter(|s| !s.is_empty())
        .and_then(|s| History::new(&plan, "HEAD").section(task, s));
    let n = number_of(spec_dir);
    let how = format!("Record it: the JSON is `{{\"section_sha256\": \"{}\", \"decisions\": [...]}}`, written under /tmp, then `make -C {} plan-verdict F={n} TASK={task}{} FILE=<it> AS={PLAN_REVIEW}`.", digest(section.as_bytes()), tree_of(spec_dir), if second { " READ=2" } else { "" });
    let how = alone.map_or(how, |a| a.how.clone());
    let earlier: Vec<(String, String, String)> = was
        .into_iter()
        .map(|t| {
            (
                task.to_owned(),
                t,
                text_of(&entry, "verdict").unwrap_or("").to_owned(),
            )
        })
        .collect();
    // The tree is hashed into the name: a task can be started in a pool tree and the clone both, and a second `make decide` would otherwise
    // rewrite the first's bundle under the first's reviewer. The shape, `plan-<feature>-<task>-<8 hex>`, is the one the plan hold matches.
    // The rule's bundles, and a second read's, are hashed apart from the plan review's, which is built beside them.
    let keyed =
        tree_of(spec_dir) + alone.map_or(if second { "second-plan" } else { "" }, |a| a.apart);
    let name = format!("{task}-{}", &digest(keyed.as_bytes())[..8]);
    let under = [(format!("{SECTION_OF}{task}"), section.clone())];
    let manifest = build_for((spec_dir, out_root), &name, &under, &earlier, (&how, alone))?;
    let review = super::second::told(&review, task);
    rounds::name_rounds(&manifest, &review, &[task.to_owned()]);
    let feature = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let what = if alone.is_some() {
        format!("{ALONE_ASKED}, 529 FR-010")
    } else {
        "(a decision preflight, feature 375 FR-003a".to_owned()
    };
    Ok(format!("MODE 4: PLAN REVIEW of one task's section - feature {feature}, task {task} {what}), on its bundle: read {} and the files beside it, and nothing in the repository{}.", manifest.display(), but_named(&[&section], alone.is_some())))
}

// `make plan-delta`'s dispatch on the bundle of the plan's changed blocks.
pub(super) fn delta_prompt(
    spec_dir: &Path,
    out_root: &Path,
    keys: &[String],
) -> Result<String, String> {
    let plan = spec_dir.join("plan.md");
    let text = read(&plan);
    let under: Vec<(String, String)> = blocks(&text)
        .into_iter()
        .filter(|(k, ..)| keys.contains(k))
        .map(|(k, b, _)| (k, b))
        .collect();
    let have = reviewed_blocks(&review_of(spec_dir));
    let history = History::new(&plan, "HEAD");
    let removed: Vec<&str> = keys
        .iter()
        .filter_map(|k| k.strip_prefix(REMOVED))
        .collect();
    let text_at = |k: &str| -> String {
        let entry = &have[k];
        text_of(entry, "text")
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .or_else(|| history.block(k, text_of(entry, "sha256").unwrap_or("None")))
            .unwrap_or_default()
    };
    let verdict_at = |k: &str| text_of(&have[k], "verdict").unwrap_or("").to_owned();
    let mut earlier: Vec<(String, String, String)> = Vec::new();
    for (k, _) in under.iter().filter(|(k, _)| have.contains_key(k)) {
        earlier.push((k.clone(), text_at(k), verdict_at(k)));
    }
    for k in removed.iter().filter(|k| have.contains_key(**k)) {
        earlier.push((format!("{REMOVED}{k}"), text_at(k), verdict_at(k)));
    }
    let n = number_of(spec_dir);
    let mut shas: Vec<String> = under
        .iter()
        .map(|(k, b)| format!("{}: \"{}\"", ascii_json(k), block_digest(b)))
        .collect();
    shas.extend(
        removed
            .iter()
            .map(|k| format!("{}: \"removed\"", ascii_json(&format!("{REMOVED}{k}")))),
    );
    let shas = format!("{{{}}}", shas.join(", "));
    let how = format!("Record it: the JSON is `{{\"blocks\": {shas}, \"decisions\": [...]}}`, written under /tmp, then `make -C {} plan-verdict F={n} BLOCKS=1 FILE=<it> AS=spec-fidelity`.", tree_of(spec_dir));
    let tasks: BTreeSet<String> = under
        .iter()
        .filter_map(|(k, _)| {
            BLOCK_TASK
                .captures(k)
                .ok()
                .flatten()
                .map(|c| c[1].to_owned())
        })
        .collect();
    let listed: Vec<String> = tasks.iter().cloned().collect();
    let label = if tasks.is_empty() {
        "plan".to_owned()
    } else {
        tasks.into_iter().collect::<Vec<_>>().join("-")
    };
    // The tree is hashed with the blocks: every worktree writes under one bundles root, and two trees whose plans agree owe the same blocks
    // at the same digests, so the second `make plan-delta` would otherwise rewrite the first's bundle, its tree line and recording command
    // the other tree's, under the first's reviewer. The name keeps its shape (`blocks-<tasks>-<8 hex>`) for the readers that match it: the
    // plan hold, the plan-round cap, the ledger's subject.
    let keyed = format!("{shas}\n{}", tree_of(spec_dir));
    let name = format!("blocks-{label}-{}", &digest(keyed.as_bytes())[..8]);
    let kept: Vec<(String, String, String)> = earlier
        .into_iter()
        .filter(|(_, t, _)| !t.is_empty())
        .collect();
    let manifest = build(spec_dir, out_root, &name, &under, &kept, &how)?;
    rounds::name_rounds(&manifest, &review_of(spec_dir), &listed);
    let feature = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let bodies: Vec<&str> = under.iter().map(|(_, b)| b.as_str()).collect();
    let but = but_named(&bodies, false);
    Ok(format!("MODE 4: PLAN REVIEW of {} changed block(s) of feature {feature}'s plan (feature 375 FR-043), on their bundle: read {} and the files beside it, and nothing in the repository{}.", under.len() + removed.len(), manifest.display(), but))
}

mod cited;
mod other_requests;
mod rounds;
pub(super) mod rule_history;
pub use rounds::rounds_of;
mod rulings;
mod section;
mod task_lines;

#[cfg(test)]
use cited::ids_in;
use cited::{cited_text, named, SECTION_DECISION};
use section::{ours, owners_of};

#[cfg(test)]
mod tests;
