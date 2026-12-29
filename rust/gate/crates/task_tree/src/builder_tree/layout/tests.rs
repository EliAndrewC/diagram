// `make layout-check` on a scratch world: a checkout and its bare `origin`, the checkout being the main one (no `.clones/` above
// it). Each precondition of making the new trees is shown standing or not, with its fix; every action the move would take is
// listed; the four places that hold work in flight (the lane's log, the pool's trees, their build caches, the hand-ins'
// refs) are shown as they are; and nothing is written.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_text::builder_pool::{self, Tree};

use super::ROLES;
use crate::builder_tree::run;
use crate::told::world;
use crate::world::{env, words};

// Every file and directory under `dir`, as relative paths, sorted: what "nothing written" is measured against.
pub(super) fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            out.push(p.strip_prefix(dir).unwrap().to_path_buf());
            if p.is_dir() && !p.is_symlink() {
                stack.push(p);
            }
        }
    }
    out.sort();
    out
}

// `root`'s `main` made ready for the new trees and pushed: the `.gitignore` lines, the task that made the cache sweep keep these
// trees ticked, and the record's line for every tree.
pub(super) fn ready(root: &Path) {
    put(root, ".gitignore", ".clones/\n.worktrees/\n");
    put(
        root,
        "specs/open/features/463-develop-branch-layout/tasks-done.md",
        "- [x] T013 (waits: T002 lands) Step 2, unit H3\n",
    );
    let lines = ROLES.iter().fold(String::new(), |mut out, r| {
        let _ = writeln!(out, "- `.worktrees/{r}`: cold builds 1.1 min, cache 16 GB");
        out
    });
    commit(
        root,
        "specs/open/features/463-develop-branch-layout/migration.md",
        &lines,
    );
    git(root, &["push", "-q", "origin", "main"]);
}

// Each of `wants` is in `out`, the first missing one and `out` said where not.
pub(super) fn has(out: &str, wants: &[&str]) {
    for w in wants {
        assert!(out.contains(w), "{w}\n{out}");
    }
}

fn check(root: &Path, dir: &Path, step: &str) -> karo_gate_core::Reply {
    run(&words(&["layout", "check", step]), root, &env(dir))
}

#[test]
fn a_world_not_ready_names_each_ground_with_its_fix_and_writes_nothing() {
    let (dir, root) = world("layout-check-bare");
    let before = files(&dir);
    let r = check(&root, &dir, "trees");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    let out = &r.stdout;
    has(
        out,
        &[
            "layout-check: step trees",
            "NOT  origin/main's .gitignore has no `.worktrees/` line",
            "463 T069 (unit S1)",
            "NOT  463 T013 (unit H3",
            "lands on main first",
            "NOT  the migration record on origin/main",
            "missing: coordinator, b1, b2, b3, b4, b5, b6, check, land, review, pages",
            "ok   nothing but the layout's own trees stands under",
            "builder-pool.json",
            "a `layout` line on the lane's log",
        ],
    );
    has(&r.stderr, &["3 preconditions of step trees do not stand"]);
    // every action listed, each tree off the checkout at origin/main
    let main = git(&root, &["rev-parse", "--short=10", "origin/main"]);
    let (main, at) = (main.trim(), root.display());
    for role in ROLES {
        let path = root.join(".worktrees").join(role);
        let p = path.display();
        let want = format!("make {p}: git -C {at} worktree add --detach {p} origin/main ({main})");
        has(out, &[&want]);
    }
    // nothing written: not a file, not a ref, no tree
    assert_eq!(files(&dir), before);
    assert!(!root.join(".worktrees").exists());
}

#[test]
fn a_ready_world_is_clean() {
    let (dir, root) = world("layout-check-ready");
    ready(&root);
    let r = check(&root, &dir, "");
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    has(
        &r.stdout,
        &["layout-check: step trees (463 step 7) - 5 of 5 preconditions stand"],
    );
    assert!(!r.stdout.contains("NOT  "), "{}", r.stdout);
    assert!(r.stderr.is_empty(), "{}", r.stderr);
}

