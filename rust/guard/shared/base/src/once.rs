// PROCESS: GUARD_MESSAGE_TERSE.repeat_shortened
//
// A Stop guard's block is said in full once and then in one line, so that a standing block does not cost its whole text at every
// Stop. The first time, the refusal is said in full, with its fix command and its escape. While its text is unchanged, a repeat is
// `still: <its first 8 words> - unchanged since HH:MM` (UTC, the time it was said in full), and it is still a refusal. A changed
// text is said in full again. So is a block that returns after a Stop that passed without it: the first may by then be hours back,
// past a compaction, and its command must be there again.
//
// Each guard's last full block is kept, by the SHA-256 of its text, in one file a session, `<git dir>/karo-said/<session id>.json`,
// so a fixture's clone holds its own and sessions that share a clone never read each other's. A payload with no session id keeps
// nothing and says every block in full. So does a file that cannot be read or written: the short form saves words, and must never
// cost a refusal.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// How many of a block's words its one-line form repeats. GUESS: enough to name the block.
const WORDS: usize = 8;

// The session's file, `<git dir>/karo-said/<session id>.json`, its directory made; None for a payload with no session id.
#[must_use]
pub fn file(git_dir: &Path, input: &Value) -> Option<PathBuf> {
    if crate::state::field(input, "session_id").is_empty() {
        return None;
    }
    let dir = git_dir.join("karo-said").to_string_lossy().into_owned();
    Some(crate::state::session_file(input, Some(dir), "", "json"))
}

