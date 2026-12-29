// A close-out's pool tree is held from its take to its record, since the tree may otherwise read as free while the close-out works
// there. Catches a close-out's tree handed out, parked by a release or a landing of the task holding it, dropped by the shed, held
// twice, or held where nothing is handed out.

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::{run, Env};

// A tool's tree (the coordinator's, `root`) or a worktree of `dir` no pool entry names holds nothing.
fn none_held(dir: &Path, root: &Path, e: &Env) {
    let tail = "is no builder's pool tree, never handed out - no hold for 9001 T04's close-out, none needed\n";
    // the coordinator's tree, a tool's
    let coordinator = run(&words(&["close-out", "9001", "T04"]), root, e);
    let said = coordinator.code == 0 && coordinator.stdout.ends_with(tail);
    assert!(said, "{}", coordinator.stdout);
    // a worktree no pool entry names
    let outside = dir.join("outside");
    let place = outside.to_string_lossy().into_owned();
    git(root, &["worktree", "add", "-q", "--detach", &place]);
    let none = run(&words(&["close-out", "9001", "T04"]), &outside, e);
    let said = none.code == 0 && none.stdout.ends_with(tail);
    assert!(said, "{}", none.stdout);
    assert!(!common_of(root).join("close-out-holds.json").exists());
}

// The pool log's events, in order.
fn events(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(common_of(root).join("builder-pool.log")).unwrap();
    text.lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .map(|l| {
            format!(
                "{} {}",
                l["event"].as_str().unwrap(),
                l["detail"].as_str().unwrap_or_default()
            )
        })
        .collect()
}

// Asserts BUILDER_TREES_FROM_POOL.close_out_holds_tree.
#[test]
fn a_free_tree_a_close_out_holds_is_passed_over_till_its_free() {
    let (dir, root) = layout_world("pool-close-out");
    let e = env(&dir);
    none_held(&dir, &root, &e);
    let b1 = dir.join("repo/.worktrees/b1");
    assert_eq!(run(&words(&["take", "T01", "9001-x"]), &root, &e).code, 0);
    assert_eq!(
        run(&words(&["release", "T01", "9001-x"]), &root, &e).code,
        0
    );
    // the close-out of T97 runs in the freed tree
    let held = run(&words(&["close-out", "9001-x", "T97"]), &b1, &e);
    let said = format!("builder-tree: {} is held by 9001 T97's close-out till its record, whoever holds it in the pool (free): no handout takes it, no release moves it; the close-out's last step frees it (make procedure-free F=9001 T=T97)\n", b1.display());
    assert_eq!((held.code, held.stdout), (0, said));
    assert!(events(&root).contains(&"close-out 9001 T97".to_owned()));
    // asked again (a resumed close-out), it stands as it was; another close-out's ask is refused
    let again = run(&words(&["close-out", "9001", "T97"]), &b1, &e);
    let still = format!(
        "builder-tree: {} is held by 9001 T97's close-out already, since 2026-11-26T12:00:00Z\n",
        b1.display()
    );
    assert_eq!((again.code, again.stdout.clone()), (0, still.clone()));
    let other = run(&words(&["close-out", "9001", "T98"]), &b1, &e);
    assert_eq!((other.code, other.stdout), (1, still));
    // a handout passes it over, said: a new tree, not the close-out's
    let taken = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    assert_ne!(taken.stdout.trim(), b1.display().to_string());
    let passed = format!("builder-tree: {} is free but held by 9001 T97's close-out since 2026-11-26T12:00:00Z - passed over (500 T06)", b1.display());
    assert!(taken.stderr.contains(&passed), "{}", taken.stderr);
    // freed after its filing: the next handout takes it
    let freed = run(&words(&["close-out-free", "9001", "T97"]), &b1, &e);
    let gone = format!("builder-tree: {} is no longer held by 9001 T97's close-out (since 2026-11-26T12:00:00Z); the pool's own hold of it, if any, stands\n", b1.display());
    assert_eq!((freed.code, freed.stdout), (0, gone));
    assert!(events(&root).contains(&"close-out-free 9001 T97".to_owned()));
    let none = run(&words(&["close-out-free", "9001", "T97"]), &b1, &e);
    assert_eq!(
        none.stdout,
        "builder-tree: no tree is held for 9001 T97's close-out\n"
    );
    let next = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    let b1_named = b1.display().to_string();
    assert_eq!(next.stdout.trim(), b1_named, "{}", next.stderr);
}

