//! The reviewer's snapshot on scratch clones: every check's prompt, each side copied or lacking, the stale renders, every refusal and
//! raise (feature 449 T132). The same outputs as `scripts/reviews/review_snapshot.py` are the differential's (`scratchpad/t132/`);
//! these pin the branches.

use std::path::{Path, PathBuf};

use super::super::owed::Unit;
use super::super::tests::{dir, map, put, repo, sheet};
use super::{cli, copy2, flag_like, map_dir, parse, snapshot, stale_renders, Sides};

/// A snapshot taken in the clone itself, as before the review tree (451 T164).
fn here(root: &Path) -> Sides<'_> {
    Sides {
        root,
        state: root,
        commit: "",
    }
}

fn unit(check: &str, subject: &str, on: &str) -> Unit {
    Unit {
        check: check.to_owned(),
        subject: subject.to_owned(),
        on: on.to_owned(),
        occasion: "an occasion".to_owned(),
    }
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn an_owed_map_is_snapshot_from_the_clone_and_the_mirror() {
    let main = dir("snapshot-main");
    let clone = main.join(".clones/c");
    std::fs::create_dir_all(&clone).unwrap();
    let held = repo("snapshot-clone");
    // the clone is a repository under main's `.clones/`, so main is read as its mirror
    std::fs::rename(&*held, &clone).unwrap();
    std::fs::create_dir_all(&*held).unwrap();
    map(&clone, "pool", "m", &["house"]);
    put(&clone, "pool/hamlets/m/m.png", "png");
    map(&main, "pool", "m", &["house"]);
    put(&main, "pool/hamlets/m/m.html", "html");
    let r = clone.to_string_lossy().into_owned();
    // a map the generation cache does not serve (the clone has no cache) named first, its folder for `make map MAP=`
    let stale = cli(&words(&[
        "--root",
        &r,
        "--stale-renders",
        "settlement-review--m",
    ]));
    assert_eq!((stale.code, stale.stdout.as_str()), (0, "pool/hamlets/m\n"));
    let got = cli(&words(&[
        "--ro",
        &r,
        "--key=k1",
        "settlement-review--m",
        "settlement-review--m",
    ]));
    assert_eq!(got.code, 0, "{}", got.stderr);
    let snap = clone.join(".git/review-snapshot/settlement-review--m");
    let line = format!(
        "snapshot settlement-review--m (on m): clone {}/clone (missing in the clone: .svg .html .notes.md - regenerate it with make map) | main {}/main | prompt {}/dispatch.md\n",
        snap.display(),
        snap.display(),
        snap.display()
    );
    assert_eq!(got.stdout, format!("{line}{line}"));
    assert_eq!(
        std::fs::read_to_string(snap.join("clone/m.png")).unwrap(),
        "png"
    );
    assert_eq!(
        std::fs::read_to_string(snap.join("main/m.html")).unwrap(),
        "html"
    );
    let prompt = std::fs::read_to_string(snap.join("dispatch.md")).unwrap();
    assert!(prompt.starts_with("UNIT: settlement-review--m\nsettlement-review - the WHOLE-MAP review of m: a map new to the pool."));
    assert!(prompt.contains("Engine key: k1."));
    assert!(prompt.contains("/clone  (missing in the clone: .svg .html .notes.md - regenerate it with make map)\n  before (main):     "));
    // a named mirror with no such map, and no key
    let other = dir("snapshot-other");
    let got = cli(&words(&[
        "--root",
        &r,
        "--mirror",
        &other.to_string_lossy(),
        "--",
        "settlement-review--m",
    ]));
    assert!(got
        .stdout
        .contains("| main unavailable (no mirror, or main has no such map) |"));
    assert!(std::fs::read_to_string(snap.join("dispatch.md"))
        .unwrap()
        .contains("Engine key: not computed."));
    assert!(!snap.join("main").exists());
    // a slug not owed is refused by name, the snapshot untouched
    let refused = cli(&words(&["--root", &r, "settlement-review--m", "nope", "x"]));
    assert_eq!(
        (refused.code, refused.stderr.as_str()),
        (2, "_review_snapshot: not owed by this delta: nope x\n")
    );
}

#[test]
fn each_check_is_asked_its_own_question() {
    let root = dir("snapshot-checks");
    sheet(&root, "pool", "s", &["bench"]);
    put(&root, "pool/compounds/s/s.png", "png");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let units = [
        unit("building-review", "s", "s"),
        unit("glyph-check", "it's", "s"),
        unit("size-audit", "bench", "s"),
        unit("fix-check", "s", "s"),
        unit("glyph-check", "well", ""),
    ];
    let refs: Vec<&Unit> = units.iter().collect();
    let lines = snapshot(&here(&root), None, &refs, "").unwrap();
    // a sheet lacks no manifest; the render it has is copied
    assert!(
        lines[0].contains("(missing in the clone: .html .notes.md - regenerate it with make map)")
    );
    assert!(lines[4].starts_with(
        "snapshot glyph-check--well (on ?): clone not in the clone's pool | main unavailable"
    ));
    let prompt = |slug: &str| {
        std::fs::read_to_string(
            root.join(".git/review-snapshot")
                .join(slug)
                .join("dispatch.md"),
        )
        .unwrap()
    };
    assert!(prompt("building-review--s")
        .contains("give that one severity `outside`, its `what` ending `effect: sheet - <that outcome>` (`effect: tool - ...` for a command or check that answers wrongly), list the rest in your reply, and judge the verdict on the change alone.\n"));
    assert!(prompt("glyph-check--it-s--s")
        .contains("the glyph check of the element \"it's\", on s: an occasion."));
    assert!(prompt("size-audit--bench").contains("the size audit of 'bench' on s"));
    assert!(prompt("fix-check--s").contains("the fix check on s: an occasion. Answer"));
    let well = prompt("glyph-check--well");
    assert!(well.contains("on no map draws it"));
    assert!(well.contains("after (the clone): not in the clone's pool\n"));
    // a check with no prompt raises after its copies, as the Python's KeyError did
    let odd = unit("odd-check", "s", "s");
    let raised = snapshot(&here(&root), None, &[&odd], "").unwrap_err();
    assert_eq!(raised, "KeyError: 'odd-check'");
    assert!(root
        .join(".git/review-snapshot/odd-check--s/clone/s.svg")
        .is_file());
    // a snapshot that cannot be cleared or written raises: the git directory the `.git` file names is a file (451 T275: a linked
    // worktree's own `.git` file is read through to its clone's common directory, so it no longer fails by itself)
    std::fs::remove_dir_all(root.join(".git")).unwrap();
    std::fs::write(root.join("blocker"), "").unwrap();
    std::fs::write(root.join(".git"), "gitdir: blocker\n").unwrap();
    assert!(snapshot(&here(&root), None, &refs, "")
        .unwrap_err()
        .starts_with("OSError"));
}

/// The stale renders (feature 449 T221): each live map the generation cache does not serve, by its folder and once however often it is
/// asked; a map no engine draws only where its sheet has no picture; a unit on no map, or a map no folder bears, nothing.
#[test]
fn the_stale_renders_are_the_live_maps_the_cache_does_not_serve() {
    let root = dir("snapshot-stale");
    map(&root, "pool", "a", &[]);
    sheet(&root, "legacy-hand-authored-pool", "s", &[]);
    sheet(&root, "legacy-hand-authored-pool", "w", &[]);
    put(&root, "legacy-hand-authored-pool/compounds/w/w.png", "png");
    sheet(&root, "pool", "t", &[]);
    let (a, s, t, w, none) = (
        unit("x", "a", "a"),
        unit("x", "s", "s"),
        unit("x", "t", "t"),
        unit("x", "w", "w"),
        unit("x", "n", ""),
    );
    let gone = unit("x", "g", "g");
    assert_eq!(
        stale_renders(&root, &[&a, &s, &t, &w, &none, &gone, &a]),
        [
            "pool/hamlets/a",
            "sheet:legacy-hand-authored-pool/compounds/s/s.svg",
            "pool/compounds/t"
        ]
    );
    assert!(stale_renders(&root, &[&w, &none]).is_empty());
    assert!(copy2(&root.join("none"), &root.join("x"))
        .unwrap_err()
        .starts_with("OSError"));
    // `*` matches a dot folder, and the first in sorted order wins
    put(&root, "pool/.h/a/x", "");
    let pool = l7r_gate_pool::walk(&root);
    assert_eq!(map_dir(&pool, "a"), Some(root.join("pool/.h/a")));
    assert_eq!(map_dir(&pool, "zz"), None::<PathBuf>);
}

#[test]
fn the_command_line_is_read_as_argparse_reads_it() {
    let ok = parse(&words(&[
        "--root",
        "r",
        "--mirror=m",
        "--k",
        "-5",
        "--stale",
        "a",
        "b",
    ]))
    .unwrap();
    assert_eq!(
        (
            ok.root.as_deref(),
            ok.mirror.as_deref(),
            ok.key.as_str(),
            ok.stale,
            ok.units
        ),
        (Some("r"), Some("m"), "-5", true, words(&["a", "b"]))
    );
    for (w, why) in [
        (&["a"][..], "the following arguments are required: --root"),
        (
            &["--root", "r"],
            "the following arguments are required: units",
        ),
        (&[], "the following arguments are required: --root, units"),
        (&["--root"], "argument --root: expected one argument"),
        (
            &["--root", "--key"],
            "argument --root: expected one argument",
        ),
        (
            &["--root", "r", "a", "--key", "k", "b"],
            "unrecognized arguments: b",
        ),
        (&["--root", "r", "-x", "a"], "unrecognized arguments: -x"),
        (
            &["--root", "r", "--stale-renders=1", "a"],
            "argument --stale-renders: ignored explicit argument",
        ),
        (
            &["--", "--root", "r"],
            "the following arguments are required: --root",
        ),
    ] {
        assert_eq!(parse(&words(w)).err().as_deref(), Some(why), "{w:?}");
    }
    assert!(parse(&words(&["--root", "r", "--", "-a"])).is_ok());
    assert!(parse(&words(&["--root", "r", "-1.5", "- a"])).is_ok());
    assert!(
        !flag_like("--root x")
            && flag_like("--root")
            && !flag_like("-x y")
            && !flag_like("-.5")
            && flag_like("-5.")
            && flag_like("-1e5")
    );
    let help = cli(&words(&["-h"]));
    assert_eq!((help.code, help.stderr.as_str()), (0, ""));
    assert_eq!(cli(&words(&["--help=x"])).code, 2);
    let bad = cli(&words(&["--root", "r"]));
    assert_eq!((bad.code, bad.stdout.as_str()), (2, ""));
    assert!(bad.stderr.starts_with("l7r-gate reviews snapshot: "));
}

#[test]
fn a_raise_is_a_trace_and_exit_one() {
    let held = repo("snapshot-raise");
    let root: &Path = &held;
    map(root, "pool", "m", &[]);
    std::fs::create_dir_all(root.join(".git/review-snapshot/settlement-review--m")).unwrap();
    std::fs::write(root.join(".git/review-snapshot/settlement-review--m/x"), "").unwrap();
    let r = root.to_string_lossy().into_owned();
    // the clone's `.git` read-only: the old snapshot cannot be cleared
    let snaps = root.join(".git/review-snapshot");
    std::fs::set_permissions(&snaps, std::os::unix::fs::PermissionsExt::from_mode(0o555)).unwrap();
    let got = cli(&words(&["--root", &r, "settlement-review--m"]));
    std::fs::set_permissions(&snaps, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    assert_eq!((got.code, got.stdout.as_str()), (1, ""));
    assert!(got
        .stderr
        .starts_with("Traceback (most recent call last):\n  l7r-gate reviews snapshot\nOSError"));
    // the map the cache does not serve (the clone has none), by its folder
    let stale = cli(&words(&[
        "--root",
        &r,
        "--stale-renders",
        "settlement-review--m",
    ]));
    assert_eq!(stale.stdout, "pool/hamlets/m\n");
}

/// THE REVIEW TREE'S SNAPSHOT (451 T164): read from the review tree, written into the clone's `.git`, each unit with its `tree.json`, and
/// a prompt sending every `make` target but the clone's two to the review tree.
#[test]
fn a_review_trees_snapshot_is_kept_in_the_clone_with_its_tree() {
    let tree = repo("snapshot-tree");
    let clone = repo("snapshot-state");
    sheet(&tree, "pool", "c", &["gate"]);
    let (t, c) = (
        tree.to_string_lossy().into_owned(),
        clone.to_string_lossy().into_owned(),
    );
    // a prefix two options share names neither
    assert_eq!(
        cli(&words(&["--root", &t, "--sta", &c, "building-review--c"])).code,
        2
    );
    let got = cli(&words(&[
        "--root",
        &t,
        "--state",
        &c,
        "--commit",
        "abc123def4567",
        "--key",
        "K9",
        "--mirror",
        "",
        "building-review--c",
    ]));
    assert_eq!(got.code, 0, "{}", got.stderr);
    let snap = clone.join(".git/review-snapshot/building-review--c");
    assert!(snap.join("clone/c.svg").is_file());
    assert!(!tree.join(".git/review-snapshot").exists());
    let rec: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(snap.join("tree.json")).unwrap()).unwrap();
    assert_eq!(
        rec,
        serde_json::json!({"commit": "abc123def4567", "key": "K9", "tree": t, "on": "c"})
    );
    let prompt = std::fs::read_to_string(snap.join("dispatch.md")).unwrap();
    for want in [
        "make review-paired-gate UNIT=building-review--c",
        &format!("Review tree: {t}, a worktree at abc123def4"),
        &format!("make -C {t} pack-audit"),
    ] {
        assert!(prompt.contains(want), "{want} not in {prompt}");
    }
}

/// 463 T061: in the develop branch layout the tree is `<checkout>/.worktrees/<role>` (no `.clones/` above it), so main's mirror is the
/// resolver's main checkout and the snapshot is kept in the common directory the checkout holds.
#[test]
fn in_the_develop_branch_layout_the_mirror_is_the_main_checkout() {
    let checkout = repo("snapshot-layout");
    let coordinator = checkout.join(".worktrees").join("coordinator");
    let added = std::process::Command::new("git")
        .current_dir(&*checkout)
        .args(["worktree", "add", "-q", "--detach"])
        .arg(&coordinator)
        .status()
        .unwrap();
    assert!(added.success());
    let entry = l7r_shared::builder_pool::Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![l7r_shared::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_shared::builder_pool::write(&checkout.join(".git"), &[entry]).unwrap();
    map(&coordinator, "pool", "m", &["house"]);
    map(&checkout, "pool", "m", &["house"]);
    put(&checkout, "pool/hamlets/m/m.html", "html");
    let r = coordinator.to_string_lossy().into_owned();
    let got = cli(&words(&["--root", &r, "settlement-review--m"]));
    assert_eq!(got.code, 0, "{}", got.stderr);
    let snap = checkout.join(".git/review-snapshot/settlement-review--m");
    assert_eq!(
        std::fs::read_to_string(snap.join("main/m.html")).unwrap(),
        "html"
    );
    assert!(!got.stdout.contains("main unavailable"), "{}", got.stdout);
    // the main checkout itself has no other side: no mirror, as before
    let m = checkout.to_string_lossy().into_owned();
    let got = cli(&words(&["--root", &m, "settlement-review--m"]));
    assert!(got.stdout.contains("| main unavailable"), "{}", got.stdout);
}

/// A state no repository holds has no git directory to keep a snapshot in: it raises, and no `.git` is made (463 T061).
#[test]
fn a_state_in_no_repository_raises_and_makes_no_git_directory() {
    let root = dir("snapshot-norepo");
    sheet(&root, "pool", "s", &["bench"]);
    let u = unit("building-review", "s", "s");
    let raised = snapshot(&here(&root), None, &[&u], "").unwrap_err();
    assert!(raised.starts_with("OSError"), "{raised}");
    assert!(!root.join(".git").exists());
}
