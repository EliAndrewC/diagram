// An owed item comes due (the owed list itself is the escalation guard's `owed.rs`): when an item of `l7r-owed.jsonl` in the git
// common directory is due ([`due`]), and the open items due at a moment ([`due_open`]). Here so `make lane-wait`
// asks the same rule, at its start and each poll: the Stop rule names a due item only at a Stop, so one that comes due while the
// coordinator is stopped would wait for its next prompt.

use std::io::Write as _;
use std::path::Path;

use serde_json::{json, Value};

use l7r_base::state::field;
use l7r_os::iso::gm_utc_offset_hours;
use l7r_os::log::civil;
use l7r_os::os_lock;

// The owed list's file, in the git common directory.
pub const FILE: &str = "l7r-owed.jsonl";
const LOCK: &str = "l7r-owed.lock";
// The field of an item that is news for the GM: the words a helper gave for them. The Stop closes such an item once a message shown to them
// holds it, and nothing else does (the escalation guard's `owed/news.rs`).
// PROCESS: `GM_ESCALATIONS_FILTERED.gm_news_kept`
pub const GM_NEWS: &str = "gm";

// Runs `f` with the list under `common` locked, so that a writer that rewrites it whole drops no line another adds meanwhile. Never within
// another `f`. A lock that cannot be made holds nobody up.
pub fn locked<T>(common: &Path, f: impl FnOnce() -> T) -> T {
    let lock = std::fs::File::create(common.join(LOCK));
    // let go with its file, at the end of this function
    let _held = lock.inspect(|l| {
        let _ = os_lock::asked(l, os_lock::LOCK_EX);
    });
    f()
}

// Writes `news`, a helper's words for the GM, on the list at `now` as due at once; news that stands there open in the same words is not
// written twice, so a runner cut short may write it again.
//
// # Errors
// The list cannot be written.
// PROCESS: `GM_ESCALATIONS_FILTERED.gm_news_kept`
pub fn keep_news(common: &Path, now: u64, news: &str) -> Result<(), String> {
    locked(common, || {
        if open(common).iter().any(|(_, r)| field(r, GM_NEWS) == news) {
            return Ok(());
        }
        let utc = stamp(now);
        let row = json!({"utc": utc, "at": now, "note": format!("news for the GM: {news}"), "when": utc, "state": "open", "reminded": 0, (GM_NEWS): news});
        let path = common.join(FILE);
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .and_then(|mut f| f.write_all(format!("{row}\n").as_bytes()))
            .map_err(|e| format!("{}: {e}", path.display()))
    })
}

