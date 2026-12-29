// What the checks, the hand-in and a conversion's close-out read of comments and tests: a comment read or taken out of a source and
// whether a change is comments alone (`comment_form`), the files that cite a process decision (`ident_scope`), and the tests of a
// code file (`test_files`).

pub mod comment_form;
pub mod ident_scope;
pub mod test_files;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
