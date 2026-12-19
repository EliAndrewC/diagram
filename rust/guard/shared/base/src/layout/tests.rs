// GUARD_EDIT_OK: feature 463 T002 - adding an operation, the layout resolver's tests in both shapes
use super::*;
use crate::builder_pool::{Tree, COORDINATOR};
use crate::tempdir::TempDir;

// A worktree at `tree` of the repository whose common directory is `common`: its `.git` file names `common/worktrees/<id>` (in
// `gitdir` form, as git writes it), whose `commondir` is `../..`.
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

// The coordinator's entry written to the registry of `common`, the switch to the new layout (D3, step 8).
fn name_coordinator(common: &Path, tree: &Path) {
    let entry = Tree {
        tree: tree.to_path_buf(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    crate::builder_pool::write(common, &[entry]).unwrap();
}

#[test]
fn today_s_clone_answers_as_the_derivations_do_today() {
    let dir = TempDir::new("layout-clone");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let mirror = root.join("diagram");
    std::fs::create_dir_all(mirror.join(".git")).unwrap();
    let clone = mirror.join(".clones/diagram-backlog");
    let common = clone.join(".git");
    std::fs::create_dir_all(common.join("refs")).unwrap();
    let b1 = mirror.join(".clones/diagram-backlog-b1");
    worktree(&common, &b1, "diagram-backlog-b1");
    std::fs::create_dir_all(b1.join("rust/guard")).unwrap();

    // from the clone itself, from a tree beside it, from a file deep in one: the same answers
    for at in [
        clone.clone(),
        b1.clone(),
        b1.join("rust/guard"),
        b1.join("rust/guard/none.rs"),
    ] {
        let l = Layout::of(&at).unwrap();
        assert_eq!(l.shape(), Shape::Clone, "{}", at.display());
        assert_eq!(l.common(), common.as_path());
        assert_eq!(l.main_checkout(), mirror, "the mirror, cut at /.clones/");
        // no registry entry: the common directory's parent
        assert_eq!(l.coordinator(), clone);
        assert_eq!(l.switch_home(), clone, "tiers::clone_of's answer today");
        assert_eq!(l.carry_tree(), clone);
        assert_eq!(
            l.role_tree("land"),
            mirror.join(".clones/diagram-backlog-land")
        );
        assert_eq!(l.role_tree("b2"), mirror.join(".clones/diagram-backlog-b2"));
        assert_eq!(
            l.role_tree("check"),
            mirror.join(".clones/diagram-backlog-check")
        );
    }
    // a registry of builders and the lane's tree, but no coordinator: still today's shape
    let lane = Tree {
        tree: mirror.join(".clones/diagram-backlog-land"),
        feature: String::new(),
        tasks: vec![crate::builder_pool::LANE.to_owned()],
        since: String::new(),
    };
    crate::builder_pool::write(&common, &[lane]).unwrap();
    assert_eq!(Layout::from_common(&common).shape(), Shape::Clone);

    // the mirror itself, today: its own `.git`, no `.clones/` above it, so the main checkout is its parent's answer
    let m = Layout::of(&mirror).unwrap();
    assert_eq!(
        (m.shape(), m.main_checkout(), m.coordinator()),
        (Shape::Clone, mirror.clone(), mirror.clone())
    );
}

#[test]
fn the_new_layout_answers_from_the_checkout_once_the_registry_names_the_coordinator() {
    let dir = TempDir::new("layout-new");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let checkout = root.join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&common, &coord, "coordinator");
    let b1 = checkout.join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    // before step 8 writes the entry, the checkout reads as today's shape: the coordinator is the common directory's parent
    let before = Layout::of(&b1).unwrap();
    assert_eq!(
        (before.shape(), before.coordinator()),
        (Shape::Clone, checkout.clone())
    );
    assert_eq!(before.role_tree("land"), root.join("diagram-land"));

    name_coordinator(&common, &coord);
    for at in [checkout.clone(), coord.clone(), b1.clone()] {
        let l = Layout::of(&at).unwrap();
        assert_eq!(l.shape(), Shape::Layout, "{}", at.display());
        assert_eq!(l.common(), common.as_path());
        assert_eq!(l.main_checkout(), checkout);
        assert_eq!(l.coordinator(), coord);
        // the switch record's home is the coordinator's tree, not the common directory's parent
        assert_eq!(l.switch_home(), coord);
        assert_eq!(l.carry_tree(), coord);
        assert_eq!(l.role_tree("land"), checkout.join(".worktrees/land"));
        assert_eq!(l.role_tree("b2"), checkout.join(".worktrees/b2"));
    }
}

// Feature 463 T122: step 7's `make layout-move STEP=trees` (T116) writes the new trees into the main checkout's registry FREE, the
// coordinator's among them, and the cutover (T118) writes the reserved holders; the resolver must stay on today's shape until then,
// so `render-sync` and the mirror's sync in `/diagram` resolve today's clone. Only the [`COORDINATOR`] holder switches it.
#[test]
fn the_new_trees_written_free_leave_today_s_shape_until_the_cutover_holds_the_coordinator_s() {
    let dir = TempDir::new("layout-free");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let checkout = root.join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let roles = [
        "coordinator",
        "b1",
        "b2",
        "check",
        "land",
        "review",
        "pages",
    ];
    let free: Vec<Tree> = roles
        .iter()
        .map(|role| {
            let tree = checkout.join(".worktrees").join(role);
            worktree(&common, &tree, role);
            Tree {
                tree,
                feature: String::new(),
                tasks: Vec::new(),
                since: String::new(),
            }
        })
        .collect();
    crate::builder_pool::write(&common, &free).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    for at in [checkout.clone(), coord.clone()] {
        let l = Layout::of(&at).unwrap();
        let got = (
            l.shape(),
            l.coordinator(),
            l.switch_home(),
            l.role_tree("land"),
        );
        let want = (
            Shape::Clone,
            checkout.clone(),
            checkout.clone(),
            root.join("diagram-land"),
        );
        assert_eq!(got, want, "{at:?}");
    }

    // the cutover holds the coordinator's entry: the switch
    let mut held = free;
    held[0].tasks = vec![COORDINATOR.to_owned()];
    crate::builder_pool::write(&common, &held).unwrap();
    let l = Layout::from_common(&common);
    assert_eq!((l.shape(), l.coordinator()), (Shape::Layout, coord));
}

#[test]
fn the_common_directory_is_read_from_the_files_alone() {
    let dir = TempDir::new("layout-common");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    // no `.git` above: no answer (a path under the temp root, which stands in no repository)
    let bare = root.join("nothing/here");
    std::fs::create_dir_all(&bare).unwrap();
    assert_eq!(common_dir(&bare), None);
    assert_eq!(Layout::of(&bare), None);
    // a `.git` file naming no gitdir: no answer
    let odd = root.join("odd");
    std::fs::create_dir_all(&odd).unwrap();
    std::fs::write(odd.join(".git"), "not a pointer\n").unwrap();
    assert_eq!(common_dir(&odd), None);
    // a relative `gitdir:` with no `commondir` (a submodule's): the git directory it names is the answer
    let sub = root.join("super/sub");
    std::fs::create_dir_all(root.join("super/.git/modules/sub")).unwrap();
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join(".git"), "gitdir: ../.git/modules/sub\n").unwrap();
    assert_eq!(common_dir(&sub), Some(root.join("super/.git/modules/sub")));
    // a `gitdir:` naming a directory that is gone: the path as written, uncanonical
    let gone = root.join("gone");
    std::fs::create_dir_all(&gone).unwrap();
    std::fs::write(gone.join(".git"), "gitdir: /no/such/gitdir\n").unwrap();
    assert_eq!(common_dir(&gone), Some(PathBuf::from("/no/such/gitdir")));
    // a `commondir` naming nothing: joined onto the gitdir's real form, so `<tree>/../g/nowhere` reads `<root>/g/nowhere` (475 T01)
    let wt = root.join("wt");
    std::fs::create_dir_all(root.join("g")).unwrap();
    std::fs::create_dir_all(&wt).unwrap();
    std::fs::write(root.join("g/commondir"), "nowhere\n").unwrap();
    std::fs::write(wt.join(".git"), "gitdir: ../g\n").unwrap();
    assert_eq!(common_dir(&wt), Some(root.join("g/nowhere")));
    // a common directory with no parent: its own path is its owner (the root, as `tiers::clone_of` answers)
    let top = Layout::from_common(Path::new("/"));
    assert_eq!(
        (top.coordinator(), top.main_checkout()),
        (PathBuf::from("/"), PathBuf::from("/"))
    );
    assert_eq!(top.role_tree("land"), PathBuf::from("/-land"));
}

