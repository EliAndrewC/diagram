// The live closing-checks script over a bundle's edits, on git itself: it is bash that asks git, so no repository in memory stands in.

use std::path::Path;
use std::process::Command;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::write_executable;

use super::started_as_one;

// The gate the closing checks call, a stub: each call's words logged to `<its dir>/gate-calls`, a `closing-split` answered from
// `<its dir>/stub-split/` (its stdout, its code, the files it writes into the run's directory, its seventh word), every other call
// 0. The real launcher in its place would rebuild the tree's `l7r-gate` after any gate or guard edit, from inside `make rust-test`.
const STUB_GATE: &str = "#!/usr/bin/env bash\nd=$(dirname \"$0\")\nprintf '%s\\n' \"$*\" >> \"$d/gate-calls\"\n\
[ \"$1\" = closing-split ] || exit 0\ncp -R \"$d/stub-split/files/.\" \"$7/\"\ncat \"$d/stub-split/stdout\"\nexit \"$(cat \"$d/stub-split/code\")\"\n";

// The split the stub answers: the gate's own `closing-split`, asked in this process over the clone as the script asks it; its words.
fn split_answered(root: &Path, events: &Path) -> Vec<String> {
    let at = |p: &Path| p.to_string_lossy().into_owned();
    let top = git(root, &["rev-parse", "--show-toplevel"]);
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    let stub = root.join(".git/stub-split");
    let files = stub.join("files");
    std::fs::create_dir_all(&files).unwrap();
    let events = at(events);
    let words =
        |out: &str| [top.as_str(), &events, &common, "449", "T1,T2,T3", out, ""].map(str::to_owned);
    let said = l7r_gate_task_tick::closing_split::cli(&words(&at(&files)));
    assert!(said.stdout.contains("judged as T1,T2,T3's"), "{said:?}");
    put(&stub, "stdout", &said.stdout);
    put(&stub, "code", &said.code.to_string());
    words("").to_vec()
}

// CLOSING CHECKS: every member's edit judged as the bundle's, the other task's file apart.
#[test]
fn the_closing_checks_judge_a_bundle_s_edits_as_one() {
    let fx = crate::testkit::fx("land-bundle-closing");
    let root = fx.root.as_path();
    started_as_one(root);
    for t in ["one", "two", "three", "four"] {
        put(root, &format!("docs/{t}.md"), t);
    }
    let events = root.join(".git/l7r-events");
    let now = "2099-01-01T00:00:00.000Z";
    let line = |f: &str, t: &str| {
        format!("{{\"t\":\"{now}\",\"ev\":\"PostToolUse\",\"tool\":\"Edit\",\"cat\":\"edit\",\"path\":\"{}/{f}\",\"task\":\"{t}\"}}\n", root.display())
    };
    let lines = [
        line("docs/one.md", "T1"),
        line("docs/two.md", "T2"),
        line("docs/three.md", "T3"),
        line("docs/four.md", "T4"),
    ]
    .concat();
    put(&events, "449-x.jsonl", &lines);
    let make = root.join(".git/stub-make");
    write_executable(&make, "#!/usr/bin/env bash\necho \"output of $2\"\n");
    let gate = root.join(".git/stub-gate");
    write_executable(&gate, STUB_GATE);
    let mut asked = split_answered(root, &events);
    // the live script, since it is the code tested; all it reads is the fixture's
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/gates/closing-checks.sh");
    let closed = Command::new("bash")
        .arg(&script)
        .current_dir(root)
        .env("CLOSING_MAKE", &make)
        .env("CLOSING_GATE", &gate)
        .env("CLOSING_SPLIT_GATE", &gate)
        .env("CLOSING_TASK", "T1,T2,T3")
        .env("CLOSING_FEATURE", "449")
        .env("SPECIFY_FEATURE", "")
        .env("L7R_EVENTS_DIR", &events)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&closed.stdout).into_owned();
    assert!(closed.status.success(), "{said}");
    assert!(said.contains("judged as T1,T2,T3's"), "{said}");
    let run = std::fs::read_link(root.join(".git/closing-checks/latest")).unwrap();
    // the split asked of the stub, never of the tree's launcher, in the words the gate's own split answered
    let calls = std::fs::read_to_string(root.join(".git/gate-calls")).unwrap();
    asked[5] = root
        .join(".git/closing-checks")
        .join(&run)
        .to_string_lossy()
        .into_owned();
    let split = format!("closing-split {}", asked.join(" "));
    assert!(calls.lines().any(|l| l == split), "{calls}");
    let others =
        std::fs::read_to_string(root.join(".git/closing-checks").join(run).join("others")).unwrap();
    assert_eq!(others, "docs/four.md\tT4@449-x\n");
}
