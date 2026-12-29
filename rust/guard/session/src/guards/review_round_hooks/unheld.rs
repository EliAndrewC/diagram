// PROCESS: `LATER_ROUND_READS_DIFF`
//
// The files of a feature directory that its snapshot does not hold, being of another kind or over the size. Each one's digest is
// kept beside the snapshot, so a later round names those that changed, whose text the diff cannot show.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const RECORD: &str = "unheld.json";

// Each file the snapshot of `feature_dir` leaves out, with its digest.
fn digests(feature_dir: &Path) -> BTreeMap<PathBuf, String> {
    let left_out = super::walked(feature_dir).1;
    left_out
        .into_iter()
        .map(|rel| {
            let digest = digest_of(&feature_dir.join(&rel));
            (rel, digest)
        })
        .collect()
}

fn digest_of(path: &Path) -> String {
    karo_os::sha1::hex(&std::fs::read(path).unwrap_or_default())
}

// Writes the record in `state`, where the snapshot is. The old one goes first, so that a failed write leaves none and not a
// stale one.
pub(super) fn keep(feature_dir: &Path, state: &Path) {
    let path = state.join(RECORD);
    let _ = std::fs::remove_file(&path);
    let text = serde_json::to_vec(&digests(feature_dir)).unwrap_or_default();
    let _ = karo_os::file_swap::put(&path, &text);
}

// Each file left out of the snapshot in `state` that is not as it was then, with what became of it. One that was held then and is
// not now is in the diff, its old text being kept. A snapshot taken before the record was kept cannot tell, and says so.
// PROCESS: LATER_ROUND_READS_DIFF.unheld_named
pub(super) fn changed(state: &Path, feature_dir: &Path) -> BTreeMap<PathBuf, &'static str> {
    let now = digests(feature_dir);
    let kept = std::fs::read(state.join(RECORD))
        .ok()
        .and_then(|text| serde_json::from_slice::<BTreeMap<PathBuf, String>>(&text).ok());
    let snap = state.join("snapshot");
    let fresh = if kept.is_some() {
        "new"
    } else {
        "not known whether it changed"
    };
    let before = kept.unwrap_or_default();
    let mut out: BTreeMap<PathBuf, &'static str> = now
        .into_keys()
        .filter(|rel| !before.contains_key(rel) && !snap.join(rel).is_file())
        .map(|rel| (rel, fresh))
        .collect();
    for (rel, digest) in before {
        let path = feature_dir.join(&rel);
        if !path.is_file() {
            out.insert(rel, "removed");
        } else if digest_of(&path) != digest {
            out.insert(rel, "changed");
        }
    }
    out
}

// The list a later round's reviewer is given after the diff; empty where no such file changed.
pub(super) fn told(changed: &BTreeMap<PathBuf, &'static str>) -> String {
    if changed.is_empty() {
        return String::new();
    }
    let rows: String = changed
        .iter()
        .map(|(rel, what)| format!("\n- {} ({what})", rel.display()))
        .collect();
    format!("\n\n=== Changed files the diff cannot show ===\n\nThe snapshot holds no earlier text of these. Read one where an item or a changed passage rests on it:\n{rows}")
}
