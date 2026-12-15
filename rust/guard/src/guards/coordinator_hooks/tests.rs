//! `coordinator-hooks` (feature 461 T129) on a fixture of the develop branch layout with a pool: each rule refuses the main session's write and names its
//! route, each escape passes with a reason and is refused bare, and what must never be refused - request.md, tasks.md, the
//! port-talk notes, the ledger, scratch, a pool tree's files, a subagent's every call, a tree with no pool - passes.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{held, judge, now, permit, refusal, Rule, GUARD, PERMIT_FILE};
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;
use crate::shared::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The develop branch layout (463 T016, plan D2) with a pool of one builder's tree: the coordinator's tree and the pool tree `b1`
/// (`layout_world`). Returns the coordinator's tree, the tree the guard judges.
fn world(tag: &str) -> (TempDir, PathBuf) {
    let (dir, _checkout, coord) = layout_world(tag, true);
    (dir, coord)
}

/// The pool's builder tree of `world`'s layout.
fn pool_tree(dir: &TempDir) -> PathBuf {
    dir.path()
        .canonicalize()
        .unwrap()
        .join("diagram/.worktrees/b1")
}

/// The git common directory of `world`'s layout: the checkout's `.git`, which the coordinator's tree shares.
fn common(coord: &Path) -> PathBuf {
    coord.parent().unwrap().parent().unwrap().join(".git")
}

fn event(tool: &str, input: &Value, cwd: &Path) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "tool_input": input, "cwd": cwd}),
    }
}

fn ask(e: &Event, clone: &Path, at: f64) -> Vec<Answer> {
    crate::shared::log::quiet();
    judge(e, &Session::from_input(&e.input), Some(clone), at)
}

fn edit(clone: &Path, file: &str) -> Vec<Answer> {
    let input = json!({"file_path": clone.join(file), "old_string": "x", "new_string": "y"});
    ask(&event("Edit", &input, clone), clone, 1000.0)
}

fn bash_at(clone: &Path, dir: &Path, cmd: &str, at: f64) -> Vec<Answer> {
    ask(&event("Bash", &json!({ "command": cmd }), dir), clone, at)
}

fn bash(clone: &Path, cmd: &str) -> Vec<Answer> {
    bash_at(clone, clone, cmd, 1000.0)
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

#[test]
fn a_file_is_held_by_whole_components_of_its_path_in_the_clone() {
    let (_dir, clone) = world("held");
    let at = |f: &str| held(&clone.join(f).to_string_lossy(), &clone).map(|(r, _)| r);
    assert_eq!(at("specs/461-lane/spec.md"), Some(Rule::Spec));
    assert_eq!(at("specs/461-lane/plan.md"), Some(Rule::Spec));
    assert_eq!(at("specs/461-lane/plan/01-t01.md"), Some(Rule::Spec)); // 477 T329: a rolled-over part
    assert_eq!(at("rust/guard/src/lib.rs"), Some(Rule::Code));
    assert_eq!(at("scripts/new/file.sh"), Some(Rule::Code));
    for free in [
        "specs/461-lane/request.md",
        "specs/461-lane/tasks.md",
        "specs/461-lane/plan-done.md",
        "specs/461-lane/contracts/plan.md",
        "specs/461-lane/plan/notes.txt",
        "specs/449-rust-codebase/port-talk-handoff.md",
        "specs/spec.md",
        "docs/records/review-ledger/2026-12.md",
        "docs/rust/x.md",
        "rust",
        "Makefile",
    ] {
        assert_eq!(at(free), None, "{free}");
    }
    // another tree whose name the clone's begins, and a file outside every tree
    let tree = format!("{}-t1/rust/guard/src/lib.rs", clone.display());
    assert_eq!(held(&tree, &clone), None);
    assert_eq!(held("/tmp/scratchpad/rust/x.rs", &clone), None);
    let named = held(&clone.join("rust/a/../b.rs").to_string_lossy(), &clone);
    assert_eq!(named, Some((Rule::Code, "rust/b.rs".to_owned())));
}

#[test]
fn the_main_sessions_edit_of_a_spec_a_plan_or_code_is_refused_naming_its_route() {
    let (_dir, clone) = world("edit");
    let spec = edit(&clone, "specs/461-lane/spec.md");
    assert!(refused(
        &spec,
        "BLOCKED: specs/461-lane/spec.md - a spec or plan is drafted by an agent"
    ));
    assert!(refused(
        &spec,
        "subagent_type: \"spec-cycle\", run_in_background: true, prompt: \"TREE="
    ));
    assert!(refused(&spec, " FEATURE=461 WHAT=<what to draft> HEADING="));
    assert!(refused(
        &spec,
        "COORDINATOR_EDIT_OK=\"<why, two words or more>\" true  then edit within 10 minutes"
    ));
    assert!(refused(
        &edit(&clone, "specs/461-lane/plan.md"),
        "BLOCKED: specs/461-lane/plan.md"
    ));
    let code = edit(&clone, "rust/guard/src/lib.rs");
    assert!(refused(&code, "BLOCKED: rust/guard/src/lib.rs - the coordinating session's own code changes go to a builder"));
    assert!(refused(
        &code,
        "make builder-brief T=<task> F=<feature> KIND=fix"
    ));
    assert!(refused(
        &edit(&clone, "scripts/x.sh"),
        "BLOCKED: scripts/x.sh"
    ));
    // a Write of a new file and a notebook's edit are writes too
    let write = json!({"file_path": clone.join("specs/463-new/spec.md"), "content": "x"});
    assert!(refused(
        &ask(&event("Write", &write, &clone), &clone, 0.0),
        "a new feature's first spec and each Review history line"
    ));
    assert!(refused(
        &ask(&event("Write", &write, &clone), &clone, 0.0),
        &format!("TREE={} FEATURE=463 ", clone.display())
    ));
    let book = json!({"notebook_path": clone.join("scripts/n.ipynb")});
    assert!(refused(
        &ask(&event("NotebookEdit", &book, &clone), &clone, 0.0),
        "scripts/n.ipynb"
    ));
}

#[test]
fn what_the_coordinator_records_and_files_is_never_refused() {
    let (dir, clone) = world("free");
    for free in [
        "specs/461-lane/request.md",
        "specs/461-lane/tasks.md",
        "docs/process/reviewer-notes.md",
        "docs/records/review-ledger/2026-12.md",
    ] {
        assert!(edit(&clone, free).is_empty(), "{free}");
    }
    // a builder's report, in the common directory every tree shares
    let report = common(&clone).join("l7r-reports/461-T1.md");
    assert!(edit(&clone, &report.to_string_lossy()).is_empty());
    // scratch, a pool tree's file, a relative path and a call naming no file
    let scratch = json!({"file_path": "/tmp/claude-1000/scratchpad/rust/x.rs", "content": ""});
    assert!(ask(&event("Write", &scratch, &clone), &clone, 0.0).is_empty());
    let tree = json!({"file_path": pool_tree(&dir).join("rust/guard/src/lib.rs")});
    assert!(ask(&event("Edit", &tree, &clone), &clone, 0.0).is_empty());
    let relative = json!({"file_path": "rust/guard/src/lib.rs"});
    assert!(ask(&event("Edit", &relative, &clone), &clone, 0.0).is_empty());
    assert!(ask(&event("Edit", &json!({}), &clone), &clone, 0.0).is_empty());
    let none = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Edit", "cwd": clone.join("rust")}),
    };
    assert!(ask(&none, &clone, 0.0).is_empty());
    // the shell's appends and filings
    let request =
        "cat >> specs/461-lane/request.md <<'EOF'\n## The GM\n> edit rust/x.rs and plan.md\nEOF";
    assert!(bash(&clone, request).is_empty());
    assert!(bash(
        &clone,
        "make task-add F=461 TITLE=\"a guard, rust/guard/src\""
    )
    .is_empty());
    assert!(bash(&clone, "echo note >> docs/process/reviewer-notes.md").is_empty());
    assert!(bash(&clone, "sed -i 's/T1/T1 [perf]/' specs/461-lane/tasks.md").is_empty());
    assert!(bash(
        &clone,
        "cd rust && cargo build 2> /tmp/build.log; cat scripts/x.sh"
    )
    .is_empty());
    assert!(bash(&clone, "ls").is_empty());
    // the cheap screen: a call that names no held word is answered before the pool is read (here from a place naming none)
    let plain = event("Bash", &json!({"command": "ls"}), Path::new("/nowhere"));
    assert!(ask(&plain, &clone, 0.0).is_empty());
}

