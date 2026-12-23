// PROCESS: LANDING_TAKES_FINISHED_WORK.active_task_holds
// PROCESS: LANDING_TAKES_FINISHED_WORK.landing_own_tasks
// PROCESS: LANDING_TAKES_FINISHED_WORK.ready_beside
//
// A feature's state, what it affects and what holds its landing (feature 330; ported from a Python script by
// feature 449 T118, the round arbiter's `ask:449-T83-scope`: "its Rust callers calling it in-process").
//
// THE STATE RULE (feature 330 plan D1). A feature is CLOSED when its tasks (`tasks.md` and the ticked ones `make tick` archived in
// `tasks-done.md`, feature 449 T142, [`tasks`]) hold at least one task and no open one, or when its
// spec's `**Status**:` value begins with one of [`CLOSING`]. Otherwise it is OPEN: FILED (no tasks yet), PLANNED (tasks, none ticked)
// or IN PROGRESS (some ticked). A task is a box at column 0 - the form `make tick` writes and `l7r-gate plan` counts; an indented box
// is part of its task. `Implemented` closes nothing: features say it while holding open tasks, so only the tasks or a closing word
// decide. A checkbox form this does not read leaves the feature OPEN - a parsing miss shows as open work, never as finished work.
//
// WHAT IT AFFECTS, AND THE STAGE FROM THAT (the GM, 2026-10-10). Every open feature names what it affects in an `**Affects**:` line -
// tags from `.tooling/affects.json` - and the stage it is owed at is DERIVED: the earliest stage among its tags (*"If something will be
// required for both towns and cities, then it is owed at the towns stage"*). An `**Owed at**:` line naming a stage overrides it.
//
// WHAT HOLDS A LANDING (feature 405 T32, D4; the GM, 2026-10-20: "I do not want each landing to owe a lands open line"). A feature in
// progress holds a landing only through the tasks being worked - the started task of the pushing tree (`make task-start`, its own
// mark, [`marks`], 451 T254), and another tree's started task only where the push's delta carries its edits ([`touch`]) - while that task is open and the landing does not tick it (`L7R_LAND_TICKS`, the ids `make land` sets, ticks of the feature `SPECIFY_FEATURE` names alone: another feature's task of the same id still holds, 451 T479). A task nobody has started holds
// nothing, nor does the GM-review box. NOR DOES IT HOLD A LANDING THAT RULED ITS OWN TASKS READY (feature 451 T101): with builders
// rolling (T88) the mark names whichever task started last, so a finished task was refused "held by" a task started after it - T81,
// T88 and T93, each CLEAR, at 18:32:27Z on 2026-11-21, the mark moved by hand to land them and back after. `make land` rules each of
// its tasks started, its plan section CLEAR and its delta's files its own (`rust/gate/crates/land_run/src/ready.rs`) and names
// those it ruled in `L7R_LAND_READY`; the push and the CI merge ask this hold again under that export, so it is asked here, once.
// The ruling is the landed feature's alone (`SPECIFY_FEATURE`, exported beside it): another feature's hold stands (451 T432).
//
// WHY HERE, IN THE GUARD (feature 449 T118): `set_down_hooks` asks whether a status line closes a feature and `feature_approval_hooks`
// reads the same status line and boxes at a past revision, and the guard cannot build on the gate's crates; the gate's CI merge
// (`ci::features`), the glyph hour (`reviews::glyph`) and `l7r-gate open-features` (the `cohort` crate) build on this one copy (FR-003),
// as T117 put the review ledger's lint here.
//
// The reads keep Python's: a file read as `read_text(errors="replace")` (invalid UTF-8 replaced, `\r\n` and `\r` read as `\n`),
// `str.splitlines`, `str.strip` and `re`'s `\s` (`py_text`). A read that raised in the Python is an `Err` carrying the reason, which
// the command prints as the traceback did.

use std::path::{Component, Path, PathBuf};
use std::sync::{LazyLock, OnceLock};

use fancy_regex::Regex;
use serde_json::Value;

use l7r_base::py_text::{split, strip, SPACE_CLASS};

pub mod archive;
pub mod lookup; // GUARD_EDIT_OK: feature 498 T02 - the one lookup of a feature or a task by its number (FR-006)
pub mod marks;
pub mod moved; // GUARD_EDIT_OK: feature 489 T04 - the task map's reader (plan D5)
pub mod spec_dir; // GUARD_EDIT_OK: feature 498 T05 - the lookup's thin callers' module, moved from the gate's core crate
pub mod task_file; // GUARD_EDIT_OK: feature 498 T06 - the one reading of a task's own file (FR-002 to FR-004)
pub mod task_view; // GUARD_EDIT_OK: feature 498 T07 - a task's file read as the line and the section it stands for
pub mod tasks;
pub mod touch;
pub mod waits; // GUARD_EDIT_OK: feature 494 T60 - a task line's wait clause, its one reading shared with the gate

