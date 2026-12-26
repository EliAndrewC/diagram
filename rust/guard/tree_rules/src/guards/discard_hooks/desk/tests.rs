// A helper of the desk deletes its own scratch and nothing else, in the shapes that helpers ran on 2026-12-26; any other session is not asked.

use serde_json::json;

use super::{deletes, refusal};
use crate::guards::discard_hooks::judge;
use l7r_hooks::protocol::{Answer, Event};
use l7r_lane_facts::agent::desk::{DESK, DESK_READER};
use l7r_lane_facts::agent::ENV;
use l7r_os::session::Session;

// Would catch the sweep that deleted 28 GB of kept scratch, and a deletion spelled another way.
// Asserts COORDINATOR_KEPT_AWAKE.desk_deletes_nothing.
#[test]
fn what_nothing_brings_back_is_named_and_own_scratch_passes() {
    for cmd in [
        "df -BM /diagram | tail -1; L7R_SWEEP_KEPT_DAYS=2 make disk-sweep DRY=0 2>&1 | tail -16",
        "export L7R_SWEEP_KEPT_DAYS=2; make disk-sweep DRY=0",
        "L7R_SWEEP_KEPT_DAYS=1 scripts/hooks/l7r-guard.sh --scratch-sweep hourly act",
        "k=/diagram/.git/l7r-legacy-renders; rm -r -- $k",
        "d=$(mktemp -d); rm -r $d",
        "if true; then rm -f /tmp/other.txt; fi",
        "rm /tmp/desk-a /diagram/.git/l7r-reports/x.md",
        "rm -r /tmp/desk-kept/x",
        "rm -r /tmp/desk-a/../b",
        "find /tmp/desk-a -name x -delete",
        "ls | xargs rm -f",
        "python3 - <<'E'\nimport shutil\nshutil.rmtree('/x')\nE",
        "git branch -D a",
        "git -C /diagram update-ref -d refs/heads/a",
        "git push origin :a",
        "git worktree remove /diagram/.worktrees/x",
        "git stash drop",
        "git clean -fd",
        "git reset --hard",
        "git reflog expire --all",
        "git gc --prune=now",
    ] {
        assert!(deletes(cmd, "/diagram").is_some(), "{cmd}");
    }
    for cmd in [
        "rm -f /tmp/desk-*.py /tmp/desk-inc.txt",
        "cd /tmp && rm -r desk-a",
        "make disk-sweep DRY=0",
        "L7R_SWEEP_KEPT_DAYS=2 make disk-sweep | tail",
        "echo rm -r /diagram",
        "find . -name x",
        "python3 -c 'print(1)'",
        "git restore --staged -- a",
        "git clean -n",
        "git stash list",
        "git push origin a",
        "X=1",
    ] {
        assert_eq!(deletes(cmd, "/diagram"), None, "{cmd}");
    }
    assert!(refusal(&"x".repeat(900)).len() < 700);
}

// Asserts COORDINATOR_KEPT_AWAKE.desk_deletes_nothing.
#[test]
fn a_helper_alone_is_refused_and_no_reason_lets_it_by() {
    l7r_os::log::quiet();
    let run = |cmd: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_input": {"command": cmd}}),
        };
        judge(&e, &Session::from_input(&e.input), "/")
    };
    let cmd = "rm -r /diagram/.git/l7r-tmp-kept/top # DISCARD_OK=\"it frees 28 GB\"";
    assert!(run(cmd).is_empty());
    let marked = |who: &str| {
        l7r_text::env::VARS.with(|v| v.borrow_mut().insert(ENV.to_owned(), who.to_owned()));
        run(cmd)
    };
    for who in [DESK, DESK_READER] {
        assert!(
            matches!(&marked(who)[..], [Answer::Refuse(t)] if t.contains("SESSION:") && t.contains("l7r-tmp-kept/top"))
        );
    }
    assert!(marked("restart-review").is_empty());
}