#[test]
fn a_subagent_a_session_with_no_clone_and_a_clone_with_no_pool_pass() {
    let (_dir, clone) = world("who");
    let input = json!({"file_path": clone.join("rust/guard/src/lib.rs")});
    let mut sub = event("Edit", &input, &clone);
    sub.input["agent_id"] = json!("a5dd43c87068bca07");
    assert!(ask(&sub, &clone, 0.0).is_empty());
    let mut carry = event("Bash", &json!({"command": "make carry FROM=/x"}), &clone);
    carry.input["agent_id"] = json!("a5dd43c87068bca07");
    assert!(ask(&carry, &clone, 0.0).is_empty());
    let main = event("Edit", &input, &clone);
    assert!(judge(&main, &Session::from_input(&main.input), None, 0.0).is_empty());
    assert!(refused(&ask(&main, &clone, 0.0), "BLOCKED"));
    std::fs::remove_file(common(&clone).join("builder-pool.json")).unwrap();
    assert!(ask(&main, &clone, 0.0).is_empty());
    assert!(bash(&clone, "make carry FROM=/x").is_empty());
}

#[test]
fn a_shell_write_is_judged_by_the_same_rule_as_an_edit() {
    let (_dir, clone) = world("shell");
    let plan = bash(&clone, "sed -i 's/a/b/' specs/461-lane/plan.md");
    assert!(refused(&plan, "BLOCKED: specs/461-lane/plan.md"));
    assert!(refused(
        &plan,
        "COORDINATOR_EDIT_OK=\"<why, two words or more>\" before the command"
    ));
    let heredoc = "cat >> specs/461-lane/spec.md <<'EOF'\n## Amendment 3\nEOF";
    assert!(refused(&bash(&clone, heredoc), "spec-cycle"));
    let program =
        "python3 - <<'PY'\np='rust/guard/src/lib.rs'\ns=open(p).read()\nopen(p,'w').write(s)\nPY";
    assert!(refused(
        &bash(&clone, program),
        "BLOCKED: rust/guard/src/lib.rs"
    ));
    let moved = bash_at(
        &clone,
        &clone.join("rust/guard"),
        "echo x > src/lib.rs",
        0.0,
    );
    assert!(refused(&moved, "rust/guard/src/lib.rs"));
    assert!(refused(
        &bash(&clone, "cp /tmp/x.sh scripts/x.sh"),
        "scripts/x.sh"
    ));
    // a read of a held file, and a write beside one, are no write of it
    assert!(bash(&clone, "grep -n D13 specs/461-lane/plan.md > /tmp/d13.txt").is_empty());
}

#[test]
fn the_edit_escape_passes_its_command_and_opens_ten_minutes_for_edits_and_bare_it_is_refused() {
    let (_dir, clone) = world("escape");
    let bare = bash(
        &clone,
        "COORDINATOR_EDIT_OK=x sed -i 's/a/b/' specs/461-lane/plan.md",
    );
    assert!(refused(&bare, "COORDINATOR_EDIT_OK with no reason given"));
    assert_eq!(permit(&clone, 1000.0), None);
    let why = "COORDINATOR_EDIT_OK=\"the lane is down\" sed -i 's/a/b/' specs/461-lane/plan.md";
    assert!(bash(&clone, why).is_empty());
    // the permit: the reason stated once, the session's edits for ten minutes, then refused again
    assert_eq!(permit(&clone, 1599.0), Some("the lane is down".to_owned()));
    assert!(edit(&clone, "rust/guard/src/lib.rs").is_empty());
    let input = json!({"file_path": clone.join("specs/461-lane/spec.md")});
    let late = ask(&event("Edit", &input, &clone), &clone, 1600.0);
    assert!(refused(&late, "BLOCKED: specs/461-lane/spec.md"));
    assert_eq!(permit(&clone, 999.0), None);
    // a command that only states the reason opens it too; a mention of the token is no escape
    assert!(bash_at(
        &clone,
        &clone,
        "COORDINATOR_EDIT_OK=\"a guard locked me out\" true",
        5000.0
    )
    .is_empty());
    assert!(ask(&event("Edit", &input, &clone), &clone, 5001.0).is_empty());
    assert!(bash(&clone, "grep -rn COORDINATOR_EDIT_OK docs/guards.md").is_empty());
    // a store that is no JSON, or holds no time, permits nothing
    put(&common(&clone).join(PERMIT_FILE), "not json");
    assert_eq!(permit(&clone, 5001.0), None);
    put(
        &common(&clone).join(PERMIT_FILE),
        "{\"reason\": \"two words\"}",
    );
    assert_eq!(permit(&clone, 5001.0), None);
}

