// PROCESS: LANDING_TAKES_FINISHED_WORK.active_task_holds
// PROCESS: LANDING_TAKES_FINISHED_WORK.landing_own_tasks
// PROCESS: LANDING_TAKES_FINISHED_WORK.ready_beside
//
// A feature's state, what it affects and what holds its landing.
//
// THE STATE RULE. A feature is CLOSED when its spec's `**Status**:` value begins with one of [`CLOSING`], when its tasks
// (`tasks.md` and the ticked ones archived in `tasks-done.md`, [`tasks`]) hold at least one task and no open one, or when the
// only box still open is the GM's review, no row waits for that review ([`only_gm_open`]) and the feature's close check passes
// ([`ask_close_check`]). Otherwise it is open: FILED (no tasks yet), PLANNED (tasks, none ticked), IN PROGRESS (some ticked),
// or done with only the GM's box open and rows for him to review. A task is a box at column 0, the form `make tick` writes and `l7r-gate plan`
// counts; an indented box is part of its task. `Implemented` closes nothing, since features say it while they hold open tasks.
// A form of checkbox this does not read leaves the feature open: a parsing miss shows as open work, never as finished work.
//
// WHAT IT AFFECTS, AND THE STAGE FROM THAT. Every open feature names what it affects in an `**Affects**:` line, by tags from
// `.tooling/affects.json`, and it is owed at the earliest stage among its tags: what towns and cities both need is owed at the
// towns stage. An `**Owed at**:` line naming a stage overrides that.
//
// WHAT HOLDS A LANDING. Only the tasks being worked do: a task nobody has started holds nothing, nor does the GM-review box. A
// started task of the pushing tree (`make task-start`'s mark, [`marks`]) holds the landing, and another tree's only where the
// push's delta carries its edits ([`touch`]), while the task is open and the landing does not tick it. The landing's ticks
// (`L7R_LAND_TICKS`) are those of the feature `SPECIFY_FEATURE` names: another feature's task of the same id still holds.
//
// Nor does a started task hold a landing that ruled its own tasks ready. With several builders at work the mark names whichever
// task started last, so a finished task would otherwise be refused for one started after it. `make land` rules on each of its
// tasks (started, its plan section CLEAR, its delta's files its own: `rust/gate/crates/land_run/src/ready.rs`) and names those
// it ruled ready in `L7R_LAND_READY`. It is read here because the push and the CI merge ask this hold again. A ruling speaks
// for the features it names alone, so another feature's hold stands.
//
// WHY HERE, IN THE GUARD. `feature_approval_hooks` and the builders' queue read the same status line and boxes, and the guard
// cannot build on the gate's crates; the gate's CI merge (`ci::features`), its reviews and `l7r-gate open-features` build on
// this one copy.
//
// A file is read as Python's `read_text(errors="replace")` reads it (invalid UTF-8 replaced, `\r\n` and `\r` read as `\n`), and
// lines, blanks and `\s` are Python's (`py_text`). A file that cannot be read is an `Err` carrying the reason, which the
// command prints.

use std::path::{Component, Path, PathBuf};
use std::sync::{LazyLock, OnceLock};

use fancy_regex::Regex;
use serde_json::Value;

use l7r_text::py_text::{split, strip, SPACE_CLASS};

pub mod archive;
pub mod lookup;
pub mod marks;
pub mod moved;
pub mod numbered;
pub mod open_work;
pub mod recent;
pub mod refusal;
pub mod review_record;
pub mod rulings;
pub mod shelf;
pub mod spec_dir;
pub mod stood;
pub mod task_diff;
pub mod task_file;
pub mod task_turned;
pub mod task_view;
pub mod tasks;
pub mod testkit;
pub mod touch;
pub mod waits;
pub mod work_type;

// What a `**Status**:` value begins with when a feature is closed without every task ticked.
pub const CLOSING: [&str; 3] = ["done", "superseded by", "withdrawn"];
// The open states, in the report's order.
pub const STATES: [&str; 4] = [
    "filed",
    "planned",
    "in progress",
    "done - GM review pending",
];
// When an open feature is owed, in the order the work reaches it.
pub const STAGES: [&str; 5] = ["now", "village", "town", "provincial city", "capital"];
// The tag vocabulary, by its name in the tooling home (`l7r_os::tooling_home`).
pub const AFFECTS: &str = "affects.json";

