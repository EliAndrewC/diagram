// The decider on the suite's shapes; `tests/hooks/test-gm-tree-hooks.sh` drives the hook itself.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::{decide, judge, offending};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::testkit::git;

const G: &str = "/gm/gm-assistant";

fn event(tool: &str, input: &serde_json::Value, cwd: &str) -> Event {
    karo_os::log::quiet();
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

// Asserts GM_ASSISTANT_TREE_UNWRITTEN.no_main_tree_write.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.two_routes.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.other_places_pass.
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

// A git command exempted whole would let through the file its redirect or output option fills.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.no_main_tree_write.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.git_writes_left.
#[test]
fn a_file_git_fills_is_judged_and_gits_own_write_is_left() {
    for writes in [
        format!("git show HEAD:a.md > {G}/setting/a.md"),
        format!("git -C {G} log >> {G}/a.md"),
        format!("A=1 timeout 5 /usr/bin/git show HEAD:a.md > {G}/a.md"),
        format!("git -C {G} commit -m x > {G}/a.log"),
        format!("git diff --output={G}/a.diff"),
        format!("timeout 5 git archive -o {G}/a.tar HEAD"),
        format!("git -C {G} format-patch -1"),
    ] {
        assert!(refused(&bash(&writes), "main working tree"), "{writes}");
    }
    for passes in [
        format!("git -C {G} show HEAD:a.md > /tmp/a.md"),
        format!("git -C {G} status 2>/dev/null"),
        format!("git -C {G} commit -m x 2>&1"),
        format!("git -C {G} diff --output=/tmp/a.diff"),
        format!("git show HEAD:a.md > {G}/.worktrees/m/a.md"),
        format!("git -C {G} worktree add {G}/x"),
    ] {
        assert!(bash(&passes).is_empty(), "{passes}");
    }
}

// Asserts GM_ASSISTANT_TREE_UNWRITTEN.no_main_tree_write.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.judged_by_landing.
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
    // a name no one assigns is empty, so the write is `/gm-assistant`, not the tree's; a write where the shell stands after a `cd` the
    // walk cannot read is the tree, standing in it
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
    // a `python3 -c` that only reads (the walk's target marked "read") is no write in gm-assistant's tree either
    for read in [
        "python3 -c 'x' # gm-assistant",
        "python3 -I -c \"import json; print(json.load(open('setting/a.json'))['k'])\" # gm-assistant",
    ] {
        let read = event("Bash", &json!({ "command": read }), G);
        assert_eq!(offending(&read, G, "/h"), None);
    }
    // a heredoc's Python program is judged by its body - one that writes, standing in the tree, is a write there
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

// Asserts GM_ASSISTANT_TREE_UNWRITTEN.escape_bash_only.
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

// A git command is left to the other guards however git is spelled: the walk reads `/usr/bin/git` as git, so the exemption must too, or
// the path's spelling would be refused where the bare one passes. A program whose name only ends in git is no git.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.git_writes_left.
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

// A path under `.clones/` or `.worktrees/` belongs to the tree standing there, never to the main working tree (`tree::classify`'s
// `TREE_DIRS`), so a write there passes; the main tree's own files beside those directories stay held.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.other_places_pass.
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

// A repository standing for gm-assistant's main tree.
fn gm(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("gm-after-{tag}"));
    let at = d.canonicalize().unwrap().join("gm-assistant");
    std::fs::create_dir_all(at.join(".worktrees/b1")).unwrap();
    std::fs::write(at.join("a.md"), "old\n").unwrap();
    let s = at.to_string_lossy().into_owned();
    git::run(&s, &["init", "-q"]);
    git::run(&s, &["add", "-A"]);
    git::run(&s, &["commit", "-q", "-m", "base"]);
    d.hold(at)
}

// The whole call, started in `cwd`: judged before, its script writing `file` of the tree, judged after.
fn call(tree: &Path, cwd: &Path, cmd: &str, file: &str) -> Vec<Answer> {
    let home = tree.parent().unwrap().file_name().unwrap();
    let mut e = event("Bash", &json!({ "command": cmd }), &cwd.to_string_lossy());
    e.input["tool_use_id"] = json!(format!("toolu_{}", home.to_string_lossy()));
    let ask = |e: &Event| {
        let tree = tree.to_string_lossy();
        judge(e, &Session::from_input(&e.input), &tree, "/h")
    };
    for a in ask(&e) {
        let Answer::OnPass(w) = a else {
            panic!("{a:?}")
        };
        (w.apply)(&w.with);
    }
    let at = tree.join(file);
    std::fs::write(&at, "new\n").unwrap();
    let f = std::fs::File::options().write(true).open(&at).unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(10))
        .unwrap();
    e.name = "PostToolUse".to_owned();
    ask(&e)
}

// Catches the write of 2026-12-26 passed with no word: a program on standard input, started elsewhere, that opens a file of the tree.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.script_judged_after.
#[test]
fn a_file_a_script_wrote_in_the_tree_is_told_after_it() {
    let (d, tmp) = (gm("told"), Path::new("/tmp"));
    let t = d.to_string_lossy();
    let stdin = format!("python3 - <<'E'\nopen('{t}/a.md','w').write('x')\nE");
    let got = call(&d, tmp, &stdin, "a.md");
    assert!(refused(&got, &format!("{t}/a.md")) && refused(&got, "GM_TREE_OK: undoes"));
    assert!(refused(&call(&d, &d, "bash x.sh", "new.md"), "/new.md"));
}

// Catches a command told of what it could not have written, or what the GM asked for.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.script_judged_after.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.escape_bash_only.
// Asserts GM_ASSISTANT_TREE_UNWRITTEN.other_places_pass.
#[test]
fn a_command_that_names_no_tree_or_has_a_reason_is_not_told() {
    let (d, tmp) = (gm("free"), Path::new("/tmp"));
    let t = d.to_string_lossy();
    assert!(call(&d, tmp, "python3 no-such-s2063.py", "a.md").is_empty());
    assert!(call(&d, &d, "git status", "a.md").is_empty());
    let asked = format!("python3 e.py {t}  # GM_TREE_OK: the GM asked for this");
    assert!(call(&d, tmp, &asked, "a.md").is_empty());
    let d = gm("tree");
    let named = format!("python3 e.py {}", d.display());
    assert!(call(&d, tmp, &named, ".worktrees/b1/a.md").is_empty());
}
