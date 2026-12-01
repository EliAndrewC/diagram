//! The decider on the suite's shapes (`tests/hooks/test-gm-tree-hooks.sh`, replayed through the shim, is the verdict).

use serde_json::json;

use super::{decide, judge, offending};
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;

const G: &str = "/gm/gm-assistant";

fn event(tool: &str, input: &serde_json::Value, cwd: &str) -> Event {
    crate::shared::log::quiet();
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "tool_input": input, "cwd": cwd}),
    }
}

fn run(e: &Event) -> Vec<Answer> {
    judge(e, &Session::from_input(&e.input), G, "/h")
}

fn bash(cmd: &str) -> Vec<Answer> {
    run(&event("Bash", &json!({"command": cmd}), "/tmp"))
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

#[test]
fn a_file_tool_is_refused_in_the_main_tree_and_nowhere_else() {
    let edit = |tool: &str, key: &str, path: &str| run(&event(tool, &json!({key: path}), "/tmp"));
    let got = edit("Edit", "file_path", &format!("{G}/setting/a.md"));
    assert!(
        refused(&got, "main working tree (/gm/gm-assistant/setting/a.md)")
            && refused(&got, "gm-assistant clone")
            && refused(&got, "issue_watch.py open")
    );
    assert!(refused(
        &edit("NotebookEdit", "notebook_path", &format!("{G}/x.ipynb")),
        "main working tree"
    ));
    assert!(edit("Edit", "file_path", &format!("{G}/.clones/m/a.md")).is_empty());
    assert!(edit("Edit", "file_path", "/elsewhere/gm-assistant-notes.md").is_empty());
    assert!(edit("Edit", "file_path", "relative/gm-assistant.md").is_empty());
    assert!(edit("Edit", "other", "gm-assistant").is_empty());
}

#[test]
fn a_bash_write_lands_by_invocation_never_by_mention() {
    assert!(refused(
        &bash(&format!("echo x >> {G}/a.md")),
        "main working tree"
    ));
    assert!(refused(
        &bash(&format!("cp /tmp/a {G}/b")),
        "main working tree"
    ));
    assert!(bash(&format!("grep -rn koku {G}/setting")).is_empty());
    assert!(bash(&format!("cat {G}/a > /tmp/x")).is_empty());
    assert!(bash(&format!("echo x > {G}/.clones/m/a")).is_empty());
    assert!(bash(&format!("git -C {G} commit -m x")).is_empty());
    assert!(bash(&format!("echo 'never edit {G}' > /tmp/n")).is_empty());
    let standing = event(
        "Bash",
        &json!({"command": "echo x > a.md # gm-assistant"}),
        G,
    );
    assert!(refused(&run(&standing), "main working tree ("));
    let other = event("Bash", &json!({"command": "echo x > a.md"}), "/tmp");
    assert_eq!(offending(&other, G, "/h"), None);
    let var = event(
        "Bash",
        &json!({"command": "echo x > $UNSET/gm-assistant"}),
        G,
    );
    // a name no one assigns is empty, so the write is `/gm-assistant`, not the tree's (451 T79, the walk's for every guard that
    // reads it); a write where the shell stands after a `cd` the walk cannot read is the tree, standing in it (spec 204's D6)
    assert_eq!(offending(&var, G, "/h"), None);
    let lost = event(
        "Bash",
        &json!({"command": "cd $(somewhere) && echo x > f"}),
        G,
    );
    assert_eq!(offending(&lost, G, "/h"), Some(G.to_owned()));
    let unresolved = event(
        "Bash",
        &json!({"command": "python3 -c 'open(\"x\", \"w\")' # gm-assistant"}),
        G,
    );
    assert_eq!(offending(&unresolved, G, "/h").as_deref(), Some(G));
    // 451 T31: a `python3 -c` that only reads (the walk's target marked "read") is no write in gm-assistant's tree either
    for read in [
        "python3 -c 'x' # gm-assistant",
        "python3 -I -c \"import json; print(json.load(open('setting/a.json'))['k'])\" # gm-assistant",
    ] {
        let read = event("Bash", &json!({ "command": read }), G);
        assert_eq!(offending(&read, G, "/h"), None);
    }
    // 451 T42: a heredoc's Python program is judged by its body - one that writes, standing in the tree, is a write there
    let heredoc = |body: &str| {
        event(
            "Bash",
            &json!({ "command": format!("python3 - <<'PY'\n{body}\nPY\n# gm-assistant") }),
            G,
        )
    };
    assert_eq!(
        offending(&heredoc("open('x', 'w').write('y')"), G, "/h").as_deref(),
        Some(G)
    );
    assert_eq!(
        offending(&heredoc("print(open('setting/a.md').read())"), G, "/h"),
        None
    );
}

#[test]
fn the_escape_serves_a_bash_call_with_a_reason() {
    let write = format!("echo x > {G}/a");
    assert!(bash(&format!("{write}  # GM_TREE_OK: the GM asked for this")).is_empty());
    assert!(refused(
        &bash(&format!("{write}  # GM_TREE_OK")),
        "GM_TREE_OK with no reason"
    ));
}

#[test]
fn no_mention_of_the_tree_is_no_business_of_this_guard() {
    assert!(bash("echo hello").is_empty());
    let none = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "note": "gm-assistant"}),
    };
    assert!(run(&none).is_empty());
    let e = event("Bash", &json!({"command": "echo gm-assistant"}), "/tmp");
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

/// 451 T295: a git command is left to the other guards however git is spelled - the walk now reads `/usr/bin/git` as git, and the
/// exemption read the segment's first letters, so the path's spelling would have been refused where the bare one passes; a
/// program whose name only ends in git is no git.
#[test]
fn a_git_command_is_exempt_however_git_is_spelled() {
    for s in [
        "/usr/bin/",
        "\\",
        "command ",
        "A=1 ",
        "timeout 5 ",
        "env -i ",
    ] {
        let cmd = format!("{s}git -C {G} commit -m x");
        assert!(bash(&cmd).is_empty(), "{cmd}");
    }
    assert!(refused(
        &bash(&format!("cp /tmp/mygit {G}/b")),
        "main working tree"
    ));
}

/// 463 T019 (FR-008): a tree's directory is a tree's in both layouts (`tree::classify`'s `TREE_DIRS`, 463 T005), so a write into a
/// worktree under the main tree's `.worktrees/` is no write into the main working tree, as one under `.clones/` is none; the main
/// tree's own files beside them stay held.
#[test]
fn a_write_in_a_tree_of_either_layout_is_no_main_tree_write() {
    let edit = |path: &str| run(&event("Edit", &json!({"file_path": path}), "/tmp"));
    for tree in [".clones/m", ".worktrees/coordinator", ".worktrees/b1"] {
        assert!(edit(&format!("{G}/{tree}/a.md")).is_empty(), "{tree}");
        assert!(bash(&format!("echo x > {G}/{tree}/a")).is_empty(), "{tree}");
    }
    assert!(refused(
        &edit(&format!("{G}/.worktrees-notes.md")),
        "main working tree"
    ));
    assert!(refused(
        &bash(&format!("echo x > {G}/setting/.worktrees")),
        "main working tree"
    ));
}