fn record(file: &Path) -> serde_json::Map<String, Value> {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

// The words to say for `guard`'s block `text` at `now` (seconds past the epoch). Where the block recorded for `guard` is this one,
// they are its one-line form; otherwise they are `text` itself, which is recorded.
#[must_use]
pub fn say(file: Option<&Path>, guard: &str, text: &str, now: i64) -> String {
    let Some(since) = repeat(file, guard, text, now) else {
        return text.to_owned();
    };
    let head: Vec<&str> = text.split_whitespace().take(WORDS).collect();
    format!(
        "still: {} - unchanged since {}",
        head.join(" "),
        hhmm(since)
    )
}

// When `guard`'s `text` was said in full, where it is the text recorded for `guard`; else None, and `text` is recorded as said at
// `now`. A guard whose repeat is a line of its own, or nothing, asks this and not [`say`].
#[must_use]
pub fn repeat(file: Option<&Path>, guard: &str, text: &str, now: i64) -> Option<i64> {
    let file = file?;
    let since = since(file, guard, text);
    if since.is_none() {
        note(file, guard, text, now);
    }
    since
}

// [`repeat`]'s question alone, recording nothing. What a guard says beside a call that another guard may still refuse is asked by this,
// and recorded by [`note`] once the call has passed (`karo_hooks::protocol::notice_once`).
#[must_use]
pub fn since(file: &Path, guard: &str, text: &str) -> Option<i64> {
    let hash = crate::sha256::hex(text.as_bytes());
    record(file)
        .get(guard)
        .filter(|k| k.get("hash").and_then(Value::as_str) == Some(hash.as_str()))
        .and_then(|k| k.get("since").and_then(Value::as_i64))
}

// Records `guard`'s `text` as said in full at `now`.
pub fn note(file: &Path, guard: &str, text: &str, now: i64) {
    let mut kept = record(file);
    let hash = crate::sha256::hex(text.as_bytes());
    kept.insert(guard.to_owned(), json!({"hash": hash, "since": now}));
    let _ = karo_os::file_swap::put(file, Value::Object(kept).to_string().as_bytes());
}

// `HH:MM` (UTC) of `at`, seconds past the epoch.
#[must_use]
pub fn hhmm(at: i64) -> String {
    let day = at.rem_euclid(86_400);
    format!("{:02}:{:02}", day / 3600, day % 3600 / 60)
}

// The `SessionStart` sources after which the context may no longer hold a block said in full (Claude Code's `source`: `compact` after
// a compaction, `clear` after `/clear`, `resume` on a resumed session); `startup` is a new session id, whose record is empty already.
const FORGETS: [&str; 3] = ["compact", "clear", "resume"];

// Removes the session's record at a `SessionStart` whose `source` is in [`FORGETS`], so that the next Stop says each block in full:
// after a compaction, the `still:` line alone would leave out the command that the full block carried.
pub fn forget(file: Option<&Path>, source: &str) {
    if let Some(file) = file.filter(|_| FORGETS.contains(&source)) {
        let _ = std::fs::remove_file(file);
    }
}

// A Stop that passed without `guard`'s block: its record dropped, so the block's return is said in full.
pub fn clear(file: Option<&Path>, guard: &str) {
    let Some(file) = file else {
        return;
    };
    let mut kept = record(file);
    if kept.remove(guard).is_some() {
        let _ = karo_os::file_swap::put(file, Value::Object(kept).to_string().as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{clear, file, forget, hhmm, repeat, say};

    const BLOCK: &str = "BLOCKED: a builder slot is free - 2 of 3 builders running (449 T341) - start the next: make task-start F=451 T=T90";

    // Asserts GUARD_MESSAGE_TERSE.repeat_shortened.
    #[test]
    fn a_block_is_said_once_then_summarized_until_it_changes_or_a_stop_passes_without_it() {
        let d = karo_os::tempdir::TempDir::new("guard-once");
        let f = file(&d, &json!({"session_id": "s/1"})).unwrap();
        assert_eq!(f, d.join("karo-said/s_1.json"));
        // 05:45 UTC on 2026-11-23
        let at = 1_795_412_700;
        assert_eq!(say(Some(&f), "set-down", BLOCK, at), BLOCK);
        let again = say(Some(&f), "set-down", BLOCK, at + 600);
        assert_eq!(
            again,
            "still: BLOCKED: a builder slot is free - 2 - unchanged since 05:45"
        );
        // another guard's block is its own
        assert_eq!(say(Some(&f), "finished-run", "A RUN", at), "A RUN");
        assert!(say(Some(&f), "finished-run", "A RUN", at).starts_with("still: A RUN - "));
        // a changed block is said in full, and is the one kept
        let changed = BLOCK.replace("2 of 3", "1 of 3");
        assert_eq!(say(Some(&f), "set-down", &changed, at + 900), changed);
        assert!(say(Some(&f), "set-down", &changed, at + 960).ends_with("since 06:00"));
        // a Stop without the block: its return is said in full; clearing what is not kept keeps the rest
        clear(Some(&f), "set-down");
        clear(Some(&f), "set-down");
        assert_eq!(say(Some(&f), "set-down", &changed, at), changed);
        assert!(say(Some(&f), "finished-run", "A RUN", at).starts_with("still: "));
    }

    // Asserts GUARD_MESSAGE_TERSE.repeat_shortened.
    #[test]
    fn repeat_gives_the_time_an_unchanged_text_was_said_and_records_a_changed_one() {
        let d = karo_os::tempdir::TempDir::new("guard-once-repeat");
        let f = file(&d, &json!({"session_id": "s1"})).unwrap();
        assert_eq!(repeat(Some(&f), "clone-sync", "MID", 60), None);
        assert_eq!(repeat(Some(&f), "clone-sync", "MID", 900), Some(60));
        assert_eq!(repeat(Some(&f), "clone-sync", "OTHER", 960), None);
        assert_eq!(repeat(Some(&f), "clone-sync", "OTHER", 990), Some(960));
        assert_eq!(repeat(None, "clone-sync", "MID", 0), None);
        assert_eq!(hhmm(3_660), "01:01");
    }

    // Asserts GUARD_MESSAGE_TERSE.repeat_shortened.
    #[test]
    fn a_compaction_clear_or_resume_forgets_the_record_and_a_startup_keeps_it() {
        let d = karo_os::tempdir::TempDir::new("guard-once-forget");
        let f = file(&d, &json!({"session_id": "s1"})).unwrap();
        for source in ["compact", "clear", "resume"] {
            assert_eq!(say(Some(&f), "set-down", BLOCK, 0), BLOCK);
            forget(Some(&f), "startup");
            forget(Some(&f), "");
            assert!(say(Some(&f), "set-down", BLOCK, 0).starts_with("still: "));
            forget(Some(&f), source);
            assert!(!f.exists(), "{source}");
        }
        // nothing kept, or no session: nothing to forget
        forget(Some(&f), "compact");
        forget(None, "compact");
        assert_eq!(say(Some(&f), "set-down", BLOCK, 0), BLOCK);
    }

    // Asserts GUARD_MESSAGE_TERSE.repeat_shortened.
    #[test]
    fn no_session_or_an_unreadable_record_says_the_block_in_full() {
        let d = karo_os::tempdir::TempDir::new("guard-once-none");
        assert_eq!(file(&d, &json!({})), None);
        assert_eq!(say(None, "set-down", BLOCK, 0), BLOCK);
        assert_eq!(say(None, "set-down", BLOCK, 0), BLOCK);
        clear(None, "set-down");
        // a record that is not an object, or a directory where the file would be, keeps nothing
        let f = d.join("said.json");
        std::fs::write(&f, "[1]").unwrap();
        assert_eq!(say(Some(&f), "set-down", BLOCK, 0), BLOCK);
        let dir = d.join("a-directory");
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(say(Some(&dir), "set-down", BLOCK, 0), BLOCK);
        assert_eq!(say(Some(&dir), "set-down", BLOCK, 0), BLOCK);
    }
}
