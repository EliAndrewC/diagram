// The guard on a stand-in `/proc` and an `sh` stand-in for the gate's tree check, which says "unseen" while `unseen` exists
// (`tests/hooks/test-gate-write-hooks.sh`, replayed through the shim, is the verdict).

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{decide, judge, top_of, Ctx};
use crate::guards::finished_run_hooks::runs::Procs;
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;
use crate::shared::tool::ask;

struct World {
    top: PathBuf,
    proc: PathBuf,
    _root: crate::shared::tempdir::TempDir,
}

fn world(tag: &str) -> World {
    crate::shared::log::quiet();
    let root = crate::shared::tempdir::TempDir::new(&format!("guard-gate-write-{tag}"));
    let top = root.join("tree");
    std::fs::create_dir_all(top.join("scripts/gates")).unwrap();
    std::fs::create_dir_all(top.join("l7r/x")).unwrap();
    std::fs::create_dir_all(root.join("proc")).unwrap();
    let t = top.canonicalize().unwrap();
    assert!(ask(
        Path::new("/"),
        "git",
        &["init", "-q", &t.to_string_lossy()],
        ""
    )
    .ok());
    crate::guards::write_executable(
        &t.join("scripts/gates/l7r-gate.sh"),
        &format!("#!/bin/sh\n[ -f {}/unseen ]\n", t.display()),
    );
    World {
        top: t,
        proc: root.join("proc"),
        _root: root,
    }
}

impl World {
    fn make(&self, pid: u32, program: &str, target: &str, cwd: &Path) {
        let d = self.proc.join(pid.to_string());
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("cmdline"), format!("{program}\0{target}\0")).unwrap();
        std::os::unix::fs::symlink(cwd, d.join("cwd")).unwrap();
    }

    fn run(&self, tool: &str, input: &Value) -> Vec<Answer> {
        self.run_at(tool, input, "")
    }

    fn run_at(&self, tool: &str, input: &Value, cwd: &str) -> Vec<Answer> {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": tool, "tool_input": input, "cwd": cwd}),
        };
        let s = Session::from_input(&e.input);
        judge(
            &e,
            &s,
            &Ctx {
                procs: Procs {
                    root: self.proc.clone(),
                    mine: 99_999,
                },
                top: self.top.clone(),
            },
        )
    }

    fn bash(&self, cmd: &str) -> Vec<Answer> {
        self.run("Bash", &json!({"command": cmd}))
    }

    // A call from a session whose hook process stands in `here`, the event naming no `cwd`.
    fn run_from(&self, here: &Path, tool: &str, input: &Value) -> Vec<Answer> {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": tool, "tool_input": input}),
        };
        let s = Session::from_input(&e.input);
        judge(
            &e,
            &s,
            &Ctx {
                procs: Procs {
                    root: self.proc.clone(),
                    mine: 99_999,
                },
                top: here.to_path_buf(),
            },
        )
    }

    fn file(&self, rel: &str) -> String {
        self.top.join(rel).to_string_lossy().into_owned()
    }
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn nothing_is_refused_with_no_gate_running_here() {
    let w = world("idle");
    assert_eq!(top_of(Path::new("/proc/self")), Path::new("/proc/self"));
    assert_eq!(top_of(&w.top.join("l7r/x")), w.top);
    assert!(w.bash("git commit -qm x").is_empty());
    w.make(50, "make", "done", Path::new("/elsewhere"));
    w.make(51, "/usr/bin/python3", "make done", &w.top);
    // a gate whose cwd cannot be read stands in no tree (451 T406)
    let gone = w.proc.join("52");
    std::fs::create_dir_all(&gone).unwrap();
    std::fs::write(gone.join("cmdline"), "make\0done\0").unwrap();
    assert!(w.bash("git commit -qm x").is_empty());
}

// The refusal's wording, cut for message-check BREVITY (451 T483): the escape and its bar, no feature trail, no aside.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn the_refusal_names_the_escape_and_its_bar_and_nothing_spare() {
    let w = world("wording");
    w.make(61, "/usr/bin/make", "done", &w.top);
    let refusal = w.bash("git add -A");
    assert!(refused(
        &refusal,
        "`make verify-wait`, run_in_background, then make the change.\n(escape: GATE_WRITE_OK=\"<reason>\", two words or more)"
    ));
    assert!(!refused(&refusal, "its exit is the notification") && !refused(&refusal, "plan D13"));
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_running_gate_refuses_a_change_it_would_see() {
    let w = world("gate");
    w.make(60, "/usr/bin/make", "done", &w.top);
    let refusal = w.bash("git add -A");
    assert!(
        refused(&refusal, "while this tree's `make done` runs")
            && refused(&refusal, "make verify-wait")
    );
    assert!(refused(
        &w.bash("make tick F=1 T=T1"),
        "make tick (it writes a tracked record)"
    ));
    assert!(refused(
        &w.bash("make record-checked X=1"),
        "make record-checked"
    ));
    // feature 451 T02: the target the one make detector reads, never a word of an argument
    assert!(refused(
        &w.bash("timeout 60 make accept X=1"),
        "make accept (it writes a tracked record)"
    ));
    // 467 T39: behind `flock <lock>` the make is still where it stands
    assert!(refused(
        &w.bash("flock /tmp/heavy.lock make tick F=1 T=T1"),
        "make tick (it writes a tracked record)"
    ));
    assert!(w.bash("make land T=T1 NOTE=tick").is_empty());
    assert!(w.bash("tail -3 log").is_empty() && w.bash("make append LINE=x").is_empty());
    // 461 T191 (measured 2026-11-29, `--would-write` exit 1): research/to-download.md, docs/records/work-budget-changes.jsonl and, on its
    // flag alone, specs/<f>/report.md - a plain feature-report, and a WRITE= left empty, only read
    for (cmd, target) in [
        ("make download-add FILE=d.md", "download-add"),
        (
            "make budget-change PHASE=p TO=1 WORDS=\"x y\"",
            "budget-change",
        ),
        ("make feature-report F=461 WRITE=1", "feature-report"),
        ("WRITE=1 make feature-report F=461", "feature-report"),
    ] {
        let refusal = format!("make {target} (it writes a tracked record)");
        assert!(refused(&w.bash(cmd), &refusal), "{cmd}");
    }
    for read in [
        "make feature-report F=461",
        "make feature-report F=461 WRITE=",
        "make feature-report F=461 | grep WRITE=1",
        "make tiers; echo WRITE=1",
    ] {
        assert!(w.bash(read).is_empty(), "{read}");
    }
    assert!(w.run("Read", &json!({"file_path": "/x"})).is_empty());
    assert!(w
        .run(
            "Edit",
            &json!({"file_path": "/outside/a.txt", "old_string": "a", "new_string": "b"})
        )
        .is_empty());
}

