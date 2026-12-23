use super::cli;
use l7r_base::builder_pool::{Tree, COORDINATOR};
use l7r_base::tempdir::TempDir;
use std::path::{Path, PathBuf};

// A worktree at `tree` of the repository whose common directory is `common`, as git writes one (`gitdir:` naming
// `common/worktrees/<id>`, whose `commondir` is `../..`).
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

// `layout <words>` asked at `here`: (stdout, stderr, code).
fn ask(words: &[&str], here: &Path) -> (String, String, i32) {
    let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let r = cli(&args, here);
    (r.stdout, r.stderr, r.code)
}

// The answer to `layout <words>` at `here`: one path and a newline, exit 0, nothing on stderr.
fn path(words: &[&str], here: &Path) -> PathBuf {
    let (out, err, code) = ask(words, here);
    let at = here.display().to_string();
    assert_eq!((code, err.as_str()), (0, ""), "{words:?} at {at}");
    let line = out.strip_suffix('\n').unwrap_or_default();
    let lines = out.matches('\n').count();
    assert_eq!(lines, 1, "{words:?}: one line and a newline, got {out:?}");
    PathBuf::from(line)
}

fn word(words: &[&str], here: &Path) -> String {
    path(words, here).display().to_string()
}

// The clone shape: the clone `<mirror>/.clones/diagram-backlog` holds the common directory, and a builder's tree stands beside it.
#[test]
fn every_name_in_today_s_clone_shape() {
    let dir = TempDir::new("gate-layout-clone");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let mirror = root.join("diagram");
    std::fs::create_dir_all(mirror.join(".git")).unwrap();
    let clone = mirror.join(".clones/diagram-backlog");
    let common = clone.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let b1 = mirror.join(".clones/diagram-backlog-b1");
    worktree(&common, &b1, "diagram-backlog-b1");
    std::fs::create_dir_all(b1.join("rust/gate")).unwrap();
    for at in [clone.clone(), b1.clone(), b1.join("rust/gate")] {
        assert_eq!(path(&["common"], &at), common);
        assert_eq!(path(&["main-checkout"], &at), mirror);
        // the registry names no coordinator: the common directory's parent, the clone
        assert_eq!(path(&["coordinator"], &at), clone);
        assert_eq!(path(&["switch-home"], &at), clone);
        assert_eq!(path(&["carry-tree"], &at), clone);
        for role in ["land", "check", "b2", "pages"] {
            assert_eq!(
                path(&["role-tree", role], &at),
                mirror.join(format!(".clones/diagram-backlog-{role}"))
            );
        }
        assert_eq!(word(&["shape"], &at), "clone");
    }
}

// The layout shape: `/diagram/.git` is the common directory and every tree is under `.worktrees/`; the registry's coordinator entry
// decides between the shapes.
#[test]
fn every_name_in_the_new_layout_with_the_coordinator_entry_absent_then_present() {
    let dir = TempDir::new("gate-layout-new");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let checkout = root.join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&common, &coord, "coordinator");
    let b1 = checkout.join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    // the entry absent: the clone shape's answers, the checkout its own coordinator
    assert_eq!(word(&["shape"], &b1), "clone");
    assert_eq!(path(&["coordinator"], &b1), checkout);
    assert_eq!(path(&["role-tree", "land"], &b1), root.join("diagram-land"));
    // the entry present: the layout shape's
    let entry = Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&common, &[entry]).unwrap();
    for at in [checkout.clone(), coord.clone(), b1.clone()] {
        assert_eq!(path(&["common"], &at), common);
        assert_eq!(path(&["main-checkout"], &at), checkout);
        assert_eq!(path(&["coordinator"], &at), coord);
        assert_eq!(path(&["switch-home"], &at), coord);
        assert_eq!(path(&["carry-tree"], &at), coord);
        for role in ["land", "check", "b2", "pages"] {
            assert_eq!(
                path(&["role-tree", role], &at),
                checkout.join(".worktrees").join(role)
            );
        }
        assert_eq!(word(&["shape"], &at), "layout");
    }
}

// A name it does not know, a missing or extra word, or a role that is no single path part: exit 2 with the usage; a path in no
// tree: exit 1 with nothing on its output.
#[test]
fn it_refuses_what_it_does_not_know_and_answers_nothing_outside_a_tree() {
    let dir = TempDir::new("gate-layout-refusals");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    std::fs::create_dir_all(root.join("repo/.git")).unwrap();
    let repo = root.join("repo");
    for words in [
        &[][..],
        &["pool-root"][..],
        &["common", "extra"][..],
        &["role-tree"][..],
        &["role-tree", ""][..],
        &["role-tree", "a/b"][..],
        &["role-tree", ".."][..],
        &["role-tree", "land", "extra"][..],
    ] {
        let (out, err, code) = ask(words, &repo);
        assert_eq!((code, out.as_str()), (2, ""), "{words:?}");
        let usage = err.starts_with("usage: l7r-gate layout ");
        assert!(usage, "{words:?}: {err}");
    }
    let nowhere = root.join("nowhere");
    std::fs::create_dir_all(&nowhere).unwrap();
    let (out, err, code) = ask(&["common"], &nowhere);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains("no git tree holds"), "{err}");
    // a name it does not know is refused before the tree is looked for
    assert_eq!(ask(&["bogus"], &nowhere).2, 2);
}

// The binary's door: `layout` reaches this command.
#[test]
fn the_layout_arm_reaches_the_command() {
    let r = crate::cli(&["layout".to_owned()]);
    assert_eq!(r.code, 2);
    assert!(
        r.stderr.starts_with("usage: l7r-gate layout "),
        "{}",
        r.stderr
    );
    let here = crate::cli(&["layout".to_owned(), "shape".to_owned()]);
    assert_eq!(here.code, 0, "{}", here.stderr);
    assert!(["clone\n", "layout\n"].contains(&here.stdout.as_str()));
}
