// A pass the session CLOSED is ended: where a round's reviewer said CHANGES REQUIRED and the session closed it FAITHFUL on the
// round arbiter's direction, recorded so in the Review history of a dated spec part, the next dispatch is round 1 of a new pass.
// Otherwise the next amendment's first review would be held as past the round cap. A FAITHFUL line that no ruling backs resets
// nothing.

use std::path::Path;

use serde_json::json;

use super::tests::{passed, rewritten};
use super::{verdict, Ctx};

const HEAD: &str = "# Amendment\n\nUS9 stands.\n\n## Review history\n\n";
const DIRECTS: &str = "If the round returns only wording findings, apply them and close.";

// What a world is given: the history file, its entries before the round and after it, the arbiter's `what` on `@1` ("" for no
// ruling), whether the round's reviewer left a transcript.
struct Given<'a> {
    file: &'a str,
    before: &'a str,
    entry: &'a str,
    what: &'a str,
    reviewed: bool,
}

const GIVEN: Given = Given {
    file: "spec-2026-12-15.md",
    before: "",
    entry: "",
    what: DIRECTS,
    reviewed: true,
};

// The arbiter's `continue` on round 1 of pass 1, its `what` as given.
fn rule(dir: &Path, what: &str) {
    std::fs::create_dir_all(dir.join(".tooling")).unwrap();
    let pointer = r#"{"feature_directory": "specs/open/features/301-x"}"#;
    std::fs::write(dir.join(".tooling/feature.json"), pointer).unwrap();
    let row =
        json!({"trigger": "round:spec-fidelity|301-x#1@1", "ruling": "continue", "what": what});
    std::fs::write(
        dir.join("specs/open/features/301-x/arbiter.jsonl"),
        format!("{row}\n"),
    )
    .unwrap();
}

// A feature with a round dispatched (answered CHANGES REQUIRED by its reviewer where `reviewed`), then a next dispatch ending in
// `last`: its rewritten prompt ("" for `last` given) and the pass the guard then holds.
fn sent_after(g: &Given, last: &str) -> (String, String) {
    karo_os::log::quiet();
    let held = karo_os::tempdir::TempDir::new("guard-round-closed");
    let dir = held.canonicalize().unwrap();
    let feat = dir.join("specs/open/features/301-x");
    let sub = dir.join("sess/subagents");
    std::fs::create_dir_all(&feat).unwrap();
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::create_dir_all(dir.join("scripts/gates")).unwrap();
    karo_os::testkit::launcher(&dir.join("scripts/gates/karo-gate.sh"), |_| {
        karo_os::testkit::says(0, "")
    });
    if !g.what.is_empty() {
        rule(&dir, g.what);
    }
    std::fs::write(feat.join("notes.md"), "FR-001.\n").unwrap();
    let part = feat.join(g.file);
    std::fs::write(&part, format!("{HEAD}{}", g.before)).unwrap();
    let ctx = Ctx { tree: dir.clone() };
    let transcript = dir.join("sess.jsonl").to_string_lossy().into_owned();
    let send = |prompt: &str| {
        let input = json!({"session_id": "t", "transcript_path": transcript, "tool_input": {"subagent_type": "spec-fidelity", "prompt": prompt, "description": "x"}});
        passed(verdict(&input, "Agent", &dir.to_string_lossy(), &ctx).unwrap())
    };
    let first = "MODE 2: SPECIFICATION REVIEW of feature specs/open/features/301-x, the amendment.";
    send(&format!("{first} REVIEW_ROUND_OK=\"a first reading\""));
    if g.reviewed {
        let lines = [
            json!({"message": {"role": "user", "content": first}}).to_string(),
            json!({"message": {"role": "assistant", "content": [{"type": "text", "text": "US9 wording.\n\nCHANGES REQUIRED"}]}}).to_string(),
        ];
        std::fs::write(sub.join("agent-r1.jsonl"), lines.join("\n")).unwrap();
        let meta = json!({"agentType": "spec-fidelity"}).to_string();
        std::fs::write(sub.join("agent-r1.meta.json"), meta).unwrap();
    }
    std::fs::write(&part, format!("{HEAD}{}{}", g.before, g.entry)).unwrap();
    std::fs::write(feat.join("notes.md"), "FR-001, FR-002.\n").unwrap();
    let o = send(&format!(
        "MODE 2: SPECIFICATION REVIEW of feature specs/open/features/301-x, the next amendment.{last}"
    ));
    let pass =
        std::fs::read_to_string(dir.join(".git/review-round/301-x/pass")).unwrap_or_default();
    let prompt = if last.is_empty() {
        rewritten(&o)["prompt"].as_str().unwrap().to_owned()
    } else {
        String::new()
    };
    (prompt, pass)
}

