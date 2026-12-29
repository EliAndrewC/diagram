// `builder-confine-hooks` on a clone and a linked pool tree, git held in memory: a builder's write outside its tree - in the session's clone, elsewhere,
// in the git directory's other state - is refused naming its tree; its tree, the open places, its handoff and report directories pass;
// the main session, an agent with no marker and a clone with no registry pass; the escapes.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{judge, GUARD};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::tempdir::TempDir;

pub(crate) struct World {
    _dir: TempDir,
    pub(crate) base: PathBuf,
    pub(crate) clone: PathBuf,
    pub(crate) tree: PathBuf,
}

pub(crate) fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A clone with a pool tree held by task T06 of feature 470, and the builder `a1`'s brief naming it (`extra` lines after the marker).
pub(crate) fn world(tag: &str, holder: &[&str], extra: &str) -> World {
    let trees = karo_os::testkit::held_linked_worktree;
    world_on(trees, tag, holder, extra)
}

// [`world`] on the real git, for a test whose child asks git itself.
pub(crate) fn real_world(tag: &str, holder: &[&str], extra: &str) -> World {
    world_on(karo_os::testkit::linked_worktree, tag, holder, extra)
}

fn world_on(
    trees: fn(&Path) -> (PathBuf, PathBuf),
    tag: &str,
    holder: &[&str],
    extra: &str,
) -> World {
    let dir = TempDir::new(&format!("guard-confine-{tag}"));
    let base = dir.path().canonicalize().unwrap();
    let (clone, tree) = trees(&base);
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
            format!("{}/karo-check", self.base.display()),
            "/dev/".to_owned(),
        ]
    }

    fn ask(&self, agent: &str, tool: &str, input: &Value, cwd: &Path) -> Vec<Answer> {
        karo_os::log::quiet();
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
    assert_eq!(GUARD.matcher, "Bash|Edit|Write|NotebookEdit|Read|Grep");
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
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

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_write_elsewhere_or_in_the_git_directory_s_other_state_is_refused() {
    let w = world("elsewhere", &["T06"], "");
    assert!(refusal(&w.write(&w.base.join("other/x.txt"))).is_some());
    assert!(refusal(&w.write(&w.clone.join(".git/builder-pool.json"))).is_some());
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn its_tree_the_open_places_and_its_handoff_and_report_pass() {
    let w = world("pass", &["T06"], "");
    for file in [
        w.tree.join("rust/x.rs"),
        w.base.join("scratch/t06-notes.txt"),
        w.base.join("karo-check/out.log"),
        w.clone.join(".git/karo-handoffs/T06-build.md"),
        w.clone.join(".git/karo-reports/470-T06.md"),
    ] {
        assert!(w.write(&file).is_empty(), "{}", file.display());
    }
}

// The brief names `/tmp/<feature>-t<n>-*`. Catches a builder's own such file refused, another task's or feature's passed, and a link there
// that leads into a tree.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn its_own_tasks_scratch_in_tmp_passes_and_another_s_is_refused_naming_its_own() {
    let w = world("own-scratch", &["T06"], "");
    for own in [
        "/tmp/470-t06-notes.txt",
        "/tmp/470-t06-exp/a/b.rs",
        "/tmp/470-t06.pl",
    ] {
        assert!(w.write(Path::new(own)).is_empty(), "{own}");
        assert!(w.bash(&format!("make x > {own} 2>&1")).is_empty(), "{own}");
    }
    for other in [
        "/tmp/470-t07-notes.txt",
        "/tmp/471-t06-notes.txt",
        "/tmp/470-t061-notes.txt",
        "/tmp/t06-notes.txt",
        "/tmp/x/470-t06-notes.txt",
        "/tmp/470-t06-exp/../notes.txt",
    ] {
        let said = w.write(Path::new(other));
        let text = refusal(&said).expect(other);
        assert!(text.contains("`/tmp/470-t06-*`"), "{text}");
        // the escape's reason rule, or a one-word reason is refused a second time
        assert!(text.contains("2+ words, 8+ characters"), "{text}");
    }
    let link = PathBuf::from(format!("/tmp/470-t06-link-{}", std::process::id()));
    std::os::unix::fs::symlink(&w.clone, &link).unwrap();
    let said = w.write(&link.join("x.rs"));
    std::fs::remove_file(&link).unwrap();
    assert!(refusal(&said).is_some());
}

// Catches a builder refused the large scratch place its rules send it to, or let into another task's or the rest of that folder.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn its_own_tasks_large_scratch_on_the_repository_s_disk_passes_and_another_s_is_refused() {
    let w = world("large-scratch", &["T06"], "");
    let kept = w.clone.join(".git/karo-tmp-kept");
    let own = kept.join("builders/470-t06-replay");
    assert!(w.write(&own.join("a/notes.txt")).is_empty());
    let copy = format!("cp -r {} {}", w.tree.display(), own.display());
    assert!(w.bash(&copy).is_empty());
    for other in ["builders/470-t07-replay", "470-t06-replay", "top/x"] {
        let said = w.write(&kept.join(other).join("a.txt"));
        let text = refusal(&said).expect(other);
        assert!(
            text.contains("/karo-tmp-kept/builders/470-t06-*`"),
            "{text}"
        );
    }
}