// A hold that cannot be written is an error, never said as held; one that cannot be dropped is said so, and stands.
#[test]
fn a_close_out_s_hold_that_cannot_be_written_is_said_and_holds_nothing() {
    let (dir, root) = layout_world("pool-close-out-unwritten");
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    assert_eq!(run(&words(&["take", "T01", "9001-x"]), &root, &e).code, 0);
    // the file beside the holds', where they are written first, is a directory
    let beside = common_of(&root).join("close-out-holds.json.tmp");
    std::fs::create_dir(&beside).unwrap();
    let ask = |verb: &str| run(&words(&[verb, "9001", "T97"]), &b1, &e);
    let held = ask("close-out");
    let why = "builder-tree: the close-outs' holds were not written: ";
    assert_eq!((held.code, held.stdout.as_str()), (1, ""));
    assert!(held.stderr.starts_with(why), "{}", held.stderr);
    std::fs::remove_dir(&beside).unwrap();
    assert_eq!(ask("close-out").code, 0);
    std::fs::create_dir(&beside).unwrap();
    let freed = ask("close-out-free");
    assert_eq!((freed.code, freed.stdout.as_str()), (1, ""));
    assert!(freed.stderr.starts_with(why), "{}", freed.stderr);
    assert!(ask("close-out").stdout.contains("already"));
}

// Asserts BUILDER_TREES_FROM_POOL.close_out_holds_tree.
#[test]
fn a_landing_of_the_task_holding_a_close_out_s_tree_leaves_it_where_it_stands() {
    let (dir, root) = layout_world("pool-close-out-landed");
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    // the task's own tree, held for its close-out (a held close-out, or the session's hold under another task)
    assert_eq!(run(&words(&["take", "T04", "9001"]), &root, &e).code, 0);
    let held = run(&words(&["close-out", "9001", "T04"]), &b1, &e);
    let whose = held
        .stdout
        .contains("whoever holds it in the pool (9001 T04)");
    assert!(whose, "{}", held.stdout);
    // the close-out's commit and its uncommitted record in the tree
    put(&b1, "docs/record.md", "kept\n");
    git(&b1, &["add", "docs/record.md"]);
    git(&b1, &["commit", "-qm", "the close-out's apply"]);
    let at = git(&b1, &["rev-parse", "HEAD"]);
    put(&b1, "docs/open.md", "uncommitted\n");
    // T04 lands while its close-out runs: the tree is freed in the pool, but neither parked nor handed out
    let landed = run(&words(&["landed", "9001", "T04"]), &root, &e);
    let left = "left where it stands, held by 9001 T04's close-out (500 T06)";
    let stands = landed.stdout.contains(left);
    assert!(stands, "{}", landed.stdout);
    assert!(pool_of(&root)[0].free());
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), at);
    assert_eq!(
        std::fs::read_to_string(b1.join("docs/open.md")).unwrap(),
        "uncommitted\n"
    );
    let taken = run(&words(&["take", "T09", "9001"]), &root, &e);
    let b1_named = b1.display().to_string();
    assert_ne!(taken.stdout.trim(), b1_named, "{}", taken.stderr);
    assert_eq!(
        std::fs::read_to_string(b1.join("docs/open.md")).unwrap(),
        "uncommitted\n"
    );
}

// Asserts BUILDER_TREES_FROM_POOL.shed_past_count.
#[test]
fn the_shed_keeps_a_close_out_s_tree_past_the_count() {
    let (dir, root) = layout_world("pool-close-out-shed");
    let mut e = env(&dir);
    let b2 = dir.join("repo/.worktrees/b2");
    for task in ["T01", "T02"] {
        assert_eq!(run(&words(&["take", task, "9001"]), &root, &e).code, 0);
    }
    for r in ["refs/heads/staging", "refs/heads/develop"] {
        git(&root, &["update-ref", r, "HEAD"]);
    }
    assert_eq!(run(&words(&["close-out", "9001", "T02"]), &b2, &e).code, 0);
    // the count lowered to 1: b2, freed and clean past it, stays while its close-out holds it
    e.cap = 1;
    assert_eq!(run(&words(&["landed", "9001", "T02"]), &root, &e).code, 0);
    assert!(b2.is_dir());
    assert_eq!(pool_of(&root).len(), 2);
}