#[test]
fn make_carry_in_the_clone_needs_its_recorded_reason() {
    let (dir, clone) = world("carry");
    let tree = pool_tree(&dir);
    let carry = bash(&clone, "make carry FROM=/x COMMIT=abc");
    assert!(refused(
        &carry,
        "BLOCKED: make carry in the coordinating session's clone"
    ));
    assert!(refused(
        &carry,
        "CARRY_HERE_OK=\"<why, two words or more>\" make carry"
    ));
    let named = format!("make -C {} carry FROM=/x", clone.display());
    assert!(refused(&bash_at(&clone, &tree, &named, 0.0), "make carry"));
    let both = format!(
        "cd {} && make carry COMMIT=a; cd {} && make carry COMMIT=b",
        tree.display(),
        clone.display()
    );
    assert!(refused(&bash_at(&clone, &tree, &both, 0.0), "make carry"));
    // in a pool tree, by a mention, by another target, or from nowhere known
    let there = format!("cd {} && make carry FROM=/x", tree.display());
    assert!(bash(&clone, &there).is_empty());
    assert!(bash(&clone, "grep -n carry Makefile").is_empty());
    assert!(bash(&clone, "make builder-done T=T1 F=461 MSG=\"carry it\"").is_empty());
    let nowhere = event(
        "Bash",
        &json!({"command": "make carry FROM=/x"}),
        Path::new(""),
    );
    assert!(ask(&nowhere, &clone, 0.0).is_empty());
    // the escape
    assert!(bash(
        &clone,
        "CARRY_HERE_OK=\"the lane stopped on it\" make carry FROM=/x"
    )
    .is_empty());
    let bare = bash(&clone, "CARRY_HERE_OK=1 make carry FROM=/x");
    assert!(refused(&bare, "CARRY_HERE_OK with no reason given"));
    // both tokens: the edit's reason does not carry
    let edit_only = bash(
        &clone,
        "COORDINATOR_EDIT_OK=\"two words\" make carry FROM=/x",
    );
    assert!(refused(&edit_only, "BLOCKED: make carry"));
}

#[test]
fn the_refusals_name_the_feature_and_the_escape_in_the_calls_own_form() {
    let clone = Path::new("/diagram/.worktrees/coordinator");
    let spec = refusal(Rule::Spec, "specs/461-landing-lane/plan.md", true, clone);
    assert!(
        spec.contains("TREE=/diagram/.worktrees/coordinator FEATURE=461 ")
            && spec.contains("before the command")
    );
    assert!(spec.contains("[TASK=T<n>]\")  - it returns one line.\n"));
    assert!(!spec.contains("(recorded)"));
    let code = refusal(Rule::Code, "scripts/x.sh", false, clone);
    assert!(code.contains("a builder.\n") && code.contains("true  then edit within 10 minutes"));
    // both forms of both rules name the repair of a carry's conflict as the escape's case
    for said in [
        &spec,
        &code,
        &refusal(Rule::Spec, "specs/1-x/spec.md", false, clone),
        &refusal(Rule::Code, "rust/x.rs", true, clone),
    ] {
        assert!(said.contains("(the repair of a conflict its own CARRY_HERE_OK carry left is)"));
    }
}

#[test]
fn the_guard_reads_its_clone_and_its_clock_from_their_seams() {
    let (_dir, clone) = world("decide");
    assert!((now(Some("12.5".to_owned())) - 12.5).abs() < f64::EPSILON);
    assert!(now(None) > 1.7e9 && now(Some("soon".to_owned())) > 1.7e9);
    crate::shared::log::quiet();
    crate::shared::env::set("COORDINATOR_ROOT", &clone);
    crate::shared::env::set("L7R_PERMIT_NOW", "1000");
    let e = event(
        "Edit",
        &json!({"file_path": clone.join("scripts/x.sh")}),
        &clone,
    );
    let got = (GUARD.decide)(&e, &Session::from_input(&e.input));
    assert!(refused(&got, "BLOCKED: scripts/x.sh"));
    assert_eq!(
        (GUARD.name, GUARD.matcher),
        ("coordinator-hooks", "Bash|Edit|Write|NotebookEdit|Read")
    );
}