// Catches a builder refused the external drive's place its brief names, or let into another task's there; and the refusal naming the other.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn its_large_scratch_on_the_external_drive_passes_while_the_drive_is_there() {
    let w = world("drive-scratch", &["T06"], "");
    let drive = w.clone.with_file_name("drive");
    std::fs::create_dir_all(&drive).unwrap();
    // the settings are read in the coordinator's tree, as the registry names it
    let home = karo_lane_facts::knobs::clone_of(&w.clone.join(".git")).join(".settings");
    std::fs::create_dir_all(&home).unwrap();
    let list = serde_json::json!({
        "builds-outside": {"takes": "trees", "default": ""},
        "builds-outside-at": {"takes": "folder", "default": drive}
    });
    std::fs::write(home.join("knobs.json"), list.to_string()).unwrap();
    let own = drive.join("scratch/470-t06-copy/a.txt");
    assert!(refusal(&w.write(&own)).is_some());
    std::fs::write(drive.join(".karo-drive-present"), "").unwrap();
    assert!(w.write(&own).is_empty());
    let kept = w
        .clone
        .join(".git/karo-tmp-kept/builders/470-t06-copy/a.txt");
    assert!(w.write(&kept).is_empty());
    let said = w.write(&drive.join("scratch/470-t07-copy/a.txt"));
    let text = refusal(&said).unwrap();
    assert!(text.contains("/drive/scratch/470-t06-*`"), "{text}");
}

// The folder its large scratch stands in is made beside the copy, and a copy's build folder is its own. Catches either refused (S2621), and
// that folder or another task's build removed.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn the_large_scratch_s_folder_is_made_and_its_copies_builds_are_its_own() {
    let w = world("copies", &["T06"], "");
    let kept = w.clone.join(".git/karo-tmp-kept/builders");
    let make = format!("mkdir -p {}", kept.display());
    assert!(w.bash(&make).is_empty());
    std::fs::create_dir_all(&kept).unwrap();
    assert!(w.bash(&make).is_empty());
    assert!(refusal(&w.bash(&format!("rm -r {}", kept.display()))).is_some());
    let builds = "/home/x/.cache/l7r-cargo-target";
    assert!(w.bash(&format!("rm -rf {builds}/470-t06-clone")).is_empty());
    for other in ["470-t07-clone", "b2", ""] {
        let said = w.bash(&format!("rm -rf {builds}/{other}"));
        assert!(refusal(&said).is_some(), "{other}");
    }
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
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

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn the_escapes_pass_with_a_reason_and_the_bare_token_is_refused() {
    let w = world("escape", &["T06"], "");
    let reason = w.bash("echo x > notes.txt  # BUILDER_CONFINE_OK: the fixture asks it");
    assert!(reason.is_empty(), "{reason:?}");
    let bare = w.bash("echo x > notes.txt  # BUILDER_CONFINE_OK");
    assert!(refusal(&bare).is_some_and(|t| t.contains("no reason")));
    // the session's grant in the brief opens the Edit and Write tools, and a shell write that gives no reason of its own
    let g = world(
        "grant",
        &["T06"],
        "BUILDER_CONFINE_OK: the job edits the clone's notes\n",
    );
    assert!(g.write(&g.clone.join("notes.txt")).is_empty());
    assert!(g.bash("echo x > notes.txt").is_empty());
}

