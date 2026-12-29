// PROCESS: COORDINATOR_HANDOVER_NOTE.stop_noted
// PROCESS: COORDINATOR_HANDOVER_NOTE.handover_by_hand
//
// THE HANDOVER NOTE: every coordinator Stop notes the session's id, transcript and context (`karo_lane::handover::note`), because only
// a hook's payload names the transcript, and `make coordinator-handover`, which reads the GM's messages from it, is a `make` run with
// none. It holds no Stop and says nothing. The command is run by hand, and its file is a record that outlives a compaction's summary.
//
// IT DOES NOT NOTE in any session that is not the coordinator: a subagent (its payload's `agent_id`), a page session (a top-level
// `claude -p` of the clone carrying `KARO_PAGE_SESSION`), a session whose clone has no builder's pool tree (no feature's coordinator),
// and where the pool names the coordinator's tree, a session standing in any other tree ([`coordinates`]) - a page session's Stop
// noted would overwrite the coordinator's `session.json`, and its handover be written from the wrong transcript. Nor outside a clone,
// or on a transcript whose context cannot be read.

use std::path::Path;

use serde_json::Value;

use karo_base::state::field;
use karo_lane::handover::{self, Seen};

// A page session's environment marker (`make page-session`'s runner sets it): a top-level session that is no coordinator.
const PAGE_SESSION: &str = "KARO_PAGE_SESSION";

// Note the Stop of the session whose clone's git common directory is `common`, at `now` (seconds since the epoch), where it is the
// coordinator and its context reads.
// PROCESS: COORDINATOR_HANDOVER_NOTE.stop_noted
pub(crate) fn note_stop(input: &Value, common: Option<&Path>, here: Option<&Path>, now: u64) {
    let Some(common) = coordinator(input, common, here) else {
        return;
    };
    let transcript = field(input, "transcript_path");
    let Some(tokens) = karo_lane_facts::context::context(Path::new(transcript)) else {
        return;
    };
    handover::note(
        common,
        &Seen {
            session: field(input, "session_id").to_owned(),
            transcript: transcript.to_owned(),
            tokens,
            utc: karo_os::iso::utc(now),
        },
    );
}

// Whether the session standing in the tree `here` coordinates the repository whose git common directory is `common`: its pool
// holds a tree other than the coordinator's, and where the pool names the coordinator's tree (the develop branch layout, every tree
// sharing one git directory and one pool), `here` is that tree - a session started by hand in a review, pages, builder's, lane or
// check tree is no coordinator. Where the pool names none, any session of the clone is.
// PROCESS: COORDINATOR_HANDOVER_NOTE.stop_noted
fn coordinates(common: &Path, here: Option<&Path>) -> bool {
    let pool = karo_text::builder_pool::read_all(common);
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    pool.iter().any(|t| !t.coordinator())
        && pool
            .iter()
            .find(|t| t.coordinator())
            .is_none_or(|c| here.is_some_and(|h| real(h) == real(&c.tree)))
}

// The git common directory where the session of `input`, standing in `here`, is the coordinator: no subagent, no page session, and
// [`coordinates`] holds.
fn coordinator<'a>(
    input: &Value,
    common: Option<&'a Path>,
    here: Option<&Path>,
) -> Option<&'a Path> {
    if !field(input, "agent_id").is_empty()
        || karo_text::env::opt(PAGE_SESSION).is_some_and(|s| !s.is_empty())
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
    use karo_lane::handover;
    use karo_os::tempdir::TempDir;

    // A transcript whose last call read `tokens`.
    fn transcript(dir: &Path, tokens: u64) -> String {
        let path = dir.join("s1.jsonl");
        let row = json!({"type": "assistant", "message": {"usage": {"input_tokens": tokens, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0}}});
        std::fs::write(&path, format!("{row}\n")).unwrap();
        path.display().to_string()
    }

    // A clone's git common directory whose pool holds one builder's tree: a feature's coordinator's clone.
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

    // The coordinator's Stop is noted for `make coordinator-handover`, at any context; a subagent's, a Stop outside a clone and one
    // whose context cannot be read are not.
    // Asserts COORDINATOR_HANDOVER_NOTE.stop_noted.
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

    // A page session (its `KARO_PAGE_SESSION`) and a session of a clone with no builder's tree are no coordinator - neither overwrites
    // the coordinator's noted session.
    // Asserts COORDINATOR_HANDOVER_NOTE.stop_noted.
    #[test]
    fn a_page_session_and_a_session_of_a_clone_with_no_pool_pass_unnoted() {
        let t = TempDir::new("guard-handover-not-coordinator");
        let common = pooled(t.path());
        let path = transcript(t.path(), 250_000);
        karo_text::env::set("KARO_PAGE_SESSION", "page-1");
        note_stop(&stop(&path), Some(&common), None, 0);
        karo_text::env::unset("KARO_PAGE_SESSION");
        assert!(handover::seen(&common).is_none());
        // a clone whose git directory holds no pool, and one whose pool holds only the coordinator's own tree
        let bare = t.path().join("bare/.git");
        std::fs::create_dir_all(&bare).unwrap();
        note_stop(&stop(&path), Some(&bare), None, 0);
        assert!(handover::seen(&bare).is_none());
        let pool = json!({"trees": [{"tree": "/c", "feature": "", "tasks": [karo_text::builder_pool::COORDINATOR], "since": ""}]});
        std::fs::write(bare.join("builder-pool.json"), pool.to_string()).unwrap();
        note_stop(&stop(&path), Some(&bare), None, 0);
        assert!(handover::seen(&bare).is_none());
        // the coordinator's own stop is noted
        note_stop(&stop(&path), Some(&common), None, 0);
        assert!(handover::seen(&common).is_some());
    }

    // In the develop branch layout every tree shares one git directory and one pool, which names the coordinator's tree - a top-level
    // session in any other tree (a review or pages tree, a builder's, the lane's) is no coordinator and is not noted; only the session
    // standing in the coordinator entry's tree is.
    // Asserts COORDINATOR_HANDOVER_NOTE.stop_noted.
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
            {"tree": land, "feature": "", "tasks": [karo_text::builder_pool::LANE], "since": ""},
            {"tree": coordinator, "feature": "", "tasks": [karo_text::builder_pool::COORDINATOR], "since": ""},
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
