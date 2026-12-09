//! The claim map and the sessions directory as `clone-sync-hooks` reads them: a clone forbidden by name, the edit misrouted to
//! another session's clone, and a live session's claim (moved out of `clone_sync_hooks.rs` by 477 T324, at the 1,000-line bar).

use std::path::Path;

use serde_json::Value;

use super::Ctx;
use crate::protocol::Answer;

/// A clone named after a repository, never a session's (`forbidden_clone`).
pub(super) fn forbidden(path: &Path, main: &Path) -> bool {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    name == "gm-assistant"
        || main
            .file_name()
            .is_some_and(|m| m.to_string_lossy() == name)
}

thread_local! {
    /// The listings of the sessions directory made on this thread, for the test that pins them (451 T386).
    pub(super) static LISTINGS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// The git subcommands asked on this thread, for the test that pins a clean Edit's calls (477 T324).
    /// PROCESS: NONE (a test count)
    #[cfg(test)]
    pub(super) static GITS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The claim files opened on this thread, for the same test (477 T324).
    /// PROCESS: NONE (a test count)
    #[cfg(test)]
    pub(super) static CLAIMS_READ: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The sessions directory as one decision reads it: each parsed record with its file's stem, in the listing's order.
///
/// WHY (451 T386): `pid_of` listed and parsed the directory on each call, and a clean clone's edit called it for the dispatcher's
/// fork, `parked_by` listed it again, and `pid_of` again for each claim of the clone - 131 claims, 9,546 opens, 147 ms a clean
/// edit, measured 2026-11-26 (`docs/records/measurements/2026-11-26/edit-hook/t373-results.md`, lever D). One listing a decision, every
/// verdict as before: the first record naming a session still gives its pid. Do not list the directory per claim again.
pub(super) struct Sessions(pub(super) Vec<(String, Value)>);

impl Sessions {
    pub(super) fn read(dir: &Path) -> Self {
        LISTINGS.with(|n| n.set(n.get() + 1));
        Self(
            std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .filter_map(|p| {
                    let d = serde_json::from_str(&std::fs::read_to_string(&p).ok()?).ok()?;
                    let stem = p.file_stem().unwrap_or_default().to_string_lossy();
                    Some((stem.into_owned(), d))
                })
                .collect(),
        )
    }

    /// The pid of the process backing session `sid`: its record names it, and the record's file name is the pid.
    fn pid_of(&self, sid: &str) -> Option<String> {
        self.0
            .iter()
            .find(|(_, d)| ids(d).iter().any(|i| i == sid))
            .map(|(p, _)| p.clone())
            .filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
    }
}

/// A record's field `k` as text, "" where it is missing.
pub(super) fn text(d: &Value, k: &str) -> String {
    d.get(k).and_then(Value::as_str).unwrap_or("").to_owned()
}

/// A record's three session ids, "" for each it lacks.
pub(super) fn ids(d: &Value) -> [String; 3] {
    ["id", "sessionId", "session_id"].map(|k| text(d, k))
}

/// A process's arguments, or none when it has ended.
pub(super) fn args_of(pid: &str) -> Vec<String> {
    std::fs::read(format!("/proc/{pid}/cmdline"))
        .map(|c| {
            String::from_utf8_lossy(&c)
                .split('\0')
                .filter(|a| !a.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Whether a live process backs session `sid` (`sid_is_live`): its sessions json's file name is its pid, and that pid runs claude.
pub(super) fn sid_is_live(sid: &str, sessions: &Sessions) -> bool {
    sessions
        .pid_of(sid)
        .is_some_and(|p| args_of(&p).join(" ").contains("claude"))
}

/// The session `sid` was forked from, or "": a background job Claude Code starts from an interactive session runs as
/// `--fork-session --resume <the parent's transcript or id>`, and the parent - still live, and claiming the same clone - is its
/// dispatcher, as `L7R_DISPATCHER` names a page session's (feature 449 T162: T147's port agent was refused in its own clone by
/// the interactive session that launched it, which nothing had named).
pub(super) fn forked_from(sid: &str, sessions: &Sessions) -> String {
    let args = sessions
        .pid_of(sid)
        .map(|p| args_of(&p))
        .unwrap_or_default();
    if !args.iter().any(|a| a == "--fork-session") {
        return String::new();
    }
    args.iter()
        .position(|a| a == "--resume")
        .and_then(|i| args.get(i + 1))
        .map(|r| {
            let leaf = r.rsplit('/').next().unwrap_or(r);
            leaf.strip_suffix(".jsonl").unwrap_or(leaf).to_owned()
        })
        .unwrap_or_default()
}

/// The session that parked `sid`'s job, or "": a job Claude Code runs in the background (a record of `kind: bg`) runs as `claude
/// bg-spare --bg-spare <socket>`, whose command line names no parent and whose `jobs/<jobId>/state.json` names only itself, and the
/// session it was parked from - still live, and claiming the same clone - names the job as its own record's `parkedJobId` (feature 451
/// T62: the job's builders, its in-process subagents carrying its session id, were refused on the first edit of a clean clone by the
/// interactive session that parked it, measured 2026-11-21). One pass over the records; a `jobId` or `parkedJobId` that is empty
/// matches nothing, or every session that parked nothing would be every other's dispatcher.
pub(super) fn parked_by(sid: &str, sessions: &Sessions) -> String {
    let records = || sessions.0.iter().map(|(_, d)| d);
    let jobs: Vec<String> = records()
        .filter(|d| !sid.is_empty() && ids(d).iter().any(|i| i == sid))
        .map(|d| text(d, "jobId"))
        .filter(|j| !j.is_empty())
        .collect();
    records()
        .find(|d| jobs.contains(&text(d, "parkedJobId")))
        .and_then(|d| ids(d).into_iter().find(|i| !i.is_empty()))
        .unwrap_or_default()
}

/// The edit's clone refused where it is forbidden, another session's by name, or another live session's claim.
pub(super) fn misrouted(
    cx: &Ctx,
    clone: &Path,
    canon: Option<&Path>,
    sid: &str,
    sessions: &std::cell::OnceCell<Sessions>,
) -> Option<Answer> {
    let base = |p: &Path| {
        p.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    if let Some(c) = canon.filter(|c| forbidden(c, &cx.main)) {
        cx.block("forbidden-name-unnamed", clone);
        return Some(Answer::Refuse(format!(
            "BLOCKED: this session has no distinct name - it resolves to the FORBIDDEN '.clones/{}' (a repository's name, not a session \
workspace). Ask the GM to /rename this session to something distinct, then work in .clones/<that-name>.   (CLAUDE.md 'Worktrees' - \
forbidden clone names)",
            base(c)
        )));
    }
    if forbidden(clone, &cx.main) {
        cx.block("forbidden-name", clone);
        let resolves = canon
            .map(|c| format!(" (this session resolves to {})", c.display()))
            .unwrap_or_default();
        return Some(Answer::Refuse(format!(
            "BLOCKED: '.clones/{}' is a FORBIDDEN clone name (a repository's name, not a session). Work in .clones/<your-session-name>{resolves}. \
  (CLAUDE.md 'Worktrees' - forbidden clone names)",
            base(clone)
        )));
    }
    if let Some(c) = canon.filter(|c| *c != clone) {
        cx.block("name-routing", clone);
        let (m, c) = (cx.main.display(), c.display());
        return Some(Answer::Refuse(format!(
            "BLOCKED: this session's clone is {c} (resolved from its session name); the edit targets {}. Two sessions must never share a \
working tree. Work in {c} - if it does not exist: git clone {m} {c} && cd {c} && git config user.name \
\"$(git -C {m} config user.name)\" && git config user.email \"$(git -C {m} config user.email)\" && scripts/sync-with-main.sh sync-in   \
(CLAUDE.md 'Worktrees' - name-routing guard)",
            clone.display()
        )));
    }
    let other = live_claim(cx, clone, sid, sessions)?;
    cx.block("live-claim", clone);
    Some(Answer::Refuse(format!(
        "BLOCKED: {} is already occupied by another live session ({other}) - two sessions must not share a working tree. Ask the GM to /rename \
one session distinctly and use its own clone.   (CLAUDE.md 'Worktrees' - claim backstop)",
        clone.display()
    )))
}

/// The live session, neither `sid` nor its dispatcher, whose claim in the claim map names `clone`; None for a session with no id.
///
/// WHY (477 T324): the claim map holds every session's claim ever made (2,869 files, 1,289 non-empty, 477 T300's probe) and was
/// read whole, each non-empty claim opened (0.05-0.23 s at load 30-50), where only a live session's claim can refuse - and the
/// sessions directory, listed here anyway for the dispatcher, names every live one. So the claims read are the listed sessions'
/// alone, each opened only once its session is live: the same sessions refused, a dead one's claim never opened.
// GUARD_EDIT_OK: 477 T324 - fixing a slow guard: only the live sessions' claims read, the same sessions refused
pub(super) fn live_claim(
    cx: &Ctx,
    clone: &Path,
    sid: &str,
    sessions: &std::cell::OnceCell<Sessions>,
) -> Option<String> {
    // `shared::env`: a test reads its own environment, never a session's export (feature 451 T32)
    let listed = || sessions.get_or_init(|| Sessions::read(&cx.session.sessions_dir));
    let mut dispatcher = crate::shared::env::var("L7R_DISPATCHER");
    if dispatcher.is_empty() {
        dispatcher = forked_from(sid, listed());
    }
    if dispatcher.is_empty() {
        dispatcher = parked_by(sid, listed());
    }
    if sid.is_empty() {
        return None;
    }
    let (map, want) = (cx.mapdir(), clone.to_string_lossy());
    let mut asked: Vec<String> = Vec::new();
    let ids = listed().0.iter().flat_map(|(_, d)| ids(d));
    ids.into_iter().find(|other| {
        // a claim's file is named by its session's id: a dot file, or a name with a separator, was never one
        let named = !other.is_empty() && !other.starts_with('.') && !other.contains('/');
        let fresh = named && other != sid && *other != dispatcher && !asked.contains(other);
        if fresh {
            asked.push(other.clone());
        }
        fresh && sid_is_live(other, listed()) && {
            #[cfg(test)]
            CLAIMS_READ.with(|n| n.set(n.get() + 1));
            std::fs::read_to_string(map.join(other)).ok().as_deref() == Some(want.as_ref())
        }
    })
}