// Feature 463 T82: a tree's OWN git directory - `.git` itself where it is a directory or stands nowhere (never an ancestor's), the
// directory a `.git` file names, absolute or relative to the tree; for the new layout's coordinator, its `worktrees/coordinator`.
#[test]
fn a_tree_s_own_git_directory_is_never_the_common_one() {
    let dir = TempDir::new("layout-own");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let checkout = root.join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(common.join("refs")).unwrap();
    assert_eq!(own_git_dir(&checkout), common);
    let tree = checkout.join(".worktrees/coordinator");
    worktree(&common, &tree, "coordinator");
    name_coordinator(&common, &tree);
    let l = Layout::of(&tree).unwrap();
    assert_eq!(l.shape(), Shape::Layout);
    assert_eq!(
        own_git_dir(&l.coordinator()),
        common.join("worktrees/coordinator")
    );
    assert_ne!(own_git_dir(&tree), l.common());
    std::fs::write(
        tree.join(".git"),
        "gitdir: ../../.git/worktrees/coordinator\n",
    )
    .unwrap();
    assert_eq!(
        own_git_dir(&tree),
        tree.join("../../.git/worktrees/coordinator")
    );
    // a tree with no git of its own answers inside itself, never with the checkout's above it
    let bare = checkout.join("scratch");
    assert_eq!(own_git_dir(&bare), bare.join(".git"));
    // a .git file naming no gitdir is no pointer
    std::fs::create_dir_all(&bare).unwrap();
    std::fs::write(bare.join(".git"), "not a pointer\n").unwrap();
    assert_eq!(own_git_dir(&bare), bare.join(".git"));
}

