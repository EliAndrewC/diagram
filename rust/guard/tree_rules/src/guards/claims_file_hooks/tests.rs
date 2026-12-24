// The decider on the suite's shapes; `tests/hooks/test-claims-file-hooks.sh` drives the hook itself.

use serde_json::{json, Value};

use super::{decide, hit};
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event};

const F: &str = "research/RESEARCH-CLAIMS.md";

fn event(tool: &str, input: &Value) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "tool_input": input}),
    }
}

fn bash(cmd: &str) -> Option<String> {
    hit(&event("Bash", &json!({"command": cmd})))
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
#[test]
fn a_file_tool_on_the_sheet_is_a_hit() {
    assert_eq!(
        hit(&event("Read", &json!({"file_path": F}))).as_deref(),
        Some("Read")
    );
    assert_eq!(
        hit(&event("NotebookEdit", &json!({"notebook_path": F}))).as_deref(),
        Some("NotebookEdit")
    );
    assert_eq!(hit(&event("Edit", &json!({"file_path": "other.md"}))), None);
    assert_eq!(
        hit(&Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Read"})
        }),
        None
    );
    assert_eq!(
        hit(&event("Grep", &json!({"command": format!("cat {F}")}))),
        None
    );
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_bash_command_that_touches_the_file_is_a_hit_and_a_mention_is_not() {
    assert_eq!(bash(&format!("cat {F}")).as_deref(), Some("Bash"));
    assert_eq!(bash(&format!("echo x >> {F}")).as_deref(), Some("Bash"));
    assert_eq!(
        bash(&format!("make lines FILE={F}")).as_deref(),
        Some("Bash")
    );
    assert_eq!(bash(&format!("ls; grep -n x {F}")).as_deref(), Some("Bash"));
    assert_eq!(bash(&format!("git add {F}")), None);
    assert_eq!(bash("grep -rn RESEARCH-CLAIMS.md docs"), None);
    assert_eq!(bash("grep -c"), None);
    assert_eq!(bash("make research-claims Q=1"), None);
    assert_eq!(
        bash("make research-claims-move TO=/diagram/.worktrees"),
        None
    );
    assert_eq!(bash("echo RESEARCH-CLAIMS"), None);
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn the_refusal_names_the_tools_and_nothing_else_is_read() {
    l7r_base::log::quiet();
    let e = event("Read", &json!({"file_path": F}));
    let got = decide(&e, &Session::from_input(&e.input));
    assert!(
        matches!(&got[..], [Answer::Refuse(t)] if t.contains("not opened by hand (Read)") && t.contains("make research-claim Q=") && t.contains("make research-claims-move TO=<dir>"))
    );
    let other = event("Read", &json!({"file_path": "x"}));
    assert!(decide(&other, &Session::from_input(&other.input)).is_empty());
    let mention = event("Bash", &json!({"command": "echo RESEARCH-CLAIMS"}));
    assert!(decide(&mention, &Session::from_input(&mention.input)).is_empty());
}

// A git command is no touch of the sheet however git is spelled, as the bare `git` is not.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn git_is_read_however_it_is_spelled() {
    for s in ["", "\\", "/usr/bin/", "command ", "env -i "] {
        assert_eq!(bash(&format!("{s}git mv {F} x.md")), None, "{s}");
        assert_eq!(bash(&format!("ls; {s}git rm {F}")), None, "{s}");
    }
    assert_eq!(bash(&format!("legit mv {F} x.md")).as_deref(), Some("Bash"));
}

// `make lines` or `make append` touches the sheet only as a call (`l7r_base::make::invoked`), not where a script quotes one.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_quoted_make_lines_is_no_touch() {
    let script = "cd x && python3 - <<'EOF'\np='Makefile'\ns=open(p).read()\nold='e.g. make lines FILE=/diagram/.clones/RESEARCH-CLAIMS.md KEY=\"^- 269\"'\nassert old in s\nEOF\nmake lines 2>&1 | head -2";
    assert_eq!(bash(script), None);
    assert_eq!(bash(&format!("echo 'make append FILE={F}'")), None);
    assert_eq!(
        bash(&format!("timeout 60 make -s lines FILE={F}")).as_deref(),
        Some("Bash")
    );
    assert_eq!(
        bash(&format!("make append FILE={F} LINE=x")).as_deref(),
        Some("Bash")
    );
}

// A quoted argument of several words is a mention, never a touch, such as a `make task-add` TITLE naming the sheet's file and the word
// cp; a quoted lone path, and a `-c` script, are still read.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_quoted_title_naming_the_sheet_is_a_mention() {
    let title =
        format!("make task-add F=463 TITLE=\"the guard refused a cp of {F} by hand, paths: x\"");
    assert_eq!(bash(&title), None);
    assert_eq!(bash(&format!("make task-add F=1 TITLE='cp to {F}'")), None);
    assert_eq!(bash(&format!("cat \"{F}\"")).as_deref(), Some("Bash"));
    assert_eq!(bash(&format!("cp x '{F}'")).as_deref(), Some("Bash"));
    assert_eq!(
        bash(&format!("python3 -c \"print(open('{F}').read())\"")).as_deref(),
        Some("Bash")
    );
    assert_eq!(bash(&format!("bash -c 'cat {F}'")).as_deref(), Some("Bash"));
    assert_eq!(
        bash(&format!("echo \"a title\" && cp x {F}")).as_deref(),
        Some("Bash")
    );
}

// A multi-word quoted program is a script, never a mention, judged by the pipeline segment the quote stands in (after the last `|`,
// `(` or backtick), not by the piece's first word; a double quote holding `$(` or a backtick runs a command.
// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_quoted_script_is_a_touch_wherever_it_stands() {
    let touch = |cmd: String| assert_eq!(bash(&cmd).as_deref(), Some("Bash"), "{cmd}");
    touch(format!("awk 'BEGIN{{print \"x\" > \"{F}\"}}'"));
    touch(format!("perl -e 'open my $f, \">>\", \"{F}\"'"));
    touch(format!("bash -lc \"cat {F}\""));
    touch(format!("echo x | awk 'BEGIN{{print \"x\" > \"{F}\"}}'"));
    touch(format!(
        "find . -exec awk 'BEGIN{{print \"x\" > \"{F}\"}}' \\;"
    ));
    touch(format!("echo \"$(cat {F})\""));
    touch(format!("echo \"`cat {F}`\""));
    touch(format!("eval \"cat {F}\""));
    touch(format!("ls | xargs sed -i 's/a b/c/' {F}"));
    assert_eq!(bash(&format!("make task-add F=1 --desc 'cat {F}'")), None);
    let piped = format!("echo x | make task-add F=1 TITLE=\"awk wrote {F} | cp\"");
    assert_eq!(bash(&piped), None);
    let after = format!("make task-add F=1 TITLE=\"x | awk\" MSG='cp to {F}'");
    assert_eq!(bash(&after), None);
}
