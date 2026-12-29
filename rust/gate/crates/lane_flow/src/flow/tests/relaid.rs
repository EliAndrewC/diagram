// A TREE CUT BEFORE THE FEATURES MOVED to `specs/open/` and `specs/closed/`, its hand-in met by a `staging` that has the move (498 T11,
// SC-006): its work arrives in the new layout, its tick with it, in the one commit, with no path left at the old place and nothing for the
// builder to edit. The rewriting is the carry's (`land_carry`'s `relaid.rs`), whose own tests hold its cases.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_records::features::lookup::{self, At};
use karo_records::features::task_turned;

use super::{handed, World, SPEC, STAGING, WORK};

const OLD: &str = "specs/498-a";
const HOME: &str = "specs/open/features/498-a";
const TASKS: &str = "# Tasks\n\n- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n";
const PLAN: &str = "# Plan\n\n### T01 (one)\n\nstub\n\n### T02 (two)\n\nsecond\n";
const OLD_900: &str = "specs/900-flow";
const HOME_900: &str = "specs/open/features/900-flow";

// `act` in a tree of `staging`'s tip, what it leaves committed there and `staging` moved to it.
fn landed(w: &World, name: &str, act: &dyn Fn(&Path)) -> String {
    let at: PathBuf = w.root.parent().unwrap().join(name);
    let tree = at.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &tree, STAGING],
    );
    act(&at);
    git(&at, &["add", "-A"]);
    git(&at, &["commit", "-qm", name]);
    let tip = git(&at, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    tip
}

// The world with a second feature, 498, beside the flow's, the builder's tree at that tip.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    let tip = landed(&w, "feature", &|at| {
        git(at, &["mv", HOME_900, OLD_900]);
        put(at, &format!("{OLD}/tasks.md"), TASKS);
        put(at, &format!("{OLD}/plan.md"), PLAN);
        put(at, &format!("{OLD}/spec.md"), "# Spec\n");
        put(at, "docs/a.md", "a\n");
    });
    git(&w.tree, &["checkout", "-q", "--detach", &tip]);
    w
}

// The move: each feature's directory, and each of its tasks its own file.
fn moved(w: &World) -> String {
    landed(w, "move", &|at| {
        std::fs::create_dir_all(at.join("specs/open/features")).unwrap();
        for (old, home, number) in [(OLD, HOME, "498"), (OLD_900, HOME_900, "900")] {
            git(at, &["mv", old, home]);
            let read = |file: &str| std::fs::read_to_string(at.join(home).join(file)).unwrap();
            let lists = task_turned::lists(&read("tasks.md"), &read("plan.md"), &[]);
            for task in &lists.tasks {
                let file = task_turned::turned(number, task, &[]).written();
                // the move labels each task with its type
                let file = file.replacen("\ntitle:", "\ntype: Check\ntitle:", 1);
                let path = format!("{home}/tasks/F{number}.{}.md", task.id);
                put(at, &path, &file);
            }
            put(at, &format!("{home}/tasks.md"), &lists.tasks_rest);
            put(at, &format!("{home}/plan.md"), &lists.plan_rest);
        }
    })
}

// `path` as `staging` holds it.
fn at(w: &World, path: &str) -> String {
    git(&w.root, &["show", &format!("{STAGING}:{path}")])
}