// A directory a file tool names is written, where the command puts it and where a failed `cd` would have.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined and WHO_MAY_WRITE_WHERE.git_writes_placed.
#[test]
fn a_directory_a_file_tool_names_is_a_write_and_the_place_a_make_runs_in_is_not() {
    let w = world("dir", &["T06"], "");
    for dir in [&w.clone, &w.tree] {
        std::fs::create_dir_all(dir.join("rust")).unwrap();
    }
    let (tree, named) = (w.tree.display(), w.clone.join("rust"));
    for cmd in [
        "rm -r rust".to_owned(),
        format!("cp {tree}/x.rs {}", named.display()),
        format!("tool; cd {tree}; rm -r rust"),
    ] {
        let said = w.bash(&cmd);
        let names = refusal(&said).is_some_and(|t| t.contains(&named.display().to_string()));
        assert!(names, "{cmd}");
    }
    for cmd in [
        format!("cd {tree} && rm -r rust"),
        // a `cd` to a directory that stands cannot fail
        format!("cd {tree}; rm -r rust"),
        // the directory a make or a Python program runs in is no file it names
        format!("cd {tree}; make plan-section T=T06"),
        "make -C rust x".to_owned(),
        format!("cd {tree}; python3 - <<'PY'\nopen('x','w').write('y')\nPY"),
        // bash refuses a redirect onto a directory
        "echo x > rust".to_owned(),
    ] {
        assert!(w.bash(&cmd).is_empty(), "{cmd}");
    }
}

