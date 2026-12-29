// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// A LIGHT BUILDER'S SCRIPTS, THEIR MEMORY CAPPED. A builder of documents or measurements writes one-off scripts and searches over the whole
// record. On 2026-12-22 one such script filled the container, and one pattern of a `grep` took 2.7 GB; each time the memory guard killed
// other sessions' work. So a builder started in a light tree finds a `python3` and a `grep` of the lane's own ahead on its `PATH`, which hold
// the program to a bound of address space: past it the script fails by itself, with an error its builder reads, and nothing else is touched.
//
// The programs are written here as the builder is started, into [`DIR`] of the lane's directory, so that none can be missing or behind.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

// Their directory, in the lane's.
pub const DIR: &str = "capped";
// Each by name, the program it runs and its bound in KiB: 2.5 GiB for a script, 1 GiB for a search.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
const PROGRAMS: [(&str, &str, u32); 3] = [
    ("python3", "/usr/bin/python3", 2_621_440),
    ("python", "/usr/bin/python3", 2_621_440),
    ("grep", "/usr/bin/grep", 1_048_576),
];

// The `PATH` of a builder started in `tree` whose starter's is `path`, the capped programs ahead; none for a tree that is not light.
//
// # Errors
//
// A program that cannot be written.
pub fn path(
    common: &Path,
    tree: &Path,
    path: Option<OsString>,
) -> Result<Option<OsString>, String> {
    if !karo_text::builder_pool::is_light(tree) {
        return Ok(None);
    }
    let dir = karo_text::names::lane_dir(common).join(DIR);
    written(&dir).map_err(|e| format!("its capped programs could not be written: {e}"))?;
    let rest = path.unwrap_or_else(|| "/usr/local/bin:/usr/bin:/bin".into());
    let all = std::iter::once(dir).chain(std::env::split_paths(&rest).collect::<Vec<PathBuf>>());
    std::env::join_paths(all)
        .map(Some)
        .map_err(|e| e.to_string())
}

// Each program written into `dir` where it is not there as it should be.
fn written(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::create_dir_all(dir)?;
    for (name, program, kib) in PROGRAMS {
        let at = dir.join(name);
        let text = format!("#!/bin/sh\nulimit -v {kib}\nexec {program} \"$@\"\n");
        if std::fs::read_to_string(&at).is_ok_and(|t| t == text) {
            continue;
        }
        // put in place whole, since a builder may be running the one before
        let new = dir.join(format!(".{name}.{}", std::process::id()));
        std::fs::write(&new, text)?;
        std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755))?;
        std::fs::rename(&new, &at)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
