// The process table read at `root`: `/proc`, or a test's stand-in.

use std::path::{Path, PathBuf};

// Every process's pid, in order.
#[must_use]
pub fn pids(root: &Path) -> Vec<u32> {
    let mut out: Vec<u32> = std::fs::read_dir(root)
        .map(|d| {
            d.filter_map(Result::ok)
                .filter_map(|e| e.file_name().to_string_lossy().parse().ok())
                .collect()
        })
        .unwrap_or_default();
    out.sort_unstable();
    out
}

// The file `name` of the process `pid`; empty where it cannot be read, as of one that has ended.
#[must_use]
pub fn read(root: &Path, pid: u32, name: &str) -> String {
    std::fs::read(root.join(pid.to_string()).join(name)).map_or_else(
        |_| String::new(),
        |b| String::from_utf8_lossy(&b).into_owned(),
    )
}

// Where the link `name` of the process `pid` leads.
#[must_use]
pub fn link(root: &Path, pid: u32, name: &str) -> Option<PathBuf> {
    std::fs::read_link(root.join(pid.to_string()).join(name)).ok()
}

#[cfg(test)]
mod tests {
    use super::{link, pids, read};

    // Catches a pid passed over or out of order, and a process that has ended taken for an error.
    #[test]
    fn each_process_is_read_and_one_that_ended_reads_empty() {
        let d = crate::tempdir::TempDir::new("proc-table");
        for pid in ["20", "3", "self"] {
            std::fs::create_dir_all(d.join(pid)).unwrap();
        }
        std::fs::write(d.join("3/comm"), "make\n").unwrap();
        std::os::unix::fs::symlink("/a", d.join("3/cwd")).unwrap();
        assert_eq!(pids(d.path()), [3, 20]);
        assert_eq!(read(d.path(), 3, "comm"), "make\n");
        assert_eq!(read(d.path(), 20, "comm"), "");
        assert_eq!(link(d.path(), 3, "cwd"), Some("/a".into()));
        assert_eq!(link(d.path(), 20, "cwd"), None);
        assert_eq!(pids(&d.join("none")), [] as [u32; 0]);
    }
}
