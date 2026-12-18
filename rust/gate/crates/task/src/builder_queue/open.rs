// AN ENTRY ALREADY OPEN in the queue, as `make queue-add` meets it: refused as a second line (477 T64, T67), or - with `WAITS=` and
// the same tasks and kind - its waits amended in place (477 T604), or with signed `FILES=` paths its files (490 T60). Moved out of
// `builder_queue.rs` at the 1,000-line bar.

use std::fmt::Write as _;
use std::path::Path;

use l7r_shared::builder_pool;
use l7r_shared::builder_queue::{self as queue, State};

use super::word;
use crate::builder_tree::Pool;

// The open entry of `entry`'s kind whose tasks overlap the new one's - the same set, a bundle holding one of them or one task of a
// bundle - neither landed nor built, with its state. Another kind of the same task (a closing half after its build half) and a line
// after a built one (a task that needs another builder) are no duplicate. A queue that does not parse is read as no queue here.
fn found(p: &Pool, dir: &Path, entry: &queue::Entry) -> Option<(queue::Entry, State)> {
    let board = queue::board(&p.clone, &p.common, dir, &builder_pool::read(&p.common)).ok()?;
    let (e, s) = board.entries.iter().zip(&board.states).find(|(e, s)| {
        e.kind == entry.kind
            && e.tasks.iter().any(|t| entry.tasks.contains(t))
            && !matches!(s, State::Landed | State::Built(_))
    })?;
    Some((e.clone(), s.clone()))
}

fn sorted(tasks: &[String]) -> Vec<String> {
    let mut t = tasks.to_vec();
    t.sort();
    t
}

// The words of `entry`'s `waits=` as its line writes them: tasks, the GM, the lane, `alone` and `session`.
fn waits_of(entry: &queue::Entry) -> Vec<String> {
    let mut bare = entry.clone();
    bare.note.clear();
    bare.text()
        .split_once(" waits=")
        .map(|(_, w)| w.split(',').map(str::to_owned).collect())
        .unwrap_or_default()
}

// `entry`'s `files=` by sign: the paths to add (`+<path>`), those to drop (`-<path>`) and those with no sign.
fn signed(entry: &queue::Entry) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (mut adds, mut drops, mut plain) = (Vec::new(), Vec::new(), Vec::new());
    for f in &entry.files {
        if let Some(path) = f.strip_prefix('+').filter(|p| !p.is_empty()) {
            adds.push(path.to_owned());
        } else if let Some(path) = f.strip_prefix('-') {
            drops.push(path.to_owned());
        } else {
            plain.push(f.clone());
        }
    }
    (adds, drops, plain)
}

// Why `make queue-add` refuses a signed path of `entry`, which [`amended`] found no open entry for: written as given, `-docs/a.md`
// would stand in the line as a path no tree holds.
pub(super) fn unopened(at: &str, entry: &queue::Entry) -> Option<String> {
    let (adds, drops, _) = signed(entry);
    (!adds.is_empty() || !drops.is_empty()).then(|| {
        format!(
            "FILES={} amends an open entry, and {at} has none of {} {} (make queue lists them): name a new entry's paths unsigned",
            entry.files.join(","),
            entry.name(),
            entry.kind
        )
    })
}

// Why `make queue-add` refuses `entry` as a second line of one already open (477 T64, T67), named with its state and line.
pub(super) fn already_open(p: &Pool, dir: &Path, at: &str, entry: &queue::Entry) -> Option<String> {
    let (e, s) = found(p, dir, entry)?;
    let what = if sorted(&e.tasks) == sorted(&entry.tasks) {
        format!("{} {} is already queued", entry.name(), entry.kind)
    } else {
        format!(
            "{} {} overlaps {} {}, already queued",
            entry.name(),
            entry.kind,
            e.name(),
            e.kind
        )
    };
    Some(format!(
        "{what}, {}, at {at} line {}: {}; on its own tasks and kind WAITS= adds to its waits and FILES=\"+<path> -<path>\" adds and drops paths, or add another once it is built",
        word(&s),
        e.line,
        e.text()
    ))
}

// AN OPEN ENTRY AMENDED: `make queue-add` naming its own tasks and kind adds the `WAITS=` given to that line (477 T604) and, by
// their signs, adds (`+<path>`) and drops (`-<path>`) the `FILES=` given (490 T60), in place - each named once, the line's other
// fields kept as written, whatever else the command gave: the queue's text so amended, read back through the queue's own parser,
// and the line said, which [`super::add`] writes, or why the paths cannot be amended. Any other entry, one with neither given, or
// one with unsigned paths alone is `None`, left to [`already_open`].
// WHY: 485 T136-T140 stood READY for an hour on 2026-12-16 though the session had asked them to wait on T130-T135, and on
// 2026-12-18 490 T02's opening check had a file split out of its conversion's `files=`: a task already queued was refused, and the
// coordinator guard refuses a plain edit of queue.txt. A signed path and no bare one, since a bare list reads as the whole new
// `files=` as well as it does an addition.
pub(super) fn amended(
    p: &Pool,
    dir: &Path,
    at: &str,
    entry: &queue::Entry,
) -> Option<Result<(String, String), String>> {
    let (mut e, _) = found(p, dir, entry)?;
    let (adds, drops, plain) = signed(entry);
    let signs = !adds.is_empty() || !drops.is_empty();
    if sorted(&e.tasks) != sorted(&entry.tasks) || (waits_of(entry).is_empty() && !signs) {
        return None;
    }
    if !plain.is_empty() {
        return signs.then(|| Err("FILES= mixes signed and unsigned paths: on an open entry sign each, +<path> to add, -<path> to drop".to_owned()));
    }
    if let Some(f) = drops.iter().find(|f| !e.files.contains(f)) {
        return Some(Err(format!(
            "FILES=-{f}: line {} of {at} has no such path in files={}",
            e.line,
            e.files.join(",")
        )));
    }
    e.files.retain(|f| !drops.contains(f));
    for f in adds {
        if !e.files.contains(&f) {
            e.files.push(f);
        }
    }
    let mut words = waits_of(&e);
    for w in waits_of(entry) {
        if !words.contains(&w) {
            words.push(w);
        }
    }
    // the line written with no waits and its words set as a line sets them, so a GM, lane, `alone` or `session` wait is its field
    let (note, waits) = (std::mem::take(&mut e.note), words.join(","));
    (e.waits, e.gm, e.gm_row, e.lane) = Default::default();
    (e.alone, e.session) = (false, false);
    let mut line = e.text();
    for (name, value) in [("waits", waits), ("note", note)] {
        if !value.is_empty() {
            let _ = write!(line, " {name}={value}");
        }
    }
    let path = dir.join(l7r_shared::names::QUEUE_FILE);
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let mut text = String::new();
    for (i, l) in old.lines().enumerate() {
        let _ = writeln!(text, "{}", if i + 1 == e.line { &line } else { l });
    }
    let read = queue::parse(&text).ok()?;
    let now = read.iter().find(|o| o.line == e.line)?.text();
    Some(Ok((
        text,
        format!("queue-add: {at} line {} amended: {now}\n", e.line),
    )))
}