/// 461 T148, the rows of `docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/results/2026-11-29T17-29-52Z/`: a git write of a held file in the clone is judged by
/// the files it names - `checkout <rev> -- <paths>`, `checkout -- <path>`, `restore`, `apply`'s patch - and `stash pop`, whose files
/// the hook cannot read, as a write of the clone; what it writes outside every rule, the index alone or a pool tree passes.
#[test]
fn a_git_write_of_a_held_file_is_judged_by_the_paths_it_names() {
    let (dir, clone) = world("git-paths");
    let base = dir.path().canonicalize().unwrap();
    let taken = "git checkout staging -- specs/464-develop-to-main-tier/tasks.md specs/464-develop-to-main-tier/plan.md";
    assert!(refused(
        &bash(&clone, taken),
        "BLOCKED: specs/464-develop-to-main-tier/plan.md"
    ));
    let discard = "git checkout -- rust/gate/crates/task/src/builder_brief.rs 2>/dev/null";
    assert!(refused(
        &bash(&clone, discard),
        "BLOCKED: rust/gate/crates/task/src/builder_brief.rs"
    ));
    let named = format!("git -C {} restore scripts/x.sh", clone.display());
    assert!(refused(
        &bash_at(&clone, &base, &named, 0.0),
        "BLOCKED: scripts/x.sh"
    ));
    assert!(refused(
        &bash(&clone, "git checkout --theirs rust/guard/src/lib.rs"),
        "rust/guard/src/lib.rs"
    ));
    assert!(refused(&bash(&clone, "git checkout -- ."), "BLOCKED: . - "));
    assert!(refused(
        &bash(&clone, "git restore --source=HEAD~1 rust"),
        "BLOCKED: rust - "
    ));
    assert!(refused(&bash(&clone, "git stash pop"), "BLOCKED: . - "));
    assert!(refused(
        &bash(&clone, "git checkout HEAD -- specs"),
        "BLOCKED: specs - a spec or plan"
    ));
    put(&clone.join("dev/x.md"), "x\n");
    put(
        &base.join("held.patch"),
        "--- a/scripts/x.sh\n+++ b/scripts/x.sh\n@@ -1 +1 @@\n-x\n+y\n",
    );
    let apply = format!("git apply {}", base.join("held.patch").display());
    assert!(refused(&bash(&clone, &apply), "BLOCKED: scripts/x.sh"));
    // batch lane-24's review, f40: the 2026-11-28T17:03:53Z shape, a patch the same command writes, then applies (read at
    // PreToolUse, before its redirect runs), and a patch the hook cannot read: each a write of the clone
    let fresh = format!(
        "git diff -- specs/462-efficiency-backlog/plan.md > {p}; git apply --3way {p}",
        p = base.join("t572-specs.patch").display()
    );
    assert!(refused(
        &bash(&clone, &fresh),
        "BLOCKED: specs/462-efficiency-backlog/plan.md"
    ));
    let unread = format!("git apply {}", base.join("gone.patch").display());
    assert!(refused(&bash(&clone, &unread), "BLOCKED: . - "));
    // f41: a sole checkout operand on disk is the path it discards to
    put(&clone.join("scripts/x.sh"), "x\n");
    assert!(refused(
        &bash(&clone, "git checkout scripts/x.sh"),
        "BLOCKED: scripts/x.sh"
    ));
    // the escape passes it, as any held write's
    assert!(bash(
        &clone,
        &format!("COORDINATOR_EDIT_OK=\"a hand repair\" {apply}")
    )
    .is_empty());
    // outside every rule: the measurement's tasks.md and guard-messages writes, the index alone, a check, a pool tree, a read
    put(
        &base.join("free.patch"),
        "--- a/docs/records/guard-messages.tsv\n+++ b/docs/records/guard-messages.tsv\n",
    );
    // 461 T260: a patch of a file outside the kept files is a write of it, as an edit is
    assert!(refused(
        &bash(
            &clone,
            &format!("git apply {}", base.join("free.patch").display())
        ),
        "BLOCKED: docs/records/guard-messages.tsv - "
    ));
    for free in [
        format!("git apply --check {}", base.join("held.patch").display()),
        format!("git apply --cached {}", base.join("held.patch").display()),
        "git checkout -- docs/records/guard-messages.tsv".to_owned(),
        "git checkout staging -- specs/464-develop-to-main-tier/tasks.md".to_owned(),
        "git restore --staged rust/guard/src/lib.rs".to_owned(),
        "git stash list".to_owned(),
        format!(
            "git -C {}-t1 checkout -- rust/guard/src/lib.rs",
            clone.display()
        ),
        "git log -- rust/guard/src/lib.rs".to_owned(),
        "git checkout HEAD -- dev".to_owned(),
        format!("git -C {}-t1 checkout -- rust", clone.display()),
    ] {
        assert!(bash(&clone, &free).is_empty(), "{free}");
    }
}

/// 461 T203 (the round arbiter's ask:lane-24-fixup): a patch the same command writes by a lone `git diff -- <files> > p` is read
/// by those files - 2026-11-28T17:03:53Z's, a pool tree's held plan.md diffed into the clone, stays refused; 2026-11-29T04:44:24Z's,
/// a free file's, passes; what the diff's paths cannot vouch for stays a write of the clone.
#[test]
fn a_diff_then_apply_in_one_command_is_judged_by_the_diffs_files() {
    let (dir, clone) = world("git-diffed");
    let base = dir.path().canonicalize().unwrap();
    let t1 = pool_tree(&dir).display().to_string();
    for f in [
        "specs/462-efficiency-backlog/plan.md",
        "docs/records/guard-messages.tsv",
    ] {
        put(&pool_tree(&dir).join(f), "x\n");
    }
    let p = base.join("t572-specs.patch").display().to_string();
    let held_diff = format!(
        "git -C {t1} diff -- specs/462-efficiency-backlog/plan.md specs/462-efficiency-backlog/tasks.md > {p}; \
         wc -l {p}; git apply --3way {p} 2>&1 | tail -3"
    );
    assert!(refused(
        &bash(&clone, &held_diff),
        "BLOCKED: specs/462-efficiency-backlog/plan.md"
    ));
    // lane-39's f67: an apply from a subdirectory writes the patch's names from the repository's top, as git does
    let sub_apply = format!(
        "git -C {t1} diff -- specs/462-efficiency-backlog/plan.md > {p}; cd specs && git apply {p}"
    );
    assert!(refused(
        &bash(&clone, &sub_apply),
        "BLOCKED: specs/462-efficiency-backlog/plan.md"
    ));
    let free_diff = format!(
        "git diff -- docs/records/guard-messages.tsv > {p}; git checkout -- docs/records/guard-messages.tsv; cd {c} && git apply {p}",
        c = clone.display()
    );
    // 461 T260: docs/records/guard-messages.tsv is no longer a free file - the diff still names it, not the clone
    assert!(refused(
        &bash_at(&clone, &pool_tree(&dir), &free_diff, 1000.0),
        "BLOCKED: docs/records/guard-messages.tsv - "
    ));
    // a directory, an appended patch, another strip, no paths, a moved prefix
    let gm = "docs/records/guard-messages.tsv";
    for whole in [
        format!("git -C {t1} diff -- docs > {p}; git apply {p}"),
        format!("git -C {t1} diff -- {gm} >> {p}; git apply {p}"),
        format!("git -C {t1} diff -- {gm} > {p}; git apply -p2 {p}"),
        format!("git -C {t1} diff > {p}; git apply {p}"),
        format!("git -C {t1} diff --no-prefix -- {gm} > {p}; git apply {p}"),
        // lane-39's f66: braces the shell expands to the held plan.md; f67: a root the apply moves
        format!("git -C {t1} diff -- specs/462-efficiency-backlog/{{plan,tasks}}.md > {p}; git apply {p}"),
        format!("git -C {t1} diff -- plan.md > {p}; git apply --directory=specs/462-efficiency-backlog {p}"),
    ] {
        assert!(refused(&bash(&clone, &whole), "BLOCKED: . - "), "{whole}");
    }
}

