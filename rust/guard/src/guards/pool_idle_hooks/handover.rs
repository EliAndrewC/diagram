//! THE HANDOVER RULE (feature 470 T59): the coordinating session's Stop past the knob `handover-at` (`shared::tiers::handover_at`,
//! a GUESS of 200k tokens) is held until `make coordinator-handover` has written the state a fresh session restarts from
//! (`shared::handover`). WHY: on 2026-12-02 the session's context stood at 400k-590k tokens, re-read on every call, cache reads
//! 87-93% of its input-equivalent cost (the reviewer notes' fiftieth entry). Held ONCE a session: a handover it wrote at the
//! threshold or past it passes every later Stop - the restart (`/clear`) is the GM's, and the fresh session's `SessionStart` is handed the
//! handover file (`resume`, 470 T87), once.
//!
//! Every coordinator Stop also notes the session's id, transcript and context (`shared::handover::note`): only a hook's payload names
//! the transcript, and `make coordinator-handover`, which reads the GM's messages from it, is a `make` run with none.
//!
//! IT DOES NOT FIRE, NOR NOTES, in any session that is not the coordinator (review f199): a subagent (its payload's `agent_id`), a
//! page session (a top-level `claude -p` of the clone carrying `L7R_PAGE_SESSION`, `pages::runner::work`), a session whose clone
//! has no builder's pool tree (no feature's coordinator, as the pool rule's `judge`), and where the pool names the coordinator's
//! tree, a session standing in any other tree (review f201; `coordinates`) - a page session's Stop noted would overwrite
//! the coordinator's `session.json`, and its handover be written from the wrong transcript. Nor outside a clone, on a transcript whose context cannot be read (a guard
//! that cannot see the context does not guess it, as `context_cap_hooks`), or below the knob. THE ESCAPE: a line of the final
//! message that STARTS `HANDOVER_OK: <reason of two words or more>`, recorded.
// GUARD_EDIT_OK: feature 470 T59 - adding a rule, the coordinator handover Stop rule past handover-at
// GUARD_EDIT_OK: feature 470 T59 review f199 - a page session and a clone with no builder's tree pass unnoted

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::{re, reason};
use crate::shared::escape::enough;
use crate::shared::handover::{self, Seen};
use crate::shared::state::field;

/// A page session's environment marker (`make page-session`'s runner sets it): a top-level session that is no coordinator.
const PAGE_SESSION: &str = "L7R_PAGE_SESSION";

/// The escape's token.
pub(crate) const TOKEN: &str = "HANDOVER_OK";

/// The escape, which STARTS its line, its reason captured.
static ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*HANDOVER_OK[ \t]*[=:][ \t]*(.*)$"));

/// What the handover rule says of one stop.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Handover {
    /// Not held, nothing recorded.
    Quiet,
    /// Not held, recorded: the escape's reason.
    Escaped(String),
    /// The escape with no reason: held.
    NoReason,
    /// Held: the context and the threshold it passed.
    Held { tokens: u64, at: u64 },
}

/// The verdict on one stop of the session whose clone's git common directory is `common`, at `now` (seconds since the epoch).
pub(crate) fn judge_handover(
    input: &Value,
    common: Option<&Path>,
    here: Option<&Path>,
    now: u64,
) -> Handover {
    let Some(common) = coordinator(input, common, here) else {
        return Handover::Quiet;
    };
    let transcript = field(input, "transcript_path");
    let Some(tokens) = crate::shared::context::context(Path::new(transcript)) else {
        return Handover::Quiet;
    };
    let session = field(input, "session_id");
    handover::note(
        common,
        &Seen {
            session: session.to_owned(),
            transcript: transcript.to_owned(),
            tokens,
            utc: handover::utc(now),
        },
    );
    let at = crate::shared::tiers::handover_at(common);
    if tokens < at || handover::handed_over(common, session, at) {
        return Handover::Quiet;
    }
    match reason(&ESCAPE, field(input, "last_assistant_message")) {
        Some(why) if enough(&why) => Handover::Escaped(why),
        Some(_) => Handover::NoReason,
        None => Handover::Held { tokens, at },
    }
}

/// Whether the session standing in the tree `here` coordinates the repository whose git common directory is `common`: its pool
/// holds a tree other than the coordinator's, and where the pool names the coordinator's tree (the new layout, every tree sharing
/// one git directory and one pool), `here` is that tree (review f201: a session started by hand in a review, pages, builder's, lane
/// or check tree is no coordinator). A pool naming none, an old-layout clone's, keeps the rule as it was.
// GUARD_EDIT_OK: feature 470 T88 - review f201, the coordinator told by the pool's coordinator entry
fn coordinates(common: &Path, here: Option<&Path>) -> bool {
    let pool = crate::shared::builder_pool::read_all(common);
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    pool.iter().any(|t| !t.coordinator())
        && pool
            .iter()
            .find(|t| t.coordinator())
            .is_none_or(|c| here.is_some_and(|h| real(h) == real(&c.tree)))
}

