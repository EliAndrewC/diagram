// The setup that the tests of this crate share: `git` in a repository held in memory.

use std::path::Path;

// `git -C <at> <args>` of a fixture, which must succeed: what it said, trimmed. `init` makes the repository in memory
// (`l7r_base::testkit::git`), its files on disk, and every `git` the code under test then asks is answered from it with no process
// started.
pub fn git(at: &Path, args: &[&str]) -> String {
    let said = l7r_base::testkit::git::run(&at.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
    said.out.trim().to_owned()
}

// A repository of its own beside a test's files under `dir`, which no test looks in: while it stands, the rest of `dir` is outside any
// repository, as a git directory made by hand is to git, and is answered so with no process started.
pub fn no_repository(dir: &Path) {
    let apart = dir.join("elsewhere");
    git(&apart, &["init", "-q"]);
}