/// 461 T148: rule `COORDINATOR_ONLY_ORCHESTRATES.carries` reads `git merge <rev>` and `git cherry-pick <rev>` in the clone as the hand carry they are - the night's 37
/// unescaped merges - asking `CARRY_HERE_OK` as of `make carry`; a merge's or pick's own `--abort`, `--continue` or `--quit`, one in a
/// pool tree and `merge-base` carry nothing.
#[test]
fn a_git_merge_or_cherry_pick_in_the_clone_is_a_carry() {
    let (dir, clone) = world("git-carry");
    let tree = pool_tree(&dir);
    let merge = bash(
        &clone,
        "git merge --no-edit staging > .git/merge-staging.log 2>&1",
    );
    assert!(refused(
        &merge,
        "BLOCKED: git merge in the coordinating session's clone"
    ));
    assert!(refused(
        &merge,
        "CARRY_HERE_OK=\"<why, two words or more>\" git merge"
    ));
    assert!(refused(&merge, "scripts/sync-with-main.sh sync-in"));
    let pick = format!("git -C {} cherry-pick -n 76e0e224f6", clone.display());
    assert!(refused(
        &bash_at(&clone, &tree, &pick, 0.0),
        "BLOCKED: git cherry-pick"
    ));
    assert!(refused(
        &bash(&clone, "c=abc; git merge --no-edit $c"),
        "BLOCKED: git merge"
    ));
    // the edit's reason does not carry; the carry's does
    let edit_only = "COORDINATOR_EDIT_OK=\"merging staging\" git merge --no-edit staging";
    assert!(refused(&bash(&clone, edit_only), "BLOCKED: git merge"));
    assert!(bash(
        &clone,
        "CARRY_HERE_OK=\"the bypass the GM gave\" git merge --no-edit staging"
    )
    .is_empty());
    for free in [
        "git merge --abort".to_owned(),
        "git cherry-pick --continue".to_owned(),
        "git cherry-pick --quit".to_owned(),
        "git merge-base HEAD staging".to_owned(),
        format!(
            "git -C {} merge -q --no-edit -m \"a b\" staging",
            tree.display()
        ),
        "grep -n merge Makefile".to_owned(),
    ] {
        assert!(bash(&clone, &free).is_empty(), "{free}");
    }
}

/// 461 T255 (the GM 2026-11-30: "I thought this was just supposed to be orchestration and talking to me"): the main session's Edit
/// or Write of any file of its clone but those it keeps is a builder's - the day's docs/process/audits entry written by hand among them -
/// and the refusal names the brief, and the tasks that automate the session's hand fixes of tooling gaps.
#[test]
fn an_edit_outside_the_files_the_coordinator_keeps_goes_to_a_builder() {
    let (_dir, clone) = world("other");
    // a file that is no .md doc (477 T273: a .md doc's refusals are `tests/doc.rs`')
    let audit =
        json!({"file_path": clone.join("docs/process/audits/carry-tries.tsv"), "content": "x"});
    let got = ask(&event("Write", &audit, &clone), &clone, 1000.0);
    assert!(refused(
        &got,
        "BLOCKED: docs/process/audits/carry-tries.tsv - the coordinating session writes only"
    ));
    // 479 T17: the coverage ledger, the session's since 479 T02, is named among the kept files a refused session may write
    assert!(refused(&got, "docs/process/coverage.jsonl"));
    // 479 T18: so are its coverage-check rulings, kept beside the ledger
    assert!(refused(&got, "docs/process/coverage-rulings.jsonl"));
    assert!(refused(
        &got,
        "make builder-brief T=<task> F=<feature> KIND=fix"
    ));
    assert!(refused(
        &got,
        "A tooling gap's hand fix is its task's: a tasks.md or archive merge, a sync merge, a stale done ref."
    ));
    // 461 T265: the task numbers live in the constant's comment, not the message (message-check BREVITY).
    assert!(!refused(&got, "464 T118"));
    assert!(refused(&got, "then edit within 10 minutes"));
    for other in [
        "Makefile",
        ".gitignore",
        "specs/461-lane/plan-done.md",
        "specs/461-lane/archive/INDEX.md",
        "specs/461-lane/queue.txt",
    ] {
        let (got, words) = (edit(&clone, other), format!("BLOCKED: {other} - "));
        assert!(refused(&got, &words), "{other}");
    }
    // the clone's git directory, scratch and a pool tree stay free; the permit passes the rule as it passes the others
    let tree = format!("{}-t1/docs/x.md", clone.display());
    assert!(ask(
        &event("Edit", &json!({"file_path": tree}), &clone),
        &clone,
        0.0
    )
    .is_empty());
    let scratch = json!({"file_path": "/tmp/claude-1000/scratchpad/docs/process/audits/x.md"});
    assert!(ask(&event("Write", &scratch, &clone), &clone, 0.0).is_empty());
    assert!(bash(&clone, "COORDINATOR_EDIT_OK=\"a typo in docs\" true").is_empty());
    assert!(edit(&clone, "Makefile").is_empty());
    // the shell's writes take the same list (461 T260)
    assert!(refused(
        &bash(&clone, "echo x >> dev/notes.txt"),
        "BLOCKED: dev/notes.txt - the coordinating session writes only"
    ));
}

