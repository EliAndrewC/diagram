//! THE START BASE AT `develop` (feature 461 T134, plan D18): main taken into `staging` in the handed-out tree, the tree at
//! `develop`'s tip with `origin/main` merged into its own base kept at `refs/l7r/base/<feature>-<tasks>` until its release,
//! `develop` never moved, and the registry recording the start and the base. The land crate's doors are its own tests'
//! (`land/take_main/base/tests.rs`); here they are a stand-in program doing what each door does to the refs.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git};
use l7r_gate_core::write_executable;
use l7r_shared::builder_pool::{self, Started};

use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::{run, Env};

const MAIN: &str = "refs/remotes/origin/main";
const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";
const BASE: &str = "refs/l7r/base/9001-T01";

/// The stand-in for the gate binary's `land` doors: `--take-main` moves `staging` to `origin/main` where it does not hold it
/// already, and exits `take`;
/// `--file-onto-staging <sha>` moves `staging` to that sha (464 T130);
/// `--merge-main <ref>` merges `origin/main` onto that ref in the tree with git's own merge, the base's sha on stdout, 3 on a conflict.
pub(super) fn doors(dir: &Path, take: i32) -> Vec<String> {
    let script = dir.join(format!("land-doors-{take}"));
    write_executable(
        &script,
        &format!(
            "#!/bin/sh\n\
             case \"$2\" in\n\
             --take-main) git merge-base --is-ancestor {MAIN} {STAGING} || git update-ref {STAGING} {MAIN}; echo \"take-main: taken\"; exit {take};;\n\
             --file-onto-staging) git update-ref {STAGING} \"$3\"; echo \"file-staged: filed $3\"; exit 0;;\n\
             --merge-main) git checkout -q -f --detach \"$3\" || exit 2\n\
             if git merge-base --is-ancestor {MAIN} HEAD; then git rev-parse HEAD; echo \"merge-main: held\" >&2; exit 0; fi\n\
             if git merge -q --no-ff --no-edit {MAIN} >/dev/null 2>&1; then git rev-parse HEAD; echo \"merge-main: merged\" >&2; exit 0; fi\n\
             git merge --abort; echo \"merge-main: stops in scripts/both.py\" >&2; exit 3;;\n\
             esac\nexit 2\n"
        ),
    );
    vec![script.to_string_lossy().into_owned(), "land".to_owned()]
}

/// The clone with `develop` one commit past its HEAD and `origin/main` one commit past it the other way: their shas.
fn branches(root: &Path) -> (String, String) {
    git(root, &["update-ref", STAGING, "HEAD"]);
    commit(root, "scripts/ran.py", "ran = 1\n");
    let develop = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", DEVELOP, &develop]);
    git(root, &["reset", "-q", "--hard", "HEAD~1"]);
    commit(root, "scripts/filed.py", "filed = 1\n");
    let main = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", MAIN, &main]);
    (develop, main)
}

pub(super) fn at_develop(dir: &Path, take: i32) -> Env {
    Env {
        develop: true,
        land: doors(dir, take),
        ..env(dir)
    }
}

fn started(root: &Path, tree: &Path) -> Option<Started> {
    builder_pool::started(&common_of(&root), tree)
}

