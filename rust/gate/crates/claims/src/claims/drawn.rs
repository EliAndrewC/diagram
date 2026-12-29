// Owes a claim on a building procedure a fresh check when the code that draws it changes.
//
// A claim of `map-data/buildings/drawing.md` or `map-data/buildings/programs/magistracies.md` is fingerprinted by its section's text and
// its pages, never by the Rust that draws the section. By those alone, a claim judged DRIFTED with `fix: code` would stand in `make
// claims-report` after the code was mended, since nothing the index reads would have moved. So such a finding's row keeps a digest of
// the building-map engine's sources (`drawn`), and the claim is owed again when the digest differs. The price is that every such
// finding is judged once more after any change under `rust/building_maps/src`, whether or not the change draws its section.

use std::path::Path;

use karo_base::sha256;
use serde_json::Value;

use super::index::field;

// The reason given when such a finding is owed again.
pub const DRAWN: &str = "the code that draws it changed since the finding";
// The sources that draw the procedure sections' plans.
const ENGINE: &str = "rust/building_maps/src";

fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

// A fingerprint of the building-map engine's sources under `root`: the path and bytes of every `.rs` file.
pub fn drawn_by(root: &Path) -> String {
    let mut files = Vec::new();
    walk(&root.join(ENGINE), &mut files);
    let mut all = Vec::new();
    for f in files {
        all.extend_from_slice(
            f.strip_prefix(root)
                .unwrap_or(&f)
                .to_string_lossy()
                .as_bytes(),
        );
        all.push(0);
        all.extend(std::fs::read(&f).unwrap_or_default());
        all.push(0);
    }
    sha256::hex(&all).chars().take(16).collect()
}

// Does a finding's row keep the engine it was judged against? Only a DRIFTED whose note says that the code is what must change.
pub fn keeps(verdict: &str, note: &str) -> bool {
    verdict == "DRIFTED" && note.contains("fix: code")
}

// Is `was` such a finding, judged against an engine that has changed since?
pub fn moved(was: &Value, root: &Path) -> bool {
    keeps(field(was, "verdict"), field(was, "note"))
        && was
            .get("drawn")
            .and_then(Value::as_str)
            .is_some_and(|d| d != drawn_by(root))
}

#[cfg(test)]
mod tests {
    use super::{drawn_by, moved};
    use serde_json::json;

    #[test]
    fn a_section_s_code_fix_drift_is_owed_again_when_the_engine_moves() {
        let root = crate::checks::scratch("claims-drawn");
        let put = |rel: &str, text: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        // the section says the porch is drawn 8 by 6 ft, and the code is what must be mended
        put(
            "rust/building_maps/src/compound/layout.rs",
            "const GENKAN: (f64, f64) = (8.0, 6.0);\n",
        );
        put("rust/building_maps/src/notes.md", "not code\n");
        let at = drawn_by(&root);
        let known = json!({"verdict": "DRIFTED", "note": "known (417 T33): the porch is drawn 8 by 6 ft; fix: code; effect: a short porch", "drawn": at});
        assert!(!moved(&known, &root));
        put("rust/building_maps/src/notes.md", "still not code\n");
        assert!(!moved(&known, &root));
        // the code is mended: the finding is owed again, though no section or page moved
        put(
            "rust/building_maps/src/compound/layout.rs",
            "const GENKAN: (f64, f64) = (12.0, 9.0);\n",
        );
        assert!(moved(&known, &root));
        // not owed again: a finding whose claim is what must change, a pass, and a row that keeps no digest
        for other in [
            json!({"verdict": "DRIFTED", "note": "reads loosely; fix: claim; effect: none", "drawn": at}),
            json!({"verdict": "IN-STEP", "note": "fine", "drawn": at}),
            json!({"verdict": "DRIFTED", "note": "known (417 T33): x; fix: code; effect: y"}),
        ] {
            assert!(!moved(&other, &root), "{other}");
        }
    }
}
