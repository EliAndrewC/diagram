// The build folders kept on the external drive. A builder tree that the setting `builds-outside` names has a link where its folder in
// the build cache (`~/.cache/l7r-cargo-target/<tree>`) would stand, to a folder of the same name under the drive's (`builds-outside-at`).
// [`placed`] is asked as a tree is handed to a builder, so the share is changed by the setting alone and the container stays as it is.
//
// - The drive is there where its [`MARKER`] is and a small file written beside it reads back once synced ([`there`]). The folder says
//   nothing, since it stands empty with the drive away, and a dead drive still answers some reads out of memory.
// - With no drive a link gives way to a plain folder at once, whatever runs: nothing is moved, and a build through the link fails anyway.
//   Every other move waits until no process uses the folder.
// - A folder changed over starts empty, one full rebuild. What an unplugged drive last took may be half written, and cargo judges a file
//   by its time, not by what it holds.
// - Whoever takes a build folder away uses [`removed`], since `remove_dir_all` of a link leaves what it leads to.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use l7r_text::builder_pool;

use crate::knobs;

// The settings: the trees outside, and the drive's folder.
pub const TREES: &str = "builds-outside";
pub const AT: &str = "builds-outside-at";
// The file that says the drive is mounted.
pub const MARKER: &str = ".l7r-drive-present";
// The folder beside the trees' in which builders' large scratch stands (`builder_brief/scratch.rs`).
pub const SCRATCH: &str = "scratch";
// The file written, synced and read back beside it.
const TRIED: &str = ".l7r-drive-tried";
// The folder every build cache stands in.
const CACHES: &str = "l7r-cargo-target";
// The folder of the shared tools, on the laptop and on the drive, whose targets `tools_target` (`scripts/hooks/lib/tool-refresh.sh`) links.
const TOOLS: &str = "l7r-tools";
// A build's line for a folder on the machine's own drive.
pub const LAPTOP: &str = "laptop";

// Whether a tree of this name may have its folder outside: never the lane's, the correctness tier's or another tool's.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting
#[must_use]
pub fn may_move(name: &str) -> bool {
    !builder_pool::ROLES.contains(&name)
}

// What the settings say.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Share {
    pub at: PathBuf,
    pub trees: Vec<String>,
}

impl Share {
    // The settings of the clone whose git common directory is `common`; none where they do not read, or no drive's folder is named.
    #[must_use]
    pub fn of(common: &Path) -> Option<Self> {
        let clone = knobs::clone_of(common);
        let at = knobs::value(&clone, AT).ok()?;
        let trees = knobs::value(&clone, TREES).ok()?;
        Some(Self {
            at: PathBuf::from(at),
            trees: trees.split(' ').map(str::to_owned).collect(),
        })
    }

    fn names(&self, tree: &str) -> bool {
        may_move(tree) && self.trees.iter().any(|t| t == tree)
    }
}

// Why the drive at `at` cannot be built on; Ok where it can.
//
// # Errors
// No marker, or a file that could not be written, synced and read back.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting
pub fn there(at: &Path) -> Result<(), String> {
    if !at.join(MARKER).is_file() {
        return Err(format!("no {MARKER} in {}", at.display()));
    }
    let path = at.join(format!("{TRIED}-{}", std::process::id()));
    let tried = || -> std::io::Result<bool> {
        let mut file = std::fs::File::create(&path)?;
        file.write_all(b"tried")?;
        file.sync_all()?;
        Ok(std::fs::read(&path)? == b"tried")
    };
    let got = tried();
    let _ = std::fs::remove_file(&path);
    match got {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!("{} gave back other bytes", at.display())),
        Err(e) => Err(format!("{}: {e}", at.display())),
    }
}

// The folder of large scratch on the drive of the clone whose git common directory is `common`, None while the marker is not there. The
// marker alone is read, since the builder guard asks this at each write.
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
#[must_use]
pub fn scratch(common: &Path) -> Option<PathBuf> {
    let at = Share::of(common)?.at;
    at.join(MARKER).is_file().then(|| at.join(SCRATCH))
}

// The same folder where `path` lies in it, told by the marker beside it and no setting.
#[must_use]
pub fn scratch_over(path: &Path) -> Option<&Path> {
    path.ancestors()
        .filter(|a| a.ends_with(SCRATCH))
        .find(|a| a.with_file_name(MARKER).is_file())
}

// Where the build folder `cache` leads, if it is a link.
fn link(cache: &Path) -> Option<PathBuf> {
    std::fs::read_link(cache).ok()
}

// The build folder `cache` as a process's paths in `/proc` name it: with its link followed.
#[must_use]
pub fn real(cache: &Path) -> PathBuf {
    link(cache).unwrap_or_else(|| cache.to_path_buf())
}