// A loop whose path is built from `set --`'s words, and the other words the walk reads only in part, are each judged by the known start;
// a word wholly unread names nothing.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_write_whose_path_is_known_in_part_is_judged_by_its_start() {
    let w = world("begun", &["T06"], "");
    let (clone, tree) = (w.clone.display(), w.tree.display());
    let looped = |to: &str| {
        format!("cd {tree}; for p in \"T1 461\" \"T7 477\"; do set -- $p; make x > {to}; done")
    };
    for (cmd, start) in [
        (
            looped("/tmp/470-t07-$2-$1.txt 2>&1"),
            "/tmp/470-t07-...".to_owned(),
        ),
        (
            looped(&format!("{clone}/docs/$1.md")),
            format!("{clone}/docs/..."),
        ),
        // a relative word, where the shell stands; a file tool's; a name read from input; a substitution
        (
            "while read n; do rm notes-$n.md; done < l".to_owned(),
            format!("{clone}/notes-..."),
        ),
        (
            format!("cp a {clone}/rust/$(date +%s).rs"),
            format!("{clone}/rust/..."),
        ),
        // what goes on the tree's own name may be another tree
        (looped(&format!("{tree}$1/f")), format!("{tree}...")),
    ] {
        let said = w.bash(&cmd);
        let text = refusal(&said).expect(&cmd);
        assert!(text.contains(&start), "{cmd}: {text}");
        assert!(!text.contains("For git, `git -C"), "{text}");
    }
    // after a `cd` that may fail a relative one is judged where the shell stood too, as a plain one is
    let said = w.bash(&format!("cd {tree}/none; echo x > notes-$1.md"));
    let stray = format!("{clone}/notes-...");
    let text = refusal(&said).expect("refused");
    assert!(text.contains(&stray), "{text}");
    let said = w.bash(&looped(&format!("{clone}/docs/$1.md")));
    let own = format!("-> write {tree}/docs/...");
    assert!(refusal(&said).is_some_and(|t| t.contains(&own)), "{said:?}");
    for cmd in [
        looped("/tmp/470-t06-$2-$1.txt"),
        looped(&format!("{tree}/docs/$1.md")),
        format!("cd {tree} && echo x > docs-$1.md"),
        looped("$1/x.md"),
        // where a make or a Python program runs is no file it names
        "make -C /srv/$1 x".to_owned(),
    ] {
        assert!(w.bash(&cmd).is_empty(), "{cmd}");
    }
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_tree_the_registry_no_longer_holds_for_the_task_is_not_its_own() {
    // released at the hand-in and handed to another task: the marker's tree is that task's now
    let w = world("released", &["T07"], "");
    let said = w.write(&w.tree.join("rust/x.rs"));
    let none = refusal(&said).is_some_and(|t| t.contains("no pool tree"));
    assert!(none, "{said:?}");
    // its report still passes
    assert!(w
        .write(&w.clone.join(".git/karo-reports/470-T06.md"))
        .is_empty());
    // a bundle's tree is held by each of its tasks
    let b = world("bundle", &["T05", "T06"], "");
    assert!(b.write(&b.tree.join("rust/x.rs")).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn who_is_not_a_builder_passes() {
    let w = world("who", &["T06"], "");
    let input = json!({"file_path": w.clone.join("x.txt"), "content": "x"});
    // the main session, through the guard's own entry too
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

// A test fixture in a fresh `$(mktemp -d)` is in a place no tree holds, so its writes pass.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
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

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_file_in_the_clone_s_git_directory_is_pointed_at_the_scratchpad_not_the_tree_s_git_file() {
    let w = world("gitdir", &["T06"], "");
    let said = w.write(&w.clone.join(".git/t102-done.log"));
    let text = refusal(&said).expect("refused");
    assert!(!text.contains("-> write"), "{text}");
    let tree_git = format!("{}/.git", w.tree.display());
    assert!(!text.contains(&tree_git), "{text}");
}

// A builder's Read, Grep or shell read of a plan file is refused naming `make plan-section` for its task.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_builder_s_read_of_a_plan_file_is_refused_naming_make_plan_section() {
    let w = world("plan", &["T06"], "");
    let plan = w.tree.join("specs/open/features/470-x/plan.md");
    put(&plan, "# Plan\n\n### T06 (why)\n\nthe section\n");
    let read = json!({"file_path": plan, "offset": 10, "limit": 40});
    let said = w.ask("a1", "Read", &read, &w.tree);
    let text = refusal(&said).expect("refused");
    assert!(text.contains("make plan-section T=T06 F=470"), "{text}");
    assert!(text.contains(&plan.display().to_string()), "{text}");
    // the escape states its reason rule, as the escape's own refusal does
    let rule = "=\"<reason: 2+ words, 8+ characters>\" in the command, or `PLAN_READ_OK: <reason>` in the brief.";
    assert!(text.contains(rule), "{text}");
    let grep = json!({"pattern": "T06", "path": plan, "output_mode": "content"});
    assert!(refusal(&w.ask("a1", "Grep", &grep, &w.tree)).is_some());
    assert!(refusal(&w.bash(&format!("sed -n 1,40p {}", plan.display()))).is_some());
    // a glob and a recursive search of the feature's directory reach its plan
    let dir = w
        .tree
        .join("specs/open/features/470-x")
        .display()
        .to_string();
    assert!(refusal(&w.bash(&format!("grep -rn T06 {dir}/*.md"))).is_some());
    let search = json!({"pattern": "T06", "path": dir, "output_mode": "content"});
    assert!(refusal(&w.ask("a1", "Grep", &search, &w.tree)).is_some());
    // a read of another file, a Grep for file names, and the main session pass
    let tasks = json!({"file_path": w.tree.join("specs/open/features/470-x/tasks.md")});
    assert!(w.ask("a1", "Read", &tasks, &w.tree).is_empty());
    let names = json!({"pattern": "T06", "path": plan});
    assert!(w.ask("a1", "Grep", &names, &w.tree).is_empty());
    assert!(w.ask("", "Read", &read, &w.tree).is_empty());
    // an agent with no marker
    assert!(w.ask("a3", "Read", &read, &w.tree).is_empty());
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_plan_read_escapes_with_a_reason_in_the_command_or_the_brief() {
    let w = world("plan-escape", &["T06"], "");
    put(
        &w.tree.join("specs/open/features/470-x/plan.md"),
        "### T06 (why)\n",
    );
    let plan = w
        .tree
        .join("specs/open/features/470-x/plan.md")
        .display()
        .to_string();
    let why = w.bash(&format!(
        "grep -n T06 {plan}  # PLAN_READ_OK: the section has no heading"
    ));
    assert!(why.is_empty(), "{why:?}");
    let bare = w.bash(&format!("grep -n T06 {plan}  # PLAN_READ_OK"));
    assert!(refusal(&bare).is_some_and(|t| t.contains("no reason")));
    // the form the refusal prints, before the searcher it refused
    let said = w.bash(&format!(
        "PLAN_READ_OK=\"the section has no heading\" grep -n T06 {plan}"
    ));
    assert!(said.is_empty(), "{said:?}");
    let short = w.bash(&format!("PLAN_READ_OK=\"ok\" grep -n T06 {plan}"));
    assert!(refusal(&short).is_some_and(|t| t.contains("no reason")));
    // the session's grant opens the Read and Grep tools
    let g = world(
        "plan-grant",
        &["T06"],
        "PLAN_READ_OK: the job audits the plan's headings\n",
    );
    put(
        &g.tree.join("specs/open/features/470-x/plan.md"),
        "### T06 (why)\n",
    );
    let read = json!({"file_path": g.tree.join("specs/open/features/470-x/plan.md")});
    assert!(g.ask("a1", "Read", &read, &g.tree).is_empty());
}

// plan-section cannot print a `### Step <n>` section of a plan with no task heading, nor another feature's plan: neither read is refused.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_plan_read_plan_section_cannot_serve_passes() {
    let w = world("plan-unserved", &["T06"], "");
    let own = w.tree.join("specs/open/features/470-x/plan.md");
    put(&own, "### Step 2 - the resolver\n\nT06 builds it.\n");
    put(
        &w.tree.join("specs/open/features/451-x/plan.md"),
        "### T06 (why)\n",
    );
    for file in [own, w.tree.join("specs/open/features/451-x/plan.md")] {
        let said = w.ask("a1", "Read", &json!({ "file_path": file }), &w.tree);
        assert!(said.is_empty(), "{file:?}");
    }
    // a design part with no task section passes; the task's own unfilled stub, in the next part, does not
    for (part, text, free) in [
        ("01-design.md", "### D1 - the map (T06)\n", true),
        (
            "02-t06.md",
            "### T06 (<why: the finding or measurement that files it>)\n",
            false,
        ),
    ] {
        let file = w.tree.join("specs/open/features/470-x/plan").join(part);
        put(&file, text);
        let said = w.ask("a1", "Read", &json!({ "file_path": file }), &w.tree);
        assert_eq!(refusal(&said).is_none(), free, "{part}");
    }
}

// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn at_review_tier_builder_a_read_with_a_limit_passes_before_its_section_s_edit() {
    let w = world("plan-tier", &["T06"], "");
    karo_os::testkit::knobs::write(
        &w.clone,
        &json!({"review-tier": {"state": "builder"}}).to_string(),
    );
    let plan = w.tree.join("specs/open/features/470-x/plan.md");
    put(&plan, "# Plan\n\n### T06 (why)\n");
    let part = json!({"file_path": plan, "offset": 1, "limit": 20});
    assert!(w.ask("a1", "Read", &part, &w.tree).is_empty());
    // the whole file is still refused
    let whole = json!({"file_path": plan});
    assert!(refusal(&w.ask("a1", "Read", &whole, &w.tree)).is_some());
}

// A plan read `make plan-section` does not serve leaves the same command's writes judged: the read is no pass for them.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_plan_read_beside_a_write_outside_its_tree_is_still_confined() {
    let w = world("plan-write", &["T06"], "");
    put(
        &w.tree.join("specs/open/features/451-x/plan.md"),
        "### T06 (why)\n",
    );
    let said = w.bash(&format!(
        "sed -n 1,5p {}/specs/open/features/451-x/plan.md; echo x > notes.txt",
        w.tree.display()
    ));
    let text = refusal(&said).expect("refused");
    assert!(text.contains(&format!("cd {}", w.tree.display())), "{text}");
}