#[test]
fn a_tree_cut_before_the_move_lands_each_thing_in_its_file() {
    let w = world("flow-relaid");
    // a line edited, a section filled, a task ticked, one filed, a file added, and a document that names a path
    put(
        &w.tree,
        &format!("{OLD}/tasks.md"),
        "# Tasks\n\n- [ ] T01 one\n- [ ] T03 three, more\n- [ ] T04 [bugfix] a hook, docs/a.md\n",
    );
    put(
        &w.tree,
        &format!("{OLD}/tasks-done.md"),
        "# 498-a\n\n- [x] T02 two\n      verify: DONE. seen\n",
    );
    put(
        &w.tree,
        &format!("{OLD}/plan.md"),
        "# Plan\n\n### T01 (one)\n\n- **Approach**: filled\n\n### T04 (four)\n\nfourth\n",
    );
    put(
        &w.tree,
        &format!("{OLD}/plan-done.md"),
        "# 498-a\n\n### T02 (two)\n\nsecond\n",
    );
    put(&w.tree, &format!("{OLD}/note.md"), "a note\n");
    put(&w.tree, "docs/a.md", "a\nsee specs/498-a/note.md\n");
    let doc = "```sh\nwc specs/498-a/note.md\n```\n```\n$ cat specs/498-a/note.md\nspecs/498-a/note.md\n```\n";
    put(&w.tree, "docs/b.md", doc);
    put(
        &w.tree,
        "rust/b.rs",
        "const P: &str = r\"^specs/(\\d{3})-\";\n",
    );
    let was = moved(&w);
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let changed = w.changed(&tip);
    let ticked = format!("{HOME_900}/tasks/closed/F900.T01.md");
    assert!(changed.contains(&WORK.to_owned()) && changed.contains(&ticked));
    let flat = git(&w.root, &["ls-tree", "--name-only", &tip, "specs/"]);
    assert_eq!(flat, "specs/open");
    let specs = git(
        &w.root,
        &["ls-tree", "-r", "--name-only", &tip, &format!("{HOME}/")],
    );
    let want = [
        "note.md",
        "plan.md",
        "spec.md",
        "tasks.md",
        "tasks/F498.T01.md",
        "tasks/F498.T03.md",
        "tasks/F498.T04.md",
        "tasks/closed/F498.T02.md",
    ];
    assert_eq!(specs, want.map(|f| format!("{HOME}/{f}")).join("\n"));
    let file = |id: &str| at(&w, &format!("{HOME}/tasks/{id}.md"));
    assert_eq!(file("F498.T01"), "---\nid: F498.T01\ntype: Check\ntitle: one\n---\n\n### T01 (one)\n\n- **Approach**: filled");
    assert_eq!(file("closed/F498.T02"), "---\nid: F498.T02\ntype: Check\ntitle: two\nverify: DONE. seen\n---\n\n### T02 (two)\n\nsecond");
    assert!(file("F498.T03").contains("title: three, more\n"));
    // filed before the move, so with no type: it has the one its line shows, and what it touches
    assert_eq!(
        file("F498.T04"),
        "---\nid: F498.T04\ntitle: a hook, docs/a.md\ntype: Hook\ntouches: docs/a.md\nbugfix: yes\n---\n\n### T04 (four)\n\nfourth"
    );
    assert_eq!(at(&w, "docs/a.md"), "a\nsee F498/note.md");
    // a command asks the lookup, which knows the file; output stays as it was captured
    let find = "$(scripts/gates/karo-gate.sh find F498/note.md)";
    let doc = format!("```sh\nwc {find}\n```\n```\n$ cat {find}\nspecs/498-a/note.md\n```");
    assert_eq!(at(&w, "docs/b.md"), doc);
    let found = lookup::path(At::Rev(&w.root, &tip), "F498/note.md");
    assert_eq!(found.unwrap(), format!("{HOME}/note.md"));
    // a pattern in code reaches a closed feature as an open one
    let code = at(&w, "rust/b.rs");
    let pattern = karo_text::regex::build(code.split('"').nth(1).unwrap()).unwrap();
    for folder in ["open", "closed"] {
        let path = format!("specs/{folder}/features/312-b");
        assert!(pattern.is_match(&path).unwrap(), "{code}");
    }
}

#[test]
fn a_conflict_of_such_a_tree_is_resolved_and_resumed_in_the_new_layout() {
    let w = world("flow-relaid-resumed");
    put(&w.tree, &format!("{OLD}/note.md"), "a note\n");
    put(&w.tree, "docs/a.md", "of specs/498-a/note.md\n");
    moved(&w);
    let was = landed(&w, "another", &|at| put(at, "docs/a.md", "theirs\n"));
    let said = w.hand_in();
    assert_eq!(said.code, 2);
    assert!(said.stderr.contains("hand-in: STOPPED"));
    assert_eq!(w.tip(STAGING), was);
    put(&w.tree, "docs/a.md", "theirs\nof F498/note.md\n");
    git(&w.tree, &["add", "--", "docs/a.md"]);
    handed(&w.hand_in());
    let changed = w.changed(&w.tip(STAGING));
    assert!(changed.contains(&format!("{HOME}/note.md")));
    assert!(!changed.iter().any(|c| c.starts_with("specs/498-a")));
}
