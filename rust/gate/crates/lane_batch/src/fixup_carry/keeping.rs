// Where an ended fix-up's commits are kept for real: each ref written with git, and one that git did not write said.

use std::cell::RefCell;
use std::path::Path;

use super::At;

// The words of `f`, run where each ref it keeps is written in `clone` with `git update-ref`. Every ref that git did not write is named
// after them ([`unkept`]): `f`'s words say a commit is kept there, and the batch's ref, the only other one at it, is deleted next.
// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.fixup_ends_with_batch
pub(super) fn keeping(clone: &Path, f: impl FnOnce(&At) -> String) -> String {
    let lost = RefCell::new(String::new());
    let keep = |name: &str, commit: &str| {
        let (rc, _, err) = crate::run::git(clone, &["update-ref", name, commit]);
        lost.borrow_mut().push_str(&unkept(rc, &err, name, commit));
    };
    let said = f(&At { clone, keep: &keep });
    said + &lost.into_inner()
}

// What is said of ref `name`, to be kept at `commit`, by the exit `rc` and stderr `err` of git's writing it: "" where it was
// written, else git's reason on one line and the command that keeps the commit.
fn unkept(rc: Option<i32>, err: &str, name: &str, commit: &str) -> String {
    if rc == Some(0) {
        return String::new();
    }
    let why = err.split_whitespace().collect::<Vec<_>>().join(" ");
    let why = if why.is_empty() {
        "git gave no reason"
    } else {
        &why
    };
    format!("; BUT {name} was NOT written ({why}): keep the commit before git prunes it, git update-ref {name} {commit}")
}

#[cfg(test)]
mod tests;