// 451 T307: on 2026-11-26 07:51 the session, standing in the clone while its gate ran, was refused `cd <a builder's worktree> &&
// git add -u; git commit` - a commit that moves another tree's HEAD and index, which the clone's gate never compares. A git commit
// or add, and a make that writes a tracked record, are held only where the walk places them in the gated tree (or cannot place
// them); and a file under the tree's `.git` (a builder's handoff, refused 2026-11-26 01:22) is no file of the tree.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_commit_in_another_tree_is_not_held() {
    let w = world("other-tree");
    w.make(60, "/usr/bin/make", "done", &w.top);
    let other = w.top.parent().unwrap().join("tree-t265");
    std::fs::create_dir_all(&other).unwrap();
    let (top, there) = (w.top.display().to_string(), other.display().to_string());
    assert!(ask(Path::new("/"), "git", &["init", "-q", &there], "").ok());
    for cmd in [
        format!("cd {there} && rm -f x.profraw; git add -u; git commit -q -F /tmp/m 2>&1|tail -1"),
        format!("git -C {there} commit -qm x"),
        format!("git -C {there} add -A"),
        format!("cd {there} && make tick F=1 T=T1 NOTE=x"),
        // a make's own `-C` places it (451 T409)
        format!("make -C {there} accept X=1"),
        // ...behind `flock <lock>` too (467 T39: read as the program `flock`, the make went unplaced and was held)
        format!("flock /tmp/heavy.lock make -C {there} accept X=1"),
    ] {
        assert_eq!(w.bash(&cmd), Vec::new(), "{cmd}");
    }
    for cmd in [
        "git commit -qm x".to_owned(),
        "git -C . add -A".to_owned(),
        format!("cd {there} && git -C {top} commit -qm x"),
        format!("cd {there}; cd {top}/l7r && git add -A"),
        format!("git -C {there} add -A; git commit -qm x"),
        // a place the walk cannot read is held, as before
        "cd \"$T307_SOMEWHERE\" && git commit -qm x".to_owned(),
        // ...and a commit the walk does not find where the pattern does
        "echo 'a; git commit -qm x'".to_owned(),
        format!("cd {there}; cd {top} && make tick F=1 T=T1 NOTE=x"),
        // ...and a make sent back into the gated tree by its own `-C` is held (451 T409)
        format!("cd {there} && make -C {top} tick F=1 T=T1 NOTE=x"),
    ] {
        let held = refused(&w.bash(&cmd), "while this tree's `make done` runs");
        assert!(held, "{cmd}");
    }
    let handoff = format!("{top}/.git/l7r-handoffs/T254-a.md");
    assert!(w
        .run("Write", &json!({"file_path": handoff, "content": "x"}))
        .is_empty());
    assert!(refused(
        &w.run(
            "Write",
            &json!({"file_path": w.file("l7r/x/a.py"), "content": "x"})
        ),
        "an Write of l7r/x/a.py"
    ));
}

