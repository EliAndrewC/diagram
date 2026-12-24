// A `/proc` of a test's own, for what reads one by its root: no process is started and none is looked for among the machine's.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

// Process `pid` under `proc`: its name, its parent, asleep.
pub(super) fn process(proc: &Path, pid: u32, comm: &str, parent: u32) -> PathBuf {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(at.join("fd")).unwrap();
    std::fs::create_dir_all(at.join("fdinfo")).unwrap();
    std::fs::write(at.join("comm"), format!("{comm}\n")).unwrap();
    let stat = format!("{pid} ({comm}) S {parent} {}0\n", "0 ".repeat(18));
    std::fs::write(at.join("stat"), stat).unwrap();
    std::fs::write(
        at.join("status"),
        format!("Name:\t{comm}\nPPid:\t{parent}\n"),
    )
    .unwrap();
    std::fs::write(at.join("cmdline"), format!("{comm}\x0030\0")).unwrap();
    at
}

// The process at `at` holds descriptor `fd` on `to`; `lock` is what `fdinfo` says of it.
pub(super) fn holds(at: &Path, fd: u32, to: &Path, lock: &str) {
    symlink(to, at.join("fd").join(fd.to_string())).unwrap();
    std::fs::write(at.join("fdinfo").join(fd.to_string()), lock).unwrap();
}

// The process's link `name` (`cwd`, `exe`) to `to`.
pub(super) fn link(at: &Path, name: &str, to: &Path) {
    symlink(to, at.join(name)).unwrap();
}