#[test]
fn a_develop_handout_takes_main_into_staging_and_stands_on_its_own_merged_base_until_released() {
    let (dir, root) = layout_world("pool-develop");
    let (develop, main) = branches(&root);
    let e = at_develop(&dir, 0);
    let take = |t: &str| run(&words(&["take", t, "9001"]), &root, &e);
    // cold: a new tree, main taken into staging, its HEAD develop with main merged in, kept at its own ref; develop unmoved
    let cold = take("T01");
    assert_eq!(cold.code, 0, "{}", cold.stderr);
    let tree = PathBuf::from(cold.stdout.trim());
    let base = git(&tree, &["rev-parse", "HEAD"]);
    assert_eq!(
        git(&root, &["rev-list", "--parents", "-n1", &base]),
        format!("{base} {develop} {main}")
    );
    assert_eq!(git(&root, &["rev-parse", BASE]), base);
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), develop);
    assert_eq!(git(&root, &["rev-parse", STAGING]), main);
    assert!(tree.join("scripts/ran.py").exists() && tree.join("scripts/filed.py").exists());
    assert!(
        cold.stderr.contains("take-main: taken")
            && cold.stderr.contains(&format!(
                "the tree's own base {} kept at {BASE} until its release (develop is not moved)",
                &base[..10]
            )),
        "{}",
        cold.stderr
    );
    let want = Started {
        start: "develop".to_owned(),
        base: base.clone(),
    };
    assert_eq!(started(&root, &tree), Some(want.clone()));
    // released: the ref and the record gone
    run(&words(&["release", "T01", "9001"]), &root, &e);
    assert!(crate::git(&root, &["rev-parse", "-q", "--verify", BASE]).0 != Some(0));
    assert_eq!(started(&root, &tree), None);
    // warm: the same tree, said to stand at develop's tip, on the same base again
    let warm = take("T01");
    assert_eq!(warm.stdout, cold.stdout);
    assert!(
        warm.stderr.contains(&format!(
            "held by 9001 T01, at develop's tip ({})",
            &develop[..10]
        )),
        "{}",
        warm.stderr
    );
    // merged afresh at this handout: the same two parents, recorded and kept as this hold's
    let again = git(&tree, &["rev-parse", "HEAD"]);
    assert_eq!(
        git(&root, &["rev-list", "--parents", "-n1", &again]),
        format!("{again} {develop} {main}")
    );
    assert_eq!(git(&root, &["rev-parse", BASE]), again);
    assert_eq!(
        started(&root, &tree),
        Some(Started {
            base: again,
            ..want
        })
    );
    // once develop holds main, the base is develop's tip itself
    run(&words(&["release", "T01", "9001"]), &root, &e);
    git(&root, &["update-ref", DEVELOP, &base]);
    let held = take("T01");
    assert_eq!(held.code, 0, "{}", held.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), base);
    assert_eq!(git(&root, &["rev-parse", BASE]), base);
}

#[test]
fn a_develop_handout_is_refused_released_where_develop_is_missing_or_its_base_will_not_merge() {
    let (dir, root) = layout_world("pool-develop-refused");
    git(&root, &["update-ref", MAIN, "HEAD"]);
    // no develop: refused before any tree is made
    let e = at_develop(&dir, 0);
    let none = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(none.code, 2);
    assert!(
        none.stderr
            .contains("start-base is develop and refs/heads/develop does not exist in"),
        "{}",
        none.stderr
    );
    assert!(pool_of(&root).is_empty());
    // develop and main changing one file both ways: the base stops, the handout refused and the tree freed, nothing kept
    git(&root, &["update-ref", STAGING, "HEAD"]);
    commit(&root, "scripts/both.py", "a = 1\n");
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    commit(&root, "scripts/both.py", "a = 2\n");
    git(&root, &["update-ref", MAIN, "HEAD"]);
    let conflict = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(conflict.code, 2, "{}", conflict.stderr);
    assert!(
        conflict
            .stderr
            .contains("origin/main could not be merged onto develop's tip as the tree's own base")
            && conflict
                .stderr
                .contains("merge-main: stops in scripts/both.py"),
        "{}",
        conflict.stderr
    );
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    assert!(crate::git(&root, &["rev-parse", "-q", "--verify", BASE]).0 != Some(0));
    // 470 T108: the refusal recorded over develop's and main's tips, which the pool-idle Stop reads
    let kept = l7r_shared::base_refused::standing(&common_of(&root)).unwrap();
    assert_eq!(
        (kept.develop, kept.main),
        (
            git(&root, &["rev-parse", DEVELOP]),
            git(&root, &["rev-parse", MAIN])
        )
    );
    assert!(kept.said.contains("merge-main: stops in scripts/both.py"));
    // a take of main that is refused refuses the handout too; one that conflicts (its repair filed) is said and passed
    let refused = run(
        &words(&["take", "T01", "9001"]),
        &root,
        &at_develop(&dir, 2),
    );
    assert!(
        refused.code == 2
            && refused
                .stderr
                .contains("main could not be taken into staging"),
        "{}",
        refused.stderr
    );
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let passed = run(
        &words(&["take", "T01", "9001"]),
        &root,
        &at_develop(&dir, 3),
    );
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    // no binary known: refused naming it
    let unknown = Env {
        land: Vec::new(),
        ..at_develop(&dir, 0)
    };
    run(&words(&["release", "T01", "9001"]), &root, &unknown);
    let blind = run(&words(&["take", "T01", "9001"]), &root, &unknown);
    assert!(
        blind.stderr.contains("the gate binary is not known"),
        "{}",
        blind.stderr
    );
    // a binary named that cannot be started: refused naming it
    let gone = dir.join("no-such-gate");
    let missing = Env {
        land: vec![gone.to_string_lossy().into_owned(), "land".to_owned()],
        ..at_develop(&dir, 0)
    };
    let lost = run(&words(&["take", "T01", "9001"]), &root, &missing);
    let said = format!("{} could not run: ", gone.display());
    assert!(lost.stderr.contains(&said), "{}", lost.stderr);
}