fn re(pattern: &str) -> Regex {
    // Python's `\s` and `\S` (the separator characters `\x1c`-`\x1f` included), spelled out for the regex crate
    let pattern = pattern
        .replace(r"\s", &format!("[{SPACE_CLASS}]"))
        .replace(r"\S", &format!("[^{SPACE_CLASS}]"));
    l7r_text::regex::build(&pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A task box at column 0.
pub static BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[( |x|X)\] "));
// The status line, in either bold form.
pub static STATUS: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\*\*Status\*\*:?\s*(.+)$|^\*\*Status:\*\*\s*(.+)$"));
static OWED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\*\*Owed at\*\*:?\s*(.+)$|^\*\*Owed at:\*\*\s*(.+)$"));
static AFFECTS_LINE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\*\*Affects\*\*:?\s*(.+)$|^\*\*Affects:\*\*\s*(.+)$"));
static TITLE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^#\s+(?:Feature(?: Specification)?\s*(?:\d+)?\s*[:-]\s*)?(.+)$"));
static TASK_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^(\s*)- \[([ xX])\] (\S+)"));
static OPEN_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*- \[ \] (.*)$"));

// One feature directory's state, tags and stage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Feature {
    pub name: String,
    pub title: String,
    pub state: String,
    pub ticked: usize,
    pub total: usize,
    pub no_spec: bool,
    pub why: String,
    pub owed: String,
    pub affects: Vec<String>,
    pub unknown: Vec<String>,
}

// The tags and the stage of each, the aliases, and each later stage's placeholder feature, in the file's order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vocabulary {
    // Each tag and its stage (`None` where the file's stage is not a string, which names no stage).
    pub stage: Vec<(String, Option<String>)>,
    pub aliases: Vec<(String, Vec<String>)>,
    pub placeholders: Vec<(String, Value)>,
}

impl Vocabulary {
    // The tag's entry: its name and its stage, where the vocabulary knows it.
    fn entry(&self, tag: &str) -> Option<&(String, Option<String>)> {
        self.stage.iter().find(|(t, _)| t == tag)
    }

    // The placeholder feature of a stage, where the file names one.
    #[must_use]
    pub fn placeholder(&self, stage: &str) -> Option<&Value> {
        self.placeholders
            .iter()
            .find(|(s, _)| s == stage)
            .map(|(_, v)| v)
    }
}

// `Path(text)` as Python reads it: `.` parts and repeated or trailing slashes dropped, the empty path `.`.
#[must_use]
pub fn py_path(text: &str) -> PathBuf {
    let path = Path::new(text);
    let kept: PathBuf = path
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .collect();
    if kept.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        kept
    }
}

// `path.parent` as Python reads it: `.` above a relative name, `/` above the root.
#[must_use]
pub fn py_parent(path: &Path) -> PathBuf {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        Some(_) => PathBuf::from("."),
        None => path.to_path_buf(),
    }
}

// `path.name`: "" for `.` and `/`.
#[must_use]
pub fn py_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// `str.splitlines()` (Python's line boundaries, the separators `\x0b`, `\x0c`, `\x1c`-`\x1e`, `\x85`, U+2028 and U+2029 among them).
#[must_use]
pub fn splitlines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(|c: char| {
        matches!(
            c,
            '\n' | '\r' | '\x0b' | '\x0c' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    }) {
        out.push(&rest[..at]);
        let skip = if rest[at..].starts_with("\r\n") {
            2
        } else {
            rest[at..].chars().next().map_or(1, char::len_utf8)
        };
        rest = &rest[at + skip..];
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

// A file as `read_text(errors="replace")` reads it: invalid UTF-8 replaced, every `\r\n` and `\r` a `\n`.
//
// # Errors
// What the read raised (a missing file, a directory, no permission).
pub fn read_text(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes)
        .replace("\r\n", "\n")
        .replace('\r', "\n"))
}

// The file's text where it is a file, else "".
fn text_if_file(path: &Path) -> Result<String, String> {
    if path.is_file() {
        read_text(path)
    } else {
        Ok(String::new())
    }
}

// The first capture of a two-form line pattern (`group(1) or group(2)`), or None when the text has no such line.
fn line_value(pattern: &Regex, text: &str) -> Option<String> {
    let caps = pattern.captures(text).ok().flatten()?;
    let got = caps
        .get(1)
        .filter(|m| !m.as_str().is_empty())
        .or_else(|| caps.get(2));
    Some(got.map_or_else(String::new, |m| m.as_str().to_owned()))
}