/// The git common directory where the session of `input`, standing in `here`, is the coordinator: no subagent, no page session
/// (review f199), and `coordinates` holds (review f201). The Stop rule and the `SessionStart` hand-off ask the same.
fn coordinator<'a>(
    input: &Value,
    common: Option<&'a Path>,
    here: Option<&Path>,
) -> Option<&'a Path> {
    if !field(input, "agent_id").is_empty()
        || crate::shared::env::opt(PAGE_SESSION).is_some_and(|s| !s.is_empty())
    {
        return None;
    }
    common.filter(|c| coordinates(c, here))
}

/// THE FRESH SESSION IS HANDED ITS HANDOVER (470 T87): a coordinator's `SessionStart` after `/clear` is told the latest handover file
/// not yet handed to one and still its writer's last state (`shared::handover::take`, review f212), in place of the GM pasting the line `make coordinator-handover` printed (T59 left
/// that manual). Only at source `clear`, the restart the Stop rule asks for: a compaction or a resume keeps its own context, and a
/// fresh `claude` start may be any session of the clone.
pub(crate) fn resume(input: &Value, common: Option<&Path>, here: Option<&Path>) -> Option<String> {
    if field(input, "source") != "clear" {
        return None;
    }
    let file = handover::take(coordinator(input, common, here)?)?;
    Some(format!(
        "pool-idle: the coordinator handed over before this /clear. Read {} whole and resume coordinating from it.\n",
        file.display()
    ))
}

