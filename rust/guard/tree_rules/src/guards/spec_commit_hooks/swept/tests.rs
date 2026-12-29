// The sweep over a repository: a spec agent's recorded edit, the main session's broad add and commit.

use std::path::Path;

use serde_json::{json, Value};

use super::{add_specs, held, located, refusal, repo_of, taken, Held};
use crate::guards::spec_commit_hooks::{Commit, GUARD};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::tool::ask;

// The repository is held in memory: no process is started, and the guard's own questions are answered from it.
fn git(dir: &str, args: &[&str]) {
    assert!(karo_os::testkit::git::run(dir, args).ok(), "git {args:?}");
}

fn repo(tag: &str) -> karo_os::tempdir::Held<String> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-swept-{tag}"));
    for dir in ["specs/open/features/477-a", "specs/open/features/479-b"] {
        std::fs::create_dir_all(d.join(dir)).unwrap();
    }
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    for f in [
        "specs/open/features/477-a/tasks.md",
        "specs/open/features/479-b/spec.md",
    ] {
        std::fs::write(d.join(f), "base\n").unwrap();
    }
    git(&at, &["init", "-q", "-b", "main"]);
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "one"]);
    d.hold(at)
}

fn call(input: Value) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input,
    };
    (GUARD.decide)(&e, &Session::from_input(&e.input))
}

// A spec agent's call of `tool` on `file` (its hook first), then the edit itself.
fn agent_edits(agent: &str, tool: &str, at: &str, rel: &str) {
    let file = format!("{at}/{rel}");
    let ti = match tool {
        "Bash" => json!({"command": format!("echo changed > {file}")}),
        "NotebookEdit" => json!({"notebook_path": file}),
        _ => json!({"file_path": file}),
    };
    let got = call(
        json!({"tool_name": tool, "tool_input": ti, "cwd": at, "agent_type": agent, "agent_id": "s1"}),
    );
    assert!(got.is_empty(), "{got:?}");
    std::fs::write(Path::new(at).join(rel), "changed\n").unwrap();
}

