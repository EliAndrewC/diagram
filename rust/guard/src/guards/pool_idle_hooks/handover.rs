//! THE HANDOVER NOTE (feature 470 T59; its restart half retired by 477 T269): every coordinator Stop notes the session's id,
//! transcript and context (`shared::handover::note`), because only a hook's payload names the transcript, and `make
//! coordinator-handover`, which reads the GM's messages from it, is a `make` run with none. It holds no Stop and says nothing.
//!
//! RETIRED (477 T269, `docs/process/audits/coordinator-handover.md`): the Stop hold past the knob `handover-at`, its escape
//! `HANDOVER_OK` and the `SessionStart` hand-off after `/clear` (470 T87). WHY: the GM chose autocompact, so the coordinating session
//! never `/clear`s and a restart after a handover cannot happen; 17 compactions past 200k drew 0 holds, and 477 T01 found 2 handovers
//! and 0 restarts. The command stays, run by hand, its file a record that outlives a compaction's summary.
//!
//! IT DOES NOT NOTE in any session that is not the coordinator (review f199): a subagent (its payload's `agent_id`), a page session
//! (a top-level `claude -p` of the clone carrying `L7R_PAGE_SESSION`, `pages::runner::work`), a session whose clone has no builder's
//! pool tree (no feature's coordinator, as the pool rule's `judge`), and where the pool names the coordinator's tree, a session
//! standing in any other tree (review f201; `coordinates`) - a page session's Stop noted would overwrite the coordinator's
//! `session.json`, and its handover be written from the wrong transcript. Nor outside a clone, or on a transcript whose context
//! cannot be read.
// GUARD_EDIT_OK: feature 470 T59 - adding a rule, the coordinator handover Stop rule past handover-at
// GUARD_EDIT_OK: feature 470 T59 review f199 - a page session and a clone with no builder's tree pass unnoted
// GUARD_EDIT_OK: feature 477 T269 - retiring the handover rule's restart half (its Stop hold and /clear hand-off): the GM chose autocompact

use std::path::Path;

use serde_json::Value;

use crate::shared::handover::{self, Seen};
use crate::shared::state::field;

/// A page session's environment marker (`make page-session`'s runner sets it): a top-level session that is no coordinator.
const PAGE_SESSION: &str = "L7R_PAGE_SESSION";

/// Note the Stop of the session whose clone's git common directory is `common`, at `now` (seconds since the epoch), where it is the
/// coordinator and its context reads.
pub(crate) fn note_stop(input: &Value, common: Option<&Path>, here: Option<&Path>, now: u64) {
    let Some(common) = coordinator(input, common, here) else {
        return;
    };
    let transcript = field(input, "transcript_path");
    let Some(tokens) = crate::shared::context::context(Path::new(transcript)) else {
        return;
    };
    handover::note(
        common,
        &Seen {
            session: field(input, "session_id").to_owned(),
            transcript: transcript.to_owned(),
            tokens,
            utc: handover::utc(now),
        },
    );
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
/// (review f199), and `coordinates` holds (review f201).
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::{json, Value};

    use super::note_stop;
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

    fn stop(transcript: &str) -> Value {
        json!({"hook_event_name": "Stop", "session_id": "s1", "transcript_path": transcript, "last_assistant_message": "Done."})
    }

    /// The coordinator's Stop is noted for `make coordinator-handover`, at any context; a subagent's, a Stop outside a clone and one
    /// whose context cannot be read are not.
    #[test]
    fn a_coordinator_stop_is_noted_and_a_subagent_no_clone_and_an_unread_context_are_not() {
        let t = TempDir::new("guard-handover-note");
        let common = pooled(t.path());
        let path = transcript(t.path(), 250_000);
        let mut sub = stop(&path);
        sub["agent_id"] = json!("a1");
        note_stop(&sub, Some(&common), None, 0);
        note_stop(&stop(&path), None, None, 0);
        let gone = t.path().join("none.jsonl").display().to_string();
        note_stop(&stop(&gone), Some(&common), None, 0);
        assert!(handover::seen(&common).is_none());
        note_stop(&stop(&path), Some(&common), None, 1_764_705_600);
        let seen = handover::seen(&common).unwrap();
        assert_eq!(
            (seen.session.as_str(), seen.tokens, seen.utc.as_str()),
            ("s1", 250_000, "2025-12-02T20:00:00Z")
        );
    }

    /// Review f199: a page session (its `L7R_PAGE_SESSION`) and a session of a clone with no builder's tree are no coordinator -
    /// neither overwrites the coordinator's noted session.
    #[test]
    fn a_page_session_and_a_session_of_a_clone_with_no_pool_pass_unnoted() {
        let t = TempDir::new("guard-handover-not-coordinator");
        let common = pooled(t.path());
        let path = transcript(t.path(), 250_000);
        crate::shared::env::set("L7R_PAGE_SESSION", "page-1");
        note_stop(&stop(&path), Some(&common), None, 0);
        crate::shared::env::unset("L7R_PAGE_SESSION");
        assert!(handover::seen(&common).is_none());
        // a clone whose git directory holds no pool, and one whose pool holds only the coordinator's own tree
        let bare = t.path().join("bare/.git");
        std::fs::create_dir_all(&bare).unwrap();
        note_stop(&stop(&path), Some(&bare), None, 0);
        assert!(handover::seen(&bare).is_none());
        let pool = json!({"trees": [{"tree": "/c", "feature": "", "tasks": [crate::shared::builder_pool::COORDINATOR], "since": ""}]});
        std::fs::write(bare.join("builder-pool.json"), pool.to_string()).unwrap();
        note_stop(&stop(&path), Some(&bare), None, 0);
        assert!(handover::seen(&bare).is_none());
        // the coordinator's own stop is noted
        note_stop(&stop(&path), Some(&common), None, 0);
        assert!(handover::seen(&common).is_some());
    }

    /// Review of 213eea3cda, f201: in the live layout every tree shares one git directory and one pool, which names the
    /// coordinator's tree - a top-level session in any other tree (a review or pages tree, a builder's, the lane's) is no
    /// coordinator and is not noted; only the session standing in the coordinator entry's tree is.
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
            note_stop(&stop(&path), Some(&common), other, 0);
        }
        assert!(handover::seen(&common).is_none());
        // the session standing in the coordinator's own tree is noted
        note_stop(&stop(&path), Some(&common), Some(&coordinator), 0);
        assert!(handover::seen(&common).is_some());
    }
}