// A builder resolving its hand-in's conflict reads the conflicted lines of its plan file: plan-section prints no conflict.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn a_plan_file_in_conflict_is_read_freely() {
    let w = world("plan-conflict", &["T06"], "");
    let plan = w.tree.join("specs/open/features/470-x/plan.md");
    put(
        &plan,
        "### T06 (why)\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> 56d06270b6 (x)\n",
    );
    assert!(w
        .ask("a1", "Read", &json!({ "file_path": plan }), &w.tree)
        .is_empty());
    let sed = format!("sed -n 1,40p {}", plan.display());
    assert!(w.bash(&sed).is_empty());
}

// The lane runner's headless builder - no `agent_id`, `KARO_LANE_AGENT` on its process, its marker in its session transcript's first
// prompt after rows that carry no message - is confined as a dispatched one; without the lane's marker the same call is the main
// session's and passes.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn the_lane_runner_s_headless_builder_is_confined() {
    let w = world("headless", &["T06"], "");
    let brief = format!(
        "BUILDER-BRIEF 470 T06 KIND=fixup JOBS=1 TREE={}\nSTOP POINT (fixup)",
        w.tree.display()
    );
    let rows = [
        json!({"type": "queue-operation", "operation": "enqueue"}),
        json!({"type": "user", "message": {"role": "user", "content": brief}}),
    ];
    put(
        &w.base.join("s.jsonl"),
        &rows
            .iter()
            .map(|r| r.to_string() + "\n")
            .collect::<String>(),
    );
    let ask = || {
        karo_os::log::quiet();
        let input = json!({"file_path": w.clone.join("x.txt"), "content": "x"});
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Write", "tool_input": input, "cwd": w.clone,
                "session_id": "9dc7a22a", "transcript_path": w.base.join("s.jsonl")}),
        };
        judge(&e, &Session::from_input(&e.input), &w.open(), "/home/x")
    };
    assert!(ask().is_empty());
    karo_text::env::set("KARO_LANE_AGENT", "lane-9");
    let refused = ask();
    karo_text::env::unset("KARO_LANE_AGENT");
    assert!(refusal(&refused).is_some_and(|t| t.contains(&w.tree.display().to_string())));
    // a child session (`claude -p --agent builder`, no lane marker) is confined the same
    let builder = karo_lane_facts::agent::testkit::hook(true);
    let child = ask();
    drop(builder);
    assert_eq!(child, refused);
    // the main session, whose hooks carry the same variable, is no builder
    let _main = karo_lane_facts::agent::testkit::hook(false);
    assert!(ask().is_empty());
}