// [`sent_after`] with a plain next dispatch: its rewritten prompt.
fn next_after(g: &Given) -> String {
    sent_after(g, "").0
}

// The round a rewritten prompt's first line names.
fn round_of(prompt: &str) -> &str {
    let head = prompt
        .strip_prefix("MODE 3 (VERIFY) - round ")
        .unwrap_or("?");
    head.split(' ').next().unwrap_or("?")
}

const CLOSE: &str =
    "- 2026-12-15, round 1: FAITHFUL, closed on the round arbiter's ruling @1: wording applied.\n";
const APPLIED: &str = "- 2026-12-15, round 1: CHANGES REQUIRED, 2 items, applied.\n";

#[test]
fn a_close_the_session_recorded_ends_the_pass() {
    // Asserts LATER_ROUND_READS_DIFF.pass_restarted.
    let prompt = next_after(&Given {
        entry: CLOSE,
        ..GIVEN
    });
    assert_eq!(round_of(&prompt), "1");
    assert!(prompt.contains("NEW PASS"));
}

#[test]
fn a_whole_reread_after_a_recorded_close_opens_the_next_pass() {
    // Asserts LATER_ROUND_READS_DIFF.full_read_escapes.
    // Asserts LATER_ROUND_READS_DIFF.pass_restarted.
    let full = " REVIEW_ROUND_OK=\"the next amendment read whole\"";
    let (_, pass) = sent_after(
        &Given {
            entry: CLOSE,
            ..GIVEN
        },
        full,
    );
    assert_eq!(pass, "2\n");
    assert_eq!(
        sent_after(
            &Given {
                entry: APPLIED,
                ..GIVEN
            },
            full
        )
        .1,
        ""
    );
}

#[test]
fn a_close_in_spec_md_itself_ends_the_pass() {
    // Asserts LATER_ROUND_READS_DIFF.pass_restarted.
    let prompt = next_after(&Given {
        file: "spec.md",
        entry: CLOSE,
        ..GIVEN
    });
    assert_eq!(round_of(&prompt), "1");
}

#[test]
fn a_round_applied_is_no_close() {
    // Asserts LATER_ROUND_READS_DIFF.pass_restarted.
    let prompt = next_after(&Given {
        entry: APPLIED,
        ..GIVEN
    });
    assert_eq!(round_of(&prompt), "2");
    assert!(!prompt.contains("NEW PASS"));
}

#[test]
fn a_close_no_ruling_backs_ends_nothing() {
    // Asserts LATER_ROUND_READS_DIFF.pass_restarted.
    let bare = "- 2026-12-15, round 1: FAITHFUL.\n";
    assert_eq!(
        round_of(&next_after(&Given {
            entry: bare,
            ..GIVEN
        })),
        "2"
    );
    let unruled = Given {
        entry: CLOSE,
        what: "",
        ..GIVEN
    };
    assert_eq!(round_of(&next_after(&unruled)), "2");
    let another = Given {
        entry: CLOSE,
        what: "One more round on US9.",
        ..GIVEN
    };
    assert_eq!(round_of(&next_after(&another)), "2");
}

#[test]
fn a_close_already_in_the_snapshot_is_an_earlier_pass() {
    // Asserts LATER_ROUND_READS_DIFF.pass_restarted.
    let old = "- 2026-12-14, round 1: FAITHFUL, closed @1.\n  Its second line.\n";
    let prompt = next_after(&Given {
        before: old,
        entry: APPLIED,
        ..GIVEN
    });
    assert_eq!(round_of(&prompt), "2");
}

#[test]
fn a_close_in_another_file_is_not_the_reviews() {
    // Asserts LATER_ROUND_READS_DIFF.pass_restarted.
    let prompt = next_after(&Given {
        file: "plan-notes.md",
        entry: CLOSE,
        ..GIVEN
    });
    assert_eq!(round_of(&prompt), "2");
}

#[test]
fn with_no_transcript_the_previous_verdict_is_the_newest_parts() {
    // Asserts LATER_ROUND_READS_DIFF.verdict_recovered.
    let entry = "- 2026-12-15, round 1: CHANGES REQUIRED, the D5 item.\n";
    let g = Given {
        entry,
        reviewed: false,
        ..GIVEN
    };
    let prompt = next_after(&g);
    assert!(prompt.contains("the D5 item") && prompt.contains("Review history"));
    assert_eq!(super::review_history(Path::new("/nonexistent/spec.md")), "");
}

// A spec path with no parent directory (the empty path) holds no history: the last entry is "".
#[test]
fn a_spec_path_with_no_parent_has_no_last_entry() {
    assert_eq!(super::closed::last_entry(Path::new("")), "");
}
