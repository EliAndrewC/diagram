// A fixture that git makes once in a process and every test is given a copy of: its files held as bytes and written again, no git
// started. A test process may ask for one repository a hundred times, and git takes some seven processes to make it.

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::scratch;

// The directories and the files of a fixture, each by its path under it. The sample hooks git installs are left out, their directory
// kept.
pub struct Kept {
    dirs: Vec<PathBuf>,
    files: Vec<(PathBuf, Vec<u8>)>,
}

impl Kept {
    // What `make` writes in an empty directory, which is gone once it is read. `make` has a thread of its own: a test's thread may
    // have its git answered from values (`crate::spawn::answering`), and the files of that git would be kept for every later test.
    //
    // # Panics
    //
    // Where `make` does, which fails the test that asked for it.
    pub fn of(tag: &str, make: impl FnOnce(&Path) + Send) -> Self {
        let dir = scratch(tag);
        std::thread::scope(|s| s.spawn(|| make(dir.path())).join()).unwrap();
        let mut kept = Self {
            dirs: vec![PathBuf::new()],
            files: Vec::new(),
        };
        let mut next = 0;
        while let Some(rel) = kept.dirs.get(next).cloned() {
            kept.read(&dir, &rel);
            next += 1;
        }
        // an index last, since it holds the times of the files written before it
        kept.files.sort_by_key(|(rel, _)| rel.ends_with(INDEX));
        kept
    }

    fn read(&mut self, dir: &Path, rel: &Path) {
        for entry in std::fs::read_dir(dir.join(rel)).unwrap() {
            let entry = entry.unwrap();
            let rel = rel.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                self.dirs.push(rel);
            } else if rel.extension().is_none_or(|e| e != "sample") {
                self.files.push((rel, std::fs::read(entry.path()).unwrap()));
            }
        }
    }

    // The fixture, written at `at`, which is made where it is not there.
    //
    // # Panics
    //
    // Where a file cannot be written, which fails the test that asked for it.
    pub fn write(&self, at: &Path) {
        for rel in &self.dirs {
            std::fs::create_dir_all(at.join(rel)).unwrap();
        }
        for (rel, bytes) in &self.files {
            let path = at.join(rel);
            if rel.ends_with(INDEX) {
                let tree = path.ancestors().nth(2).unwrap();
                std::fs::write(&path, restamped(bytes, tree)).unwrap();
            } else {
                std::fs::write(&path, bytes).unwrap();
            }
        }
    }
}

const INDEX: &str = ".git/index";

// Of git's index format, version 2 (`gitformat-index`): the header's bytes, an entry's before its path, and the checksum's at the end.
// PROCESS: NONE - git's file format, no process decision lies behind it.
const HEADER: usize = 12;
// PROCESS: NONE - git's file format, no process decision lies behind it.
const BEFORE_PATH: usize = 62;
// PROCESS: NONE - git's file format, no process decision lies behind it.
const CHECKSUM: usize = 20;

// The index `bytes` with the times, the device and the inode that the files of `tree` have now. With the first copy's, git would hold
// every file for changed until it had read it again, and a command that never does (`diff-files`, `diff-index`) would list them all. The
// checksum is left zero, which git reads as none taken.
fn restamped(bytes: &[u8], tree: &Path) -> Vec<u8> {
    let mut index = bytes.to_vec();
    assert_eq!(index[..8], *b"DIRC\0\0\0\x02");
    let entries = u32::from_be_bytes(index[8..HEADER].try_into().unwrap());
    let mut at = HEADER;
    for _ in 0..entries {
        let path = at + BEFORE_PATH;
        let len = index[path..].iter().position(|b| *b == 0).unwrap();
        let rel = std::str::from_utf8(&index[path..path + len]).unwrap();
        let now = std::fs::symlink_metadata(tree.join(rel)).unwrap();
        let stat = [
            now.ctime().to_be_bytes(),
            now.ctime_nsec().to_be_bytes(),
            now.mtime().to_be_bytes(),
            now.mtime_nsec().to_be_bytes(),
            now.dev().to_be_bytes(),
            now.ino().to_be_bytes(),
        ];
        // each field is the low four bytes of its number
        for (field, value) in stat.iter().enumerate() {
            index[at + 4 * field..][..4].copy_from_slice(&value[4..]);
        }
        // an entry ends in one to eight zero bytes, at a multiple of eight from its start
        at += (BEFORE_PATH + len + 8) & !7;
    }
    let end = index.len() - CHECKSUM;
    index[end..].fill(0);
    index
}

#[cfg(test)]
mod tests;
