//! 467 T03: `make apply-edits` judged only as a call.

use serde_json::json;

use super::super::apply_refusal;
use crate::checks::testkit::dir;

/// 467 T03: a mention of `make apply-edits FROM=` is no call - 37 commands of the sessions' transcripts to 2026-12-01 (a handoff's
/// heredoc, a task title, a perl substitution) were read as one, their reply's blocks judged against an open round; the call is
/// `shared::make::invoked`'s, the reply the one a real call names.
#[test]
fn a_mentioned_apply_edits_is_no_call() {
    let d = dir("apply-mention");
    let reply = d.join("r.md");
    std::fs::write(
        &reply,
        "EDIT research/questions/0105-x.html\n<<<\nold\n===\nnew\n>>>\n",
    )
    .unwrap();
    let state = json!({"dispatches": {"a": {"check": "quote-check", "subjects": ["q:0105"], "state": "running", "t": 1000.0}}});
    let r = reply.display();
    let call = format!("make apply-edits FROM={r}");
    assert!(apply_refusal(&state, &call, 1000.0).contains("frozen"));
    for mention in [
        format!(
            "cat >> handoff.md <<'EOF'\n- applied: make apply-edits FROM={r} and recorded\nEOF"
        ),
        format!("make task-add F=1 TITLE='a reply read by make apply-edits FROM={r}'"),
        format!("echo make apply-edits FROM={r}"),
    ] {
        assert_eq!(apply_refusal(&state, &mention, 1000.0), "", "{mention}");
    }
    // a call beside a heredoc that mentions another reply judges the call's own
    let other = d.join("other.md");
    std::fs::write(&other, "no edits here\n").unwrap();
    let both = format!(
        "cat > n.md <<'EOF'\nmake apply-edits FROM={}\nEOF\nmake apply-edits FROM={r}",
        other.display()
    );
    assert!(apply_refusal(&state, &both, 1000.0).contains("frozen"));
    let timed = format!("timeout 60 make -s apply-edits FROM={r}");
    assert!(apply_refusal(&state, &timed, 1000.0).contains("frozen"));
}
