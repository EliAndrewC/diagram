// A runner's `make` over a build folder that may stand on the external drive (`karo_lane_facts::builds_outside`): the drive looked for
// before each, and a red one asked whether the drive went away under it. What follows is the caller's:
//
// - promotion's checks (`snapshot::make`) and a plain rerun ([`crate::ask::settled`]) are made again at once, on the laptop's drive;
// - so is a run whose caller holds its outcome alone, as a compile check's ([`once_more`]);
// - a gate of validation's writes the line that [`refusal`] reads, and its batch's next attempt is the run made again.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red

use std::path::{Path, PathBuf};

use karo_lane_facts::builds_outside::{self, Share};
use karo_text::builder_pool;

// The build folder of a runner's tree under one run, on the external drive as the run began.
#[derive(Debug, PartialEq, Eq)]
pub struct Folder {
    cache: PathBuf,
    was: PathBuf,
}

// The build caches' root: `KARO_BUILDER_CACHE`, else the home's.
fn caches() -> Option<PathBuf> {
    let set = |name: &str| karo_text::env::opt(name).filter(|v| !v.is_empty());
    let home = || Some(Path::new(&set("HOME")?).join(".cache/l7r-cargo-target"));
    set("KARO_BUILDER_CACHE").map(PathBuf::from).or_else(home)
}

// The build folder of `tree` put where the settings say as a run in it begins, and what was done, empty where nothing was. No folder where
// it stands on the laptop's drive, or the tree is none of the runners' in its clone's registry.
#[must_use]
pub fn begun(tree: &Path) -> (Option<Folder>, String) {
    let found = || {
        let common = karo_text::layout::common_dir(tree)?;
        let name = tree.file_name()?.to_string_lossy().into_owned();
        let ours = builds_outside::RUNNERS.contains(&&*name)
            && builder_pool::read_all(&common)
                .iter()
                .any(|t| t.tree == tree);
        Some((Share::of(&common).filter(|_| ours)?, caches()?))
    };
    let Some((share, caches)) = found() else {
        return (None, String::new());
    };
    let said = builds_outside::placed(&share, &caches, tree, Path::new("/proc"));
    let cache = builder_pool::cache(&caches, tree);
    let was = builds_outside::outside(&cache);
    (was.map(|was| Folder { cache, was }), said)
}

impl Folder {
    // Whether the drive went away under the run, which ended red and printed `said`: the line that says so, the folder by then on the
    // laptop's drive.
    #[must_use]
    pub fn lost(&self, said: &str) -> Option<String> {
        builds_outside::lost(&self.cache, &self.was, said)
    }
}

// The outcome of `run`, a run in `tree`, and once more where the drive went away under one that ended red: `red` gives a red outcome's
// words, empty where none were kept, and none for a green one.
pub fn once_more<T>(
    tree: &Path,
    mut run: impl FnMut() -> T,
    red: impl Fn(&T) -> Option<String>,
) -> T {
    let folder = begun(tree).0;
    let first = run();
    let lost = folder.zip(red(&first)).and_then(|(f, said)| f.lost(&said));
    if lost.is_some() {
        return run();
    }
    first
}

// Whether the drive that `tree`'s build folder leads to is away, asked while a run goes on: what is red then may be the drive's.
#[must_use]
pub fn away(tree: &Path) -> bool {
    let cache = caches().map(|c| builder_pool::cache(&c, tree));
    cache.is_some_and(|c| builds_outside::away(&c))
}

// The line of a gate's `output` that says the drive went away under it.
#[must_use]
pub fn refusal(output: &str) -> Option<&str> {
    let of = |l: &&str| l.starts_with("build folder: ") && l.contains(builds_outside::WENT);
    output.lines().map(str::trim).find(of)
}

#[cfg(test)]
mod tests;