// 451 T406: the guard asked whether a gate ran in the tree its own process stood in, so `git -C <the gated clone> commit` sent
// from a session standing in a pool tree passed while the clone's gate ran. A commit, an add or a record-writing make is held in
// ANY tree where a gate runs that the walk places it in; a command it cannot place is held only in the tree it stands in.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_commit_sent_into_a_gated_tree_from_another_is_held() {
    let w = world("into-gated");
    w.make(60, "/usr/bin/make", "done", &w.top);
    // two of the tree's makes, one tree gated
    w.make(61, "make", "--no-print-directory done", &w.top.join("l7r"));
    let pool = w.top.parent().unwrap().join("pool-b1");
    std::fs::create_dir_all(&pool).unwrap();
    let (top, there) = (w.top.display().to_string(), pool.display().to_string());
    assert!(ask(Path::new("/"), "git", &["init", "-q", &there], "").ok());
    let from_pool = |cmd: &str| w.run_from(&pool, "Bash", &json!({"command": cmd}));
    for cmd in [
        format!("git -C {top} commit -qm x"),
        format!("git -C {top} add -A"),
        format!("cd {top}/l7r && git commit -qm x"),
        format!("make -C {top} tick F=1 T=T1 NOTE=x"),
        format!("cd {top} && make record-checked X=1"),
    ] {
        let held = refused(&from_pool(&cmd), "while this tree's `make done` runs");
        assert!(held, "{cmd}");
    }
    // the pool tree's own writes, and what the walk cannot place, are not the gated tree's
    for cmd in [
        "git commit -qm x".to_owned(),
        format!("git -C {there} add -A"),
        "make tick F=1 T=T1 NOTE=x".to_owned(),
        "cd \"$T406_SOMEWHERE\" && git commit -qm x".to_owned(),
        "echo 'a; git commit -qm x'".to_owned(),
    ] {
        assert_eq!(from_pool(&cmd), Vec::new(), "{cmd}");
    }
    // a Write into the gated tree from the pool tree is held as a commit is (451 T430)
    let write = json!({"file_path": w.file("l7r/x/a.py"), "content": "x"});
    let held = refused(
        &w.run_from(&pool, "Write", &write),
        "an Write of l7r/x/a.py",
    );
    assert!(held);
    // from the gated tree, a commit sent into the pool tree passes, as T307 built
    assert_eq!(w.bash(&format!("git -C {there} commit -qm x")), Vec::new());
}

// 451 T430: an Edit, a Write or a shell write was judged only in the tree the hook's process stood in, so one sent INTO a gated
// tree from a session standing in another - a builder cd'ed into its pool tree writing the clone while the clone's gate ran - was
// not held. Each is judged by the tree its target lands in: the file's for an Edit or a Write, the walk's place for a shell write.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_write_sent_into_a_gated_tree_from_another_is_held() {
    let w = world("write-into-gated");
    w.make(60, "/usr/bin/make", "done", &w.top);
    std::fs::write(w.top.join("l7r/x/a.py"), "a\n").unwrap();
    let pool = w.top.parent().unwrap().join("pool-t430");
    std::fs::create_dir_all(&pool).unwrap();
    let (top, there) = (w.top.display().to_string(), pool.display().to_string());
    assert!(ask(Path::new("/"), "git", &["init", "-q", &there], "").ok());
    std::fs::write(pool.join("b.py"), "a\n").unwrap();
    let from_pool = |tool: &str, input: &Value| w.run_from(&pool, tool, input);
    let sh = |cmd: &str| json!({"command": cmd});
    let edit = json!({"file_path": w.file("l7r/x/a.py"), "old_string": "a", "new_string": "b"});
    assert!(refused(&from_pool("Edit", &edit), "an Edit of l7r/x/a.py"));
    let nb = json!({"notebook_path": w.file("n.ipynb")});
    let held = refused(
        &from_pool("NotebookEdit", &nb),
        "an NotebookEdit of n.ipynb",
    );
    assert!(held);
    let a = "l7r/x/a.py";
    for (cmd, rel) in [
        (format!("echo x > {top}/{a}"), a),
        (format!("cp /tmp/x {top}/l7r/x/new.py"), "l7r/x/new.py"),
        (format!("cd {top} && sed -i s/a/b/ {a}"), a),
        (format!("cd {top}/l7r && rm x/a.py"), a),
        (format!("git -C {top} apply /tmp/p.patch"), "."),
        (
            format!("python3 -c \"open('{top}/{a}','w').write('x')\""),
            a,
        ),
    ] {
        let got = from_pool("Bash", &sh(&cmd));
        let held = refused(&got, &format!("a shell write of {rel}"));
        assert!(held, "{cmd}: {got:?}");
    }
    // the pool tree's own writes, a handoff under the gated tree's `.git`, and a place the walk cannot read pass
    let own = json!({"file_path": pool.join("b.py"), "old_string": "a", "new_string": "b"});
    assert_eq!(from_pool("Edit", &own), Vec::new());
    let notes = format!("{top}/.git/l7r-handoffs/T430-a.md");
    let handoff = json!({"file_path": notes, "content": "x"});
    assert_eq!(from_pool("Write", &handoff), Vec::new());
    for cmd in [
        "echo x > b.py".to_owned(),
        format!("cd {there} && cp /tmp/x b.py"),
        format!("cp {top}/l7r/x/a.py b.py"),
        "echo x > \"$T430_SOMEWHERE/l7r/x/a.py\"".to_owned(),
        "cd \"$T430_SOMEWHERE\" && cp /tmp/x l7r/x/a.py".to_owned(),
        format!("echo x > {top}/.git/t430-scratch"),
    ] {
        assert_eq!(from_pool("Bash", &sh(&cmd)), Vec::new(), "{cmd}");
    }
    // from the gated tree, a write into the pool tree passes, as T307 built
    assert_eq!(w.bash(&format!("echo x > {there}/b.py")), Vec::new());
    // and what the gated tree's own check does not see passes from the pool tree too
    std::fs::write(w.top.join("unseen"), "").unwrap();
    assert_eq!(from_pool("Edit", &edit), Vec::new());
    let cp = sh(&format!("cp /tmp/x {top}/{a}"));
    assert_eq!(from_pool("Bash", &cp), Vec::new());
}