/// The block a held stop reads; none where it passes.
pub(crate) fn handover_refusal(said: &Handover) -> Option<String> {
    match said {
        Handover::Quiet | Handover::Escaped(_) => None,
        Handover::NoReason => Some(format!(
            "pool-idle: {TOKEN} with no reason. Start a line with: {TOKEN}: <why not now, two words or more>\n"
        )),
        Handover::Held { tokens, at } => Some(format!(
            "pool-idle: the session's context is {}k tokens, past handover-at ({}k). Before this turn ends run:\n  make coordinator-handover\nand end the turn asking the GM to /clear (the fresh session is handed the file at its start).\nOr start a line of your final message with: {TOKEN}: <why not now, two words or more>\n",
            tokens / 1000,
            at / 1000
        )),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::{json, Value};

    use super::{handover_refusal, judge_handover, resume, Handover};
    use crate::shared::handover;
    use crate::shared::tempdir::TempDir;

    /// A transcript whose last call read `tokens`.
    fn transcript(dir: &Path, tokens: u64) -> String {
        let path = dir.join("s1.jsonl");
        let row = json!({"type": "assistant", "message": {"usage": {"input_tokens": tokens, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0}}});
        std::fs::write(&path, format!("{row}\n")).unwrap();
        path.display().to_string()
    }

    /// A clone's git common directory whose pool holds one builder's tree: a feature's coordinator's clone.
    fn pooled(dir: &Path) -> std::path::PathBuf {
        let common = dir.join(".git");
        std::fs::create_dir_all(&common).unwrap();
        let pool =
            json!({"trees": [{"tree": dir.join("c-b1"), "feature": "", "tasks": [], "since": ""}]});
        std::fs::write(common.join("builder-pool.json"), pool.to_string()).unwrap();
        common
    }

    fn stop(transcript: &str, message: &str) -> Value {
        json!({"hook_event_name": "Stop", "session_id": "s1", "transcript_path": transcript, "last_assistant_message": message})
    }

    #[test]
    fn a_stop_past_the_threshold_is_held_until_the_session_has_handed_over() {
        let t = TempDir::new("guard-handover-held");
        let common = pooled(t.path());
        let path = transcript(t.path(), 250_000);
        let said = judge_handover(&stop(&path, "Done."), Some(&common), None, 1_764_705_600);
        assert_eq!(
            said,
            Handover::Held {
                tokens: 250_000,
                at: 200_000
            }
        );
        assert_eq!(
            handover_refusal(&said).unwrap(),
            "pool-idle: the session's context is 250k tokens, past handover-at (200k). Before this turn ends run:\n  make coordinator-handover\nand end the turn asking the GM to /clear (the fresh session is handed the file at its start).\nOr start a line of your final message with: HANDOVER_OK: <why not now, two words or more>\n"
        );
        // the Stop noted the session for the command
        let seen = handover::seen(&common).unwrap();
        assert_eq!(
            (seen.session.as_str(), seen.tokens, seen.utc.as_str()),
            ("s1", 250_000, "2025-12-02T20:00:00Z")
        );
        // once handed over at the threshold or past it, it passes
        handover::logged(&common, &json!({"session": "s1", "tokens": 240_000})).unwrap();
        assert_eq!(
            judge_handover(&stop(&path, "x"), Some(&common), None, 0),
            Handover::Quiet
        );
    }

    #[test]
    fn the_escape_a_subagent_no_clone_an_unread_context_and_a_small_one_pass() {
        let t = TempDir::new("guard-handover-pass");
        let common = pooled(t.path());
        let path = transcript(t.path(), 250_000);
        let said = judge_handover(
            &stop(&path, "HANDOVER_OK: the GM is mid-review"),
            Some(&common),
            None,
            0,
        );
        assert_eq!(said, Handover::Escaped("the GM is mid-review".to_owned()));
        assert_eq!(handover_refusal(&said), None);
        let said = judge_handover(&stop(&path, "HANDOVER_OK: soon"), Some(&common), None, 0);
        assert_eq!(said, Handover::NoReason);
        assert!(handover_refusal(&said)
            .unwrap()
            .starts_with("pool-idle: HANDOVER_OK with no reason."));
        let mut sub = stop(&path, "x");
        sub["agent_id"] = json!("a1");
        assert_eq!(
            judge_handover(&sub, Some(&common), None, 0),
            Handover::Quiet
        );
        assert_eq!(
            judge_handover(&stop(&path, "x"), None, None, 0),
            Handover::Quiet
        );
        let gone = t.path().join("none.jsonl").display().to_string();
        assert_eq!(
            judge_handover(&stop(&gone, "x"), Some(&common), None, 0),
            Handover::Quiet
        );
        let small = transcript(t.path(), 120_000);
        assert_eq!(
            judge_handover(&stop(&small, "x"), Some(&common), None, 0),
            Handover::Quiet
        );
        assert_eq!(handover_refusal(&Handover::Quiet), None);
    }

    /// 470 T87: after `/clear` the coordinator's fresh session is handed the latest handover file once - a `SessionStart` of source
    /// `clear` in a clone with a builder's tree; never twice, never at another source, a page session or a clone with no pool.
    #[test]
    fn a_fresh_coordinator_after_clear_is_handed_the_latest_handover_once() {
        let t = TempDir::new("guard-handover-resume");
        let common = pooled(t.path());
        let start = |source: &str| json!({"hook_event_name": "SessionStart", "session_id": "s2", "source": source});
        // no handover written: nothing said
        assert_eq!(resume(&start("clear"), Some(&common), None), None);
        let file = t.path().join("20261204T100000Z.md");
        std::fs::write(&file, "# handover").unwrap();
        handover::logged(
            &common,
            &json!({"session": "s1", "tokens": 250_000, "file": file}),
        )
        .unwrap();
        noted(&common, 252_000);
        // a compaction, a resume or a fresh start is no restart from a handover; a page session and a poolless clone are no coordinator
        for source in ["compact", "resume", "startup"] {
            let said = resume(&start(source), Some(&common), None);
            assert_eq!(said, None, "{source}");
        }
        assert_eq!(resume(&start("clear"), None, None), None);
        let bare = t.path().join("bare/.git");
        std::fs::create_dir_all(&bare).unwrap();
        assert_eq!(resume(&start("clear"), Some(&bare), None), None);
        crate::shared::env::set("L7R_PAGE_SESSION", "page-1");
        let page = resume(&start("clear"), Some(&common), None);
        crate::shared::env::unset("L7R_PAGE_SESSION");
        assert_eq!(page, None);
        assert_eq!(
            resume(&start("clear"), Some(&common), None).unwrap(),
            format!("pool-idle: the coordinator handed over before this /clear. Read {} whole and resume coordinating from it.\n", file.display())
        );
        // taken once: a later /clear is handed nothing until a new handover is written
        assert_eq!(resume(&start("clear"), Some(&common), None), None);
        // a handover whose file is gone is handed to no one
        let gone = t.path().join("gone.md");
        handover::logged(
            &common,
            &json!({"session": "s1", "tokens": 252_000, "file": gone}),
        )
        .unwrap();
        assert_eq!(resume(&start("clear"), Some(&common), None), None);
    }

    /// `session.json` noting the coordinator `s1` at `tokens`, as its Stop does.
    fn noted(common: &Path, tokens: u64) {
        let seen = handover::Seen {
            session: "s1".to_owned(),
            transcript: "x".to_owned(),
            tokens,
            utc: String::new(),
        };
        handover::note(common, &seen);
    }

    /// Review f212: a handover followed by later Stops of the session that wrote it - each passing, the session handed over - is
    /// no longer its last state, so the `/clear` after them is handed nothing; one just past the handover's own Stop still is.
    #[test]
    fn a_handover_followed_by_later_stops_is_handed_to_no_fresh_session() {
        let t = TempDir::new("guard-handover-stale");
        let common = pooled(t.path());
        let clear =
            json!({"hook_event_name": "SessionStart", "session_id": "s2", "source": "clear"});
        let file = t.path().join("20261204T054043Z.md");
        std::fs::write(&file, "# handover").unwrap();
        handover::logged(
            &common,
            &json!({"session": "s1", "tokens": 285_000, "file": file}),
        )
        .unwrap();
        let path = transcript(t.path(), 290_000);
        assert_eq!(
            judge_handover(&stop(&path, "Done."), Some(&common), None, 0),
            Handover::Quiet
        );
        let path = transcript(t.path(), 334_000);
        assert_eq!(
            judge_handover(&stop(&path, "Done."), Some(&common), None, 0),
            Handover::Quiet
        );
        assert_eq!(resume(&clear, Some(&common), None), None);
        transcript(t.path(), 290_000);
        assert_eq!(
            judge_handover(&stop(&path, "Done."), Some(&common), None, 0),
            Handover::Quiet
        );
        assert!(resume(&clear, Some(&common), None).is_some());
    }

    /// Review f199: a page session (its `L7R_PAGE_SESSION`) and a session of a clone with no builder's tree are no coordinator -
    /// past the threshold they pass, and neither overwrites the coordinator's noted session.
    #[test]
    fn a_page_session_and_a_session_of_a_clone_with_no_pool_pass_unnoted() {
        let t = TempDir::new("guard-handover-not-coordinator");
        let common = pooled(t.path());
        let path = transcript(t.path(), 250_000);
        crate::shared::env::set("L7R_PAGE_SESSION", "page-1");
        let said = judge_handover(&stop(&path, "Done."), Some(&common), None, 0);
        crate::shared::env::unset("L7R_PAGE_SESSION");
        assert_eq!(said, Handover::Quiet);
        assert!(handover::seen(&common).is_none());
        // a clone whose git directory holds no pool, and one whose pool holds only the coordinator's own tree
        let bare = t.path().join("bare/.git");
        std::fs::create_dir_all(&bare).unwrap();
        assert_eq!(
            judge_handover(&stop(&path, "Done."), Some(&bare), None, 0),
            Handover::Quiet
        );
        assert!(handover::seen(&bare).is_none());
        let pool = json!({"trees": [{"tree": "/c", "feature": "", "tasks": [crate::shared::builder_pool::COORDINATOR], "since": ""}]});
        std::fs::write(bare.join("builder-pool.json"), pool.to_string()).unwrap();
        assert_eq!(
            judge_handover(&stop(&path, "Done."), Some(&bare), None, 0),
            Handover::Quiet
        );
        assert!(handover::seen(&bare).is_none());
        // the coordinator's own stop is still held and noted
        assert!(matches!(
            judge_handover(&stop(&path, "Done."), Some(&common), None, 0),
            Handover::Held { .. }
        ));
        assert!(handover::seen(&common).is_some());
    }

    /// Review of 213eea3cda, f201: in the live layout every tree shares one git directory and one pool, which names the
    /// coordinator's tree - a top-level session in any other tree (a review or pages tree, a builder's, the lane's) is no
    /// coordinator: past the threshold it passes unnoted; only the session standing in the coordinator entry's tree is held.
    #[test]
    fn a_session_in_a_tree_not_the_pools_coordinator_entry_passes_unnoted() {
        let t = TempDir::new("guard-handover-other-tree");
        let common = t.path().join(".git");
        std::fs::create_dir_all(&common).unwrap();
        let coordinator = t.path().join("coordinator");
        let review = t.path().join("review");
        std::fs::create_dir_all(&coordinator).unwrap();
        std::fs::create_dir_all(&review).unwrap();
        let (b1, land) = (t.path().join("b1"), t.path().join("land"));
        let pool = json!({"trees": [
            {"tree": b1, "feature": "", "tasks": [], "since": ""},
            {"tree": land, "feature": "", "tasks": [crate::shared::builder_pool::LANE], "since": ""},
            {"tree": coordinator, "feature": "", "tasks": [crate::shared::builder_pool::COORDINATOR], "since": ""},
        ]});
        std::fs::write(common.join("builder-pool.json"), pool.to_string()).unwrap();
        let path = transcript(t.path(), 250_000);
        for other in [
            Some(review.as_path()),
            Some(b1.as_path()),
            Some(land.as_path()),
            None,
        ] {
            let said = judge_handover(&stop(&path, "Done."), Some(&common), other, 0);
            assert_eq!(said, Handover::Quiet, "{other:?}");
        }
        assert!(handover::seen(&common).is_none());
        // the session standing in the coordinator's own tree is held and noted
        assert!(matches!(
            judge_handover(&stop(&path, "Done."), Some(&common), Some(&coordinator), 0),
            Handover::Held { .. }
        ));
        assert!(handover::seen(&common).is_some());
    }
}
