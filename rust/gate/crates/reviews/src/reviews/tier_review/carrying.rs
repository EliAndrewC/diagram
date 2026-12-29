// A CARRIED FINDING IS NEVER RED WHILE IT IS FILED: a batch review's finding of a class [`CARRIED`](super::CARRIED) names is written with
// `"carrying": true` on its own `finding` line, in the same append as the reply, and [`super::state`] reads it answered from that line on
// - its `deferred` or `folded` line, written once the lane's record has filed it, answering it after. Where the carry fails (the filing,
// the deferral or the fold), the record writes an `uncarried` line ([`uncarry`]) and the finding is red again, to be fixed in place.
//
// The mark is written with the finding because filing a task takes seconds: a poll of the lane's runner that read the finding red in
// between would hand it to the batch's fix-up, and the task filed for it would then be found already built. A mark on the finding's own
// line leaves no such window.
//
// A MARK HOLDS ONLY WHILE ITS RECORD LIVES: the carrying record takes its batch's lock ([`Hold`], an `flock` on
// `karo-lane/carrying/<batch>.lock`) before it writes the marks and keeps it to the end of its carry. Where that lock is free, the log's
// [`super::read`] takes a mark that no `deferred`, `folded` or `uncarried` line closes as no mark ([`settle`]): its record was killed
// between the finding and its filing, so the finding is red, never answered with no task. The next carrying record writes its `uncarried`
// line ([`stranded`]), so later reads take no lock for it. A new record of the same batch holds that very lock, which would make the dead
// mark read live, so it counts every open carry of its own batch as stranded. It is a lock, not the record's process id or an age: the
// kernel frees an `flock` with its holder however it dies, a pid is reused and means nothing in another container, and an age either
// reopens the window above or leaves the finding answered for its length.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// The `finding` line's field marking it carried at its record.
pub const FIELD: &str = "carrying";
// The seconds a carrying record waits for its batch's lock that another record of the batch holds.
const WAIT: f64 = 30.0;
// The seconds a lock must stay held before a reader reads its record live: another reader's look holds it for a moment, and so does a
// child a killed record had forked, until its exec. A GUESS knob; a reader pays it only while some carry is open.
const LIVE: f64 = 0.2;

// Each `finding` line of `lines` of a class [`CARRIED`](super::CARRIED) names marked [`FIELD`].
pub(super) fn mark(lines: &mut [Value]) {
    for l in lines.iter_mut().filter(|l| l["event"] == "finding") {
        let carried = l["class"]
            .as_str()
            .and_then(super::Class::of)
            .is_some_and(|c| super::CARRIED.contains(&c));
        if carried {
            l[FIELD] = json!(true);
        }
    }
}

// The findings of one batch's lines `own` marked [`FIELD`] that no `uncarried` line names: answered by their carry.
pub(super) fn held<'a>(own: &[&'a Value]) -> Vec<&'a Value> {
    let uncarried = |id: &Value| {
        own.iter()
            .any(|l| l["event"] == "uncarried" && l["id"] == *id)
    };
    own.iter()
        .filter(|l| l["event"] == "finding" && l[FIELD] == true && !uncarried(&l["id"]))
        .map(|l| &l["id"])
        .collect()
}

// Batch `batch`'s finding `id` UNCARRIED: its carry failed, so it is red again (the module's doc). One line, where none says so yet.
//
// # Errors
//
// The log that cannot be written.
pub fn uncarry(common: &Path, now: &str, batch: &str, id: &str) -> Result<(), String> {
    let log = super::read(common);
    let said = |l: &Value| l["event"] == "uncarried" && l["batch"] == batch && l["id"] == id;
    if log.iter().any(said) {
        return Ok(());
    }
    super::append(
        common,
        &[json!({"utc": now, "event": "uncarried", "batch": batch, "id": id})],
    )
}

// A carrying record's lock on its batch (the module's doc), held while this lives: dropped, or its process killed, it is free.
#[derive(Debug)]
pub struct Hold {
    pub(super) file: std::fs::File,
}

impl Drop for Hold {
    // Let go by `flock -u` and not by the close alone: a child that another thread forked before its exec holds a copy of the
    // descriptor, and the ended record would read live through it.
    fn drop(&mut self) {
        karo_os::tool::flock_released(&self.file);
    }
}

// Batch `batch`'s lock under the git common directory `common`.
fn lock(common: &Path, batch: &str) -> PathBuf {
    common
        .join(karo_text::names::LANE_DIR)
        .join(FIELD)
        .join(format!("{batch}.lock"))
}