// The tags and the stage of each, the aliases and the placeholders, from `.tooling/affects.json`; none when the file is absent.
//
// # Errors
// The file unreadable or not JSON, or a tag with no `stage`.
pub fn vocabulary(root: &Path) -> Result<Vocabulary, String> {
    let path = l7r_os::tooling_home::path(root, AFFECTS);
    if !path.is_file() {
        return Ok(Vocabulary::default());
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8(bytes).map_err(|e| format!("UnicodeDecodeError: {e}"))?;
    let data: Value =
        serde_json::from_str(&text).map_err(|e| format!("json.decoder.JSONDecodeError: {e}"))?;
    let Value::Object(data) = data else {
        return Err("AttributeError: the vocabulary is not an object".to_owned());
    };
    let mut vocab = Vocabulary::default();
    for (tag, entry) in object(data.get("tags")) {
        let stage = entry
            .get("stage")
            .ok_or_else(|| format!("KeyError: 'stage' (the tag {tag})"))?;
        vocab
            .stage
            .push((tag.clone(), stage.as_str().map(str::to_owned)));
    }
    for (alias, tags) in object(data.get("aliases")) {
        let tags = match tags {
            Value::Array(items) => items
                .iter()
                .map(|t| t.as_str().map_or_else(|| t.to_string(), str::to_owned))
                .collect(),
            Value::String(s) => s.chars().map(String::from).collect(),
            _ => return Err(format!("TypeError: the alias {alias} names no tags")),
        };
        vocab.aliases.push((alias.clone(), tags));
    }
    vocab.placeholders = object(data.get("placeholders"))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    Ok(vocab)
}

fn object(value: Option<&Value>) -> impl Iterator<Item = (&String, &Value)> {
    value.and_then(Value::as_object).into_iter().flatten()
}

// The known tags an `**Affects**:` line names (aliases expanded, in order, once each) and the unknown ones.
#[must_use]
pub fn affects(text: &str, vocab: &Vocabulary) -> (Vec<String>, Vec<String>) {
    let line = line_value(&AFFECTS_LINE, text).unwrap_or_default();
    let (mut known, mut unknown) = (Vec::new(), Vec::new());
    for word in line.split(',').map(|w| strip(w).to_lowercase()) {
        if word.is_empty() {
            continue;
        }
        let expanded = vocab
            .aliases
            .iter()
            .find(|(a, _)| *a == word)
            .map_or_else(|| vec![word.clone()], |(_, ts)| ts.clone());
        for tag in expanded {
            let into = if vocab.entry(&tag).is_some() {
                &mut known
            } else {
                &mut unknown
            };
            if !into.contains(&tag) {
                into.push(tag);
            }
        }
    }
    (known, unknown)
}

// The earliest stage among the tags, "" for none.
#[must_use]
pub fn derived_stage(tags: &[String], vocab: &Vocabulary) -> String {
    tags.iter()
        .filter_map(|t| vocab.entry(t).and_then(|(_, s)| s.as_deref()))
        .filter_map(|s| STAGES.iter().position(|st| *st == s))
        .min()
        .map_or_else(String::new, |i| STAGES[i].to_owned())
}

// The stage an overriding `**Owed at**:` line names, or "" when there is none or it names no stage (a reason may follow).
#[must_use]
pub fn owed_at(text: &str) -> String {
    let value = line_value(&OWED, text).map_or_else(String::new, |v| strip(&v).to_lowercase());
    STAGES
        .iter()
        .find(|st| {
            value == **st
                || [" ", " -", ","]
                    .iter()
                    .any(|tail| value.starts_with(&format!("{st}{tail}")))
        })
        .map_or_else(String::new, |st| (*st).to_owned())
}

// The status line's value, stripped, or "" where the spec has none.
fn status_of(text: &str) -> String {
    line_value(&STATUS, text).map_or_else(String::new, |s| strip(&s).to_owned())
}

// Does a status value open with one of [`CLOSING`]?
#[must_use]
pub fn closes(status: &str) -> bool {
    let lower = status.to_lowercase();
    CLOSING.iter().any(|w| lower.starts_with(w))
}

// Is `line` the box of a task closed by `make task-withdraw`: ticked, and carrying ` Withdrawn YYYY-MM-DD: ` as that command
// appends it to the task's line? This is the one rule of that form: its writer's test holds its line to it, and a reader that
// must tell a withdrawn task from a landed one asks here (the plan gate's scope does, since a withdrawn task decided nothing
// and owes no plan review). The word alone, or with no date, is no withdrawal, because a task's own title may say it.
#[must_use]
pub fn withdrawn_box(line: &str) -> bool {
    let boxed = line.trim_start();
    let day = |(i, b): (usize, &u8)| {
        (i == 4 || i == 7) == (*b == b'-') && (*b == b'-' || b.is_ascii_digit())
    };
    let dated = |rest: &[u8]| {
        rest.len() > 11 && rest[..10].iter().enumerate().all(day) && &rest[10..12] == b": "
    };
    let ticked = boxed.starts_with("- [x] ") || boxed.starts_with("- [X] ");
    let words = boxed.match_indices(" Withdrawn ");
    ticked
        && words
            .into_iter()
            .any(|(at, word)| dated(&boxed.as_bytes()[at + word.len()..]))
}

// The number before a directory name's first `-`.
fn number_of(name: &str) -> &str {
    name.split('-').next().unwrap_or_default()
}

// One feature directory's state, tags and stage, from its own files; `vocab` is the tree's.
//
// # Errors
// A file that cannot be read.
pub fn feature(d: &Path, vocab: &Vocabulary) -> Result<Feature, String> {
    let spec = d.join("spec.md");
    let text = text_if_file(&spec)?;
    let name = py_name(d);
    let title = TITLE
        .captures(&text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map_or_else(
            || {
                name.split_once('-')
                    .map_or(name.as_str(), |(_, t)| t)
                    .to_owned()
            },
            |m| strip(m.as_str()).to_owned(),
        );
    let (state, why, ticked, total) = state_parts(d, &text)?;
    let (known, unknown) = affects(&text, vocab);
    let mut owed = owed_at(&text);
    if owed.is_empty() {
        owed = derived_stage(&known, vocab);
    }
    Ok(Feature {
        name,
        title,
        state,
        ticked,
        total,
        no_spec: !spec.is_file(),
        why,
        owed,
        affects: known,
        unknown,
    })
}

// The GM-review box open at column 0 (`- [ ] GM review (make gm-reviewed F=<n>) [lands-open]`, or its bare older form).
static GM_BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[ \] GM review\b"));

// Is the GM-review box open in `tasks`? Where it is the one open box and `gm-review.jsonl` holds no unreviewed row, nothing is
// left for the GM, and without this the feature would stand in progress for good. The state rule and the feature-approval
// guard's reading at a revision both ask it.
#[must_use]
pub fn gm_box_open(tasks: &str) -> bool {
    GM_BOX.is_match(tasks).unwrap_or(false)
}

// Is every box still open in `tasks` a GM-review box, and at least one? A feature may hold his box twice. The state rule, the
// feature-approval guard, the tick and `make gm-reviewed` all ask it: with no row waiting on him, such a feature has nothing left to do.
// PROCESS: GM_REVIEW_AFTER_LANDING.box_follows_rows
#[must_use]
pub fn only_gm_open(tasks: &str) -> bool {
    let mut open = splitlines(tasks)
        .into_iter()
        .filter(|l| l.starts_with("- [ ] "))
        .peekable();
    open.peek().is_some() && open.all(gm_box_open)
}

// `tasks` with each open GM-review box ticked.
#[must_use]
pub fn gm_boxes_ticked(tasks: &str) -> String {
    GM_BOX.replace_all(tasks, "- [x] GM review").into_owned()
}

// Is the GM-review box, open or ticked, the one kind of box in `tasks`? It is no task: `make gm-question` and its like write it into a feature
// that has none yet, which stays filed with it - not done while it is open, nor closed once it is ticked. The state rule and the
// feature-approval guard's reading at a revision both ask it.
// PROCESS: GM_REVIEW_AFTER_LANDING.pending_state
#[must_use]
pub fn gm_box_alone(tasks: &str) -> bool {
    let mut boxes = splitlines(tasks)
        .into_iter()
        .filter(|l| BOX.is_match(l).unwrap_or(false))
        .peekable();
    boxes.peek().is_some() && boxes.all(|l| gm_box_open(&format!("- [ ] {}", &l["- [ ] ".len()..])))
}

// What a feature directory owes its close check: `l7r-gate close-check`'s reasons for it (none: it may close), or what the
// check raised. The check (`reviews::closing` with the claims crate's implementation check) lives in the gate's crates, above
// this one, so the gate hands it in once a process ([`ask_close_check`]). In a process that was handed none, such as the
// guard's, the state rule takes the feature as owing nothing.
pub type CloseOwed = fn(&Path) -> Result<Vec<String>, String>;

// The close check handed in by the gate's entry, asked by the state rule where the GM-review box is the one open.
static CLOSE_OWED: OnceLock<CloseOwed> = OnceLock::new();

// Hand the state rule its close check. The first one handed in holds for the process, so a later one is ignored.
pub fn ask_close_check(owed: CloseOwed) {
    let _ = CLOSE_OWED.set(owed);
}

// The close check this process was handed, if any. The feature-approval guard's reading at a revision asks it, and asks the
// gate's launcher in a process that was handed none.
#[must_use]
pub fn close_check() -> Option<CloseOwed> {
    CLOSE_OWED.get().copied()
}

// What `d` owes its close check, said as the state's why (`owes 3 implementation-check entries (...)`), or `None` where it passes or
// no check was handed in. A check that raises closes nothing: its last line is the why.
fn owes(d: &Path) -> Option<String> {
    let asked = format!("(l7r-gate close-check {})", lookup::place_of(d).1);
    let reasons = match CLOSE_OWED.get().map_or(Ok(Vec::new()), |f| f(d)) {
        Ok(r) if r.is_empty() => return None,
        Ok(r) => r,
        Err(why) => {
            let last = why.rsplit('\n').next().unwrap_or_default();
            return Some(format!("its close check raised: {last} {asked}"));
        }
    };
    let entries = reasons
        .iter()
        .filter(|r| r.contains(" owes its implementation check (feature 378): "))
        .count();
    let other = reasons.len() - entries;
    let plural =
        |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let parts: Vec<String> = [
        (
            entries,
            plural(
                entries,
                "implementation-check entry",
                "implementation-check entries",
            ),
        ),
        (
            other,
            plural(
                other,
                "other close-check reason",
                "other close-check reasons",
            ),
        ),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(_, said)| said)
    .collect();
    Some(format!("owes {} {asked}", parts.join(", ")))
}

// The boxes of a feature's tasks: how many are ticked, and how many there are; none where the GM's box stands alone ([`gm_box_alone`]).
fn ticks(tasks: &str) -> (usize, usize) {
    if gm_box_alone(tasks) {
        return (0, 0);
    }
    let boxes: Vec<bool> = BOX
        .captures_iter(tasks)
        .map_while(Result::ok)
        .map(|c| &c[1] != " ")
        .collect();
    (boxes.iter().filter(|b| **b).count(), boxes.len())
}

// Whether a feature's texts alone close it - its Status, or every task ticked: the state rule's reading of a revision.
fn closed_by_texts(spec: &str, tasks: &str) -> bool {
    let (ticked, total) = ticks(tasks);
    closed_text(spec) || (total > 0 && ticked == total)
}

// The state rule over the spec's text and the directory's tasks: (state, why, ticked, total).
fn state_parts(d: &Path, spec: &str) -> Result<(String, String, usize, usize), String> {
    // the ticked tasks archived in tasks-done.md count too: a feature whose every task moved there is closed, not filed
    let tasks = tasks::all_text(d)?;
    let (ticked, total) = ticks(&tasks);
    let status = status_of(spec);
    let (state, why) = if closes(&status) {
        ("closed", status)
    } else if total > 0 && ticked == total {
        ("closed", "every task ticked".to_owned())
    } else if total > 0 && only_gm_open(&tasks) && gm_rows(d)? == 0 {
        // PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks
        // landed, the GM's box the one open and no row left to review (none filed, or every one reviewed): closed only
        // where its close check passes too, since a push that touches a closed feature is refused while the feature
        // owes the check anything
        match owes(d) {
            None => (
                "closed",
                "every task ticked; no GM row to review".to_owned(),
            ),
            Some(why) => ("in progress", why),
        }
    } else if total > 0 && only_gm_open(&tasks) && holding(d)?.is_empty() && gm_rows(d)? > 0 {
        // PROCESS: GM_REVIEW_AFTER_LANDING.pending_state
        // landed, the GM's box the one open and rows left to review; a work task as the one open box is work in progress
        (
            "done - GM review pending",
            format!("make gm-reviewed F={}", number_of(&py_name(d))),
        )
    } else if total == 0 {
        ("filed", String::new())
    } else if ticked == 0 {
        ("planned", String::new())
    } else {
        ("in progress", String::new())
    };
    Ok((state.to_owned(), why, ticked, total))
}

// One feature directory's state alone, for a caller that needs nothing else. The vocabulary of the tree `d` stands in is read
// first, so that a broken `.tooling/affects.json` is an error here as it is in [`features`]; an absent one reads as none.
//
// # Errors
// The vocabulary above `d`, or a file of `d`, that cannot be read.
pub fn state(d: &Path) -> Result<String, String> {
    vocabulary(&lookup::place_of(d).0)?;
    state_given_vocabulary(d)
}

// [`state`] for a caller that has read the vocabulary already: no vocabulary is read.
//
// # Errors
// A file of `d` that cannot be read.
pub fn state_given_vocabulary(d: &Path) -> Result<String, String> {
    let text = text_if_file(&d.join("spec.md"))?;
    Ok(state_parts(d, &text)?.0)
}

// Does the spec's `**Status**:` line open with one of [`CLOSING`]? Only the line - no task is read.
//
// # Errors
// A spec that cannot be read.
pub fn closed_by_status(d: &Path) -> Result<bool, String> {
    let spec = d.join("spec.md");
    if !spec.is_file() {
        return Ok(false);
    }
    Ok(closes(&status_of(&read_text(&spec)?)))
}

// The cap on a feature's tasks: `make task-add` refuses the filing that would be a feature's TASK_CAP-th, counting every id the
// feature holds, open, done or withdrawn, so that features stay small. A feature already past it keeps its tasks and takes no
// more. `make task-move` and the feature-approval guard read it too; it is set here alone.
// PROCESS: FEATURE_TASK_CAP.task_cap
pub const TASK_CAP: usize = 100;

// The most tasks `make task-move` fills a successor to, its own tasks among them, counted as [`TASK_CAP`] counts: a successor
// is filled to the lesser of this and the task before the cap. It is set here alone.
// PROCESS: FEATURE_TASK_CAP.successor_part_filled
pub const TASK_FILL: usize = 50;

// The features the spec text `text`'s `**Successors**:` line names, in order: each run of digits on it, none without the line.
// A closing feature's successors are recorded there by a spec amendment, and `make task-add`'s refusal names them.
#[must_use]
pub fn successors(text: &str) -> Vec<String> {
    let Some(line) = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("**Successors**:"))
    else {
        return Vec::new();
    };
    line.split(|c: char| !c.is_ascii_digit())
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
        .collect()
}

// Does the spec text `text`'s `**Status**:` line open with one of [`CLOSING`]? This is [`closed_by_status`] for a text already
// read.
#[must_use]
pub fn closed_text(text: &str) -> bool {
    closes(&status_of(text))
}

// Python's `str()` of a JSON value, and whether it is truthy.
fn py_str(v: &Value) -> (String, bool) {
    match v {
        Value::Null => ("None".to_owned(), false),
        Value::Bool(b) => ((if *b { "True" } else { "False" }).to_owned(), *b),
        Value::String(s) => (s.clone(), !s.is_empty()),
        Value::Number(n) => {
            let text = l7r_text::pyjson::dumps(v, None, true);
            (text, n.as_f64().is_some_and(|f| f != 0.0))
        }
        Value::Array(a) => (l7r_text::pyjson::dumps(v, None, true), !a.is_empty()),
        Value::Object(o) => (l7r_text::pyjson::dumps(v, None, true), !o.is_empty()),
    }
}

// The tree's started task (`make task-start`, this tree's newest mark, [`marks::of_tree`]) when it is this feature's, else "".
//
// # Errors
// A mark that is not an object, or a legacy mark that cannot be read.
pub fn active_task(d: &Path) -> Result<String, String> {
    let got = marks::of_tree(d)?;
    if got.is_null() {
        return Ok(String::new());
    }
    let Value::Object(got) = got else {
        return Err("AttributeError: the active task is not an object".to_owned());
    };
    if got.get("feature").and_then(Value::as_str) != Some(py_name(d).as_str()) {
        return Ok(String::new());
    }
    Ok(got
        .get("task")
        .map(py_str)
        .filter(|(_, truthy)| *truthy)
        .map(|(s, _)| s)
        .unwrap_or_default())
}

// The rows of the feature's `gm-review.jsonl` the GM has still to review: its GM-review box is shown while there is one. A row
// the GM has reviewed carries `reviewed`.
//
// # Errors
// A file that cannot be read.
pub fn gm_rows(d: &Path) -> Result<usize, String> {
    let text = text_if_file(&d.join("gm-review.jsonl"))?;
    Ok(splitlines(&text)
        .into_iter()
        .filter(|l| waits_for_review(l))
        .count())
}

// Whether the line `l` of a `gm-review.jsonl` is a row that the GM has yet to review. An old question row is none: his questions stand in one
// list of their own ([`crate::gm_questions`]), and a feature may close with one still asked.
#[must_use]
pub fn waits_for_review(l: &str) -> bool {
    let question =
        || serde_json::from_str(l).is_ok_and(|r| crate::gm_questions::is_question_row(&r));
    !strip(l).is_empty() && !l.contains("\"reviewed\"") && !question()
}

// The open boxes that hold the landing (this file's opening gives the rule): each started task of this feature that is open and
// that the landing does not tick. The landing's ticks (`L7R_LAND_TICKS`) count where `SPECIFY_FEATURE` names this feature. This
// tree's own started task holds whatever the delta carries, another tree's only where the push's delta carries its edits
// ([`touch`]), and a mark of a tree that no longer stands is no start ([`marks::gone`]). Nothing holds where the landing ruled
// this feature's tasks ready (`L7R_LAND_READY`), by their plain ids where `SPECIFY_FEATURE` names this feature, else as
// `<feature>:<task>`.
//
// # Errors
// A file that cannot be read, or an active-task mark that is not an object.
pub fn holding(d: &Path) -> Result<Vec<String>, String> {
    // `l7r_text::env`, so that a test reads its own environment and never a landing's export
    holding_for(
        d,
        &l7r_text::env::var("L7R_LAND_TICKS"),
        &l7r_text::env::var("SPECIFY_FEATURE"),
    )
}

// [`holding`] with the landing's tasks handed in, and taken as this feature's: for a caller that asks of the landed feature's
// own directory.
//
// # Errors
// A file that cannot be read, or an active-task mark that is not an object.
pub fn holding_with(d: &Path, ticks: &str) -> Result<Vec<String>, String> {
    holding_for(d, ticks, &py_name(d))
}

// [`holding`] with the landing's `ticks` handed in, and the feature `landed` they are ticked in. They exempt this feature's
// started tasks only where `landed` names it, so one feature's landing of a task leaves another feature's started task of the
// same id holding; a landing that names no feature exempts none.
//
// # Errors
// A file that cannot be read, or an active-task mark that is not an object.
pub fn holding_for(d: &Path, ticks: &str, landed: &str) -> Result<Vec<String>, String> {
    if !spec_dir::has_tasks(d) {
        return Ok(Vec::new());
    }
    // asked for its error alone: a mark of this tree that is not an object fails the hold closed
    active_task(d)?;
    let Some((common, here)) = marks::places(d) else {
        return Ok(Vec::new());
    };
    let name = py_name(d);
    // the ticks are the landed feature's: another feature's task of the same id is no task this landing ticks
    let ticked = split(if landed == name { ticks } else { "" });
    // the landing ruled every task it ticks ready to land although other tasks are started, so those do not hold it. The
    // plain ids speak for the one feature `make land` names to the push in `SPECIFY_FEATURE`: another feature the delta
    // carries keeps its hold, and a ruling that names no feature exempts none
    let ready = l7r_text::env::var("L7R_LAND_READY");
    let ready = split(&ready);
    let named = l7r_text::env::var("SPECIFY_FEATURE") == name;
    // a landing of several features can name only one in `SPECIFY_FEATURE`, so it names each other feature's tasks as
    // `<feature>:<task>`. Each such group was ruled ready whole and the push ticks its boxes, so one such token lifts this
    // feature's hold
    let also = format!("{name}:");
    if (named && !ticked.is_empty() && ticked.iter().all(|t| ready.contains(t)))
        || ready.iter().any(|t| t.starts_with(&also))
    {
        return Ok(Vec::new());
    }
    let all = marks::all(&common);
    // each started task, and whether THIS tree started it: a mark naming no tree is read as this tree's, so the hold fails closed
    let mut started: Vec<String> = Vec::new();
    let mut own: Vec<String> = Vec::new();
    // a mark of a tree that no longer exists is no start; `all` itself stays whole, for the edit lines' trees below
    for m in all
        .iter()
        .filter(|m| m["feature"].as_str() == Some(name.as_str()) && !marks::gone(&common, m))
    {
        let ours = m["tree"]
            .as_str()
            .is_none_or(|t| t.is_empty() || marks::same_tree(Path::new(t), &here));
        for t in marks::tasks_of(m) {
            if ticked.contains(&t.as_str()) {
                continue;
            }
            if ours && !own.contains(&t) {
                own.push(t.clone());
            }
            if !started.contains(&t) {
                started.push(t);
            }
        }
    }
    if started.is_empty() {
        return Ok(Vec::new());
    }
    // read for its error alone: a tasks.md that cannot be read is an error, never an empty hold; `open_text` gives it with
    // its rolled-over parts. The standalone tasks' home has none: its tasks' files are its list
    if !lookup::is_home_dir(d) {
        read_text(&d.join("tasks.md"))?;
    }
    let text = tasks::open_text(d)?;
    let open: Vec<(String, String)> = started
        .iter()
        .filter_map(|t| open_line(&text, t).map(|line| (t.clone(), line)))
        .collect();
    if open.is_empty() {
        return Ok(Vec::new());
    }
    let number = number_of(&name);
    // the feature's number with its leading zeros dropped, or the standalone tasks' word; any other name is shown whole
    let shown = if lookup::is_home_dir(d) {
        number.to_owned()
    } else if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) {
        number.trim_start_matches('0').to_owned()
    } else {
        name.clone()
    };
    let shown = if shown.is_empty() {
        "0".to_owned()
    } else {
        shown
    };
    // THIS TREE'S OWN STARTED TASK holds the push whatever the delta carries, while it is open and this landing does not
    // tick it
    let mut out: Vec<String> = open
        .iter()
        .filter(|(t, _)| own.contains(t))
        .map(|(task, line)| {
            format!("{line}  <- the active task (make task-start), open: hand it in with make builder-done F={shown} T={task}")
        })
        .collect();
    let others: Vec<&(String, String)> = open.iter().filter(|(t, _)| !own.contains(t)).collect();
    if others.is_empty() {
        return Ok(out);
    }
    // ANOTHER TREE'S started task holds it only where the push carries its edits, so that a builder in a worktree of its
    // own holds no other tree's push merely by being started
    let (top, rel) = lookup::place_of(d);
    let Some(delta) = touch::delta_of(d, &rel) else {
        return Ok(out);
    };
    let events = Some(l7r_text::env::var("L7R_EVENTS_DIR"))
        .filter(|e| !e.is_empty())
        .map_or_else(|| common.join("l7r-events"), PathBuf::from);
    let starts: Vec<Value> = marks::starts_text(&common)
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .chain(all)
        .collect();
    let prefixes = touch::prefixes(&top, &common, &starts);
    let wanted = |t: &str| others.iter().any(|(o, _)| o == t);
    let touched = touch::touched(&events, &name, &prefixes, &delta, &wanted);
    for (task, line) in others {
        let Some(file) = touched.iter().find(|(_, (t, _))| t == task).map(|(f, _)| f) else {
            continue;
        };
        out.push(format!(
            "{line}  <- started (make task-start), its edit of {file} in this push: hand it in with make builder-done F={shown} T={task}"
        ));
    }
    Ok(out)
}