// A tree held for the conversion's own close-out task takes no second hold, which the hand-in's release would leave standing.
// Asserts BUILDER_TREES_FROM_POOL.close_out_holds_tree.
#[test]
fn a_tree_held_for_the_close_out_task_itself_takes_no_second_hold() {
    let (dir, root) = layout_world("pool-close-out-own");
    let e = env(&dir);
    let own = karo_records::procedure::close_out::title("9001", "T97", "X_Y");
    let tasks = format!("- [ ] T01 one\n- [ ] T97 a conversion\n- [ ] T98 {own}\n");
    let b1 = dir.join("repo/.worktrees/b1");
    assert_eq!(run(&words(&["take", "T98", "9001-x"]), &root, &e).code, 0);
    task_files(&b1.join("specs/open/features/9001-x"), &tasks);
    let said = run(&words(&["close-out", "9001", "T97"]), &b1, &e);
    let want = "is held for 9001 T97's close-out task already\n";
    assert!(
        said.code == 0 && said.stdout.ends_with(want),
        "{}",
        said.stdout
    );
    assert!(!common_of(&root).join("close-out-holds.json").exists());
}

// A refused take drops the hold it made, and leaves one that stood before it, a close-out's under way. Would catch the tree of a take
// refused held on, no handout taking it (light1, 2026-12-24), and a second ask of the take freeing the tree under uncommitted work.
// Asserts BUILDER_TREES_FROM_POOL.close_out_holds_tree.
#[test]
fn a_refused_take_s_free_drops_the_hold_it_made_and_no_earlier_one() {
    let (dir, root) = layout_world("pool-close-out-refused");
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    assert_eq!(run(&words(&["take", "T01", "9001-x"]), &root, &e).code, 0);
    assert_eq!(run(&words(&["close-out", "9001", "T97"]), &b1, &e).code, 0);
    let free = |since: &str| {
        let said = run(&words(&["close-out-free", "9001", "T97", since]), &b1, &e);
        assert_eq!((said.code, said.stderr.as_str()), (0, ""));
        said.stdout
    };
    // the hold is of 12:00:00
    assert_eq!(free("since=2026-11-26T12:00:01Z"), "");
    let held = run(&words(&["close-out", "9001", "T97"]), &b1, &e);
    assert!(held.stdout.contains("already"), "{}", held.stdout);
    let freed = free("since=2026-11-26T12:00:00Z");
    assert!(freed.contains("is no longer held by"), "{freed}");
}

// `make procedure-take` by the Makefile's own recipe, over a gate that notes its calls and answers each verb with the code asked. Would
// catch a refused take that frees nothing or loses its exit code or its words, a taken one that frees, and a take run past a refused hold.
// Asserts BUILDER_TREES_FROM_POOL.close_out_holds_tree.
#[test]
fn make_procedure_take_s_recipe_frees_after_a_refused_take_alone() {
    let scratch = karo_os::tempdir::TempDir::new("pool-procedure-take-make");
    let top = scratch.path();
    let inited = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(top)
        .status();
    assert!(inited.unwrap().success());
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    karo_text::makefile::copy(&tree, top);
    let gate = top.join("scripts/gates/karo-gate.sh");
    std::fs::create_dir_all(gate.parent().unwrap()).unwrap();
    let script = "#!/bin/sh\n[ \"$1\" != log ] || exit 0\necho \"$*\" >> asked\necho \"said $2\"\ncase \"$2\" in close-out) exit \"$HOLD\";; procedure-take) exit \"$TAKE\";; esac\n";
    karo_gate_core::write_executable(&gate, script);
    let make = |hold: &str, take: &str| {
        let _ = std::fs::remove_file(top.join("asked"));
        let mut make = std::process::Command::new("make");
        make.args(["procedure-take", "F=9001", "T=T97"])
            .current_dir(top)
            .env("HOLD", hold)
            .env("TAKE", take);
        for name in ["MAKEFLAGS", "MFLAGS", "MAKELEVEL"] {
            make.env_remove(name);
        }
        let done = make.output().unwrap();
        let asked = std::fs::read_to_string(top.join("asked")).unwrap();
        let said = String::from_utf8(done.stdout).unwrap();
        let last = said.lines().last().unwrap_or_default().to_owned();
        (done.status.success(), asked, last)
    };
    let (hold, take) = (
        "builder-tree close-out 9001 T97\n",
        "plan procedure-take 9001 T97\n",
    );
    let taken = "said procedure-take".to_owned();
    assert_eq!(
        make("0", "0"),
        (true, format!("{hold}{take}"), taken.clone())
    );
    assert_eq!(
        make("1", "0"),
        (false, hold.to_owned(), "said close-out".to_owned())
    );
    let (ok, asked, last) = make("0", "1");
    assert_eq!((ok, last), (false, taken));
    let freed = format!("{hold}{take}builder-tree close-out-free 9001 T97 since=20");
    assert!(asked.starts_with(&freed), "{asked}");
}
