// A repository whose git directory was moved from where it was made: known again by its inode, as the disk knows it.

use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use super::state::Repo;

// The inode of `dir`; 0 where nothing stands there.
pub(super) fn inode(dir: &Path) -> u64 {
    std::fs::metadata(dir).map_or(0, |m| m.ino())
}

// Each checkout of `repos` whose git directory left its place is found again where it stands now: at `at`, the directory a question is
// asked in, or back under its files.
pub(super) fn found(repos: &mut [Repo], at: &Path) {
    // a bare one has no inode, as a place where nothing stands has none
    let gone = |r: &&Repo| r.inode != 0 && r.own == r.common && !r.own.exists();
    let places = repos.iter().filter(gone).filter_map(|r| {
        let mut places = [at.to_path_buf(), r.top.join(".git")].into_iter();
        let now = places.find(|p| inode(p) == r.inode)?;
        Some((r.common.clone(), now))
    });
    let places: Vec<(PathBuf, PathBuf)> = places.collect();
    for (was, now) in places {
        for r in repos.iter_mut().filter(|r| r.common == was) {
            r.own = if r.own == was {
                now.clone()
            } else {
                now.join(r.own.strip_prefix(&was).unwrap())
            };
            r.common.clone_from(&now);
        }
    }
}

impl Repo {
    // Whether it is a checkout whose git directory stands away from its files, which git then finds by that directory alone.
    pub fn apart(&self) -> bool {
        // by their bytes, as [`super::within`]: asked of every repository at every question
        self.own.as_os_str() == self.common.as_os_str()
            && super::within(&self.own, &self.top).is_none()
    }

    // Whether it is a linked tree whose `.git` file names another place than its own directory.
    pub fn points_away(&self) -> bool {
        if self.own.as_os_str() == self.common.as_os_str() {
            return false;
        }
        let named = super::state::bytes(&self.top.join(".git"));
        let own = format!("gitdir: {}", self.own.display());
        named.is_some_and(|text| text.trim_ascii_end() != own.as_bytes())
    }
}