// `GUARD_EDIT_OK`: 461 T27 (plan D10, FR-001) - the fixture over the clone and the lane's tree, a worktree of the clone beside it,
// whose gate the lane starts as `make --no-print-directory done NO_CUTOFF=1` standing in it (`land/long_runs.rs`'s `run_gate`). A
// commit, an Edit and a `make task-add` in the clone are let through while the lane's gate runs; the same aimed into the lane's tree
// are held. WHY the task-add: it writes the feature's `tasks.md` and `plan.md`, which the gate's tree check sees (measured
// 2026-11-27: `preflight --tree-check --would-write` exit 1 for both), yet no make but a tick, an accept or a record-checked was held.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn the_clone_writes_while_the_lane_trees_gate_runs() {
    let w = world("lane");
    let base = w.top.parent().unwrap();
    let (clone, lane) = (base.join("clone"), base.join("clone-land"));
    let (c, l) = (clone.display().to_string(), lane.display().to_string());
    let git = |args: &[&str]| assert!(ask(Path::new("/"), "git", args, "").ok(), "{args:?}");
    git(&["init", "-q", &c]);
    std::fs::write(clone.join("a.md"), "a\n").unwrap();
    git(&["-C", &c, "add", "-A"]);
    git(&[
        "-C",
        &c,
        "-c",
        "user.email=t@t",
        "-c",
        "user.name=t",
        "commit",
        "-qm",
        "base",
    ]);
    git(&["-C", &c, "worktree", "add", "-q", "--detach", &l]);
    w.make(
        70,
        "/usr/bin/make",
        "--no-print-directory done NO_CUTOFF=1",
        &lane,
    );
    let edit = |file: &Path| json!({"file_path": file, "old_string": "a", "new_string": "b"});
    let from = |here: &Path, cmd: &str| w.run_from(here, "Bash", &json!({"command": cmd}));
    for cmd in [
        "git add -A && git commit -qm x".to_owned(),
        format!("git -C {c} commit -qm x"),
        "make task-add F=461 TITLE=x".to_owned(),
        format!("cd {c} && make task-add F=461 TITLE=x"),
    ] {
        assert_eq!(from(&clone, &cmd), Vec::new(), "{cmd}");
    }
    assert_eq!(
        w.run_from(&clone, "Edit", &edit(&clone.join("a.md"))),
        Vec::new()
    );
    for cmd in [
        format!("git -C {l} commit -qm x"),
        format!("cd {l} && git add -A"),
        format!("make -C {l} task-add F=461 TITLE=x"),
        format!("cd {l} && make task-add F=461 TITLE=x"),
    ] {
        let held = refused(&from(&clone, &cmd), "while this tree's `make done` runs");
        assert!(held, "{cmd}");
    }
    let into = w.run_from(&clone, "Edit", &edit(&lane.join("a.md")));
    assert!(refused(&into, "an Edit of a.md"));
    // in the lane's tree itself, a task-add is held as a tick is
    let own = from(&lane, "make task-add F=461 TITLE=x");
    assert!(refused(&own, "make task-add (it writes a tracked record)"));
    // 461 T80: every make target that writes a tracked spec file the gate sees is held there too, and passes in the clone (measured
    // 2026-11-29, `preflight --tree-check --would-write`: plan.md, queue.txt and gm-review.jsonl exit 1)
    // 461 T236: task-tag writes the feature's tasks.md as task-add does
    for t in [
        "task-withdraw",
        "task-tag",
        "queue-add",
        "gm-reviewed",
        "gm-escalated",
    ] {
        let said = format!("make {t} (it writes a tracked record)");
        let held = refused(&from(&lane, &format!("make {t} F=461")), &said);
        assert!(held, "{t}");
        assert_eq!(from(&clone, &format!("make {t} F=461")), Vec::new(), "{t}");
    }
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn what_the_gate_does_not_see_passes() {
    let w = world("unseen");
    w.make(60, "gmake", "--no-print-directory done", &w.top);
    std::fs::write(w.top.join("l7r/x/m.py"), "a a\n").unwrap();
    let edit = json!({"file_path": w.file("l7r/x/m.py"), "old_string": "a", "new_string": "b"});
    assert!(refused(&w.run("Edit", &edit), "an Edit of l7r/x/m.py"));
    assert!(refused(
        &w.bash("git commit -qm x"),
        "a change the gate sees"
    ));
    std::fs::write(w.top.join("unseen"), "").unwrap();
    assert!(w.run("Edit", &edit).is_empty());
    let all = json!({"file_path": w.file("l7r/x/m.py"), "old_string": "a", "new_string": "b", "replace_all": true});
    assert!(w.run("Edit", &all).is_empty());
    assert!(w
        .run(
            "Write",
            &json!({"file_path": w.file("dev/r.json"), "content": "{}"})
        )
        .is_empty());
    assert!(w.bash("git commit -qm x").is_empty());
    assert!(refused(
        &w.run("NotebookEdit", &json!({"notebook_path": w.file("n.ipynb")})),
        "an NotebookEdit of n.ipynb"
    ));
    assert!(refused(
        &w.run(
            "Edit",
            &json!({"file_path": w.file("gone.py"), "old_string": "a", "new_string": "b"})
        ),
        "an Edit of gone.py"
    ));
}