// Feature 463 T91: step 9's move-in sends a [`TREE_RECORDS`] record where its reader looks from the coordinator's tree - its OWN git
// directory - and every other entry into the common one; today both are the clone's `.git`.
#[test]
fn a_tree_s_own_records_move_in_where_the_coordinator_s_tree_reads_them() {
    let dir = TempDir::new("layout-records");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    // today: the clone's `.git` is both its own git directory and the common one
    let clone = root.join("mirror/.clones/diagram-backlog");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    let today = Layout::of(&clone).unwrap();
    for name in TREE_RECORDS {
        assert_eq!(today.home_of(name), own_git_dir(&clone), "{name}");
    }
    assert_eq!(today.home_of("l7r-lane"), clone.join(".git"));

    // the new layout: the coordinator's records go to ITS git directory, where its readers look; the rest to the common one
    let checkout = root.join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&common, &coord, "coordinator");
    let b1 = checkout.join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    name_coordinator(&common, &coord);
    let l = Layout::of(&b1).unwrap();
    let builder_s = own_git_dir(&b1);
    for name in TREE_RECORDS {
        let home = l.home_of(name);
        assert_eq!(home, own_git_dir(&coord), "{name}");
        assert_eq!(home, common.join("worktrees/coordinator"));
        assert_ne!(home, builder_s, "{name}");
    }
    for shared in ["l7r-lane", "builder-pool.json", "task-starts.jsonl"] {
        assert_eq!(l.home_of(shared), common, "{shared}");
    }
    // 463 T97: the move-in asks before the registry names the coordinator, and gets the same answers as once it does
    let moving = Layout::moving_in(&common, &coord);
    assert_eq!(moving, Layout::from_common(&common));
    assert_eq!(moving.shape(), Shape::Layout);
    for name in TREE_RECORDS
        .iter()
        .chain(&["l7r-lane", "task-starts.jsonl"])
    {
        assert_eq!(moving.home_of(name), l.home_of(name), "{name}");
    }
}

