// The scratch trees a tool works in under a git directory. A filing and a regeneration take a standing one ([`standing`]), kept from
// one to the next and moved by what changed; a landing's own filing makes one (`l7r-rows-filed`) and removes it.
//
// A fresh checkout writes every tracked file (about 32,000) and its removal deletes them all, for a filing that reads a few of them:
// 16 to 20 CPU-seconds to make and remove one, against 2 to move a standing one 60 commits and clean it (observed 2026-12-23, method:
// `time` on each git command in this repository, load average 55 to 100).
//
// Either kind's build directory goes when its holder ends. The launcher compiles no `l7r-gate` or `l7r-rust` there
// (`scripts/gates/l7r-gate.sh`), but anything else a command builds in it goes to the machine's build cache under the tree's name,
// where it can hold gigabytes that no later command reads.

use std::fs::File;
use std::path::{Path, PathBuf};

use super::unfinished::{git, refusals};
use super::{common_dir, must};

// What the name of every standing tree opens with. `make land`'s list of scratch worktrees leaves these out by the same words
// (`rust/guard/upkeep/src/guards/scratch_sweep_hooks/disk.rs`, `trees`): change both together.
const STANDING: &str = "l7r-filing-";

// A standing scratch tree, its holder's alone until it is dropped. The tree stays for the next taker; its build directory goes.
pub struct Standing {
    at: PathBuf,
    // The lock lasts as long as this open file, so a killed holder's tree is free for the next, which clears what it left.
    pub(crate) lock: File,
}

impl Standing {
    // Where the tree stands.
    #[must_use]
    pub fn at(&self) -> &Path {
        &self.at
    }
}

impl Drop for Standing {
    // Runs before the lock is let go, so no other taker builds there meanwhile. Let go by name and not by the file's closing alone: a
    // child another thread is starting holds a copy of the open file until its exec, and the next taker would find the tree still held.
    fn drop(&mut self) {
        target_gone(&self.at);
        l7r_base::tool::flock_released(&self.lock);
    }
}

// The path of standing tree `n` of the repository whose common git directory is `common`. The name holds the repository's own path,
// because a build directory is named by its tree's last component alone: two repositories' trees of one name (a test's and the real
// one's) would share it, and the end of one's filing would delete what the other builds.
#[must_use]
pub fn standing_at(common: &Path, n: usize) -> PathBuf {
    let whose = common.to_string_lossy().replace('/', "-");
    common.join(format!("{STANDING}{n}{whose}"))
}

// A standing scratch tree of `tree`'s repository, a clean detached checkout of `commit`: the first no other holder has, so a filing
// beside another, or a check inside a filing, takes the next one. It is made where none stands, and made again where the standing one
// cannot be brought to `commit`.
//
// # Errors
//
// Where `tree` is no git tree, a lock cannot be asked, or git cannot make the tree.
pub fn standing(tree: &Path, commit: &str) -> Result<Standing, String> {
    let common = common_dir(tree)?;
    // `commit` may be `HEAD`, which inside the scratch tree would name the scratch tree's own
    let named = format!("{commit}^{{commit}}");
    let commit = must(tree, &["rev-parse", "--verify", &named])?;
    let mut n = 0;
    let (at, lock) = loop {
        let at = standing_at(&common, n);
        let lock = at.with_file_name(format!("{}.lock", super::name_of(&at)));
        match l7r_base::tool::flock_within(&lock, 0.0).map_err(super::io)? {
            Some(held) => break (at, held),
            None => n += 1,
        }
    };
    if !brought(&at, &commit) {
        made(tree, &at, &commit)?;
    }
    Ok(Standing { at, lock })
}

// Whether the tree at `at` was brought to `commit` with nothing of its last holder left: no edit, no untracked or ignored file, no
// merge or replay half done. False where no tree stands there.
fn brought(at: &Path, commit: &str) -> bool {
    // without its own `.git`, git would answer for the repository around it, and the checkout and clean would run there
    at.join(".git").is_file()
        && [
            &["checkout", "-q", "--detach", "--force", commit][..],
            &["clean", "-ffdxq"],
        ]
        .iter()
        .all(|args| git(at, args).is_ok_and(|(rc, _)| rc == 0))
        && refusals(at).is_ok_and(|left| left.is_empty())
}

// The tree at `at` made at `commit`, whatever stood there removed first. `--force` twice takes the place of one still registered whose
// directory is gone, or locked by a `worktree add` that was killed.
fn made(tree: &Path, at: &Path, commit: &str) -> Result<(), String> {
    if at.exists() {
        std::fs::remove_dir_all(at).map_err(super::io)?;
    }
    let place = at.to_string_lossy();
    let args = [
        "worktree", "add", "-q", "-f", "-f", "--detach", &place, commit,
    ];
    must(tree, &args).map(drop)
}

// The build directory of the scratch tree at `at`, named for it as the launcher names one, removed where it stands.
pub fn target_gone(at: &Path) {
    let bin = l7r_base::tool::gate_binary_in(&at.join("scripts/gates/l7r-gate.sh"), None);
    if let Some(target) = bin.as_deref().and_then(Path::parent).and_then(Path::parent) {
        let _ = std::fs::remove_dir_all(target);
    }
}