// The answers to agent `agent`'s Bash call of `cmd` with `run_in_background`.
fn background(w: &World, agent: &str, cmd: &str) -> Vec<Answer> {
    let input = json!({"command": cmd, "run_in_background": true, "description": "d"});
    w.ask(agent, "Bash", &input, &w.clone)
}

// A rewrite and its notice, or `Null` and no text where the answers are not that pair (so the caller's assert names them).
fn rewritten(a: &[Answer]) -> (Value, String) {
    let [Answer::Rewrite(v), Answer::Notice(n)] = a else {
        return (Value::Null, String::new());
    };
    (v.clone(), n.clone())
}

// The helper's own miss, tested so that the line it returns there is covered.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn rewritten_reads_no_pair_as_none() {
    assert_eq!(rewritten(&[]), (Value::Null, String::new()));
}

// Asserts CHECK_OUTLIVES_ITS_CALL.long_make_foreground.
#[test]
fn a_builder_s_long_make_in_the_background_is_run_in_the_foreground() {
    let w = world("background", &["T06"], "");
    let tree = w.tree.display();
    for target in [
        "crate-checks",
        "lint-fix",
        "builder-checks",
        "rust-test",
        "builder-done",
    ] {
        let cmd = format!(
            "cd {tree} && make {target} CRATE=rust/guard > {}/scratch/log 2>&1",
            w.base.display()
        );
        let said = background(&w, "a1", &cmd);
        let (ti, text) = rewritten(&said);
        assert!(!text.is_empty(), "{target}: {said:?}");
        // the same call, in the foreground at the harness's longest timeout
        assert_eq!(ti["command"], json!(cmd));
        assert_eq!(ti["run_in_background"], json!(false));
        assert_eq!(ti["timeout"], json!(600_000));
        assert_eq!(ti["description"], json!("d"));
        assert!(text.contains(&format!("`make {target}`")), "{text}");
        // a moved call is stopped 10 min later: only the last-run checks outlive it, so each is waited on by itself
        let again = text.contains(&format!("`timeout 170 make {target} <the same arguments>`"));
        assert_eq!(again, target != "lint-fix", "{text}");
        let wait = text.contains("timeout 170 tail --pid=<pid> -f /dev/null");
        assert_eq!(wait, target == "lint-fix", "{text}");
        let lost = text.contains("10 min after the move: its run is lost");
        assert_eq!(lost, target == "lint-fix", "{text}");
    }
}