#[test]
fn a_start_on_a_tree_no_entry_holds_is_said_not_recorded() {
    let (dir, root) = layout_world("pool-unrecorded");
    let p = crate::builder_tree::pool(&root).unwrap();
    let said =
        crate::builder_tree::base::record(&p, &env(&dir), &dir.join("nowhere"), "origin", "abc");
    assert!(
        said.starts_with("builder-tree: the start is not recorded: "),
        "{said}"
    );
    assert!(said.contains("is held in no entry of the pool"), "{said}");
}

#[test]
fn an_origin_handout_records_its_start_at_the_clone_s_head() {
    let (dir, root) = layout_world("pool-origin-start");
    let e = env(&dir);
    let took = run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(
        started(&root, &tree),
        Some(Started {
            start: "origin".to_owned(),
            base: head
        })
    );
    assert!(crate::git(&root, &["rev-parse", "-q", "--verify", BASE]).0 != Some(0));
}

/// The pool's log's lines of `event`, parsed.
fn events(root: &Path, event: &str) -> Vec<serde_json::Value> {
    std::fs::read_to_string(common_of(&root).join("builder-pool.log"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["event"] == event)
        .collect()
}

#[test]
fn a_handout_refused_on_main_not_merging_is_logged_and_the_first_handout_past_it_logs_its_end() {
    // 468 T221: each refusal one `base-refused` line (the files, both tips), the first handout that merges past it one `base-cleared`
    let (dir, root) = layout_world("pool-develop-episode");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    commit(&root, "scripts/both.py", "a = 1\n");
    let develop = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", DEVELOP, &develop]);
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    commit(&root, "scripts/both.py", "a = 2\n");
    let main = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", MAIN, &main]);
    let e = at_develop(&dir, 0);
    // a success with no refusal before it logs nothing
    assert!(events(&root, "base-cleared").is_empty());
    for _ in 0..2 {
        let r = run(&words(&["take", "T01", "9001"]), &root, &e);
        assert_eq!(r.code, 2, "{}", r.stderr);
    }
    let refused = events(&root, "base-refused");
    assert_eq!(refused.len(), 2);
    assert_eq!(
        (
            &refused[0]["develop"],
            &refused[0]["main"],
            &refused[0]["stops"],
            &refused[0]["detail"]
        ),
        (
            &develop.clone().into(),
            &main.clone().into(),
            &"scripts/both.py".into(),
            &"9001 T01".into()
        )
    );
    // develop comes to hold main: the next handout merges, and its end is logged once
    git(&root, &["update-ref", DEVELOP, &main]);
    let passed = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    run(&words(&["release", "T01", "9001"]), &root, &e);
    let again = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    let cleared = events(&root, "base-cleared");
    assert_eq!(cleared.len(), 1);
    assert_eq!(
        (&cleared[0]["develop"], &cleared[0]["main"]),
        (&main.clone().into(), &main.into())
    );
}

#[test]
fn a_refusals_stops_are_the_files_the_door_names() {
    use crate::builder_tree::base::episode::stops;
    assert_eq!(
        stops("merge-main: origin/main NOT merged onto refs/heads/develop - the merge stops in Makefile (a file the carry has no rule for), dev/a.md - aborted, the tree back at refs/heads/develop\n"),
        "Makefile (a file the carry has no rule for), dev/a.md"
    );
    assert_eq!(stops("merge-main: refused - no clean tree\n"), "");
}
