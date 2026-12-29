// What reaches past the program's own memory, on `l7r_text`: programs started and signaled, temporary directories, locks, the session and
// its transcript, the guard log, dates, and what `l7r_records` reads beside them (the pages a fetch may not ask, plan text, HTML, SHA-1).
// `testkit` holds the tests' repository in memory, which `spawn` and `tool` answer from.

pub mod arena;
pub mod blocked;
pub mod bounded;
pub mod change_kind;
pub mod cpu;
pub mod file_swap;
pub mod held;
pub mod html_text;
pub mod iso;
pub mod kept_build;
pub mod listed;
pub mod log;
pub mod made;
pub mod objects;
pub mod os_lock;
pub mod plan_text;
pub mod proc_table;
pub mod ref_tips;
pub mod session;
pub mod sha1;
pub mod signal;
pub mod spawn;
pub mod tempdir;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;
pub mod tool;
pub mod tooling_home;
pub mod transcript;
pub mod url_host;
pub mod work_base;

// the git in memory, linked into the test program, where it gives `l7r_git_seam` its answers (S2363)
#[cfg(test)]
use l7r_held_git as _;