// Asserts CHECK_OUTLIVES_ITS_CALL.long_make_foreground.
#[test]
fn a_background_call_the_rule_does_not_name_passes() {
    let w = world("bg-pass", &["T06"], "");
    let tree = w.tree.display();
    // another target, a mention, a foreground call
    assert!(background(&w, "a1", &format!("cd {tree} && make plan-section T=T06")).is_empty());
    assert!(background(&w, "a1", "echo 'make crate-checks CRATE=x'").is_empty());
    let fore = json!({"command": format!("cd {tree} && make crate-checks CRATE=rust/guard")});
    assert!(w.ask("a1", "Bash", &fore, &w.clone).is_empty());
    // the main session and an agent with no marker
    let cmd = format!("cd {tree} && make crate-checks CRATE=rust/guard");
    assert!(background(&w, "", &cmd).is_empty());
    assert!(background(&w, "a9", &cmd).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_write_outside_its_tree_is_refused_before_the_background_rule() {
    let w = world("bg-write", &["T06"], "");
    let said = background(&w, "a1", "make crate-checks CRATE=rust/guard > notes.txt");
    assert!(refusal(&said).is_some(), "{said:?}");
}

// Catches a commit in the session's clone: a `cd` to a scratch directory that is not there fails, and the next lines' `> t.md`, `git add
// -A` and `git commit` run in the builder's reset shell. A git write is judged where it runs, and a line after a `cd` that may fail where
// the shell stood before it too.
// Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
#[test]
fn a_git_write_after_a_cd_that_may_fail_is_judged_in_the_clone_too() {
    let w = world("cd-fails", &["T06"], "");
    let exp = w.base.join("scratch/477-t226-exp");
    let cmd = format!(
        "cd {} && rm -rf r && git init -q r && cd r\nmk(){{ printf x > t.md; git add -A; git commit -qm c; }}\nd=$(mk)",
        exp.display()
    );
    let text = refusal(&w.bash(&cmd)).map(str::to_owned).expect("refused");
    let stray = w.clone.join("t.md").display().to_string();
    assert!(text.contains(&stray), "{text}");
    assert!(text.contains("|| exit 1"), "{text}");
    // a git write standing in the clone, no cd at all
    assert!(refusal(&w.bash("git add -A && git commit -qm c")).is_some());
    assert!(refusal(&w.bash(&format!("git -C {} reset --hard", w.clone.display()))).is_some());
}

// Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
#[test]
fn a_git_write_in_its_tree_or_scratch_and_a_cd_that_cannot_go_on_failed_pass() {
    let w = world("cd-sure", &["T06"], "");
    let (tree, exp) = (w.tree.display(), w.base.join("scratch/exp"));
    let exp = exp.display();
    for cmd in [
        format!("cd {tree} && git add -A && git commit -qm c"),
        format!("git -C {tree} add -A"),
        format!("mkdir -p {exp} && cd {exp} || exit 1\ngit init -q r && cd r\nprintf x > t.md; git add -A"),
        format!("cd {tree} || exit 1\ngit add -A"),
        format!("(cd {exp} && git init -q r)\ngit -C {tree} status"),
    ] {
        assert!(w.bash(&cmd).is_empty(), "{cmd}");
    }
    // a cd that may fail with a write after it in the same and-list only: the list stops with it
    assert!(w
        .bash(&format!("cd {exp} && git init -q r && cd r && git add -A"))
        .is_empty());
}

// Catches a builder refused its own scratch directory, made and entered in one command, for a `cd` whose failure could touch no tree (S2621);
// and a removal, or a write in a tree, let through with it.
// Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
#[test]
fn a_cd_that_may_fail_where_no_tree_stands_is_doubted_for_a_removal_alone() {
    let w = world("cd-scratch", &["T06"], "");
    let own = w.base.join("scratch/g").display().to_string();
    let from = |place: &Path, then: &str| {
        let cmd = format!(
            "cd {}; mkdir {own}; rm -f {own}/x; cd {own}; {then}",
            place.display()
        );
        refusal(&w.bash(&cmd)).map(str::to_owned)
    };
    let none = w.base.join("s");
    assert_eq!(from(&none, "echo a > a; git add a"), None);
    assert!(from(&none, "rm -rf out").is_some_and(|t| t.contains("/s/out")));
    assert!(from(&w.clone, "echo a > a").is_some());
}

// Catches the misread commands of 2026-12-22 to 12-28 (S2632) refused again, each by its form, and a write outside the tree in the same
// form let through.
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_command_misread_as_a_write_outside_passes() {
    let w = world("misread", &["T06"], "");
    let (tree, clone) = (w.tree.display(), w.clone.display());
    std::fs::create_dir_all(w.tree.join("d")).unwrap();
    let out = w.base.join("out");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("a.log"), "x").unwrap();
    let out = out.display();
    let py =
        |body: &str| format!("cd {tree}; python3 - <<'E'\n{body}\nopen('k.txt','w').write(x)\nE");
    for cmd in [
        format!("cd {tree}/d; cd {out}; a=$(grep -l x a.log | wc -l); cd - >/dev/null; echo $a | tee n.tsv"),
        format!("cd {out}; for f in a.log; do [ \"$(date -r $f +%F)\" \\> 2026-12-23 ] && cat $f; done"),
        format!("cat > {tree}/t.py <<'E'\nrun \"bash -s <<'E'\necho x\nE\"\necho x >{out}/new\nE"),
        // the word behind blanks ends no body (S2656)
        format!("cat > {tree}/t.sh <<'E'\ncat <<E\n  E\necho x >{out}/new\nE"),
        py(&format!("import subprocess\nf='{out}/a.log'\nx=subprocess.run(['tail','-c','9',f],capture_output=True)")),
        py(&format!("x=open('{out}/a.log' if n else '{out}/b.log').read()")),
        py(&format!("R='{out}/a.log'\nx=\"\"\"see %s\"\"\" % R")),
        format!("cd {tree}; mkdir -p {tree}/m/n; cd $_; cat > compare.py <<'E'\nE"),
    ] {
        assert_eq!(refusal(&w.bash(&cmd)), None, "{cmd}");
    }
    for cmd in [
        format!("cd {out}; cd {tree}/d; cd -; touch n.tsv"),
        format!("cd {out}; [ a \\> b ] && echo x > n"),
        format!("cat > {tree}/t.py <<'E'\nE\necho x >{out}/new"),
        format!("cat > {tree}/t.sh <<-'E'\n\tE\necho x >{out}/new"),
        py(&format!(
            "x=1\nopen('{out}/a.log' if n else '{out}/b.log','a').write('x')"
        )),
        format!("ls {clone}; cd $_; touch compare.py"),
    ] {
        assert!(refusal(&w.bash(&cmd)).is_some(), "{cmd}");
    }
}

mod light;
mod sleep;
mod trial;
mod whole;

// Asserts AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed.
// Catches: a runner-started builder's wait given past its five-minute cache, alone or second in one message; another caller's cut.
#[test]
fn a_runner_started_builder_s_wait_ends_before_its_cache_does() {
    let w = world("wait", &["T06"], "");
    let brief = format!(
        "BUILDER-BRIEF 470 T06 KIND=fix JOBS=1 TREE={}\nSTOP POINT (fix)",
        w.tree.display()
    );
    let call = |message: &str, id: &str, ago: f64| {
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let at = karo_os::iso::utc((karo_os::iso::now() - ago) as u64);
        json!({"type": "assistant", "timestamp": at,
            "message": {"id": message, "content": [{"type": "tool_use", "id": id}]}})
    };
    let rows = [
        json!({"type": "user", "message": {"role": "user", "content": brief}}),
        call("m1", "a", 2.0),
        call("m2", "b", 170.0),
        call("m2", "c", 169.0),
        call("m3", "d", 500.0),
        call("m3", "e", 1.0),
    ];
    let rows: String = rows.iter().map(|r| r.to_string() + "\n").collect();
    put(&w.base.join("s.jsonl"), &rows);
    let ask = |id: &str, input: Value| {
        karo_os::log::quiet();
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "tool_input": input, "cwd": w.tree, "tool_use_id": id,
                "session_id": "9dc7a22a", "transcript_path": w.base.join("s.jsonl")}),
        };
        judge(&e, &Session::from_input(&e.input), &w.open(), "/home/x")
    };
    let given = |a: &[Answer]| {
        a.iter().find_map(|x| match x {
            Answer::Rewrite(ti) => ti["timeout"].as_u64(),
            _ => None,
        })
    };
    let check = |timeout: u64| json!({"command": "timeout 170 make builder-checks CRATE=x", "timeout": timeout});
    let _runner = karo_lane_facts::agent::testkit::hook(true);
    // one call given 590 s is cut to 240; an id the transcript does not hold yet likewise
    assert_eq!(given(&ask("zz", check(590_000))), Some(240_000));
    // within the 240 s nothing is changed, the default timeout among it
    assert!(ask("a", check(200_000)).is_empty());
    assert!(ask("zz", json!({"command": "make wait-reply FORM=x"})).is_empty());
    // the second wait of a message has what the first left of the 240 s
    let second = given(&ask("c", check(200_000))).expect("cut");
    assert!((60_000..=70_000).contains(&second), "{second}");
    // and never under the floor
    let late = json!({"command": "timeout 170 tail --pid=4 -f /dev/null"});
    assert_eq!(given(&ask("e", late)), Some(30_000));
    // a call that waits on nothing, `lint-fix`, which its cut would lose, and a background call are left alone
    for cmd in [
        "ls",
        "make lint-fix",
        "make lint-fix && make builder-checks",
    ] {
        assert!(ask("zz", json!({"command": cmd, "timeout": 590_000})).is_empty());
    }
    let aside = json!({"command": "tail --pid=4 -f /dev/null", "run_in_background": true, "timeout": 590_000});
    assert!(ask("zz", aside).is_empty());
    // a run of the builder's own, which a cut would lose, is refused: it says it waits past the limit, or its message has waited
    let own = |cmd: &str, ms: u64| json!({"command": cmd, "timeout": ms});
    let long = ask("zz", own("timeout 590 bash /tmp/run.sh", 600_000));
    let held = refusal(&long).is_some_and(|t| t.contains("600 s after"));
    assert!(held, "{long:?}");
    assert!(refusal(&ask("c", own("bash /tmp/run.sh", 178_000))).is_some());
    for quiet in [
        own("git status", 600_000),
        own("timeout 170 bash /tmp/run.sh", 178_000),
    ] {
        assert!(ask("zz", quiet).is_empty());
    }
    assert!(ask("c", json!({"command": "git status"})).is_empty());
    let why = "timeout 590 bash /tmp/run.sh # BUILDER_CONFINE_OK=\"a trial that must hold\"";
    assert!(ask("zz", own(why, 600_000)).is_empty());
    let bare = own("timeout 590 bash /tmp/run.sh # BUILDER_CONFINE_OK", 600_000);
    assert!(refusal(&ask("zz", bare)).is_some());
    // a background long make moves to the foreground with the cut timeout, `lint-fix` with the longest
    let moved = |t: &str| json!({"command": format!("make {t}"), "run_in_background": true});
    assert_eq!(given(&ask("zz", moved("builder-checks"))), Some(240_000));
    assert_eq!(given(&ask("zz", moved("lint-fix"))), Some(600_000));
    // a subagent's call is not the runner's
    assert!(w.ask("a1", "Bash", &check(590_000), &w.tree).is_empty());
}