// 451 T500: the tree check is asked of the launcher by `bash`, not by its `#!/usr/bin/env bash` (2.5 ms a call), so a launcher
// with no shebang and no exec bit still answers.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn the_tree_check_is_asked_of_the_launcher_by_bash_not_its_shebang() {
    let w = world("unseen-bash");
    let launcher = w.top.join("scripts/gates/l7r-gate.sh");
    std::fs::remove_file(&launcher).unwrap();
    std::fs::write(&launcher, format!("[ -f {}/unseen ]\n", w.top.display())).unwrap();
    w.make(60, "gmake", "--no-print-directory done", &w.top);
    std::fs::write(w.top.join("l7r/x/m.py"), "a a\n").unwrap();
    std::fs::write(w.top.join("unseen"), "").unwrap();
    let edit = json!({"file_path": w.file("l7r/x/m.py"), "old_string": "a", "new_string": "b"});
    assert!(w.run("Edit", &edit).is_empty());
}

// 489 T01 (its plan review): a gate not built answers a hook's tree check `tool::UNBUILT`, and the check is skipped - the write
// goes through while a gate runs, where any other non-zero exit holds it. Asserts GATE_PREFLIGHT_FIRST.unseen_changes.
#[test]
fn a_gate_not_built_skips_the_tree_check() {
    let w = world("unbuilt");
    let launcher = w.top.join("scripts/gates/l7r-gate.sh");
    std::fs::write(&launcher, "exit 75\n").unwrap();
    w.make(60, "gmake", "--no-print-directory done", &w.top);
    std::fs::write(w.top.join("l7r/x/m.py"), "a a\n").unwrap();
    let edit = json!({"file_path": w.file("l7r/x/m.py"), "old_string": "a", "new_string": "b"});
    assert!(w.run("Edit", &edit).is_empty());
    std::fs::write(&launcher, "exit 1\n").unwrap();
    assert!(refused(
        &w.run("Edit", &edit),
        "while this tree's `make done` runs"
    ));
}

// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn the_escape_needs_a_reason() {
    let g = world("escape-gate");
    g.make(60, "make", "done", &g.top);
    assert!(g
        .bash("GATE_WRITE_OK=\"a deliberate fix for the gate\" git commit -qm x")
        .is_empty());
    assert!(refused(
        &g.bash("git commit -qm x  # GATE_WRITE_OK"),
        "with no reason"
    ));
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": "ls"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// `f`'s answer, or a failure once it runs past 20 s (feature 449 T185: a quadratic search, or a scan over an error it repeats, must
// fail the test rather than hang it).
fn within<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel();
    let _run = std::thread::spawn(move || tx.send(f()));
    rx.recv_timeout(std::time::Duration::from_secs(20))
        .expect("the search ran past its bound")
}

// A `git commit` or a `make tick` after many `git` or `make` words (feature 449 T185): unlimited, each pattern tried every trigger to its
// segment's end, its time the square of their count (24 s on 100 KB, measured 2026-11-18, scratchpad t185/sizecurve.log), and at `fancy_regex`'s old limit it erred and
// read as no write; each now starts at its segment's first trigger.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_write_after_many_triggers_is_seen_in_linear_time() {
    let git = format!("{}; git commit -m x", "git x ".repeat(40_000));
    let make = format!("{}; make tick F=1", "make x ".repeat(40_000));
    let found = within(move || {
        (
            super::GIT_WRITE.is_match(&git).ok(),
            crate::shared::make::invoked(&make)
                .into_iter()
                .find(|t| super::MAKE_WRITE.contains(&t.as_str())),
        )
    });
    assert_eq!(found, (Some(true), Some("tick".to_owned())));
}

// 451 T530: on 2026-11-27 about 17:40Z a commit reached the clone while its gate ran, sent as a heredoc append, then on its NEXT
// LINE `git add ... && git commit -q -F - <<'EOF'`, its message, `EOF`, `echo rc=$?` - the body holding `;`, `&`, `|` and
// apostrophes. At the hook the tree had not moved (the append not yet run), so the tree check called the commit unseen - and the
// guard returned there, never judging the command's own append, which the gate sees. The stand-in answers as the real check did:
// the tree as it stands unmoved, a write of the file seen.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_commit_after_its_own_write_in_one_command_is_held() {
    let w = world("heredoc-line");
    w.make(60, "/usr/bin/make", "done", &w.top);
    let goal = "docs/process/reviewer-notes.md";
    let body = "The GM's words; a pipe | and an & here,\nanother line's 'quote and it's done; x && y || z\n";
    let commit = |write: &str| {
        format!(
            "cat {write} <<'EOF'\n{body}EOF\ngit add {goal} && git commit -q -F - <<'EOF'\n451: the GM's goal; a & b | c\nEOF\necho rc=$?"
        )
    };
    let incident = commit(&format!(">> {goal}"));
    // the tree moved (the stand-in's default): the commit on its own line after a heredoc is held as a commit
    assert!(refused(&w.bash(&incident), "a git commit or add"));
    crate::guards::write_executable(
        &w.top.join("scripts/gates/l7r-gate.sh"),
        "#!/bin/sh\ncase \"$*\" in *--would-write*) exit 1 ;; esac\n",
    );
    assert!(refused(
        &w.bash(&incident),
        &format!("a shell write of {goal}")
    ));
    // the same commit after a write outside the tree commits nothing the gate sees
    assert!(w.bash(&commit("> /tmp/t530-out.md")).is_empty());
}

