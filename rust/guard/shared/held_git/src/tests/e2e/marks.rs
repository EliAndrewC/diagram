// The paths whose files git is told not to look at, the newest commit before a day, the blobs each commit of a range left, and the empty
// tree, on both.

use super::{
    compared, Step,
    Step::{Git, Remove, Write},
};

const SCRIPT: &[Step] = &[
    Write("a.md", "one\n"),
    Write("sub/ok.md", "clean\n"),
    Write("sub/other.md", "other\n"),
    Git("add -A"),
    Git("commit -q -m one"),
    Write("sub/other.md", "changed\n"),
    Git("add -A"),
    Git("commit -q -m two"),
    Git("ls-files -v"),
    Git("ls-files -v -- sub"),
    Git("rev-list -1 --before=2099-01-01T00:00:00Z HEAD"),
    Git("rev-list -1 --before=2099-01-01T00:00:00Z HEAD -- a.md"),
    Git("rev-list -1 --before=2001-01-01T00:00:00Z HEAD -- a.md"),
    Git("rev-list -1 --before=@4070908800 HEAD"),
    Git("rev-list -1 --before=@978307200 HEAD"),
    Git("log --raw --no-abbrev --no-renames --full-history -m --format= --end-of-options HEAD~1..HEAD"),
    Git("log --raw --no-abbrev --no-renames --full-history -m --format= --end-of-options HEAD"),
    Git("hash-object -t tree -w /dev/null"),
    Git("update-index --assume-unchanged none.md"),
    Git("update-index --assume-unchanged a.md"),
    Git("update-index --skip-worktree sub/ok.md"),
    Write("a.md", "not looked at\n"),
    Remove("sub/ok.md"),
    Write("sub/other.md", "looked at\n"),
    Git("ls-files -v"),
    Git("diff --name-only HEAD"),
    Git("diff --name-status --no-renames HEAD -- sub a.md"),
    Git("ls-files --modified"),
    Git("status --porcelain"),
];

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn it_answers_past_a_marked_path_as_the_real_git_does() {
    compared(SCRIPT);
}
