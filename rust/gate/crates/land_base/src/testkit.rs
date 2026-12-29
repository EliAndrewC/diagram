// What the landing crates' tests share: a needle asked of a text, the fixture's registry, and a hook that acts once.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use karo_gate_core::ci::fixtures::{git, kept::Kept, put, scratch};
use karo_gate_core::write_executable;
use karo_os::tempdir::TempDir;

// The repositories in memory.
pub mod held;

// The registry's entry for a fixture, under the module name the tests ask it by.
pub mod layout {
    pub use super::coordinator;
}

// `hay` holds `needle`, else the test fails saying what it held. One line, so the message a pass never prints is no line of its own for
// the coverage to miss.
pub fn has(hay: &str, needle: &str) {
    assert!(hay.contains(needle), "{needle:?} is not in:\n{hay}");
}

// The registry's entry naming `root` as the coordinator's tree ([`COORDINATOR`](karo_text::builder_pool::COORDINATOR)), beside any other
// the registry holds, so the layout resolver answers [`Shape::Layout`](karo_text::layout::Shape::Layout) and never falls back to the
// common directory's parent. `root` is the coordinator's tree because it is the tree these tests land and carry in, where the switch
// record is read and a done ref is spent. It keeps the common directory in itself, the main checkout and the coordinator's tree being
// one here.
pub fn coordinator(root: &Path) {
    let common = root.join(".git");
    let entry = karo_text::builder_pool::Tree {
        tree: root.to_path_buf(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    let mut pool = karo_text::builder_pool::read_all(&common);
    pool.retain(|t| !t.coordinator());
    pool.push(entry);
    karo_text::builder_pool::write(&common, &pool).unwrap();
    let shape = karo_text::layout::Layout::of(root).unwrap().shape();
    assert_eq!(shape, karo_text::layout::Shape::Layout);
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

// A repository whose `main` holds a feature's tasks.md and a code file, made by git once in a process and written again at each call.
pub fn repo(tag: &str) -> (TempDir, PathBuf) {
    static REPO: LazyLock<Kept> = LazyLock::new(|| {
        Kept::of("kept-land-repo", |root| {
            git(root, &["init", "-q", "-b", "main"]);
            git(root, &["config", "maintenance.auto", "false"]);
            begun(root);
        })
    });
    let dir = scratch(tag);
    let root = dir.join("repo");
    REPO.write(&root);
    (dir, root)
}

// [`repo`] with an `origin` beside it, a bare repository of the real git that holds its `main`: the clone and the origin.
pub fn real_origin(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root) = repo(tag);
    let origin = dir.join("origin.git");
    let at = origin.to_string_lossy();
    git(&root, &["clone", "-q", "--bare", ".", &at]);
    git(&root, &["remote", "add", "origin", &at]);
    (dir, root, origin)
}

// The first commit of [`repo`]'s, in the repository made at `root`.
pub fn begun(root: &Path) {
    git(root, &["config", "user.email", "t@t"]);
    git(root, &["config", "user.name", "t"]);
    put(root, "specs/open/features/451-x/tasks.md", TASKS);
    put(root, "rust/lib.rs", "fn a() {}\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "base"]);
}

// A carry-over stopped halfway: a builder's commit - its Occasions line and its code - on a branch, the tree's own Occasions line
// committed after the same line, and the cherry-pick of the one onto the other, stopped: tasks.md unmerged, the code staged.
pub fn t270_state(root: &Path) {
    git(root, &["checkout", "-q", "-b", "builder"]);
    put(
        root,
        "specs/open/features/451-x/tasks.md",
        &with_line("T270"),
    );
    put(root, "rust/held.rs", "fn held() {}\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "451 T270: the builder's commit"]);
    git(root, &["checkout", "-q", "-"]);
    put(
        root,
        "specs/open/features/451-x/tasks.md",
        &with_line("T271"),
    );
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "T271's line"]);
    let (rc, _) = crate::unfinished::git(root, &["cherry-pick", "builder"]).unwrap();
    assert_ne!(rc, 0);
}