// 451 T530: a `git commit` in a heredoc's body, or with git spelled in quotes, is held as at HEAD (the tree moved, the stand-in's
// default): a body may be run - by a shell reading it, a pipe, a substitution or a script it writes - so the guard fails closed;
// and `shell_write`, which leaves git's `commit` and `add` to the commit check, does not let a quoted git through.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_commit_in_a_heredoc_body_or_spelled_in_quotes_is_held() {
    let w = world("heredoc-body");
    w.make(60, "/usr/bin/make", "done", &w.top);
    for cmd in [
        "bash <<'EOF'\ngit add -A && git commit -qm x\nEOF",
        "sh -s <<EOF\ngit commit -qm x\nEOF",
        "cat <<'EOF' | sh\ngit commit -qm x\nEOF",
        "bash -c \"$(cat <<'EOF'\ngit commit -qm x\nEOF\n)\"",
        "cat > /tmp/t530-run.sh <<'EOF'\ngit commit -qm x\nEOF\nbash /tmp/t530-run.sh",
        "python3 - <<'PY'\nimport subprocess; subprocess.run('git commit -qm x', shell=True)\nPY",
        "\"git\" commit -qm x",
        "'git' add -A",
    ] {
        assert!(refused(&w.bash(cmd), "a git commit or add"), "{cmd}");
    }
}

// 451 T531: a `git commit` only in the TEXT of a heredoc `cat` writes to a file no part of the command runs, or of a commit's
// `-F -` message, is no commit (the tree moved, the stand-in's default): T530 held it, a false refusal. Every form whose body runs,
// or whose shape the reader cannot tell, stays held.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_commit_only_in_a_heredocs_text_passes() {
    let w = world("heredoc-text");
    w.make(60, "/usr/bin/make", "done", &w.top);
    for cmd in [
        "cd /tmp && git -C /tmp/t531-elsewhere commit -q -F - <<'EOF'\nmsg: git add -A && git commit\nEOF",
        "cat > /tmp/t531-note.md <<'EOF'\ngit add -A && git commit -qm x\nEOF",
        "mkdir -p /tmp/t531 && cat >> /tmp/t531/n.md <<\"EOF\"\ngit commit -qm x\nEOF\necho done",
        "cd /tmp && cat <<'EOF' > t531-n.md && wc -l t531-n.md\ngit commit -qm x\nEOF",
        "cat >/tmp/t531-n.md <<-EOF\n\tgit commit -qm x $HOME\n\tEOF",
    ] {
        assert!(w.bash(cmd).is_empty(), "{cmd}");
    }
    for cmd in [
        // a body the shell expands runs its substitutions
        "cat > /tmp/t531-n.md <<EOF\n$(git commit -qm x)\nEOF",
        "cat > /tmp/t531-n.md <<EOF\n`git commit -qm x`\nEOF",
        // read by something that runs it, or fed on
        "cat <<'EOF' > >(sh)\ngit commit -qm x\nEOF",
        "( cat <<'EOF' ) | sh\ngit commit -qm x\nEOF",
        "cat <<'EOF' | sh\ngit commit -qm x\nEOF",
        ". /dev/stdin <<'EOF'\ngit commit -qm x\nEOF",
        "cat > /dev/stdout <<'EOF'\ngit commit -qm x\nEOF",
        "cat >&2 <<'EOF'\ngit commit -qm x\nEOF",
        "cat - /tmp/a > /tmp/t531-r.sh <<'EOF'\ngit commit -qm x\nEOF",
        // the file it writes, run later in the command
        "cat > /tmp/t531-r.sh <<'EOF'\ngit commit -qm x\nEOF\n. /tmp/t531-r.sh",
        "cd /tmp && cat > t531-r.sh <<'EOF'\ngit commit -qm x\nEOF\nchmod +x t531-r.sh && ./t531-r.sh",
        "cat > /tmp/t531-r.sh <<'EOF'\ngit commit -qm x\nEOF\nfor f in /tmp/t531-*.sh; do bash $f; done",
        "F=/tmp/t531-r.sh; cat > $F <<'EOF'\ngit commit -qm x\nEOF\nbash $F",
        // a `<<` inside quotes opens no heredoc: the next line is a command
        "echo \"cat > /tmp/n <<EOF\"\ngit commit -qm x\nEOF",
        "echo \\\" \"cat > /tmp/n <<EOF\ngit commit -qm x\nEOF\n\"",
        // a terminator the shell would not take ends no body
        "cat > /tmp/t531-n.md <<'EOF'\ngit commit -qm x\n EOF\ngit commit -qm y",
    ] {
        assert!(refused(&w.bash(cmd), "a git commit or add"), "{cmd}");
    }
}

