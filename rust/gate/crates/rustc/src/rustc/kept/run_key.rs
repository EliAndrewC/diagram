// The keys of a run over built binaries (moved out of `kept.rs` by 477 T122, which added [`keyed`]'s choice): the binary key's
// ([`run_key`]), the coverage run's by its instrumented binary ([`Covered`], 462 T574), and the readers' `whole-binary` key
// (`readers::own_key`).

use std::path::{Path, PathBuf};

use l7r_base::sha256;

use super::stood::{keep_line, kept_lines, line_of, now};
use super::{
    declared_reads, hash_file, inputs, kept_path, rel_dir, under, Kept, Reads, World, WORKSPACE,
};

// A run's key over built binaries: `tag`, the compiler, each binary's bytes, and every input of the crate's tests but its Rust
// sources - which the binaries are - and all of what it declares it reads ([`binary_key`]'s, and the coverage run's, 462 T574).
pub(super) fn run_key(
    root: &Path,
    manifest: &Path,
    kept: &Kept,
    tag: &str,
    exes: &[&Path],
) -> String {
    keyed(root, manifest, kept, (tag, exes), true)
}

// [`run_key`], its declared reads hashed where `with_reads`, left out where not (`readers::own_key`, 477 T122) but for the crate's
// own files and the workspace's manifests, which any of its tests may read, though `"."` declares them too.
pub(super) fn keyed(
    root: &Path,
    manifest: &Path,
    kept: &Kept,
    (tag, exes): (&str, &[&Path]),
    with_reads: bool,
) -> String {
    let mut hash: Vec<u8> = format!("{tag}\n{}\n", kept.compiler).into_bytes();
    for exe in exes {
        hash.extend(format!("{}\n", hash_file(exe)).into_bytes());
    }
    let declared = declared_reads(manifest);
    let own = rel_dir(manifest, root);
    for (path, id) in inputs(root, manifest, Reads::Tests, &kept.all, &kept.ids) {
        let mine = (path.starts_with(own.as_str()) && !super::super::changed::notes(path))
            || WORKSPACE.contains(&path);
        let read = declared.iter().any(|d| under(path, d));
        let rust = crate::checks::has_ext(path, "rs");
        if (with_reads && read) || (!read && !rust) || (!rust && mine) {
            hash.extend(format!("{path} {id}\n").into_bytes());
        }
    }
    sha256::hex(&hash)
}

// PROCESS: COVERAGE_FLOOR_FULL.clean_result_stands
// A COVERAGE RUN KEPT BY ITS INSTRUMENTED BINARY (462 T574, the sound form of 462 T572): asked after the coverage build, where the
// crate's coverage key moved. Its key is [`run_key`] over the instrumented test binary the build named; one among the last eight
// that passed coverage clean stands, so the crate runs no test and no report - the run reads nothing else the key leaves out: its
// lines are the binary's coverage map, its tests the binary's code. WHY (measured 2026-11-28 in diagram-backlog-t269, the sha256 of
// each crate's newest instrumented test binary before and after): a body edit of `l7r_shared`'s `lane_wake::runner_lives` left 29
// of 35 instrumented binaries byte for byte the same, while every one of the 34 owed crates ran its tests and report again, 91 s
// wall of a 351 s cover step. A fresh run (`L7R_RUST_FRESH`) stands on nothing, and still keeps what it finds clean.
pub(in super::super) struct Covered {
    at: Option<PathBuf>,
    kept: Vec<String>,
    key: String,
}

impl Covered {
    // The instrumented binary `exe`'s kept result for `manifest`, and whether it stands.
    pub(in super::super) fn ask(
        world: &World,
        manifest: &Path,
        kept: &Kept,
        exe: &Path,
    ) -> (Self, bool) {
        let at = kept_path(&kept.git_dir, "cover-binary", manifest);
        let covered = Covered {
            kept: kept_lines(at.as_deref()),
            at,
            key: run_key(&world.root, manifest, kept, "cover-binary", &[exe]),
        };
        let stands = !world.no_reuse
            && covered.at.is_some()
            && line_of(&covered.kept, &covered.key).is_some();
        (covered, stands)
    }

    // A clean coverage run: its binary's key kept.
    pub(in super::super) fn keep(self) {
        keep_line(self.at.as_deref(), self.kept, Some(self.key), Some(now()));
    }
}
