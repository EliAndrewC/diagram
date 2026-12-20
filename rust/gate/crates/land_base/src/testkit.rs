// What the landing crates' tests share (497 T92): a needle asked of a text, the fixture's registry, and a hook that acts once.

use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put, scratch};
use l7r_gate_core::write_executable;

// The registry's word for a fixture, under the name each piece's tests ask it by.
pub mod layout {
    pub use super::coordinator;
}

// `hay` holds `needle`, else the test fails saying what it held. One line, so the message a pass never prints is no line of its own
// for the cover to miss (an `assert!` rustfmt splits leaves it on one, 451 T101).
pub fn has(hay: &str, needle: &str) {
    assert!(hay.contains(needle), "{needle:?} is not in:\n{hay}");
}

// The develop branch layout's word for the fixture (476 T32): the registry's entry naming `root` under the reserved holder
// [`COORDINATOR`](l7r_base::builder_pool::COORDINATOR), beside any other the registry holds, so the resolver answers
// [`Shape::Layout`](l7r_base::layout::Shape::Layout) and never its old-shape fallback (the common directory's parent, which step
// 11's R0 deletes). `root` is the coordinator's tree because it is the tree these tests land and carry in, where the switch record
// is read and a done ref is spent - the one a landing by hand, `make land` or `make carry`, runs in; it keeps the common directory
// in itself, the main checkout and the coordinator's tree being one here.
pub fn coordinator(root: &Path) {
    let common = root.join(".git");
    let entry = l7r_base::builder_pool::Tree {
        tree: root.to_path_buf(),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    let mut pool = l7r_base::builder_pool::read_all(&common);
    pool.retain(|t| !t.coordinator());
    pool.push(entry);
    l7r_base::builder_pool::write(&common, &pool).unwrap();
    let shape = l7r_base::layout::Layout::of(root).unwrap().shape();
    assert_eq!(shape, l7r_base::layout::Shape::Layout);
}

// A hook of the clone's that acts once, while `flag` stands in the common git directory, then removes it.
pub fn hook(root: &Path, name: &str, flag: &str, act: &str) {
    let body = format!("#!/bin/sh\nf=\"$(git rev-parse --git-common-dir)/{flag}\"\n[ -f \"$f\" ] || exit 0\nrm -f \"$f\"\n{act}\n");
    std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
    write_executable(&root.join(".git/hooks").join(name), &body);
}

// The Occasions block both sides add a line to.
pub const TASKS: &str =
    "# Tasks\n\n## Occasions\n\n- none: T1 - tooling only\n\n## Dependencies\n\n- [ ] T9 nine\n";

#[must_use]
pub fn with_line(line: &str) -> String {
    TASKS.replace(
        "tooling only\n",
        &format!("tooling only\n- none: {line} - tooling only\n"),
    )
}

// A repository whose `main` holds a feature's tasks.md and a code file.
pub fn repo(tag: &str) -> (TempDir, PathBuf) {
    let dir = scratch(tag);
    let root = dir.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    put(&root, "specs/451-x/tasks.md", TASKS);
    put(&root, "rust/lib.rs", "fn a() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    (dir, root)
}

// T270's carry-over (2026-11-26): a builder's commit - its Occasions line and its code - on a branch, the tree's own Occasions line
// committed after the same line, and the cherry-pick of the one onto the other, stopped: tasks.md unmerged, the code staged.
pub fn t270_state(root: &Path) {
    git(root, &["checkout", "-q", "-b", "builder"]);
    put(root, "specs/451-x/tasks.md", &with_line("T270"));
    put(root, "rust/held.rs", "fn held() {}\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "451 T270: the builder's commit"]);
    git(root, &["checkout", "-q", "-"]);
    put(root, "specs/451-x/tasks.md", &with_line("T271"));
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "T271's line"]);
    let (rc, _) = crate::unfinished::git(root, &["cherry-pick", "builder"]).unwrap();
    assert_ne!(rc, 0);
}