// 451 T531: `inert`'s method form by form - each body it blanks, and each shape it leaves the command whole for.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn the_inert_method_blanks_only_what_it_can_read() {
    let read = super::inert::text_read;
    assert_eq!(
        read("cat >> /tmp/n <<'EOF'\ngit commit\nEOF\ngit log || true"),
        "cat >> /tmp/n <<'EOF'\nEOF\ngit log || true"
    );
    for cmd in [
        "cat >/tmp/n <<\\EOF\ngit commit\nEOF",
        "git commit -F- <<'EOF'\ngit add\nEOF",
        "git commit --file=- <<'EOF'\ngit add\nEOF",
        "git -C /tmp/x commit --file - <<'EOF'\ngit add\nEOF",
        "cat > /tmp/a <<'A'\nx\nA\ncat > /tmp/b <<'B'\ngit add\nB",
        // `make` beside a data file it is not handed (a plan append, then its decide), a `>&` no separator
        "cat >> specs/451-x/plan.md <<'EOF'\ngit commit\nEOF\nmake decide F=451 T=T1 2>&1 | tail -3",
    ] {
        assert_ne!(read(cmd), cmd, "{cmd}");
    }
    for cmd in [
        "git commit -qm x",
        "cat <<< 'git commit'",
        "cat << \nx",
        "cat > /tmp/n <<'EOF\ngit commit\nEOF",
        "cat > /tmp/n <<'EOF'",
        "cat > /tmp/a <<A; cat > /tmp/b <<B\nx\nA\ny\nB",
        "git -c x=y commit -F - <<'EOF'\ngit add\nEOF",
        "git --no-pager log <<'EOF'\ngit add\nEOF",
        "git <<'EOF'\ngit add\nEOF",
        "cat > /tmp/n <<'EOF'\ngit add\nEOF\ngit -C /tmp/x",
        "git push <<'EOF'\ngit add\nEOF",
        "git commit -m x -c HEAD <<'EOF'\ngit add\nEOF",
        "git log <<'EOF'\ngit add\nEOF",
        "echo x | cat > /tmp/n <<'EOF'\ngit add\nEOF",
        "cat > /tmp/n <<'EOF' | grep x\ngit add\nEOF",
        "cat > /tmp/n /tmp/m <<'EOF'\ngit add\nEOF",
        "cat > <<'EOF'\ngit add\nEOF",
        "cat >> .git/info/x <<'EOF'\ngit add\nEOF",
        "cat > /tmp/hooks/x <<'EOF'\ngit add\nEOF",
        "cat > /tmp/${n} <<'EOF'\ngit add\nEOF",
        "make <<'EOF'\ngit add\nEOF",
        // `make` runs the program a `cat` wrote, or is handed the file by name
        "cat >> rust/x/tests.rs <<'EOF'\ngit add\nEOF\nmake rust-test CRATE=rust/x",
        "cat > /tmp/n.md <<'EOF'\ngit add\nEOF\nmake x FILE=/tmp/n.md",
        "cat > /tmp/n.md <<'EOF'\ngit add\nEOF\npython3 -c 'print(1)'",
    ] {
        assert_eq!(read(cmd), cmd, "{cmd}");
    }
}

// 467 T25, RED FIRST: a variable the same command assigned a literal earlier (`S=/tmp/x; cat > $S/f <<'EOF'`) is read as that
// literal before `inert` judges the heredoc's reader - 451 T531 held each such `cat` as a commit (18 of the 149 still held). A variable
// the shell may not hold at its use (assigned twice, in a subshell, a pipeline or after `&&`, not a literal, used before it is set,
// or a name a program reads, as `PATH`) is not read, and the command stays held.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_variable_assigned_a_literal_earlier_is_read_as_that_literal() {
    let read = super::inert::text_read;
    for cmd in [
        "S=/tmp/x; cat > $S/f.md <<'EOF'\ngit commit\nEOF",
        "S=/tmp/x && cat >> ${S}/f.md <<'EOF'\ngit commit\nEOF\nmake decide F=1",
        "J=/tmp/j; B=$J/briefs; cat > $B/n.md <<'EOF'\ngit add\nEOF",
        "d=\"/tmp/d\"\ncat > $d/n.txt <<'EOF'\ngit add\nEOF",
        "R=/tmp/l7r-check/x/REPLY.md; cat > $R <<'EOF'\ngit add\nEOF\nmake claims-checked BUNDLE=/tmp/l7r-check/x 2>&1 | tail -1",
        // the two of the 18 this frees, `cut` and `rm` quiet beside it (each runs no file it is handed)
        "S=/tmp/s; cat > $S/d.sh <<'EOF'\ngit add\nEOF\ntail -1 $S/st.log | cut -c1-120",
        "S=/tmp/s; rm -rf $S/x; cat > $S/f.txt <<'EOF'\ngit add\nEOF\ncat $S/f.txt | wc -l",
    ] {
        assert_ne!(read(cmd), cmd, "{cmd}");
    }
    for cmd in [
        // the file a variable names, run or handed on later in the command
        "F=/tmp/r.sh; cat > $F <<'EOF'\ngit add\nEOF\nbash $F",
        "S=/tmp/x; cat > $S/n.md <<'EOF'\ngit add\nEOF\nmake x FILE=$S/n.md",
        "S=/tmp/x; cat > $S/n.rs <<'EOF'\ngit add\nEOF\nmake rust-test",
        "S=.git/hooks; cat > $S/pre-commit <<'EOF'\ngit add\nEOF",
        // a value the shell may not hold at the use
        "S=/tmp/x; S=/dev; cat > $S/n.md <<'EOF'\ngit add\nEOF",
        "(S=/tmp/x); cat > $S/n.md <<'EOF'\ngit add\nEOF",
        "true && S=/tmp/x; cat > $S/n.md <<'EOF'\ngit add\nEOF",
        // a newline after `&&`, `||` or `|` carries the command on: the assignment is not sure (lane-99 f149)
        "ls /nope &&\nS=/tmp/x\ncat > $S/n.md <<'EOF'\ngit add\nEOF",
        "grep -q x f || \nS=/tmp/x\ncat > $S/n.md <<'EOF'\ngit add\nEOF",
        "echo a |\nS=/tmp/x\ncat > $S/n.md <<'EOF'\ngit add\nEOF",
        "ls /nope && # on\nS=/tmp/x\ncat > $S/n.md <<'EOF'\ngit add\nEOF",
        "S=/tmp/x & cat > $S/n.md <<'EOF'\ngit add\nEOF",
        // an escaped `$` is no variable: kept as written, and a `$` the method does not read holds the command
        "S=/tmp/x; cat > $S/n.md <<'EOF'\ngit add\nEOF\necho \\$S",
        "S=/tmp/x | true; cat > $S/n.md <<'EOF'\ngit add\nEOF",
        "S=/tmp/x cat > $S/n.md <<'EOF'\ngit add\nEOF",
        "cat > $S/n.md <<'EOF'\ngit add\nEOF\nS=/tmp/x",
        "echo $S; S=/tmp/x; cat > $S/n.md <<'EOF'\ngit add\nEOF",
        "S=$(pwd); cat > $S/n.md <<'EOF'\ngit add\nEOF",
        "S=~/x; cat > $S/n.md <<'EOF'\ngit add\nEOF",
        "S=/tmp/x; for S in /dev; do cat > $S/n.md <<'EOF'\ngit add\nEOF\ndone",
        "S=/tmp/x; cat > ${S:-/dev}/n.md <<'EOF'\ngit add\nEOF",
        // a name a program reads: `cat` itself found on a new PATH
        "PATH=/tmp/bin; cat > /tmp/n.md <<'EOF'\ngit add\nEOF",
        "GIT_PAGER=/tmp/r.sh; cat > /tmp/r.sh <<'EOF'\ngit add\nEOF\ngit log",
    ] {
        assert_eq!(read(cmd), cmd, "{cmd}");
    }
    let w = world("heredoc-variable");
    w.make(60, "/usr/bin/make", "done", &w.top);
    let freed = "S=/tmp/t25; cat > $S/n.md <<'EOF'\ngit add -A && git commit -qm x\nEOF";
    assert!(w.bash(freed).is_empty(), "{freed}");
    let held = "F=/tmp/t25-r.sh; cat > $F <<'EOF'\ngit commit -qm x\nEOF\nbash $F";
    assert!(refused(&w.bash(held), "a git commit or add"), "{held}");
}

