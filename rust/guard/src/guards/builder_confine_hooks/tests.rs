//! `builder-confine-hooks` (feature 470 T06) on a real clone and a linked pool tree: a builder's write outside its tree - in the
//! session's clone, elsewhere, in the git directory's other state - is refused naming its tree; its tree, the open places, its
//! handoff and report directories pass; the main session, an agent with no marker and a clone with no registry pass; the escapes.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{judge, GUARD};
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;
use crate::shared::tempdir::TempDir;

struct World {
    _dir: TempDir,
    base: PathBuf,
    clone: PathBuf,
    tree: PathBuf,
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A clone with a pool tree held by 470 T06, and the builder `a1`'s brief naming it (`extra` lines after the marker).
fn world(tag: &str, holder: &[&str], extra: &str) -> World {
    let dir = TempDir::new(&format!("guard-confine-{tag}"));
    let base = dir.path().canonicalize().unwrap();
    let (clone, tree) = crate::guards::linked_worktree(&base);
    let pool = json!({"trees": [{"tree": tree, "feature": "470", "tasks": holder, "since": ""}]});
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
    let brief = format!(
        "BUILDER-BRIEF 470 T06 KIND=build-half JOBS=1 TREE={}\nSTOP POINT (build half)\n{extra}",
        tree.display()
    );
    let row = json!({"type": "user", "message": {"role": "user", "content": brief}});
    put(
        &base.join("s/subagents/agent-a1.jsonl"),
        &format!("{row}\n"),
    );
    World {
        _dir: dir,
        base,
        clone,
        tree,
    }
}

impl World {
    fn open(&self) -> Vec<String> {
        vec![
            format!("{}/scratch/", self.base.display()),
            format!("{}/l7r-check", self.base.display()),
            "/dev/".to_owned(),
        ]
    }

    fn ask(&self, agent: &str, tool: &str, input: &Value, cwd: &Path) -> Vec<Answer> {
        crate::shared::log::quiet();
        let mut payload = json!({"tool_name": tool, "tool_input": input, "cwd": cwd,
            "transcript_path": self.base.join("s.jsonl")});
        if !agent.is_empty() {
            payload["agent_id"] = json!(agent);
            payload["agent_type"] = json!("general-purpose");
        }
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: payload,
        };
        judge(&e, &Session::from_input(&e.input), &self.open(), "/home/x")
    }

    fn write(&self, file: &Path) -> Vec<Answer> {
        let input = json!({"file_path": file, "content": "x\n"});
        self.ask("a1", "Write", &input, &self.clone)
    }

    fn bash(&self, cmd: &str) -> Vec<Answer> {
        self.ask("a1", "Bash", &json!({ "command": cmd }), &self.clone)
    }
}

fn refusal(a: &[Answer]) -> Option<&str> {
    a.iter().find_map(|x| match x {
        Answer::Refuse(t) => Some(t.as_str()),
        _ => None,
    })
}

#[test]
fn the_guard_takes_the_writing_tools_before_a_call() {
    assert_eq!(GUARD.name, "builder-confine-hooks");
    assert_eq!(GUARD.events, &["PreToolUse"]);
    assert_eq!(GUARD.matcher, "Bash|Edit|Write|NotebookEdit");
}

#[test]
fn a_write_in_the_session_s_clone_is_refused_naming_the_same_path_in_its_tree() {
    let w = world("clone", &["T06"], "");
    let file = w.clone.join("rust/x.rs");
    let said = w.write(&file);
    let text = refusal(&said).expect("refused");
    assert!(text.contains(&w.tree.display().to_string()), "{text}");
    let own = w.tree.join("rust/x.rs").display().to_string();
    assert!(text.contains(&own), "{text}");
    assert!(text.contains("470 T06"), "{text}");
    // the Edit and NotebookEdit tools alike
    let e = json!({"file_path": file, "old_string": "a", "new_string": "b"});
    assert!(refusal(&w.ask("a1", "Edit", &e, &w.tree)).is_some());
    let n = json!({"notebook_path": w.clone.join("n.ipynb"), "new_source": "x"});
    assert!(refusal(&w.ask("a1", "NotebookEdit", &n, &w.tree)).is_some());
}

#[test]
fn a_write_elsewhere_or_in_the_git_directory_s_other_state_is_refused() {
    let w = world("elsewhere", &["T06"], "");
    assert!(refusal(&w.write(&w.base.join("other/x.txt"))).is_some());
    assert!(refusal(&w.write(&w.clone.join(".git/builder-pool.json"))).is_some());
}

#[test]
fn its_tree_the_open_places_and_its_handoff_and_report_pass() {
    let w = world("pass", &["T06"], "");
    for file in [
        w.tree.join("rust/x.rs"),
        w.base.join("scratch/t06-notes.txt"),
        w.base.join("l7r-check/out.log"),
        w.clone.join(".git/l7r-handoffs/T06-build.md"),
        w.clone.join(".git/l7r-reports/470-T06.md"),
    ] {
        assert!(w.write(&file).is_empty(), "{}", file.display());
    }
}