// THE RESEARCH CLAIMS SHEET'S HOME (463 T92, D1): the main checkout's, shared by every session and tree - `<mirror>/.clones/` today,
// `<checkout>/.worktrees/` once the registry names the coordinator; outside any repository, today's fixed sheet.
#[test]
fn the_claims_sheet_stands_where_the_trees_stand_in_either_shape() {
    let dir = TempDir::new("layout-sheet");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    // today's: a clone and a tree beside it both read the mirror's `.clones/` sheet
    let mirror = root.join("diagram");
    let clone = mirror.join(".clones/diagram-backlog");
    let common = clone.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let b1 = mirror.join(".clones/diagram-backlog-b1");
    worktree(&common, &b1, "diagram-backlog-b1");
    for at in [&clone, &b1] {
        assert_eq!(Layout::of(at).unwrap().trees_dir(), mirror.join(".clones"));
        let (got, want) = (claims_sheet(at), mirror.join(".clones").join(CLAIMS_SHEET));
        assert_eq!(got, want, "{at:?}");
    }
    // the new layout: every tree, and the checkout itself, read the checkout's `.worktrees/` sheet
    let checkout = root.join("new");
    let shared = checkout.join(".git");
    std::fs::create_dir_all(&shared).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&shared, &coord, "coordinator");
    let nb1 = checkout.join(".worktrees/b1");
    worktree(&shared, &nb1, "b1");
    name_coordinator(&shared, &coord);
    for at in [&checkout, &coord, &nb1] {
        let (got, want) = (
            claims_sheet(at),
            checkout.join(".worktrees").join(CLAIMS_SHEET),
        );
        assert_eq!(got, want, "{at:?}");
    }
    // no repository above: today's fixed sheet
    assert_eq!(
        claims_sheet(Path::new("/no/such/tree")),
        PathBuf::from("/diagram/.clones/RESEARCH-CLAIMS.md")
    );
}

// 494 T39: the common directory moved here from the event log with its answers kept - a `.git` file naming no directory, by whatever
// text, keeps `<root>/.git`, and one naming a directory reads its `commondir`.
#[test]
fn a_git_file_that_names_no_directory_keeps_the_root_s_own() {
    let t = TempDir::new("layout-common-git-dir");
    let own = t.path().join(".git");
    assert_eq!(common_git_dir(t.path()), own);
    for text in ["gitdir:\n", "gitdir: \n", "see gitdir: ../x\n", ""] {
        std::fs::write(&own, text).unwrap();
        assert_eq!(common_git_dir(t.path()), own, "{text:?}");
    }
    let git = t.path().join("g/worktrees/w");
    std::fs::create_dir_all(&git).unwrap();
    std::fs::write(git.join("commondir"), "../..\n").unwrap();
    std::fs::write(&own, "gitdir: g/worktrees/w\n").unwrap();
    assert_eq!(
        common_git_dir(t.path()),
        t.path().join("g").canonicalize().unwrap()
    );
}

// A feature's event log: under `L7R_EVENTS_DIR` where it names one, else the clone's common directory; `_unassigned` for no feature.
#[test]
fn a_feature_s_event_log_is_under_the_events_directory_or_the_common_one() {
    let dir = TempDir::new("layout-log-path");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let events = root.join(".git/l7r-events");
    assert_eq!(log_path(&root, "500-f"), events.join("500-f.jsonl"));
    crate::env::set("L7R_EVENTS_DIR", "/e");
    assert_eq!(log_path(&root, "500-f"), Path::new("/e/500-f.jsonl"));
    let empty = |_: &str| Some(String::new());
    let unassigned = log_path_in(&root, "", &empty);
    assert_eq!(unassigned, events.join("_unassigned.jsonl"));
}
