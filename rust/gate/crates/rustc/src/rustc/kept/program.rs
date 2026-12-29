// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart
// THE TEST PROGRAM THAT STANDS: the binaries a crate's tests last passed whole on, kept with a key over what the crate alone gave them
// (`rust-checks/program-<crate>`), so that promotion can run the tests that read a moved file without building the crate
// (`rustc/standing.rs`).
//
// The key is the crate's own files, the workspace's manifests and what the crate's Rust files compile in, with the compiler and each
// program's size and time. It leaves out the crates below, which is the point: a program may be behind in one of them. A program that
// was built again since, or is gone, does not stand. Its size and time are read and not its bytes, which would be hashed a third time.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use karo_base::sha256;

use super::{declared_reads, inputs, kept_path, Kept, Reads, World};

// The kept file's name before the crate's.
pub(super) const PROGRAM: &str = "program";

// What a green run writes: where, and the key with the programs under it.
pub(super) type Record = Option<(PathBuf, String)>;

// The key of `manifest`'s programs `exes`; none where one is gone.
fn key(world: &World, manifest: &Path, kept: &Kept, exes: &[String]) -> Option<String> {
    let mut text = format!("{}\n", kept.compiler);
    for exe in exes {
        let at = std::fs::metadata(exe).ok()?;
        let since = at.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
        let _ = writeln!(text, "{exe} {} {}", at.len(), since.as_nanos());
    }
    for (path, id) in inputs(&world.root, manifest, Reads::Own, &kept.all, &kept.ids) {
        let said = kept.outside.get(path).or_else(|| kept.code.get(path));
        let _ = writeln!(text, "{path} {}", said.map_or(id, String::as_str));
        for inc in kept.includes.get(path).into_iter().flatten() {
            let id = kept.ids.get(inc).map_or("", String::as_str);
            let _ = writeln!(text, "{inc} {id}");
        }
    }
    Some(sha256::hex(text.as_bytes()))
}

// What a green whole run of `exes` is to write, for a crate whose tests read the tree: no other is ever picked for a file it reads.
pub(super) fn record(world: &World, manifest: &Path, kept: &Kept, exes: &[String]) -> Record {
    if declared_reads(manifest).is_empty() {
        return None;
    }
    let at = kept_path(&kept.git_dir, PROGRAM, manifest)?;
    let key = key(world, manifest, kept, exes)?;
    Some((at, format!("{key}\n{}\n", exes.join("\n"))))
}

// The record of a green whole run written.
pub(super) fn keep(record: Record) {
    if let Some((at, text)) = record {
        let _ = std::fs::create_dir_all(at.parent().unwrap_or(&at));
        let _ = std::fs::write(at, text);
    }
}

// The programs `manifest`'s tests last passed whole on, in `cargo test`'s order, where they stand.
pub(in crate::rustc) fn standing(
    world: &World,
    manifest: &Path,
    kept: &Kept,
) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(kept_path(&kept.git_dir, PROGRAM, manifest)?).ok()?;
    let mut lines = text.lines().map(str::to_owned);
    let was = lines.next()?;
    let exes: Vec<String> = lines.collect();
    (key(world, manifest, kept, &exes)? == was).then_some(exes)
}