// `secs` since the epoch as the list's stamp, `YYYY-MM-DDTHH:MM:SSZ`.
#[must_use]
pub fn stamp(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

// Whether `row`'s trigger has come by `now`: its `when` opens with a date (`YYYY-MM-DD`, optionally `THH:MM` or ` HH:MM`) at or
// before `now`'s stamp - a date alone read on the GM's clock ([`l7r_os::iso::gm_utc_offset_hours`]), a time as UTC, the clock of every stamp the
// list writes. A `when` that names an event is never due here - the hook cannot see an event come.
#[must_use]
pub fn due(row: &Value, now: u64) -> bool {
    let when = field(row, "when").trim().as_bytes();
    let digit = |i: usize| when.get(i).is_some_and(u8::is_ascii_digit);
    let shape = |n: &[usize], sep: &[(usize, u8)]| {
        n.iter().all(|&i| digit(i)) && sep.iter().all(|&(i, c)| when.get(i) == Some(&c))
    };
    if !shape(&[0, 1, 2, 3, 5, 6, 8, 9], &[(4, b'-'), (7, b'-')]) {
        return false;
    }
    let timed =
        matches!(when.get(10), Some(b'T' | b' ')) && shape(&[11, 12, 14, 15], &[(13, b':')]);
    let mut at = String::from_utf8_lossy(&when[..10]).into_owned();
    let mut clock = now;
    if timed {
        at.push('T');
        at.push_str(&String::from_utf8_lossy(&when[11..16]));
    } else {
        let shifted = i64::try_from(now).unwrap_or(i64::MAX) + gm_utc_offset_hours() * 3600;
        clock = u64::try_from(shifted).unwrap_or(0);
    }
    let today = stamp(clock);
    at.as_str() <= &today[..at.len()]
}

// The open items of the owed list under `common` that are due at `now`, each its id (its line number) and its line as `make owed`
// names it - `#<id> <note> (when: <when>)`; none where the list cannot be read. A line that does not parse keeps its number.
#[must_use]
pub fn due_open(common: &Path, now: u64) -> Vec<(usize, String)> {
    waking(common)
        .into_iter()
        .filter(|(_, r)| due(r, now))
        .map(|(id, r)| (id, said(id, &r)))
        .collect()
}

const PROC: &str = "/proc";

// [`due_open`] less the items that work now running takes on ([`drop_worked_on`]), the session's running agents known by their `briefs`: what
// a waiting `make lane-wait` or watchdog wakes the session for.
#[must_use]
pub fn due_idle(common: &Path, now: u64, briefs: &dyn Fn() -> Vec<String>) -> Vec<(usize, String)> {
    let mut out = waking(common);
    out.retain(|(_, r)| due(r, now));
    drop_worked_on(common, &mut out, briefs);
    out.into_iter().map(|(id, r)| (id, said(id, &r))).collect()
}

// The desk's directory in the lane's, and the endings of its files that hold asks: one laid for a helper, one laid for the reader that
// judges the desk, and a helper at work with its asks (the lane's watchdog writes them, `watchdog/desk.rs`).
pub const DESK: &str = "desk";
pub const DESK_ASKS: [&str; 3] = ["ask", "judge", "run"];

// The asks that a helper of the session's desk works on or that wait there for one, each file's text: laid within [`crate::quiet_job::KEEPS`],
// since a file older than that is one no watchdog has read.
fn desk_asks(common: &Path) -> Vec<String> {
    let dir = l7r_text::names::lane_dir(common).join(DESK);
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let young = |f: &std::fs::DirEntry| {
        let at = f.metadata().and_then(|m| m.modified());
        at.is_ok_and(|t| t.elapsed().map_or(true, |e| e < crate::quiet_job::KEEPS))
    };
    let asks = |f: &std::fs::DirEntry| {
        let path = f.path();
        let kind = path.extension().and_then(|x| x.to_str());
        kind.is_some_and(|x| DESK_ASKS.contains(&x))
    };
    files
        .filter(|f| asks(f) && young(f))
        .filter_map(|f| std::fs::read_to_string(f.path()).ok())
        .collect()
}

// The work that runs now, by its words: the scripts of the quiet jobs, the `briefs` of the session's agents and the asks of its desk. Its own end tells the
// session, so a reminder of an item it takes on asks for nothing. Neither holds work that has run for [`crate::quiet_job::KEEPS`], which
// hangs perhaps.
// PROCESS: `COORDINATOR_KEPT_AWAKE.reminder_taken_on`
pub struct AtWork {
    scripts: Vec<String>,
    briefs: Vec<String>,
}

impl AtWork {
    #[must_use]
    pub fn of(common: &Path, mut briefs: Vec<String>) -> Self {
        briefs.extend(desk_asks(common));
        let scripts = crate::quiet_job::scripts(common, Path::new(PROC));
        Self { scripts, briefs }
    }

    // Whether some of it takes on the item `id` whose words are `note`. A brief does by the number alone, since an item's words are shared
    // with unrelated prompts; a script by its number, or where it closes an owed item and names the task that `note` opens with
    // (`503 T54: ...`).
    #[must_use]
    pub fn takes(&self, id: usize, note: &str) -> bool {
        let numbered = |t: &String| named(t, &format!("#{id}")) || named(t, &format!("ID={id}"));
        let task = task_of(note);
        let closes = |t: &String| t.contains("owed-done") && task.is_some_and(|n| named(t, n));
        self.briefs.iter().any(numbered) || self.scripts.iter().any(|t| numbered(t) || closes(t))
    }
}

// Whether `text` holds `name`, which ends in a number, and not as the start of a longer one.
#[must_use]
pub fn named(text: &str, name: &str) -> bool {
    text.match_indices(name)
        .any(|(at, _)| !text[at + name.len()..].starts_with(|c: char| c.is_ascii_digit()))
}

// The task that `note` opens with, before its colon: `503 T54`, `standalone S9`.
fn task_of(note: &str) -> Option<&str> {
    let task = note.split_once(':')?.0.trim();
    let number = task.rsplit(' ').next()?.strip_prefix(['T', 'S'])?;
    (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then_some(task)
}

// Leaves out of `items`, each an id and its row, those that running work takes on ([`AtWork`]), read only where there is one.
fn drop_worked_on(
    common: &Path,
    items: &mut Vec<(usize, Value)>,
    briefs: &dyn Fn() -> Vec<String>,
) {
    if items.is_empty() {
        return;
    }
    let at_work = AtWork::of(common, briefs());
    items.retain(|(id, r)| !at_work.takes(*id, field(r, "note")));
}

// The open items of the owed list under `common`, each with its id; none where the list cannot be read.
fn open(common: &Path) -> Vec<(usize, Value)> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    text.lines()
        .enumerate()
        .filter_map(|(i, l)| Some((i + 1, serde_json::from_str::<Value>(l).ok()?)))
        .filter(|(_, r)| field(r, "state") == "open")
        .collect()
}

// The open items that may wake the session or go to its helper: all but news for the GM, which woke it as it came, and which a helper could
// only hand back.
fn waking(common: &Path) -> Vec<(usize, Value)> {
    let mut out = open(common);
    out.retain(|(_, r)| field(r, GM_NEWS).is_empty());
    out
}

// An item as its line.
fn said(id: usize, r: &Value) -> String {
    format!("#{id} {} (when: {})", field(r, "note"), field(r, "when"))
}

// Whether an item is due, a condition read too: by its date ([`due`]), or where its `when` is a condition (`wait_for::parse`) once
// that holds - `Some` the evidence, "" for a date. The date is read first, the condition (a git run) only where it has not come.
#[must_use]
pub fn due_or_held(common: &Path, row: &Value, now: u64) -> Option<String> {
    if due(row, now) {
        return Some(String::new());
    }
    crate::wait_for::row_holds(common, row)
}

// [`due_open`] with the items whose condition holds ([`due_or_held`]), their evidence said: what `make watchdog` wakes an idle
// session on. `make lane-wait`'s own step asks the dates alone ([`due_idle`]), the condition being the watchdog's to read:
// `make owe` waits on nothing itself. An item that running work takes on is left out ([`drop_worked_on`]).
#[must_use]
pub fn held_open(
    common: &Path,
    now: u64,
    briefs: &dyn Fn() -> Vec<String>,
) -> Vec<(usize, String)> {
    let mut evidence = std::collections::BTreeMap::new();
    let mut due_now: Vec<(usize, Value)> = waking(common)
        .into_iter()
        .filter(|(id, r)| {
            let why = due_or_held(common, r, now);
            why.map(|w| evidence.insert(*id, w)).is_some()
        })
        .collect();
    drop_worked_on(common, &mut due_now, briefs);
    due_now
        .into_iter()
        .map(|(id, r)| match evidence[&id].as_str() {
            "" => (id, said(id, &r)),
            why => (id, format!("{} - {why}", said(id, &r))),
        })
        .collect()
}

// The ids (line numbers) of every open item of the owed list under `common`, due or not, for the pool-idle Stop: an item that waits
// on an event needs the session woken when the event comes. None where the list cannot be read. A line that does not parse keeps
// its number.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop`
pub fn open_ids(common: &Path) -> Vec<usize> {
    open(common).into_iter().map(|(id, _)| id).collect()
}

#[cfg(test)]
mod tests;