// Batch `batch`'s lock waited for `wait` seconds; None where another holds it past them. A reader's look takes it as a [`Hold`] too, so
// that what it took for a moment is let go the same way.
fn take(common: &Path, batch: &str, wait: f64) -> std::io::Result<Option<Hold>> {
    let got = karo_os::tool::flock_within(&lock(common, batch), wait)?;
    Ok(got.map(|file| Hold { file }))
}

// Batch `batch`'s lock taken by its carrying record, waited for [`WAIT`] seconds.
//
// # Errors
//
// The lock another record of the batch holds past the wait, or one that cannot be taken.
pub(super) fn hold(common: &Path, batch: &str) -> Result<Hold, String> {
    hold_within(common, batch, WAIT)
}

// [`hold`] waited for `wait` seconds.
//
// # Errors
//
// [`hold`]'s.
pub(super) fn hold_within(common: &Path, batch: &str, wait: f64) -> Result<Hold, String> {
    let at = lock(common, batch);
    match take(common, batch, wait) {
        Ok(Some(held)) => Ok(held),
        Ok(None) => Err(format!("tier review: another record of {batch} holds {} past {wait} s - record the reply again once it ends", at.display())),
        Err(e) => Err(format!("tier review: {}: {e}", at.display())),
    }
}

// Whether a carrying record of `batch` holds its lock now (held through [`LIVE`]); a lock that cannot be read is none, its
// finding red (the module's doc).
pub(super) fn live(common: &Path, batch: &str) -> bool {
    live_within(common, batch, LIVE)
}

// [`live`], the lock seen held through `wait` seconds.
pub(super) fn live_within(common: &Path, batch: &str, wait: f64) -> bool {
    matches!(take(common, batch, wait), Ok(None))
}

// The `(batch, id)` of each finding of `log` marked [`FIELD`] that no `deferred`, `folded` or `uncarried` line closes: its carry
// not yet ended.
fn open(log: &[Value]) -> Vec<(String, String)> {
    let closed: BTreeSet<(&str, &str)> = log
        .iter()
        .filter(|l| {
            ["deferred", "folded", "uncarried"]
                .iter()
                .any(|e| l["event"] == *e)
        })
        .filter_map(|l| Some((l["batch"].as_str()?, l["id"].as_str()?)))
        .collect();
    log.iter()
        .filter(|l| l["event"] == "finding" && l[FIELD] == true)
        .filter_map(|l| Some((l["batch"].as_str()?, l["id"].as_str()?)))
        .filter(|k| !closed.contains(k))
        .map(|(b, i)| (b.to_owned(), i.to_owned()))
        .collect()
}

// Whether a batch's carrying record is live: [`live`], or a test's own answer.
pub(super) type Live<'a> = &'a dyn Fn(&str) -> bool;

// The `(batch, id)` of each finding of `log` whose carry STRANDED: open ([`open`]) and its batch's record not `live` - it ended before
// its carry did - or of batch `own`, whose lock the asking record holds: it read `log` after taking that lock and before writing its own
// marks, so every open carry of its batch there is a dead record's.
fn stranded(live: Live, log: &[Value], own: &str) -> Vec<(String, String)> {
    let found = open(log);
    let batches: BTreeSet<&str> = found.iter().map(|(b, _)| b.as_str()).collect();
    let dead: BTreeSet<&str> = batches
        .into_iter()
        .filter(|b| *b == own || !live(b))
        .collect();
    found
        .iter()
        .filter(|(b, _)| dead.contains(b.as_str()))
        .cloned()
        .collect()
}

// An `uncarried` line at `now` for each carry of `log` stranded ([`stranded`]), batch `own`'s among them: the next carrying record
// writes them, so no later read takes a lock for them.
pub(super) fn stranded_lines(live: Live, now: &str, log: &[Value], own: &str) -> Vec<Value> {
    stranded(live, log, own)
        .into_iter()
        .map(|(batch, id)| json!({"utc": now, "event": "uncarried", "batch": batch, "id": id}))
        .collect()
}

// `log` with the mark of each stranded carry ([`stranded`]) taken off, so its finding reads red.
pub(super) fn settle(live: Live, log: &mut [Value]) {
    let gone = stranded(live, log, "");
    for l in log.iter_mut().filter(|l| l["event"] == "finding") {
        let key = (
            l["batch"].as_str().unwrap_or_default().to_owned(),
            l["id"].as_str().unwrap_or_default().to_owned(),
        );
        if gone.contains(&key) {
            if let Some(o) = l.as_object_mut() {
                o.remove(FIELD);
            }
        }
    }
}