// The open line of `task` in a tasks.md: its own box's title where open, else the first open box nested under its line, since a
// task is not done while a box under it is open; none where neither is open.
fn open_line(text: &str, task: &str) -> Option<String> {
    let lines = splitlines(text);
    for (i, line) in lines.iter().enumerate() {
        let Some(m) = TASK_LINE.captures(line).ok().flatten() else {
            continue;
        };
        if &m[3] != task {
            continue;
        }
        if &m[2] == " " {
            return Some(strip(line.split_once("] ").map_or("", |(_, t)| t)).to_owned());
        }
        let indent = &m[1];
        for below in &lines[i + 1..] {
            let under = below.starts_with(&format!("{indent} "))
                || below.starts_with(&format!("{indent}\t"));
            if !under || strip(below).is_empty() {
                break;
            }
            if let Some(n) = OPEN_LINE.captures(below).ok().flatten() {
                return Some(format!("{} (open under {task})", strip(&n[1])));
            }
        }
    }
    None
}

// The feature directories of `specs` in both layouts, in number order ([`lookup`]); none where `specs` is not a directory.
#[must_use]
pub fn feature_dirs(specs: &Path) -> Vec<PathBuf> {
    lookup::dirs(specs)
}

// Every feature directory; a tree with no `specs/` has none (the push runs `--check` in any repository).
//
// # Errors
// The vocabulary, or a feature's file, that cannot be read.
pub fn features(specs: &Path) -> Result<Vec<Feature>, String> {
    let vocab = vocabulary(&py_parent(specs))?;
    feature_dirs(specs)
        .iter()
        .map(|d| feature(d, &vocab))
        .collect()
}

#[cfg(test)]
mod tests;
