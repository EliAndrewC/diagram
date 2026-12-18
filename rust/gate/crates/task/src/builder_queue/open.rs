// AN ENTRY ALREADY OPEN in the queue, as `make queue-add` meets it: refused as a second line (477 T64, T67), or - with `WAITS=` and
// the same tasks and kind - its waits amended in place (477 T604). Moved out of `builder_queue.rs` at the 1,000-line bar.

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
        "{what}, {}, at {at} line {}: {}; WAITS= on its own tasks and kind adds to its waits, or add another once it is built",
        word(&s),
        e.line,
        e.text()
    ))
}

// THE WAITS AMENDED (477 T604): `make queue-add WAITS=` naming an open entry's own tasks and kind adds the waits given to that line
// in place - each named once, the line's other fields kept as written, whatever else the command gave: the queue's text so amended
// and the line said, which [`super::add`] writes; any other entry, or one with no wait given, is `None`, left to [`already_open`].
// WHY: 485 T136-T140 stood READY for an hour on 2026-12-16 though the session had asked them to wait on T130-T135: a task already
// queued was refused, and the coordinator guard refuses a plain edit of queue.txt.
pub(super) fn amended(
    p: &Pool,
    dir: &Path,
    at: &str,
    entry: &queue::Entry,
) -> Option<(String, String)> {
    let (mut e, _) = found(p, dir, entry)?;
    if sorted(&e.tasks) != sorted(&entry.tasks) || waits_of(entry).is_empty() {
        return None;
    }
    let mut words = waits_of(&e);
    for w in waits_of(entry) {
        if !words.contains(&w) {
            words.push(w);
        }
    }
    // the words read back through the queue's own parser, so a GM, lane, `alone` or `session` wait is set as a line sets it
    let read = queue::parse(&format!(
        "{} {} crates=- files=- waits={}",
        e.name(),
        e.kind,
        words.join(",")
    ))
    .ok()?
    .into_iter()
    .next()?;
    (e.waits, e.gm, e.gm_row, e.lane) = (read.waits, read.gm, read.gm_row, read.lane);
    (e.alone, e.session) = (read.alone, read.session);
    let path = dir.join(l7r_shared::names::QUEUE_FILE);
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let mut text = String::new();
    for (i, l) in old.lines().enumerate() {
        let l = if i + 1 == e.line {
            e.text()
        } else {
            l.to_owned()
        };
        let _ = writeln!(text, "{l}");
    }
    let said = format!("queue-add: {at} line {} amended: {}\n", e.line, e.text());
    Some((text, said))
}
