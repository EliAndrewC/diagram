// The checklist tag (feature 479 T07; spec FR-013, SC-006; plan D15): a checklist carries `<!-- PROCESS: <IDENT> -->` for the
// process it encapsulates, and one with no tag is refused, but for those standing untagged when T07 landed, listed in the baseline.
//
// A checklist, for the check: a file named `*checklist*.md` under `docs/`, `.tooling/` or `.specify/`, or a `self-assessment.md` anywhere, every
// tracked file and every untracked one git does not ignore, but no link: the file it names is judged where it stands (496 T18). A tag is any citation the file's Markdown form reads (`cite.rs`): an
// ident, `GUESS` or `NONE`. A checklist outside `CITED` (one under `.tooling/` or `.specify/`, an ident's `self-assessment.md`) has its citations
// handed back to be judged as every other citation is, so its tag cannot dangle where the walk does not reach.
//
// THE BASELINE (`docs/settings/process-citation-baseline.jsonl`, D13's, shared with the settings' rows of T06): a checklist's row is
// `{"kind": "checklist", "file": <path>}`; a row of any other kind is not this module's. It only shrinks: a row whose checklist is
// now tagged or gone is refused (take the line out), and so is a row the merge base's copy lacks (at a hand-in, the base it names,
// `l7r_gate_core::delta_base`, as `gm_attributions` reads it); a baseline the base has none of is the first one, free.

use std::collections::BTreeSet;
use std::path::Path;

use super::cite::{self, Citation, CITED};
use crate::checks::{git_text, git_z};

// The baseline of what stood uncited when its rule landed (plan D13), its checklist rows T07's.
pub(super) const BASELINE: &str = "docs/settings/process-citation-baseline.jsonl";
// A checklist row's `kind`.
const KIND: &str = "checklist";
// The fix an untagged checklist is told.
const FIX: &str = "tag it with an HTML comment naming the ident of the process it encapsulates, or GUESS where no ident stands yet (docs/process/process-idents.md, \"Checklists\")";

// What the checklists came to: the citations of those `CITED` does not reach, and the counts a summary names.
pub(super) struct Checklists {
    // The citations of checklists outside `CITED`, for the caller to judge.
    pub cited: Vec<Citation>,
    // The checklists found.
    pub found: usize,
    // Those untagged and listed in the baseline.
    pub baselined: usize,
}

// Whether `path` is a checklist (plan D15).
fn is_checklist(path: &str) -> bool {
    let base = path.rsplit('/').next().unwrap_or(path);
    base == "self-assessment.md"
        || (Path::new(base)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            && base.contains("checklist")
            && ["docs/", ".tooling/", ".specify/"]
                .iter()
                .any(|top| path.starts_with(top)))
}

// Whether `path` lies under one of `CITED`, where the walk reads its citations already.
fn walked(path: &str) -> bool {
    CITED
        .iter()
        .any(|c| path == *c || path.starts_with(&format!("{c}/")))
}

// The checklist rows of a baseline's text.
fn rows(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["kind"].as_str() == Some(KIND))
        .filter_map(|v| v["file"].as_str().map(str::to_owned))
        .collect()
}

// The merge base's checklist rows, where the base has a baseline; at a hand-in, the base it names (461 T37).
fn base_rows(root: &Path) -> Option<BTreeSet<String>> {
    let base = l7r_gate_core::delta_base::named(root)
        .unwrap_or_else(|| git_text(root, &["merge-base", "HEAD", "origin/main"]));
    let spec = format!("{}:{BASELINE}", base.trim());
    if base.trim().is_empty() || git_text(root, &["cat-file", "-t", &spec]).trim() != "blob" {
        return None;
    }
    Some(rows(&git_text(root, &["show", &spec])))
}

// Every checklist at `root` judged: each problem pushed onto `problems`.
pub(super) fn judge(root: &Path, problems: &mut Vec<String>) -> Checklists {
    let mut paths = git_z(
        root,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            "docs",
            ".tooling",
            ".specify",
            ":(glob)**/self-assessment.md",
        ],
    )
    .unwrap_or_default();
    paths.retain(|p| is_checklist(p) && !root.join(p).is_symlink());
    paths.sort();
    paths.dedup();
    let listed = rows(&std::fs::read_to_string(root.join(BASELINE)).unwrap_or_default());
    let mut out = Checklists {
        cited: Vec::new(),
        found: 0,
        baselined: 0,
    };
    let mut untagged = BTreeSet::new();
    for path in &paths {
        let Ok(text) = std::fs::read_to_string(root.join(path)) else {
            continue;
        };
        out.found += 1;
        let citations = cite::of(path, &text);
        if citations.is_empty() {
            untagged.insert(path.clone());
            if listed.contains(path) {
                out.baselined += 1;
            } else {
                problems.push(format!("{path} is a checklist with no PROCESS tag - {FIX}"));
            }
        }
        if !walked(path) {
            out.cited.extend(citations);
        }
    }
    let present: BTreeSet<&String> = paths.iter().filter(|p| root.join(p).is_file()).collect();
    for file in listed.difference(&untagged) {
        let now = if present.contains(file) {
            "now carries its tag"
        } else {
            "is no longer found"
        };
        problems.push(format!(
            "{BASELINE} lists the checklist {file}, which {now} - take its line out (the baseline only shrinks)"
        ));
    }
    if let Some(base) = base_rows(root) {
        for file in listed.difference(&base) {
            problems.push(format!(
                "{BASELINE} gained the checklist {file}, which the merge base's copy does not list - the baseline only shrinks: take the line out and {FIX}"
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests;