// What a `**Status**:` value begins with when a feature is closed without every task ticked (plan D1, D3).
pub const CLOSING: [&str; 3] = ["done", "superseded by", "withdrawn"];
// The open states, in the report's order.
pub const STATES: [&str; 4] = [
    "filed",
    "planned",
    "in progress",
    "done - GM review pending",
];
// When an open feature is owed, in the order the work reaches it (the GM, 2026-10-10).
pub const STAGES: [&str; 5] = ["now", "village", "town", "provincial city", "capital"];
// The tag vocabulary, by its name in the tooling home (`l7r_base::tooling_home`, 496 T18).
pub const AFFECTS: &str = "affects.json";

fn re(pattern: &str) -> Regex {
    // Python's `\s` and `\S` (the separator characters `\x1c`-`\x1f` included), spelled out for the regex crate
    let pattern = pattern
        .replace(r"\s", &format!("[{SPACE_CLASS}]"))
        .replace(r"\S", &format!("[^{SPACE_CLASS}]"));
    l7r_base::regex::build(&pattern).unwrap_or_else(|e| unreachable!("{e}"))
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
// What the Python raised: the file unreadable or not JSON, or a tag with no `stage`.
pub fn vocabulary(root: &Path) -> Result<Vocabulary, String> {
    let path = l7r_base::tooling_home::path(root, AFFECTS);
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

// Is `line` the box of a task closed by `make task-withdraw` (feature 451 T359): ticked, and carrying ` Withdrawn YYYY-MM-DD: ` - the
// word a spec's status closes on ([`CLOSING`]), the day and a colon, as that command appends them to the task's line? THE ONE RULE OF
// THE FORM: its writer's test holds its line to it, and a reader that must tell a withdrawn task from a landed one asks here (the
// plan gate's scope: a withdrawn task decided nothing, so it owes no plan review). The word alone, or with no date, is no
// withdrawal: a task's own title may say it (451 T359's quotes `'Withdrawn: <why>'`).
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

// Is the GM-review box open in `tasks`? Where it is the one open box and gm-review.jsonl holds no unreviewed row, the feature has
// nothing left for the GM and reads closed (477 T04: 385, 413, 431, 450 and 453, every row reviewed or none written, sat under IN
// PROGRESS on 2026-12-06). The state rule and the feature-approval guard's reading at a revision both ask it.
#[must_use]
pub fn gm_box_open(tasks: &str) -> bool {
    GM_BOX.is_match(tasks).unwrap_or(false)
}

// What a feature directory owes its close check: `l7r-gate close-check`'s reasons for it (none: it may close), or what the check
// raised. The check (`reviews::closing` with the claims crate's implementation check) lives in the gate's crates, above this one, so
// the gate hands it in once a process ([`ask_close_check`]); a process that hands in none (the guard's) reads the arm as 477 T04 did.
pub type CloseOwed = fn(&Path) -> Result<Vec<String>, String>;

// The close check handed in by the gate's entry, asked by the state rule's GM-box arm (477 T07).
static CLOSE_OWED: OnceLock<CloseOwed> = OnceLock::new();

// Hand the state rule its close check (477 T07): the first one handed in holds for the process.
pub fn ask_close_check(owed: CloseOwed) {
    let _ = CLOSE_OWED.set(owed);
}

// The close check this process was handed, if any: the feature-approval guard's reading at a revision asks it in the gate's process
// and the gate's launcher in the guard's (477 T10).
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

// The boxes of a feature's tasks: how many are ticked, and how many there are.
fn ticks(tasks: &str) -> (usize, usize) {
    let boxes: Vec<bool> = BOX
        .captures_iter(tasks)
        .map_while(Result::ok)
        .map(|c| &c[1] != " ")
        .collect();
    (boxes.iter().filter(|b| **b).count(), boxes.len())
}

// Whether a feature's texts alone close it - its Status, or every task ticked: the state rule's reading of a revision (498 T02).
fn closed_by_texts(spec: &str, tasks: &str) -> bool {
    let (ticked, total) = ticks(tasks);
    closed_text(spec) || (total > 0 && ticked == total)
}

// The state rule over the spec's text and the directory's tasks: (state, why, ticked, total).
fn state_parts(d: &Path, spec: &str) -> Result<(String, String, usize, usize), String> {
    // the ticked tasks archived in tasks-done.md count as they did in tasks.md (feature 449 T142): a feature whose every task moved
    // there is closed, not filed
    let tasks = tasks::all_text(d)?;
    let (ticked, total) = ticks(&tasks);
    let status = status_of(spec);
    let (state, why) = if closes(&status) {
        ("closed", status)
    } else if total > 0 && ticked == total {
        ("closed", "every task ticked".to_owned())
    } else if total > 0 && ticked + 1 == total && gm_box_open(&tasks) && gm_rows(d)? == 0 {
        // 477 T04: landed, the GM's box the one open and no row of his to review (none filed, or every one reviewed) - closed only
        // when its close check passes too (477 T07: 385 and 413 owed implementation-check entries)
        match owes(d) {
            None => (
                "closed",
                "every task ticked; no GM row to review".to_owned(),
            ),
            Some(why) => ("in progress", why),
        }
    } else if total > 0 && ticked + 1 == total && holding(d)?.is_empty() && gm_rows(d)? > 0 {
        // feature 375 FR-012: landed, the GM's box open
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

// One feature directory's state alone - what the glyph hour and the Python callers ask - as the Python's `feature(d).state` read it:
// the vocabulary of the tree `d` stands in first, which raised where `.tooling/affects.json` was broken and so fails here too
// (FR-002, the plan review of feature 449 T118, its decision D7); an absent vocabulary reads as none.
//
// # Errors
// The vocabulary above `d`, or a file of `d`, that cannot be read.
pub fn state(d: &Path) -> Result<String, String> {
    vocabulary(&lookup::place_of(d).0)?;
    state_given_vocabulary(d)
}

// The state of `d` where the caller has read the vocabulary already (`feature(d, vocab)`): no vocabulary is read.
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

// The most tasks a feature holds (489 D2, FR-001, FR-003): `make task-add` refuses a filing that would be a feature's TASK_CAP-th,
// counting every id it holds, open, done or withdrawn - the GM's "no feature growing beyond 100 tasks or something" (489
// request.md), held until the process reviewer rules on the number (RN-199). The one place it is set; the move (489 step 2) reads it.
// PROCESS: GUESS - the GM's round number, no ident stands until RN-199's ruling.
pub const TASK_CAP: usize = 100;

// The most tasks `make task-move` fills a successor to, its own tasks among them, counted as [`TASK_CAP`] counts (489 D8, FR-011):
// a successor is filled to the lesser of this and the task before the cap. The one place it is set, beside the cap (FR-012).
// PROCESS: GUESS - the session's number in 489's spec (FR-011), no ident stands until the process reviewer rules.
pub const TASK_FILL: usize = 50;

// The features the spec text `text`'s `**Successors**:` line names, in order (489 D3): each run of digits on it, none without the
// line. A closing feature's successors are recorded there by a spec amendment, and `make task-add`'s refusal names them.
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

// GUARD_EDIT_OK: feature 470 T153 - the status line's closing word asked of spec text already read
// Does the spec text `text`'s `**Status**:` line open with one of [`CLOSING`]? [`closed_by_status`] over text already read (470 T153).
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
            let text = l7r_base::pyjson::dumps(v, None, true);
            (text, n.as_f64().is_some_and(|f| f != 0.0))
        }
        Value::Array(a) => (l7r_base::pyjson::dumps(v, None, true), !a.is_empty()),
        Value::Object(o) => (l7r_base::pyjson::dumps(v, None, true), !o.is_empty()),
    }
}

// The tree's started task (`make task-start`, this tree's newest mark, [`marks::of_tree`]) when it is this feature's, else "".
//
// # Errors
// The mark naming a value that is not an object, which the Python's `.get` raised on, or a legacy mark that cannot be read.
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

// The GM's open review rows for the feature (`gm-review.jsonl`, plan D12): its GM-review box is shown while there is one. A row the GM
// has reviewed carries `reviewed`.
//
// # Errors
// A file that cannot be read.
pub fn gm_rows(d: &Path) -> Result<usize, String> {
    let text = text_if_file(&d.join("gm-review.jsonl"))?;
    Ok(splitlines(&text)
        .into_iter()
        .filter(|l| !strip(l).is_empty() && !l.contains("\"reviewed\""))
        .count())
}

// The open boxes that hold the landing: each started task of this feature (a mark of any tree still there, [`marks::all`] but
// [`marks::gone`], 451 T437), open, not ticked by
// the landing (`L7R_LAND_TICKS`, where `SPECIFY_FEATURE` names this feature, 451 T479) nor ruled ready beside them
// (`L7R_LAND_READY`, 451 T101, where `SPECIFY_FEATURE` names this feature, 451 T432, or the ruling names it itself,
// `<feature>:<task>`, 461 T101) - this tree's own whatever the delta
// carries (feature 405 D4), another tree's only where the push's delta carries its edits ([`touch`], 451 T254); every other open
// box holds nothing.
//
// # Errors
// A file that cannot be read, or an active-task mark that is not an object.
pub fn holding(d: &Path) -> Result<Vec<String>, String> {
    // `l7r_base::env`: a test's own environment, never a landing's export (feature 451 T32)
    holding_for(
        d,
        &l7r_base::env::var("L7R_LAND_TICKS"),
        &l7r_base::env::var("SPECIFY_FEATURE"),
    )
}

// [`holding`], the landing's tasks handed in rather than read from `L7R_LAND_TICKS`, and taken as THIS feature's: the Rust land asks
// it in process of the landed feature's own directory (feature 449 T121), where `land.py` set the variable on the one command it ran,
// never in its own environment; another feature's directory is asked with no ticks (451 T479).
//
// # Errors
// A file that cannot be read, or an active-task mark that is not an object.
pub fn holding_with(d: &Path, ticks: &str) -> Result<Vec<String>, String> {
    holding_for(d, ticks, &py_name(d))
}

// [`holding`], the landing's `ticks` handed in with the feature `landed` they are ticked in: they exempt this feature's started tasks
// only where `landed` names it, so feature 449's landing of T5 leaves feature 451's started T5 holding (451 T479, as T432 scoped the
// ready ruling); a landing naming no feature exempts none.
//
// # Errors
// A file that cannot be read, or an active-task mark that is not an object.
pub fn holding_for(d: &Path, ticks: &str, landed: &str) -> Result<Vec<String>, String> {
    let tasks = d.join("tasks.md");
    if !tasks.is_file() {
        return Ok(Vec::new());
    }
    // a mark this tree reads that is not an object fails the hold closed, as the one mark of before did
    active_task(d)?;
    let Some((common, here)) = marks::places(d) else {
        return Ok(Vec::new());
    };
    let name = py_name(d);
    // the ticks are the landed feature's: another feature's task of the same id is no task this landing ticks (451 T479)
    let ticked = split(if landed == name { ticks } else { "" });
    // ...the landing ruled every task it ticks ready beside the started ones (451 T101): its own rule, made in `l7r-gate land` - and
    // for ITS OWN feature alone, the one `make land` names to the push in `SPECIFY_FEATURE`; another feature the delta carries keeps
    // its hold, and a ruling naming no feature exempts none (451 T432)
    let ready = l7r_base::env::var("L7R_LAND_READY");
    let ready = split(&ready);
    let named = l7r_base::env::var("SPECIFY_FEATURE") == name;
    // GUARD_EDIT_OK: 461 T101 - a landing of several features names one in `SPECIFY_FEATURE`, and tells each OTHER feature's ruling
    // as `<feature>:<task>`: its group was ruled ready whole and its boxes are ticked by the push, so one such token exempts its hold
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
    // a mark of a tree that no longer exists is no start (451 T437); `all` itself stays whole, for the edit lines' trees below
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
    // GUARD_EDIT_OK: 477 T330 a started task's open line read in its rolled-over part too
    read_text(&tasks)?;
    let text = tasks::open_text(d)?;
    let open: Vec<(String, String)> = started
        .iter()
        .filter_map(|t| open_line(&text, t).map(|line| (t.clone(), line)))
        .collect();
    if open.is_empty() {
        return Ok(Vec::new());
    }
    let number = number_of(&name);
    // `int(number) if number.isdigit()`: an ASCII run of digits, its leading zeros dropped
    let shown = if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) {
        number.trim_start_matches('0').to_owned()
    } else {
        name.clone()
    };
    let shown = if shown.is_empty() {
        "0".to_owned()
    } else {
        shown
    };
    // THIS TREE'S OWN STARTED TASK HOLDS AS BEFORE (feature 405 T32's D4, kept by the plan review of 451 T254, round 2): open and
    // not ticked by this landing, it holds the push whatever the delta carries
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
    // ANOTHER TREE'S started task holds it only where the push carries its edits (451 T254: a builder in its own worktree holds no
    // other tree's push by being started; `touch`, T101's rule)
    let (top, rel) = lookup::place_of(d);
    let Some(delta) = touch::delta_of(d, &rel) else {
        return Ok(out);
    };
    let events = Some(l7r_base::env::var("L7R_EVENTS_DIR"))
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

// The open line of `task` in a tasks.md: its own box's title where open, else the first open box nested under its line (a research
// pass: the task is not done, feature 330's indented rule); none where neither is open.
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
