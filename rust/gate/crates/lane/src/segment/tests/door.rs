// One reading of the line through the command's own door, which hands it the programs themselves and not a test's values: `git` answered
// from memory where it would start, `date` started. `asks/tests/e2e.rs` holds the same programs to the real git.

use karo_gate_core::ci::fixtures::{git, held_repo as repo};
use serde_json::json;

use super::{lines, pool_log, queued, AT, BATCH_AT};

#[test]
fn a_real_clone_s_open_snapshot_and_batch_read_as_the_line_shows_them() {
    let dir = repo("lane-segment-e2e");
    let root = dir.path();
    git(root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let commit = |subject: &str| {
        git(root, &["commit", "-q", "--allow-empty", "-m", subject]);
        git(root, &["rev-parse", "HEAD"])
    };
    let develop = commit("463 T9: on develop");
    git(root, &["update-ref", "refs/heads/develop", &develop]);
    let staged = commit("463 T10: staged");
    git(root, &["update-ref", "refs/heads/staging", &staged]);
    pool_log(
        root,
        &[("T9", &develop), ("T10", &staged)].map(|(t, c)| {
            json!({"utc": BATCH_AT, "event": "done", "detail": format!("463 {t}"), "commit": c, "handed_in": true})
        }),
    );
    for (t, c) in [("T9", &develop), ("T10", &staged)] {
        git(root, &["update-ref", &format!("refs/karo/done/463-{t}"), c]);
    }
    lines(
        root,
        &[
            json!({"utc": BATCH_AT, "event": "batch", "batch": "lane-1", "changes": ["aaaaaaa1"]}),
            json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-1", "snapshot": staged, "develop": develop, "changes": [staged]}),
        ],
    );
    let ask = |args: &[&str]| crate::lane::tests::ask_git(args, root);
    let said = ask(&["segment"]).stdout;
    // the times as this machine's zone has them, which `asks`' own test reads
    let (head, rest) = said.split_once(super::super::SEP).unwrap();
    assert!(head.ends_with(" builders"), "{said}");
    assert!(rest.starts_with("1 promoting since "), "{said}");
    assert!(rest.contains(" (checking) · 1 validating since "), "{said}");
    assert!(rest.ends_with(" (gate), 1 queued\n"), "{said}");
    assert_eq!(ask(&["segment", "--refresh"]).code, 0);
    assert_eq!(ask(&["segment", "--cached"]).stdout, said);
    let status = ask(&["status"]).stdout;
    assert!(
        status.starts_with("lane: 2 hand-in(s) on the lane, "),
        "{status}"
    );
    // what the watchdog reads of the same clone
    let shown = super::super::shown(&root.join(".git"));
    assert_eq!(shown.promoting.as_deref(), Some("checking"));
    assert_eq!(shown.validating.as_deref(), Some("gate"));
}