/// 461 T255: a script over the event logs, the pool's log or the lane's logs - more than a one-line read - is a measurement's or a
/// read agent's; a one-line read, a sanctioned make target and a mention pass.
#[test]
fn a_script_over_the_lanes_logs_goes_to_a_measurement_or_a_read_agent() {
    let (_dir, clone) = world("logs");
    let scripts = [
        "python3 - <<'PY'\nimport json\nrows=[json.loads(l) for l in open('.git/l7r-events/461-landing-lane.jsonl')]\nprint(len(rows))\nPY",
        "python3 -c \"import json; print(sum(1 for l in open('.git/l7r-lane/lane.jsonl')))\"",
        "jq -s 'map(.ms) | add' .git/l7r-events/464-develop-to-main-tier.jsonl",
        "awk '{s+=$3} END {print s}' .git/builder-pool.log",
        "grep hand-in .git/builder-pool.log | cut -d' ' -f2 | sort | uniq -c",
        "tail -n 50 .git/builder-pool.log\nwc -l .git/builder-pool.log",
        "cat /diagram/.git/l7r-lane/attempts/lane-1-1.log | python3 -c 'import sys; print(len(sys.stdin.read()))'",
        "for f in .git/l7r-lane/attempts/*.log; do tail -1 $f; done",
        "timeout 20 python3 scripts/count.py .git/l7r-events/461-landing-lane.jsonl",
        // 461 T260: a script stays one beside other commands - a loop, a second read of the logs, a tally
        "git fetch -q origin; for f in .git/l7r-lane/attempts/*.log; do tail -1 $f; done",
        "git log -1; while read l; do echo $l; done < .git/l7r-lane/lane.jsonl",
        "git fetch -q; grep x .git/l7r-lane/lane.jsonl | tail -1; grep y .git/l7r-lane/repairs.jsonl | tail -1",
        "git log -1; grep hand-in .git/builder-pool.log | sort | uniq -c",
    ];
    for cmd in scripts {
        let got = bash(&clone, cmd);
        let named = [
            "BLOCKED: a script over the lane's logs",
            "make builder-brief T=<task> F=<feature> KIND=measurement",
            "model: \"sonnet\"",
            "COORDINATOR_EDIT_OK=\"<why, two words or more>\" before the command",
        ];
        let missing: Vec<&str> = named.into_iter().filter(|w| !refused(&got, w)).collect();
        assert!(missing.is_empty(), "{cmd}: {missing:?}");
    }
    for read in [
        "tail -n 20 .git/builder-pool.log",
        "grep T255 .git/builder-pool.log | tail -3",
        "wc -l .git/l7r-lane/lane.jsonl",
        "cd /diagram/.worktrees/coordinator && tail -5 .git/l7r-lane/repairs.jsonl",
        "make task-time SINCE=24h",
        "make lane-status",
        "make task-add F=461 TITLE=\"a python3 script over .git/l7r-events counted by hand\"",
        "cat >> specs/461-lane/request.md <<'EOF'\n> a python3 over .git/l7r-events and | sort | uniq\nEOF",
        "git commit -m \"the jq over .git/builder-pool.log | sort | uniq\"",
        "python3 - <<'PY'\nprint(1)\nPY",
        "grep -rn 'builder-pool.log' rust | sort | uniq -c",
        // a command of assignments alone runs no program
        "LOG=.git/l7r-lane/lane.jsonl",
        // 461 T260: a one-line read free wherever it sits - the coordinator's hourly heartbeat of 2026-12-01T01:37Z, the read
        // cut for display, and a filing that mentions a log in its title before a pipe
        "git fetch -q origin; git log -1 --format='%h %cr' origin/main; git rev-list --count origin/main..develop; tail -n 3 .git/l7r-lane/lane.jsonl; git status --short | grep -v '^??' | head -4",
        "tail -n 4 .git/l7r-lane/lane.jsonl | cut -c1-200; git log -1 --format='main %h %cr: %s' origin/main | cut -c1-120",
        "tail -n 4 .git/l7r-lane/lane.jsonl | head -c 600; git log -1 --format='main %h %cr: %s' origin/main | head -n 1",
        "git rev-parse --short develop; grep '\"tier\":\"check\"' .git/l7r-lane/lane.jsonl | tail -4 | cut -c1-200",
        "make -s task-add F=464 TITLE=\"after (lane-41, .git/l7r-lane/attempts/lane-41-2.log): x\" 2>&1 | grep -oE \"T[0-9]+\" | head -1; git fetch",
    ] {
        assert!(bash(&clone, read).is_empty(), "{read}");
    }
    // the escape, stated in the command; a bare token is refused; a subagent's script passes
    let why = "COORDINATOR_EDIT_OK=\"a figure checked twice\" awk '{s+=$3} END {print s}' .git/builder-pool.log";
    assert!(bash(&clone, why).is_empty());
    let bare = "COORDINATOR_EDIT_OK=1 awk '{s+=$3} END {print s}' .git/builder-pool.log";
    assert!(refused(
        &bash(&clone, bare),
        "COORDINATOR_EDIT_OK with no reason given"
    ));
    let mut sub = event("Bash", &json!({"command": scripts[3]}), &clone);
    sub.input["agent_id"] = json!("a5dd43c87068bca07");
    assert!(ask(&sub, &clone, 0.0).is_empty());
}

/// 461 T260: the main session's SHELL writes take T255's list as its Edit and Write calls do - a heredoc, redirect, `sed -i`, copy,
/// program or git write of any file of the clone but those it keeps - its git directory, scratch and a pool tree still free,
/// and a git DISCARD (the committed text put back) of such a file free: it writes nothing the session wrote.
#[test]
fn a_shell_write_outside_the_four_files_the_coordinator_keeps_goes_to_a_builder() {
    let (dir, clone) = world("shell-other");
    for f in [
        "Makefile",
        "CLAUDE.md",
        "docs/records/guard-messages.tsv",
        "dev/x.md",
    ] {
        put(&clone.join(f), "x\n");
    }
    let audit = "cat > docs/process/audits/lane-end-carry-tries.md <<'EOF'\n# tries\nEOF";
    let got = bash(&clone, audit);
    // 477 T273: a shell write of a .md doc is told the Edit tool's small doc edit first
    assert!(refused(
        &got,
        "BLOCKED: docs/process/audits/lane-end-carry-tries.md - a shell write"
    ));
    assert!(refused(
        &got,
        "COORDINATOR_EDIT_OK=\"<why, two words or more>\" before the command"
    ));
    for (cmd, rel) in [
        ("echo x >> docs/guards.md", "docs/guards.md"),
        ("sed -i 's/a/b/' Makefile", "Makefile"),
        (
            "python3 - <<'PY'\nopen('CLAUDE.md','w').write('y')\nPY",
            "CLAUDE.md",
        ),
        ("cp /tmp/x .gitignore", ".gitignore"),
        (
            "echo x | tee -a specs/449-rust-codebase/port-talk-handoff.md",
            "specs/449-rust-codebase/port-talk-handoff.md",
        ),
        ("git checkout staging -- dev/x.md", "dev/x.md"),
        ("git checkout --theirs dev/x.md", "dev/x.md"),
        ("git checkout -- dev/x.md; echo y >> dev/x.md", "dev/x.md"),
        ("git checkout staging -- dev", "dev"),
    ] {
        let words = format!("BLOCKED: {rel} - ");
        assert!(refused(&bash(&clone, cmd), &words), "{cmd}");
    }
    // the kept files, the git directory, scratch, a pool tree, a make target, a discard, the escape
    let tree = format!("echo x > {}/docs/x.md", pool_tree(&dir).display());
    for free in [
        "printf x | tee -a specs/461-lane/request.md >> docs/process/reviewer-notes.md".to_owned(),
        "echo row >> docs/records/review-ledger/2026-12-2.md".to_owned(),
        "sed -i 's/T1/T1 [perf]/' specs/461-lane/tasks.md".to_owned(),
        "scripts/sync-with-main.sh done > .git/sync-done.log 2>&1".to_owned(),
        "echo x > /tmp/claude-1000/scratchpad/docs/process/audits/x.md".to_owned(),
        tree,
        "make task-add F=461 TITLE=\"docs/guards.md\" > .git/t.log".to_owned(),
        "git checkout -- docs/records/guard-messages.tsv".to_owned(),
        "git restore docs/records/guard-messages.tsv 2>&1 | tail -1".to_owned(),
        "git checkout HEAD -- dev".to_owned(),
        "COORDINATOR_EDIT_OK=\"a typo in docs\" sed -i 's/a/b/' docs/guards.md".to_owned(),
    ] {
        assert!(bash(&clone, &free).is_empty(), "{free}");
    }
}