#[test]
fn a_stranger_at_a_tree_s_path_holds_the_step_and_a_made_tree_is_left() {
    let (dir, root) = world("layout-check-paths");
    ready(&root);
    let made = root.join(".worktrees").join("coordinator");
    let path = made.to_string_lossy();
    git(&root, &["worktree", "add", "-q", "--detach", &path, "HEAD"]);
    std::fs::create_dir_all(root.join(".worktrees").join("b2")).unwrap();
    let r = check(&root, &dir, "trees");
    assert_eq!(r.code, 1, "{}", r.stdout);
    let b2 = root.join(".worktrees").join("b2");
    let stranger = format!(
        "NOT  {} stands and is no worktree of {}",
        b2.display(),
        root.display()
    );
    let left = format!("{} stands already - left as it is", made.display());
    has(&r.stdout, &[&stranger, "move it aside", &left]);
    let target = format!("make {}:", made.display());
    assert!(!r.stdout.contains(&target), "{}", r.stdout);
}

#[test]
fn the_four_places_are_shown_as_they_stand() {
    let (dir, root) = world("layout-check-places");
    let lane = root.join(".git/karo-lane");
    put(&lane, "lane.jsonl", "{\"a\":1}\n{\"b\":2}\n{\"c\":3}\n");
    put(&lane, "repairs.jsonl", "");
    put(&lane, "read-mark", "1234\n");
    put(
        &lane.join("attempts"),
        "lane-1.beside-1.log",
        "red\ngreen\n",
    );
    put(&lane.join("attempts"), "lane-2.beside-1.log", "");
    std::fs::create_dir_all(lane.join("attempts/not-a-file")).unwrap();
    put(&lane, "other.jsonl", "{}\n");
    let sum = karo_base::sha256::hex(b"{\"a\":1}\n{\"b\":2}\n{\"c\":3}\n");
    let mark = karo_base::sha256::hex(b"1234\n");
    let attempt = karo_base::sha256::hex(b"red\ngreen\n");
    let held = dir.join("repo-b1");
    let path = held.to_string_lossy();
    git(&root, &["worktree", "add", "-q", "--detach", &path, "HEAD"]);
    let e = env(&dir);
    std::fs::create_dir_all(e.cache.join("repo-b1")).unwrap();
    let gone = dir.join("repo-b2");
    let entry = |tree: &Path, task: &str| Tree {
        tree: tree.to_path_buf(),
        feature: "9001".to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    };
    let entries = [entry(&held, "T01"), entry(&gone, "T02")];
    builder_pool::write(&root.join(".git"), &entries).unwrap();
    let tip = git(&root, &["rev-parse", "HEAD"]);
    let refs = [
        "refs/karo/done/9001-T01",
        "refs/karo/done/9001-T02",
        "refs/karo/base/9001-T01",
        "refs/heads/develop",
    ];
    for r in refs {
        git(&root, &["update-ref", r, tip.trim()]);
    }
    let r = run(&words(&["layout", "check"]), &root, &e);
    let short = &tip.trim()[..10];
    let (sum, mark, attempt, lane) = (&sum[..16], &mark[..16], &attempt[..16], lane.display());
    // the lane's log: the files of `LANE_FILES` in its order, `attempts/` file by file, a missing one `absent`, a file it does
    // not name left out
    let log = format!(
        "1 the lane's log, {lane}:\n    lane.jsonl 3 rows sha256 {sum}\n    repairs.jsonl 0 rows\n    findings.jsonl absent\n    attempts/ 2 files\n    attempts/lane-1.beside-1.log 2 rows sha256 {attempt}\n    attempts/lane-2.beside-1.log 0 rows\n    read-mark 1 rows sha256 {mark}\n    backup-push.json absent\n"
    );
    let stands = format!("{}: 9001 T01, stands", held.display());
    let gone_said = format!("{}: 9001 T02, GONE from disk", gone.display());
    let warm = format!("{}: present", e.cache.join("repo-b1").display());
    let cold = format!("{}: none", e.cache.join("repo-b2").display());
    let refs = format!("4 the hand-ins in flight: refs/karo base 1, done 2; staging none, develop {short}, main {short}");
    has(&r.stdout, &[&log, &stands, &gone_said, &warm, &cold, &refs]);
    assert!(!r.stdout.contains("other.jsonl"), "{}", r.stdout);
}