mod shell;

// 463 T018, RED FIRST (FR-008): in the develop branch layout every tree is nested in the main checkout (`<main>/.worktrees/<role>`,
// its `.git` a file), so a write is the NEAREST tree's: a file of the coordinator's tree is no file of the main checkout's gate,
// which never sees inside a tree nested in it (git stops at the nested `.git`). The old code took a path under the gated tree's top
// for the gated tree's and refused the coordinator's own edits while a `make done` ran in the main checkout. A gate in the lane's
// nested tree still holds what lands there, wherever it is sent from - as today's `<clone>-land` does.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn in_the_develop_branch_layout_a_write_is_its_nearest_tree_s() {
    let w = world("layout");
    let base = w.top.parent().unwrap().join("diagram");
    let (main, coordinator, land) = crate::guards::finished_run_hooks::tests::layout_trees(&base);
    for t in [&main, &coordinator, &land] {
        std::fs::create_dir_all(t.join("scripts/gates")).unwrap();
        crate::guards::write_executable(
            &t.join("scripts/gates/l7r-gate.sh"),
            &format!("#!/bin/sh\n[ -f {}/unseen ]\n", t.display()),
        );
    }
    assert_eq!(top_of(&coordinator.join("a.md")), coordinator);
    let edit = |file: &Path| json!({"file_path": file, "old_string": "a", "new_string": "b"});
    let from = |cmd: &str| w.run_from(&coordinator, "Bash", &json!({"command": cmd}));
    let (co, la) = (coordinator.display(), land.display());
    // a gate in the main checkout: the coordinator's own tree is its own
    w.make(70, "/usr/bin/make", "done", &main);
    let own = w.run_from(&coordinator, "Edit", &edit(&coordinator.join("a.md")));
    assert_eq!(own, Vec::new());
    assert_eq!(from(&format!("echo b > {co}/a.md")), Vec::new());
    assert_eq!(from("git add -A && git commit -qm x"), Vec::new());
    let into = w.run_from(&coordinator, "Edit", &edit(&main.join("a.md")));
    assert!(refused(&into, "an Edit of a.md"));
    std::fs::remove_dir_all(w.proc.join("70")).unwrap();
    // a gate in the lane's tree: what lands there is held, the coordinator's own tree is not
    w.make(71, "/usr/bin/make", "done", &land);
    let into = w.run_from(&coordinator, "Edit", &edit(&land.join("a.md")));
    assert!(refused(&into, "an Edit of a.md"));
    assert!(refused(
        &from(&format!("git -C {la} commit -qm x")),
        "a git commit or add"
    ));
    assert!(refused(
        &from(&format!("echo b > {la}/a.md")),
        "a shell write of a.md"
    ));
    assert_eq!(from(&format!("echo b > {co}/a.md")), Vec::new());
    let own = w.run_from(&coordinator, "Edit", &edit(&coordinator.join("a.md")));
    assert_eq!(own, Vec::new());
}