#[test]
fn a_shell_write_is_judged_where_it_lands() {
    let w = world("shell", &["T06"], "");
    // the shell stands in the session's clone (a builder's cwd is reset there): a relative write lands in it
    let said = w.bash("echo x > notes.txt");
    let text = refusal(&said).expect("refused");
    assert!(text.contains(&format!("cd {}", w.tree.display())), "{text}");
    assert!(refusal(&w.bash(&format!("sed -i s/a/b/ {}/f.rs", w.clone.display()))).is_some());
    // in its own tree, to the open places and to /dev/null it passes
    let tree = w.tree.display();
    assert!(w
        .bash(&format!("cd {tree} && echo x > notes.txt"))
        .is_empty());
    assert!(w
        .bash(&format!("echo x > {tree}/notes.txt 2>/dev/null"))
        .is_empty());
    assert!(w
        .bash(&format!(
            "make rust-test > {}/scratch/t06-run.log",
            w.base.display()
        ))
        .is_empty());
    // a read writes nothing
    assert!(w
        .bash(&format!("cat {}/rust/x.rs", w.clone.display()))
        .is_empty());
}

#[test]
fn the_escapes_pass_with_a_reason_and_the_bare_token_is_refused() {
    let w = world("escape", &["T06"], "");
    let reason = w.bash("echo x > notes.txt  # BUILDER_CONFINE_OK: the fixture asks it");
    assert!(reason.is_empty(), "{reason:?}");
    let bare = w.bash("echo x > notes.txt  # BUILDER_CONFINE_OK");
    assert!(refusal(&bare).is_some_and(|t| t.contains("no reason")));
    // the session's grant in the brief opens the Edit and Write tools
    let g = world(
        "grant",
        &["T06"],
        "BUILDER_CONFINE_OK: the job edits the clone's notes\n",
    );
    assert!(g.write(&g.clone.join("notes.txt")).is_empty());
}

#[test]
fn a_tree_the_registry_no_longer_holds_for_the_task_is_not_its_own() {
    // released at the hand-in and handed to another task: the marker's tree is that task's now
    let w = world("released", &["T07"], "");
    let said = w.write(&w.tree.join("rust/x.rs"));
    let none = refusal(&said).is_some_and(|t| t.contains("no pool tree"));
    assert!(none, "{said:?}");
    // its report still passes
    assert!(w
        .write(&w.clone.join(".git/l7r-reports/470-T06.md"))
        .is_empty());
    // a bundle's tree is held by each of its tasks
    let b = world("bundle", &["T05", "T06"], "");
    assert!(b.write(&b.tree.join("rust/x.rs")).is_empty());
}

#[test]
fn who_is_not_a_builder_passes() {
    let w = world("who", &["T06"], "");
    let input = json!({"file_path": w.clone.join("x.txt"), "content": "x"});
    // the main session, through the guard's own entry too (lane-74's fix-up r118)
    assert!(w.ask("", "Write", &input, &w.clone).is_empty());
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Write", "tool_input": input, "cwd": w.clone}),
    };
    assert!((GUARD.decide)(&e, &Session::from_input(&e.input)).is_empty());
    assert_eq!(refusal(&[Answer::Notice("n".to_owned())]), None);
    // an agent whose brief holds no marker, or whose transcript will not read
    let row = json!({"message": {"content": "Review the plan section of T06"}});
    put(
        &w.base.join("s/subagents/agent-a2.jsonl"),
        &format!("{row}\n"),
    );
    assert!(w.ask("a2", "Write", &input, &w.clone).is_empty());
    assert!(w.ask("a3", "Write", &input, &w.clone).is_empty());
    // a clone with no registry
    std::fs::remove_file(w.clone.join(".git/builder-pool.json")).unwrap();
    assert!(w.write(&w.clone.join("x.txt")).is_empty());
}

/// The closing half's replay (2026-12-01's 260 builders, 4,753 writes): two of the six refusals were a fixture in a fresh
/// `$(mktemp -d)` - a place no tree holds - and one a log in the clone's git directory, whose refusal named `<tree>/.git/...`, a
/// file in a linked tree's `.git` FILE.
#[test]
fn a_fresh_mktemp_place_in_no_git_tree_passes_and_one_in_a_tree_is_refused() {
    let w = world("mktemp", &["T06"], "");
    let fixture = "T=$(mktemp -d) && mkdir -p $T/scripts && echo x > $T/scripts/f.sh; rm -rf $T";
    let said = w.bash(fixture);
    assert!(said.is_empty(), "{said:?}");
    let template = "d=$(mktemp -d /tmp/t06.XXXXXX) && git -C $d init -q r";
    let said = w.bash(template);
    assert!(said.is_empty(), "{said:?}");
    // made inside the session's clone, it dirties the clone
    let inside = format!("D=$(mktemp -d -p {}) && echo x > $D/f", w.clone.display());
    assert!(refusal(&w.bash(&inside)).is_some());
}

#[test]
fn a_file_in_the_clone_s_git_directory_is_pointed_at_the_scratchpad_not_the_tree_s_git_file() {
    let w = world("gitdir", &["T06"], "");
    let said = w.write(&w.clone.join(".git/t102-done.log"));
    let text = refusal(&said).expect("refused");
    assert!(!text.contains("-> write"), "{text}");
    let tree_git = format!("{}/.git", w.tree.display());
    assert!(!text.contains(&tree_git), "{text}");
}