// The drive a build into `target` writes to, read from the folder and not the setting: [`LAPTOP`], or the drive's own folder.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive
#[must_use]
pub fn drive(target: &Path) -> String {
    let in_caches = |p: &&Path| p.parent().is_some_and(|d| d.ends_with(CACHES));
    let to = target.ancestors().find(in_caches).and_then(link);
    let tools = target.ancestors().find_map(link);
    let tools = tools.as_deref().and_then(tools_on);
    to.as_deref()
        .and_then(Path::parent)
        .or(tools)
        .map_or_else(|| LAPTOP.to_owned(), |at| at.display().to_string())
}

// The drive's folder that `to`, a target of the shared tools, stands in; none for any other folder.
fn tools_on(to: &Path) -> Option<&Path> {
    let tools = to.ancestors().find(|a| a.ends_with(TOOLS));
    tools.and_then(Path::parent)
}

// The build folder `cache` taken away: a link with the folder it leads to, where that bears the same name, as every one made here does.
//
// # Errors
// What the disk said of it; the link goes first, so a dead drive leaves none.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting
pub fn removed(cache: &Path) -> std::io::Result<()> {
    let Some(to) = link(cache) else {
        return std::fs::remove_dir_all(cache);
    };
    std::fs::remove_file(cache)?;
    if to.file_name() == cache.file_name() && to.is_dir() {
        std::fs::remove_dir_all(to)?;
    }
    Ok(())
}

// Whether a process under `proc` stands in `dir`, runs a program of it or has a file of it open.
fn used(proc: &Path, dir: &Path) -> bool {
    let to = |p: PathBuf| std::fs::read_link(p).is_ok_and(|t| t.starts_with(dir));
    let all = std::fs::read_dir(proc).into_iter().flatten().flatten();
    all.map(|e| e.path())
        .filter(|p| p.join("cwd").symlink_metadata().is_ok())
        .any(|p| {
            let fds = std::fs::read_dir(p.join("fd"));
            to(p.join("cwd"))
                || to(p.join("exe"))
                || fds.into_iter().flatten().flatten().any(|f| to(f.path()))
        })
}

// `tree`'s build folder under `caches` put where `share` says: what was done or found, a line, empty where it stood right.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting
#[must_use]
pub fn placed(share: &Share, caches: &Path, tree: &Path, proc: &Path) -> String {
    let cache = builder_pool::cache(caches, tree);
    let name = cache.file_name().unwrap_or_default().to_string_lossy();
    let (named, stands) = (share.names(&name), link(&cache));
    if !named && stands.is_none() {
        return String::new();
    }
    let say = |what: &str| format!("build folder: {} {what}\n", cache.display());
    let to = share.at.join(&*name);
    let from = stands.as_ref().and_then(|s| s.parent());
    let drive = there(from.filter(|_| !named).unwrap_or(&share.at));
    let done = match &drive {
        Ok(()) if named && stands.as_ref() == Some(&to) => {
            return match std::fs::create_dir_all(&to) {
                Ok(()) => String::new(),
                Err(e) => say(&format!("leads to {}, which cannot be made: {e}", to.display())),
            };
        }
        Ok(()) if used(proc, &real(&cache)) || used(proc, tree) => {
            return say("stays where it is: a process uses it or its tree; the next handout moves it");
        }
        Ok(()) if named => outward(&cache, &to).map(|()| format!("is on {} now, empty", share.at.display())),
        Ok(()) => removed(&cache)
            .and_then(|()| std::fs::create_dir_all(&cache))
            .map(|()| "is on the laptop's drive again, empty: the setting no longer names it".to_owned()),
        Err(why) if stands.is_some() => std::fs::remove_file(&cache)
            .and_then(|()| std::fs::create_dir_all(&cache))
            .map(|()| format!("is on the laptop's drive again, empty: the external drive is not there ({why})")),
        Err(why) => return say(&format!("stays on the laptop's drive: the external drive is not there ({why})")),
    };
    say(&done.unwrap_or_else(|e| format!("could not be moved: {e}")))
}

// `cache` made a link to an emptied `to`. The folder that stood there is set aside until the link is, so a failure puts it back.
fn outward(cache: &Path, to: &Path) -> std::io::Result<()> {
    if to.symlink_metadata().is_ok() {
        std::fs::remove_dir_all(to)?;
    }
    std::fs::create_dir_all(to)?;
    let name = cache.file_name().unwrap_or_default().to_string_lossy();
    let aside = cache.with_file_name(format!("{name}-going"));
    // one that a move cut short left
    let _ = std::fs::remove_dir_all(&aside);
    let stood = if link(cache).is_some() {
        // to another folder of the drive's, before the setting moved it
        removed(cache)?;
        false
    } else {
        std::fs::rename(cache, &aside).is_ok()
    };
    if let Err(e) = std::os::unix::fs::symlink(to, cache) {
        if stood {
            std::fs::rename(&aside, cache)?;
        }
        return Err(e);
    }
    let _ = std::fs::remove_dir_all(&aside);
    Ok(())
}

#[cfg(test)]
mod tests;
