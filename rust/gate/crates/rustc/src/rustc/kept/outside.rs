// What `rust/Cargo.toml` and `rust/Cargo.lock` say that no crate's own files do. A crate added, split or taken away writes its own
// entry in the lock and its line in the members, and so moved every crate's key: 74 of the 87 commits that changed either file from
// 2026-12-16 to 26 changed the workspace crates' entries alone. What such an entry says, its crate's manifest says too, and each key
// reads the manifests its crate builds from.
//
// WHO READS IT: the keys asked once cargo has built (`run_key.rs`) and the telling of a build (`alone.rs`). A check's first key
// (`verdict_key_with`) reads both files as before, so any change of either still asks cargo of every crate, and cargo, never this
// reading, says whether the crate's program is another.
//
// WHAT CARGO DOES OF IT, tried on cargo 1.87.0 (2026-12-26, a workspace of two crates, one built from the other): a third crate added
// leaves every unit of a test build fresh and the test binary the same byte for byte, and the lock's time moved leaves clippy's units
// fresh too.

use karo_base::sha256;

use super::super::changed::{items, member_line};

const MANIFEST: &str = "rust/Cargo.toml";
const LOCK: &str = "rust/Cargo.lock";
pub(super) const FILES: [&str; 2] = [MANIFEST, LOCK];

// The id of what `text`, the file at `path`, says beyond the workspace's own crates; none for a manifest holding a line of a form
// not read.
pub(in crate::rustc) fn id(path: &str, text: &str) -> Option<String> {
    let said = if path == LOCK {
        outside(text)
    } else {
        let mut said = items(text)?;
        said.retain(|(table, key), _| !member_line(table, key));
        format!("{said:?}")
    };
    Some(sha256::hex(said.as_bytes()))
}

// A lock without the entries of the workspace's crates, the ones that name no source. The blank line between two entries is left out
// with them: the last has none, and which is last moves with a crate's name.
fn outside(lock: &str) -> String {
    let mut parts = lock.split("[[package]]\n").map(str::trim_end);
    let head = parts.next().unwrap_or_default();
    let kept = parts.filter(|p| p.lines().any(|l| l.starts_with("source = ")));
    let said: Vec<&str> = std::iter::once(head).chain(kept).collect();
    said.join("\n")
}
