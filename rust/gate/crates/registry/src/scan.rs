// The registry's two questions of the real tree, asked by `karo-gate check tree-scans`: whether each kind has its modal file and no file is
// an orphan, and whether the record's item tags and the pop-ups agree. Each problem names its fix.

use std::path::{Path, PathBuf};

use crate::about::{
    about_feature, classes, compound_classes, modal_rel, parse_explanation, MODALS,
};
use crate::items::{resolve, restated, Pages, QUESTIONS};
use crate::kinds::{Registry, REGISTRIES};

// The entries of `dir`, sorted; none where it cannot be read.
fn entries(dir: &Path) -> Vec<PathBuf> {
    let read = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut out: Vec<PathBuf> = read.map(|e| e.path()).collect();
    out.sort();
    out
}

fn name(path: &Path) -> String {
    let last = path.file_name().unwrap_or_default();
    last.to_string_lossy().into_owned()
}

// Every kind of `registry` with no modal file, and every file no kind reads.
fn unmatched(root: &Path, registry: &Registry) -> Vec<String> {
    let want: Vec<String> = registry
        .kinds()
        .iter()
        .map(|(_, k)| modal_rel(registry, k.key))
        .collect();
    let dir = format!("{MODALS}/{}", registry.dir);
    let have: Vec<String> = entries(&root.join(&dir))
        .iter()
        .map(|p| format!("{dir}/{}", name(p)))
        .collect();
    let lost = want.iter().filter(|w| !have.contains(w)).map(|w| {
        format!("{w} is missing, though the registry holds its kind - write the kind's modal file, or drop the kind")
    });
    let orphan = have.iter().filter(|h| !want.contains(h)).map(|h| {
        format!("{h} is no kind's modal file - add its kind to the registry (rust/gate/crates/registry/src/kinds.rs), or remove the file")
    });
    lost.chain(orphan).collect()
}

// Every kind without its file and every file without its kind, and the first file that either registry refuses to load.
#[must_use]
pub fn files(root: &Path) -> Vec<String> {
    let mut out: Vec<String> = REGISTRIES.iter().flat_map(|r| unmatched(root, r)).collect();
    let loads = [classes(root), compound_classes(root)];
    out.extend(loads.into_iter().filter_map(|l| l.err().map(|e| e.message)));
    out
}

// Every file at any depth under `dir`.
fn walk(dir: &Path) -> Vec<PathBuf> {
    entries(dir)
        .into_iter()
        .flat_map(|p| if p.is_dir() { walk(&p) } else { vec![p] })
        .collect()
}

// The label check: every modal's Guesses reference names a tagged item, every tagged page's tags are sound, and no About states a tagged
// guess as a fact. A modal that does not parse is `files`' to name.
#[must_use]
pub fn labels(root: &Path) -> Vec<String> {
    let pages_read = entries(&root.join(QUESTIONS));
    if pages_read.is_empty() {
        return vec![format!(
            "no page stands under {QUESTIONS} - the repository's root resolved wrong"
        )];
    }
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    let mut out: Vec<String> = pages_read
        .iter()
        .flat_map(|p| l7r_gate_research::record::items::faults(&name(p), &read(p)))
        .collect();
    let mut pages = Pages::default();
    for file in walk(&root.join(MODALS)) {
        let called = name(&file);
        let parts = parse_explanation(Some(&read(&file)), &called);
        let Ok(kind) = parts.and_then(|p| about_feature(&called, &called, &p)) else {
            continue;
        };
        out.extend(restated(root, &kind, &mut pages));
        out.extend(resolve(root, kind).err().map(|e| e.message));
    }
    out
}

#[cfg(test)]
mod tests;