#[test]
fn a_step_with_nothing_to_act_on_and_a_bad_word_are_refused() {
    let (dir, root) = world("layout-check-words");
    let park = check(&root, &dir, "park");
    assert_eq!(park.code, 1);
    has(
        &park.stdout,
        &[
            "step park (463 step 12)",
            "names no cutover's clone",
            "nothing: no clone is named to park",
        ],
    );
    let odd = check(&root, &dir, "sideways");
    assert_eq!(odd.code, 2);
    has(&odd.stderr, &["STEP is trees, cutover or park"]);
    let moved = run(&words(&["layout", "move", "sideways"]), &root, &env(&dir));
    assert_eq!(moved.code, 2);
    has(&moved.stderr, &["STEP is trees, cutover or park"]);
    let verb = run(&words(&["layout", "sideways", "trees"]), &root, &env(&dir));
    assert_eq!(verb.code, 2);
    has(
        &verb.stderr,
        &["usage: karo-gate builder-tree layout check"],
    );
}

#[test]
fn a_checkout_with_no_origin_main_is_told_to_fetch() {
    let (dir, root) = world("layout-check-nomain");
    git(&root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    let r = check(&root, &dir, "trees");
    assert_eq!(r.code, 1, "{}", r.stdout);
    let fetch = format!(
        "NOT  origin/main names no commit in {} - git -C {} fetch origin",
        root.display(),
        root.display()
    );
    has(&r.stdout, &[&fetch, "origin/main (no commit)"]);
}

#[test]
fn a_record_line_names_a_tree_only_where_the_role_ends_there() {
    use super::names;
    assert!(names("- `.worktrees/b1`: cold builds 1.1 min", "b1"));
    assert!(names(".worktrees/b1 cold", "b1"));
    assert!(names("see .worktrees/b10 and .worktrees/b1, cold", "b1"));
    for longer in [
        ".worktrees/b10",
        ".worktrees/b1x",
        ".worktrees/b1-old",
        ".worktrees/b1_old",
    ] {
        assert!(!names(&format!("{longer} cold"), "b1"), "{longer}");
    }
    assert!(!names("b1 cold", "b1"));
}

#[test]
fn a_record_line_states_d4_only_with_the_word_cold_its_minutes_and_its_disk() {
    use super::stated;
    assert!(stated(
        "- `.worktrees/b1`: cold builds 1.1 min, cache 16 GB"
    ));
    assert!(stated("`.worktrees/b1` cold: 2 minutes and 3.5GiB"));
    // one of the three missing each time: the disk figure, the minutes, the word cold
    assert!(!stated("- `.worktrees/b1`: cold builds 1.1 min"));
    assert!(!stated("- `.worktrees/b1`: cold, cache 16 GB"));
    assert!(!stated("- `.worktrees/b1`: builds 1.1 min, cache 16 GB"));
}

#[test]
fn a_record_line_with_no_disk_figure_holds_the_step() {
    let (dir, root) = world("layout-check-no-disk");
    ready(&root);
    let lines: String = ROLES
        .iter()
        .map(|r| format!("- `.worktrees/{r}`: cold builds 1.1 min"))
        .fold(String::new(), |all, l| all + &l + "\n");
    commit(
        &root,
        "specs/open/features/463-develop-branch-layout/migration.md",
        &lines,
    );
    git(&root, &["push", "-q", "origin", "main"]);
    let r = check(&root, &dir, "trees");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(
        &r.stdout,
        &[
            "NOT  the migration record on origin/main states no expected cold builds and disk (D4) for 11 of the 11 trees",
            "its cache's disk (`<n> GB`",
        ],
    );
}

#[test]
fn from_a_session_clone_the_mirror_is_the_checkout_and_the_clone_s_registry_is_only_read() {
    let (dir, root) = world("layout-check-clone");
    ready(&root);
    // the old layout: the session clone under the mirror's `.clones/`, its own common dir; the mirror is the main checkout
    let clone = root.join(".clones").join("sess");
    let at = clone.to_string_lossy();
    git(&root, &["clone", "-q", &root.to_string_lossy(), &at]);
    put(&clone.join(".git/karo-lane"), "lane.jsonl", "{\"a\":1}\n");
    let before = files(&dir);
    let r = check(&clone, &dir, "trees");
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    let lane_dir = clone.join(".git/karo-lane");
    let (mirror, lane) = (root.display(), lane_dir.display());
    let main = git(&root, &["rev-parse", "--short=10", "origin/main"]);
    let coordinator = root.join(".worktrees").join("coordinator");
    let c = coordinator.display();
    has(
        &r.stdout,
        &[
            "5 of 5 preconditions stand",
            &format!("ok   origin/main of {mirror} is {}", main.trim()),
            &format!(
                "make {c}: git -C {mirror} worktree add --detach {c} origin/main ({})",
                main.trim()
            ),
            &format!("name the trees in {mirror}/.git/builder-pool.json"),
            &format!("1 the lane's log, {lane}:\n    lane.jsonl 1 rows"),
            "\n    attempts/ absent\n",
            "2 the pool's trees, 0 in 2 registries:",
            &format!("\n    the checkout's, {mirror}/.git/builder-pool.json (0): none\n"),
        ],
    );
    assert!(
        !r.stdout
            .contains(&format!("{}/.worktrees", clone.display())),
        "{}",
        r.stdout
    );
    // read-only: neither registry is written (a coordinator entry in either would switch the tools to the new layout)
    assert_eq!(files(&dir), before);
    assert!(!root.join(".git/builder-pool.json").exists());
    assert!(!clone.join(".git/builder-pool.json").exists());
}

#[test]
fn a_path_that_cannot_be_resolved_is_kept_as_given() {
    let gone = Path::new("/nonexistent-463-layout/.worktrees/b1");
    assert_eq!(super::canonical(gone), gone.to_path_buf());
}

#[test]
fn from_a_session_clone_places_2_and_3_list_the_checkout_s_registry_and_caches_beside_the_clone_s()
{
    // once made, the new trees are in the checkout's registry, not the clone's: both are listed, each with its caches
    let (dir, root) = world("layout-check-two-registries");
    ready(&root);
    let clone = root.join(".clones").join("sess");
    git(
        &root,
        &[
            "clone",
            "-q",
            &root.to_string_lossy(),
            &clone.to_string_lossy(),
        ],
    );
    let e = env(&dir);
    let entry = |tree: PathBuf, task: &str| Tree {
        tree,
        feature: "9001".to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    };
    let old = dir.join("repo-b1");
    std::fs::create_dir_all(&old).unwrap();
    builder_pool::write(&clone.join(".git"), &[entry(old.clone(), "T01")]).unwrap();
    let (b1, land) = (root.join(".worktrees/b1"), root.join(".worktrees/land"));
    std::fs::create_dir_all(&b1).unwrap();
    builder_pool::write(
        &root.join(".git"),
        &[entry(b1.clone(), "T02"), entry(land.clone(), "T03")],
    )
    .unwrap();
    std::fs::create_dir_all(e.cache.join("b1")).unwrap();
    let r = run(&words(&["layout", "check", "trees"]), &clone, &e);
    let (c, k) = (
        clone.join(".git/builder-pool.json"),
        root.join(".git/builder-pool.json"),
    );
    let trees = format!(
        "2 the pool's trees, 3 in 2 registries:\n    the clone's, {} (1): {}: 9001 T01, stands\n    the checkout's, {} (2): {}: 9001 T02, stands; {}: 9001 T03, GONE from disk\n",
        c.display(),
        old.display(),
        k.display(),
        b1.display(),
        land.display()
    );
    let caches = format!(
        "3 the build caches:\n    the clone's trees': {}: none\n    the checkout's trees': {}: present; {}: none\n",
        e.cache.join("repo-b1").display(),
        e.cache.join("b1").display(),
        e.cache.join("land").display()
    );
    has(&r.stdout, &[&trees, &caches]);
}

// The feature's record and ticks are read where the feature stands on `origin/main`, a closed feature's folder too.
#[test]
fn the_feature_moved_to_the_new_layout_is_read_there() {
    let (dir, root) = world("layout-check-moved");
    let home = "specs/closed/features/463-develop-branch-layout";
    put(
        &root,
        &format!("{home}/tasks-done.md"),
        "- [x] T013 (waits: T002 lands) Step 2, unit H3\n",
    );
    let lines = ROLES.iter().fold(String::new(), |mut out, r| {
        let _ = writeln!(out, "- `.worktrees/{r}`: cold builds 1.1 min, cache 16 GB");
        out
    });
    commit(&root, &format!("{home}/migration.md"), &lines);
    git(&root, &["push", "-q", "origin", "main"]);
    let r = check(&root, &dir, "trees");
    assert!(!r.stdout.contains("NOT  463 T013"), "{}", r.stdout);
    assert!(
        !r.stdout.contains("NOT  the migration record"),
        "{}",
        r.stdout
    );
}