/// THE NEW LAYOUT (463 T016, plan D2): the checkout's `.git` is the common directory, the coordinator's tree is the registry's
/// `<checkout>/.worktrees/coordinator`, its `.git` a gitdir FILE, a builder's tree `b1` beside it (`builders`) - and the main
/// checkout's own files. Returns the checkout and the coordinator's tree.
fn layout_world(tag: &str, builders: bool) -> (TempDir, PathBuf, PathBuf) {
    let dir = TempDir::new(&format!("guard-coordinator-{tag}"));
    let checkout = dir.path().canonicalize().unwrap().join("diagram");
    let common = checkout.join(".git");
    let coord = checkout.join(".worktrees/coordinator");
    let b1 = checkout.join(".worktrees/b1");
    for (tree, id) in [(&coord, "coordinator"), (&b1, "b1")] {
        let gd = common.join("worktrees").join(id);
        put(&gd.join("commondir"), "../..\n");
        put(&tree.join(".git"), &format!("gitdir: {}\n", gd.display()));
    }
    let mut trees =
        vec![json!({"tree": coord, "feature": "", "tasks": ["coordinator"], "since": ""})];
    if builders {
        trees.push(json!({"tree": b1, "feature": "461", "tasks": ["T1"], "since": ""}));
    }
    put(
        &common.join("builder-pool.json"),
        &json!({ "trees": trees }).to_string(),
    );
    for f in [
        "specs/461-lane/spec.md",
        "specs/461-lane/plan.md",
        "specs/461-lane/request.md",
        "specs/461-lane/tasks.md",
        "specs/463-x/spec.md",
        "specs/463-x/tasks.md",
        "rust/guard/src/lib.rs",
        "scripts/x.sh",
    ] {
        put(&coord.join(f), "x\n");
    }
    put(&b1.join("rust/guard/src/lib.rs"), "x\n");
    put(&checkout.join("rust/guard/src/lib.rs"), "x\n");
    (dir, checkout, coord)
}

#[test]
fn the_session_resolves_to_the_coordinators_tree_and_is_held_there() {
    let (_dir, checkout, coord) = layout_world("held", true);
    // the session resolves to the registry's coordinator tree (Session's resolver, 463 T003), so the guard judges there
    let session = Session::with_env(&json!({"session_id": "s1", "cwd": coord}), |_| None);
    assert_eq!(session.clone_dir(), Some(coord.as_path()));
    let input = json!({"file_path": coord.join("rust/guard/src/lib.rs"), "old_string": "x", "new_string": "y"});
    let e = event("Edit", &input, &coord);
    crate::shared::log::quiet();
    let got = judge(&e, &session, session.clone_dir(), 1000.0);
    assert!(refused(&got, "BLOCKED: rust/guard/src/lib.rs"));
    assert!(refused(
        &edit(&coord, "specs/463-x/spec.md"),
        "BLOCKED: specs/463-x/spec.md"
    ));
    assert!(edit(&coord, "specs/463-x/tasks.md").is_empty());
    // a builder's tree and the main checkout are no file of the coordinator's tree
    for other in [
        checkout.join(".worktrees/b1/rust/guard/src/lib.rs"),
        checkout.join("rust/guard/src/lib.rs"),
    ] {
        let input = json!({"file_path": other, "old_string": "x", "new_string": "y"});
        let got = ask(&event("Edit", &input, &coord), &coord, 1000.0);
        assert_eq!(got, Vec::new(), "{other:?}");
    }
    // the permit is kept in the common directory, never under the tree's `.git` file
    assert!(bash(&coord, "COORDINATOR_EDIT_OK=\"the layout case\" true").is_empty());
    assert!(checkout.join(".git").join(PERMIT_FILE).is_file());
    assert_eq!(permit(&coord, 1001.0).as_deref(), Some("the layout case"));
    assert!(edit(&coord, "rust/guard/src/lib.rs").is_empty());
}

#[test]
fn a_registry_holding_only_the_coordinators_tree_is_no_pool() {
    // the coordinator's own entry is no builder to hand the work to (the rule a clone with no pool passes by)
    let (_dir, _checkout, coord) = layout_world("alone", false);
    assert!(edit(&coord, "rust/guard/src/lib.rs").is_empty());
    assert!(bash(&coord, "echo y > rust/guard/src/lib.rs").is_empty());
}

/// lane-72's fix-up r112 (463 T016's resolver): a coordinator's tree with no `.git` of its own is never resolved upward - its
/// `<clone>/.git`, which holds nothing.
#[test]
fn a_tree_with_no_git_of_its_own_is_its_own_dot_git() {
    let d = TempDir::new("coordinator-common-of");
    let bare = d.path().join("no-git");
    std::fs::create_dir_all(&bare).unwrap();
    assert_eq!(super::common_of(&bare), bare.join(".git"));
}

/// RED FIRST (468 T81): a session the lane's runner started (its environment marker, `shared::lane_wake::agent`) is no coordinator,
/// as a subagent is not: its edit of code and its hand carry pass, where the main session's are refused.
#[test]
fn a_session_the_lane_s_runner_started_is_not_the_coordinator() {
    let (_dir, clone) = world("runner-agent");
    assert!(refused(&edit(&clone, "rust/guard/src/lib.rs"), "BLOCKED"));
    crate::shared::env::set(crate::shared::lane_wake::agent::ENV, "468-1");
    let (code, carry) = (
        edit(&clone, "rust/guard/src/lib.rs"),
        bash(&clone, "make carry FROM=/x"),
    );
    crate::shared::env::unset(crate::shared::lane_wake::agent::ENV);
    assert!(code.is_empty(), "{code:?}");
    assert!(carry.is_empty(), "{carry:?}");
}