fn main_runs(cmd: &str, at: &str) -> Vec<Answer> {
    call(json!({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": at}))
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn the_session_s_broad_add_is_refused_while_a_spec_cycle_s_edit_stands_uncommitted() {
    let r = repo("add");
    let at = r.as_str();
    agent_edits(
        "spec-amend",
        "Edit",
        at,
        "specs/open/features/479-b/spec.md",
    );
    std::fs::write(
        Path::new(at).join("specs/open/features/477-a/tasks.md"),
        "filed\n",
    )
    .unwrap();
    // `git add specs/` from the coordinator's tree would take the agent's spec beside the session's own file
    let got = main_runs(&format!("cd {at} && git add specs/"), at);
    let ok = refused(
        &got,
        "  specs/open/features/479-b/spec.md  (spec-amend, 0 min ago)",
    );
    assert!(ok, "{got:?}");
    let ok = refused(
        &got,
        &format!("git -C {at} add -- specs/open/features/477-a/tasks.md"),
    );
    assert!(ok, "{got:?}");
    let got = main_runs(&format!("git -C {at} commit -am '477 T32: filed'"), at);
    assert!(refused(&got, "Commit your own paths only"), "{got:?}");
    let ok = refused(
        &got,
        "commit -m '477 T32: filed' -- specs/open/features/477-a/tasks.md",
    );
    assert!(ok, "{got:?}");
    // the path-only add, the escape and the agent's own add pass; a bare escape is refused
    assert!(main_runs(
        &format!("git -C {at} add -- specs/open/features/477-a/tasks.md"),
        at
    )
    .is_empty());
    assert!(main_runs(&format!("SWEEP_OK=\"the GM asked\" git -C {at} add -A"), at).is_empty());
    assert!(refused(
        &main_runs(&format!("SWEEP_OK= git -C {at} add -A"), at),
        "SWEEP_OK with no reason"
    ));
    let own = json!({"tool_name": "Bash", "tool_input": {"command": format!("git -C {at} add specs/")}, "cwd": at,
        "agent_type": "spec-amend", "agent_id": "s1"});
    assert!(call(own).is_empty());
    // its own commit spends the record
    git(
        at,
        &[
            "commit",
            "-q",
            "-m",
            "479: the amendment",
            "--",
            "specs/open/features/479-b/spec.md",
        ],
    );
    assert!(main_runs(&format!("git -C {at} add specs/"), at).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn a_later_commit_of_the_file_by_anyone_spends_the_record_and_other_agents_record_nothing() {
    let r = repo("spent");
    let at = r.as_str();
    agent_edits(
        "tier-cycle",
        "Write",
        at,
        "specs/open/features/479-b/spec.md",
    );
    let got = main_runs(&format!("git -C {at} add ."), at);
    let ok = refused(
        &got,
        "None of the changed files is yours: drop this git add.",
    );
    assert!(ok, "{got:?}");
    git(&format!("{at}/specs"), &["commit", "-qam", "the session's"]);
    std::fs::write(
        Path::new(at).join("specs/open/features/479-b/spec.md"),
        "again\n",
    )
    .unwrap();
    assert!(main_runs(&format!("git -C {at} add ."), at).is_empty());
    // a builder's or a general agent's edit is no spec agent's
    agent_edits("builder", "Edit", at, "specs/open/features/477-a/tasks.md");
    assert!(main_runs(&format!("git -C {at} add -A"), at).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn a_shell_write_and_a_notebook_edit_are_recorded_and_a_new_file_held_until_committed() {
    let r = repo("shell");
    let at = r.as_str();
    agent_edits("spec-cycle", "Bash", at, "specs/open/features/479-b/new.md");
    agent_edits(
        "spec-cycle",
        "NotebookEdit",
        at,
        "specs/open/features/477-a/n.ipynb",
    );
    let got = main_runs(&format!("git -C {at} add -u && git -C {at} add specs"), at);
    let ok = refused(&got, "  specs/open/features/479-b/new.md  (spec-cycle");
    assert!(ok, "{got:?}");
    let ok = refused(&got, "  specs/open/features/477-a/n.ipynb  (spec-cycle");
    assert!(ok, "{got:?}");
    // a plain add naming nothing, a commit with nothing staged and an add in no repository take nothing
    assert!(main_runs(&format!("git -C {at} add && git -C {at} commit -m x"), at).is_empty());
    assert!(main_runs("git -C /nonexistent-477-t33 add -A", at).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn the_parts_read_as_git_reads_them() {
    let s = |a: &[&str]| add_specs(&a.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>());
    assert_eq!(s(&["-A"]), [":/"]);
    assert_eq!(s(&["--update"]), [":/"]);
    assert_eq!(s(&["--all", "specs"]), ["specs"]);
    assert_eq!(s(&["-v", "--", "-odd"]), ["-odd"]);
    assert!(s(&["-v", "--chmod=+x"]).is_empty());
    // a call outside any repository, or naming none, takes nothing
    assert!(repo_of(Path::new("/")).is_none());
    let nowhere = Commit {
        repo: "/nonexistent-477-t33".to_owned(),
        message: None,
        args: vec!["-A".to_owned()],
    };
    assert!(taken(&nowhere).is_empty());
    let r = repo("parts");
    let at = Path::new(r.as_str());
    let (top, common) = repo_of(&at.join("specs/new/deeper.md")).unwrap();
    assert!(held(
        &top,
        &common,
        &["specs/open/features/477-a/tasks.md".to_owned()]
    )
    .is_empty());
    let one = [Held {
        path: "a".to_owned(),
        agent: "spec-amend".to_owned(),
        minutes: 3,
    }];
    let text = refusal(
        &Commit {
            repo: String::new(),
            message: None,
            args: vec![],
        },
        at,
        false,
        &one,
        &["b".to_owned()],
    );
    assert!(text.contains("commit -m '<subject>' -- b"), "{text}");
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn a_write_outside_any_repository_or_into_its_git_directory_records_nothing() {
    let r = repo("outside");
    let at = r.as_str();
    agent_edits("spec-amend", "Write", at, ".git/x");
    let out = karo_os::tempdir::TempDir::new("guard-swept-norepo");
    let got = call(
        json!({"tool_name": "Edit", "tool_input": {"file_path": out.join("f").to_string_lossy()},
        "agent_type": "spec-amend", "agent_id": "s1", "cwd": at}),
    );
    assert!(got.is_empty());
    // an edit naming the top of the repository itself is no file of it
    let got = call(
        json!({"tool_name": "Edit", "tool_input": {"file_path": at}, "agent_type": "spec-amend", "agent_id": "s1", "cwd": at}),
    );
    assert!(got.is_empty());
    assert!(!Path::new(at).join(".git/karo-agent-edits.json").exists());
    // the main session's call that neither adds nor commits is not read
    assert!(main_runs("git status", at).is_empty());
    // a read tool records nothing
    let got = call(
        json!({"tool_name": "Read", "tool_input": {"file_path": format!("{at}/x")}, "agent_type": "spec-amend", "agent_id": "s1", "cwd": at}),
    );
    assert!(got.is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn an_edit_thrown_away_uncommitted_spends_its_record_at_the_session_s_next_call() {
    // a spec-cycle's tasks.md edit discarded by `git checkout`, then the session's own filing changes the same file
    let r = repo("discard");
    let at = r.as_str();
    agent_edits(
        "spec-cycle",
        "Edit",
        at,
        "specs/open/features/477-a/tasks.md",
    );
    let discard =
        format!("DISCARD_OK=\"the cycle's draft\" git -C {at} checkout -- specs/open/features/477-a/tasks.md");
    assert!(main_runs(&discard, at).is_empty());
    git(
        at,
        &["checkout", "--", "specs/open/features/477-a/tasks.md"],
    );
    // the filing's own call: the file matches HEAD here, so the record is spent before it writes
    assert!(main_runs("make task-add F=477 TITLE=x", at).is_empty());
    std::fs::write(
        Path::new(at).join("specs/open/features/477-a/tasks.md"),
        "filed\n",
    )
    .unwrap();
    let got = main_runs(&format!("git -C {at} add specs/"), at);
    assert!(got.is_empty(), "{got:?}");
    // a record still standing is kept by the same reading, and a new file's record is spent once the file is gone
    agent_edits(
        "spec-amend",
        "Edit",
        at,
        "specs/open/features/479-b/spec.md",
    );
    agent_edits(
        "spec-amend",
        "Write",
        at,
        "specs/open/features/479-b/new.md",
    );
    std::fs::remove_file(Path::new(at).join("specs/open/features/479-b/new.md")).unwrap();
    assert!(main_runs("ls", at).is_empty());
    let got = main_runs(&format!("git -C {at} add -A"), at);
    let ok = refused(&got, "  specs/open/features/479-b/spec.md  (spec-amend");
    assert!(ok, "{got:?}");
    let all = std::fs::read_to_string(Path::new(at).join(".git/karo-agent-edits.json")).unwrap();
    let ok = !all.contains("new.md") && !all.contains("tasks.md");
    assert!(ok, "{all}");
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn a_linked_tree_is_located_by_its_git_file_and_a_damaged_one_nowhere() {
    let r = repo("linked");
    let at = r.as_str();
    let linked = format!("{at}/linked");
    // its files as `git worktree add` writes them
    karo_os::testkit::worktree(&Path::new(at).join(".git"), Path::new(&linked), "linked");
    std::fs::create_dir_all(Path::new(&linked).join("specs")).unwrap();
    let (top, common) = located(&Path::new(&linked).join("specs")).unwrap();
    assert_eq!(top, Path::new(&linked));
    assert_eq!(common.canonicalize().unwrap(), Path::new(at).join(".git"));
    // a git file naming no gitdir, and one whose gitdir holds no commondir (a submodule's), as git reads them
    let odd = karo_os::tempdir::TempDir::new("guard-swept-odd");
    std::fs::write(odd.join(".git"), "nonsense\n").unwrap();
    assert!(located(&odd).is_none());
    std::fs::write(odd.join(".git"), "gitdir: modules/x\n").unwrap();
    let (_, common) = located(&odd).unwrap();
    assert!(common.ends_with("modules/x"), "{common:?}");
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn a_record_whose_write_has_not_landed_outlives_the_session_s_calls_until_its_grace_ends() {
    // a spec agent's Bash command is recorded before it runs; the main session's calls while it runs spend nothing
    let r = repo("pending");
    let at = r.as_str();
    let file = format!("{at}/specs/open/features/479-b/spec.md");
    let ti = json!({"command": format!("sleep 5; echo changed > {file}")});
    let pre = json!({"tool_name": "Bash", "tool_input": ti, "cwd": at, "agent_type": "spec-cycle", "agent_id": "s1",
        "tool_use_id": "tu1"});
    let got = call(pre.clone());
    assert!(got.is_empty(), "{got:?}");
    assert!(main_runs("ls", at).is_empty());
    std::fs::write(&file, "changed\n").unwrap();
    let got = main_runs(&format!("git -C {at} add -A"), at);
    let ok = refused(&got, "  specs/open/features/479-b/spec.md  (spec-cycle");
    assert!(ok, "{got:?}");
    // another call's end and one naming no call settle nothing; its own end lands it, and a second end finds it landed
    let store = Path::new(at).join(".git/karo-agent-edits.json");
    for id in ["other", "", "tu1", "tu1"] {
        let mut end = pre.clone();
        end["tool_use_id"] = json!(id);
        let e = Event {
            name: "PostToolUse".to_owned(),
            input: end,
        };
        assert!((GUARD.decide)(&e, &Session::from_input(&e.input)).is_empty());
        let text = std::fs::read_to_string(&store).unwrap();
        assert_eq!(text.contains("\"landed\":true"), id == "tu1", "{text}");
    }
    // once landed, a discard spends it at the next call
    git(at, &["checkout", "--", "specs/open/features/479-b/spec.md"]);
    assert!(main_runs("ls", at).is_empty());
    std::fs::write(&file, "the session's\n").unwrap();
    assert!(main_runs(&format!("git -C {at} add -A"), at).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn a_record_whose_write_never_lands_is_spent_once_its_grace_is_past() {
    // a path the command was read to write but did not, its file matching HEAD all along
    let r = repo("grace");
    let at = r.as_str();
    let file = format!("{at}/specs/open/features/477-a/tasks.md");
    let ti = json!({"command": format!("echo changed > {file}")});
    let got = call(
        json!({"tool_name": "Bash", "tool_input": ti, "cwd": at, "agent_type": "spec-cycle", "agent_id": "s1"}),
    );
    assert!(got.is_empty(), "{got:?}");
    let store = Path::new(at).join(".git/karo-agent-edits.json");
    assert!(main_runs("ls", at).is_empty());
    let text = std::fs::read_to_string(&store).unwrap();
    assert!(text.contains("tasks.md"), "{text}");
    let mut all: Value = serde_json::from_str(&text).unwrap();
    let t = all[&file]["t"].as_f64().unwrap() - super::GRACE.as_secs_f64() - 1.0;
    all[&file]["t"] = json!(t);
    std::fs::write(&store, all.to_string()).unwrap();
    assert!(main_runs("ls", at).is_empty());
    let text = std::fs::read_to_string(&store).unwrap();
    assert!(!text.contains("tasks.md"), "{text}");
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn a_record_whose_call_ends_unseen_lands_once_its_grace_is_past_and_its_file_differs() {
    // a waiting record past GRACE whose file now differs from HEAD is marked landed, kept
    let r = repo("unseen");
    let at = r.as_str();
    let file = format!("{at}/specs/open/features/477-a/tasks.md");
    let ti = json!({"command": format!("echo changed > {file}")});
    let got = call(
        json!({"tool_name": "Bash", "tool_input": ti, "cwd": at, "agent_type": "spec-cycle", "agent_id": "s1"}),
    );
    assert!(got.is_empty(), "{got:?}");
    let store = Path::new(at).join(".git/karo-agent-edits.json");
    let mut all: Value = serde_json::from_str(&std::fs::read_to_string(&store).unwrap()).unwrap();
    assert_eq!(all[&file]["landed"], json!(false));
    let t = all[&file]["t"].as_f64().unwrap() - super::GRACE.as_secs_f64() - 1.0;
    all[&file]["t"] = json!(t);
    std::fs::write(&store, all.to_string()).unwrap();
    std::fs::write(&file, "changed\n").unwrap();
    assert!(main_runs("ls", at).is_empty());
    let left: Value = serde_json::from_str(&std::fs::read_to_string(&store).unwrap()).unwrap();
    assert_eq!(left[&file]["landed"], json!(true), "{left}");
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn spend_at_drops_a_spent_record_and_starts_no_git_where_none_is_stored() {
    // outside any repository nothing is read
    super::spend_at("/proc");
    let r = repo("spend-at");
    let at = r.as_str();
    let store = Path::new(at).join(".git/karo-agent-edits.json");
    super::spend_at(at);
    assert!(!store.exists());
    let rec = json!({"agent": "spec-cycle", "blob": "not-head"});
    let mut all = serde_json::Map::new();
    all.insert(
        format!("{at}/specs/open/features/477-a/tasks.md"),
        rec.clone(),
    );
    // another tree's record in the same store: passed over, kept
    all.insert(
        "/elsewhere/specs/open/features/477-a/tasks.md".to_owned(),
        rec,
    );
    std::fs::write(&store, Value::Object(all).to_string()).unwrap();
    super::spend_at(&format!("{at}/specs"));
    let left: Value = serde_json::from_str(&std::fs::read_to_string(&store).unwrap()).unwrap();
    let keys: Vec<&String> = left.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["/elsewhere/specs/open/features/477-a/tasks.md"]);
}

// A spec agent's Bash call `id` on `rel`: its `PreToolUse`, the write itself where `writes`, then its end (`ev`, the payload's
// `tool_response` given).
fn agent_bash(at: &str, rel: &str, id: &str, writes: bool, ev: &str, response: Value) {
    let file = format!("{at}/{rel}");
    let input = json!({"tool_name": "Bash", "tool_input": {"command": format!("echo changed > {file}")}, "cwd": at,
        "agent_type": "spec-cycle", "agent_id": "s1", "tool_use_id": id});
    assert!(call(input.clone()).is_empty());
    if writes {
        std::fs::write(&file, "changed\n").unwrap();
    }
    let mut end = input;
    end["tool_response"] = response;
    let e = Event {
        name: ev.to_owned(),
        input: end,
    };
    assert!((GUARD.decide)(&e, &Session::from_input(&e.input)).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn a_bash_record_is_settled_when_its_own_call_ends() {
    // the command names a path it never writes; it ends, and the session's own edit of the file is then its own
    let r = repo("settle");
    let at = r.as_str();
    agent_bash(
        at,
        "specs/open/features/479-b/spec.md",
        "tu1",
        false,
        "PostToolUse",
        json!({}),
    );
    std::fs::write(
        Path::new(at).join("specs/open/features/479-b/spec.md"),
        "the session's\n",
    )
    .unwrap();
    assert!(main_runs("ls", at).is_empty());
    let got = main_runs(&format!("git -C {at} add -A"), at);
    assert!(got.is_empty(), "{got:?}");
    git(at, &["checkout", "--", "specs/open/features/479-b/spec.md"]);
    // a command that writes, failing or not, lands as it ends: held, and a discard spends it at the next call
    agent_bash(
        at,
        "specs/open/features/479-b/spec.md",
        "tu2",
        true,
        "PostToolUseFailure",
        json!({}),
    );
    let got = main_runs(&format!("git -C {at} add -A"), at);
    let ok = refused(&got, "  specs/open/features/479-b/spec.md  (spec-cycle");
    assert!(ok, "{got:?}");
    git(at, &["checkout", "--", "specs/open/features/479-b/spec.md"]);
    assert!(main_runs("ls", at).is_empty());
    std::fs::write(
        Path::new(at).join("specs/open/features/479-b/spec.md"),
        "the session's\n",
    )
    .unwrap();
    assert!(main_runs(&format!("git -C {at} add -A"), at).is_empty());
    git(at, &["reset", "-q", "--hard"]);
    // a call moved to the background ends later, unseen: its record waits out GRACE, held against the session's edit meanwhile
    agent_bash(
        at,
        "specs/open/features/477-a/tasks.md",
        "tu3",
        false,
        "PostToolUse",
        json!({"backgroundTaskId": "b1"}),
    );
    std::fs::write(
        Path::new(at).join("specs/open/features/477-a/tasks.md"),
        "the session's\n",
    )
    .unwrap();
    let got = main_runs(&format!("git -C {at} add -A"), at);
    let ok = refused(&got, "  specs/open/features/477-a/tasks.md  (spec-cycle");
    assert!(ok, "{got:?}");
    // an end that names a file no record holds, or one outside any repository, another agent's end and an Edit's settle nothing
    let store = Path::new(at).join(".git/karo-agent-edits.json");
    let before = std::fs::read_to_string(&store).unwrap();
    let cmds = [
        format!("echo x > {at}/specs/open/features/477-a/other.md"),
        "echo x > /nonexistent-477-t54/f".to_owned(),
    ];
    for (agent, tool, cmd) in [
        ("spec-cycle", "Bash", &cmds[0]),
        ("spec-cycle", "Bash", &cmds[1]),
        ("builder", "Bash", &cmds[0]),
        ("spec-cycle", "Edit", &cmds[0]),
    ] {
        let e = Event {
            name: "PostToolUse".to_owned(),
            input: json!({"tool_name": tool, "tool_input": {"command": cmd}, "cwd": at, "agent_type": agent,
                "agent_id": "s1", "tool_use_id": "tu3"}),
        };
        assert!((GUARD.decide)(&e, &Session::from_input(&e.input)).is_empty());
    }
    assert_eq!(std::fs::read_to_string(&store).unwrap(), before);
}

// The close-out workflow's runner edits in the coordinator's tree as the spec agents do (a procedure's records), so the main session's broad add takes none of its uncommitted edits.
// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn the_close_out_runners_uncommitted_edit_is_held_from_the_sessions_broad_add() {
    let r = repo("close-out");
    let at = r.as_str();
    agent_edits(
        "close-out-runner",
        "Write",
        at,
        "specs/open/features/477-a/tasks.md",
    );
    let got = main_runs(&format!("git -C {at} add -A"), at);
    let ok = refused(
        &got,
        "None of the changed files is yours: drop this git add.",
    );
    assert!(ok, "{got:?}");
}

// The verdict-apply step edits an ident's directory in the coordinator's tree before its own commit, so the main session's broad
// add takes none of its uncommitted edits either.
// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
#[test]
fn the_verdict_apply_steps_uncommitted_edit_is_held_from_the_sessions_broad_add() {
    let r = repo("verdict-apply");
    let at = r.as_str();
    agent_edits(
        "verdict-apply",
        "Edit",
        at,
        "specs/open/features/479-b/spec.md",
    );
    let got = main_runs(&format!("git -C {at} add -A"), at);
    let ok = refused(
        &got,
        "None of the changed files is yours: drop this git add.",
    );
    assert!(ok, "{got:?}");
}

// Asserts WHO_MAY_WRITE_WHERE.agent_edits_not_swept.
// Catches the session's `git commit -a` with no add in it passed over an agent's uncommitted edit, the `.git` entry itself recorded as a
// file of the tree, a null background id read as a call moved there, and a store that cannot be written stopping the call.
#[test]
fn a_commit_alone_is_judged_and_a_null_background_id_is_an_end() {
    let r = repo("commit-alone");
    let at = r.as_str();
    let store = Path::new(at).join(".git/karo-agent-edits.json");
    let entry = json!({"tool_name": "Edit", "tool_input": {"file_path": format!("{at}/.git")},
        "agent_type": "spec-amend", "agent_id": "s1", "cwd": at});
    assert!(call(entry).is_empty() && !store.exists());
    let file = "specs/open/features/479-b/spec.md";
    let response = json!({"backgroundTaskId": null});
    agent_bash(at, file, "tu1", true, "PostToolUse", response);
    let all: Value = serde_json::from_str(&std::fs::read_to_string(&store).unwrap()).unwrap();
    assert_eq!(all[&format!("{at}/{file}")]["landed"], true);
    let got = main_runs(&format!("git -C {at} commit -qam x"), at);
    assert!(refused(&got, file), "{got:?}");

    let nowhere = Path::new(at).join("no-such-directory");
    super::save(&nowhere, &serde_json::Map::new());
    assert!(!nowhere.exists());
}
