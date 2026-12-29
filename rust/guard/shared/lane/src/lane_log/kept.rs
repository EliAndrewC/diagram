// The lines of a log that a reader needs, kept so that a read costs only what the log grew by. This is the lane's reader over the index of
// [`karo_base::kept_file`], which holds the index's rules; it stands beside the tail reader, which it asks first, and the parse it ends
// with.

use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use super::tail::Rows;
use super::DoneLines;

// The lines of `file` holding one of `tokens` (as [`super::lines_with`] keeps them), parsed in order; the index of them kept under
// `common`'s [`CACHE`](karo_base::kept_file::CACHE) and folded over only the bytes appended since. A `done` line of the pool's log comes
// without its `built_on`. None for a missing file.
#[must_use]
pub fn lines_kept(file: &Path, common: &Path, tokens: &[&str]) -> Vec<Value> {
    super::note_parsed(file);
    if let Some(kept) = super::tail::lines_holding(file, tokens) {
        return kept;
    }
    // what a hand-in was built on is asked of [`super::built`] alone, so an older `done` line's list is not read from disk here
    let list = file.ends_with(karo_text::names::POOL_LOG);
    super::parse_lines(&karo_base::kept_file::text_kept_without(
        file,
        common,
        tokens,
        list.then_some("built_on"),
    ))
}

// The lines of the pool's log under `common` holding one of `tokens`, as [`lines_kept`] keeps them.
#[must_use]
pub fn pool_lines(common: &Path, tokens: &[&str]) -> Vec<Value> {
    lines_kept(&common.join(karo_text::names::POOL_LOG), common, tokens)
}

// The lines of the pool's log under `common` that its hand-ins, their kinds and the moots are read from ([`super::hand_ins`],
// [`super::mooted`]). WHY: one hand-in asked these several times over of a log of 50 MB, parsing every line of it each time.
#[must_use]
pub fn hand_in_lines(common: &Path) -> Vec<Value> {
    let [done, take, make, adopt, brief] = super::DONE_LINES_READ;
    pool_lines(common, &[done, take, make, adopt, brief, "\"moot\""])
}

// The name the pool's [`DoneLines`] fold is kept under: a change to its shape or its reading bumps the number, and every kept
// fold is folded afresh.
const DONE_LINES_FOLD: &str = "done-lines-2";

// The fold of the pool's log under `common`, its `done` lines and the briefs' kinds, over only the lines appended since the last reading
// of any process ([`karo_base::kept_file::folded`]).
#[must_use]
pub fn done_lines(common: &Path) -> DoneLines {
    let log = common.join(karo_text::names::POOL_LOG);
    karo_base::kept_file::folded(
        &log,
        common,
        DONE_LINES_FOLD,
        &super::DONE_LINES_READ,
        DoneLines::fold,
    )
}

// The lines of the lane's log under `common` that settle whether a change is ejected and name its repair ([`super::ejected_task`]).
#[must_use]
pub fn fate_lines(common: &Path) -> Vec<Value> {
    let tokens = ["\"eject\"", "\"landed\""];
    lines_kept(&super::write::path(common), common, &tokens)
}

// [`lines_kept`] shared: while the logs are kept parsed ([`super::tail::enable`]), the kept rows themselves, not a copy. They hold the
// lines with none of `tokens` too, which the caller's readers pass over ([`super::lines_with`]). WHY: a runner's sweeps ask at every poll,
// from several threads, and nearly every line holds a token, so each copy was a second log of over 100 MB.
#[must_use]
pub fn rows_kept(file: &Path, common: &Path, tokens: &[&str]) -> Arc<Rows> {
    if super::tail::on() {
        return super::tail::rows(file);
    }
    Arc::new(lines_kept(file, common, tokens).into())
}

// The fields of the lane's lines that [`lines_slim`] leaves out: words for a session and paths, long, that neither a hand-in's state nor a
// repair's is read from.
const UNREAD: [&str; 4] = ["line", "appended", "cmd", "report"];

// [`lines_kept`] for a process that holds the lines beside much else, each without its [`UNREAD`] fields and in no more memory than it
// needs: a parsed object's room doubles as it grows, which was a sixth of the lane's lines' memory (2026-12-24).
#[must_use]
pub fn lines_slim(file: &Path, common: &Path, tokens: &[&str]) -> Vec<Value> {
    super::parse_by(&karo_base::kept_file::text_kept(file, common, tokens), slim)
}

// A part's objects, each less its [`UNREAD`] fields and copied, since a copy takes its exact room.
fn slim(part: &str) -> Vec<Value> {
    let less = |mut v: Value| {
        if let Some(o) = v.as_object_mut() {
            o.retain(|k, _| !UNREAD.contains(&k.as_str()));
        }
        v.clone()
    };
    let parsed = part
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok());
    parsed.filter(Value::is_object).map(less).collect()
}

#[cfg(test)]
mod tests;