/// A subagent's Edit of `file` in `clone`, its type `kind`, dispatched with `brief` (its own transcript's first row; none written
/// where `brief` is None).
fn sub_edit(clone: &Path, file: &str, kind: &str, brief: Option<&str>, at: f64) -> Vec<Answer> {
    let session = clone.parent().unwrap().join("sess.jsonl");
    let agent = "a5dd43c87068bca07";
    if let Some(text) = brief {
        let row = json!({"type": "user", "message": {"role": "user", "content": text}});
        put(
            &clone
                .parent()
                .unwrap()
                .join(format!("sess/subagents/agent-{agent}.jsonl")),
            &format!("{row}\n"),
        );
    }
    let input = json!({"file_path": clone.join(file), "old_string": "x", "new_string": "y"});
    let mut e = event("Edit", &input, clone);
    e.input["agent_id"] = json!(agent);
    e.input["agent_type"] = json!(kind);
    e.input["transcript_path"] = json!(session);
    ask(&e, clone, at)
}

/// 470 T13 (451 T484): an ad-hoc subagent dispatched with no BUILDER-BRIEF line - a builder briefed by hand, with no STOP POINT
/// line and no pool tree named, which builder-brief-hooks cannot see - is refused its first Edit or Write of a held file of the
/// coordinator's tree; a briefed builder, a defined agent, a dispatch that escaped builder-brief, the clone's permit, a kept file
/// and a subagent whose brief cannot be read pass.
#[test]
fn an_unbriefed_subagents_edit_of_the_coordinators_tree_is_refused() {
    let (_dir, clone) = world("unbriefed");
    let hand = "Fix the barracks Guesses tab in /c. Run make quick, then commit.";
    let got = sub_edit(
        &clone,
        "rust/guard/src/lib.rs",
        "general-purpose",
        Some(hand),
        0.0,
    );
    assert!(refused(
        &got,
        "BLOCKED: rust/guard/src/lib.rs - this subagent was dispatched with no BUILDER-BRIEF line"
    ));
    assert!(refused(
        &got,
        "make builder-brief T=<task> F=<feature> KIND=fix"
    ));
    assert!(refused(
        &sub_edit(&clone, "docs/x.md", "", Some(hand), 0.0),
        "BLOCKED: docs/x.md"
    ));
    // kept files, scratch and a pool tree's files are no rule's
    assert!(sub_edit(&clone, "specs/461-lane/tasks.md", "", Some(hand), 0.0).is_empty());
    let report = common(&clone).join("l7r-reports/461-T1.md");
    assert!(sub_edit(&clone, &report.to_string_lossy(), "", Some(hand), 0.0).is_empty());
    // a briefed builder, a defined agent, an escaped dispatch, the permit, an unreadable brief
    let marked = "BUILDER-BRIEF 461 T1 KIND=fix JOBS=1 TREE=/x/.worktrees/b1\nbuild it";
    assert!(sub_edit(&clone, "rust/guard/src/lib.rs", "", Some(marked), 0.0).is_empty());
    put(&clone.join(".claude/agents/spec-amend.md"), "x\n");
    // 470 T103: the builder's own defined agent, unbriefed, is held as an ad-hoc one is
    put(&clone.join(".claude/agents/builder.md"), "x\n");
    assert!(refused(
        &sub_edit(&clone, "rust/guard/src/lib.rs", "builder", Some(hand), 0.0),
        "BLOCKED: rust/guard/src/lib.rs"
    ));
    assert!(sub_edit(
        &clone,
        "rust/guard/src/lib.rs",
        "spec-amend",
        Some(hand),
        0.0
    )
    .is_empty());
    let escaped = format!("{hand}\nBUILDER_BRIEF_OK: a docs sweep, no task");
    assert!(sub_edit(&clone, "rust/guard/src/lib.rs", "", Some(&escaped), 0.0).is_empty());
    let bare = format!("{hand}\nBUILDER_BRIEF_OK: x");
    assert!(refused(
        &sub_edit(&clone, "rust/guard/src/lib.rs", "", Some(&bare), 0.0),
        "BLOCKED"
    ));
    put(
        &common(&clone).join(PERMIT_FILE),
        &json!({"at": 500.0, "reason": "a typo fixed"}).to_string(),
    );
    assert!(sub_edit(&clone, "rust/guard/src/lib.rs", "", Some(hand), 600.0).is_empty());
    std::fs::remove_file(common(&clone).join(PERMIT_FILE)).unwrap();
    std::fs::remove_dir_all(clone.parent().unwrap().join("sess")).unwrap();
    assert!(sub_edit(&clone, "rust/guard/src/lib.rs", "", None, 0.0).is_empty());
    // a subagent's shell write is not read (only the Edit and Write tools)
    std::fs::create_dir_all(clone.parent().unwrap().join("sess/subagents")).unwrap();
    let _ = sub_edit(&clone, "x", "", Some(hand), 0.0);
    let mut sh = event(
        "Bash",
        &json!({"command": "echo y > rust/guard/src/lib.rs"}),
        &clone,
    );
    sh.input["agent_id"] = json!("a5dd43c87068bca07");
    sh.input["transcript_path"] = json!(clone.parent().unwrap().join("sess.jsonl"));
    assert!(ask(&sh, &clone, 0.0).is_empty());
}

/// 470 T13: an unbriefed subagent's edit passes where the session has no clone, and where the clone has no builder pool to brief one.
#[test]
fn an_unbriefed_subagent_passes_with_no_clone_and_no_pool() {
    let (_dir, clone) = world("unbriefed-none");
    let hand = "Fix the barracks Guesses tab in /c. Run make quick, then commit.";
    let input = json!({"file_path": clone.join("rust/guard/src/lib.rs"), "old_string": "x", "new_string": "y"});
    let mut e = event("Edit", &input, &clone);
    e.input["agent_id"] = json!("a5dd43c87068bca07");
    crate::shared::log::quiet();
    assert!(judge(&e, &Session::from_input(&e.input), None, 0.0).is_empty());
    std::fs::remove_file(common(&clone).join("builder-pool.json")).unwrap();
    assert!(sub_edit(&clone, "rust/guard/src/lib.rs", "", Some(hand), 0.0).is_empty());
}

mod archive_merge;
mod doc;
mod plan_dir;
