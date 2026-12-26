// A session loads the project's root instructions once.
//
// A session started in the checkout that works in a tree under it would load CLAUDE.md twice: the checkout's at launch, and the tree's own
// copy, thousands of tokens, when it first touches a file there. `claudeMdExcludes` skips the tree's copy and leaves its nested files to
// load where they are needed.
//
// The paths come from the layout resolver (`l7r_text::layout`): every tree stands under the checkout's `.worktrees/`, and the check takes
// the copies' paths from the layout of the tree it runs in.

use std::path::{Path, PathBuf};

use l7r_text::layout::{Layout, WORKTREES};

use super::super::rust_tooling::fnmatches;
use super::read;

// The checkout that a tree with no `.git` above it, such as a scratch copy of the files, is checked as.
const CHECKOUT: &str = "/diagram";

// The checkout's own layout, its coordinator's tree at `.worktrees/coordinator`, the registry not read.
fn checkout_layout() -> Layout {
    let checkout = Path::new(CHECKOUT);
    Layout::moving_in(
        &checkout.join(".git"),
        &checkout.join(WORKTREES).join("coordinator"),
    )
}

// The layout of the tree at `at`, else the checkout's.
fn layout_at(at: &Path) -> Layout {
    Layout::of(at).unwrap_or_else(checkout_layout)
}

// The copies of the ROOT file a session must not load twice - the coordinator's tree's and a builder's tree's - and the files it
// must still load once: the checkout's root and the coordinator's nested ones.
fn places(layout: &Layout) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let coordinator = layout.coordinator();
    let copies = vec![
        coordinator.join("CLAUDE.md"),
        layout.role_tree("b1").join("CLAUDE.md"),
    ];
    let mut kept = vec![layout.main_checkout().join("CLAUDE.md")];
    kept.extend(
        ["tests", "l7r/diagram", "research", "map-data"]
            .iter()
            .map(|d| coordinator.join(d).join("CLAUDE.md")),
    );
    (copies, kept)
}

// `claudeMdExcludes` of the settings, [] where it is absent.
fn excludes(settings: &str) -> Vec<String> {
    serde_json::from_str::<serde_json::Value>(settings)
        .ok()
        .and_then(|v| v.get("claudeMdExcludes").cloned())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

// A glob over absolute paths where `*` stays within one directory, as the settings' globs do: the same number of parts, each matched by
// itself.
fn matches(path: &str, pattern: &str) -> bool {
    let (parts, globs): (Vec<&str>, Vec<&str>) =
        (path.split('/').collect(), pattern.split('/').collect());
    parts.len() == globs.len() && parts.iter().zip(&globs).all(|(a, b)| fnmatches(a, b))
}

fn excluded(path: &str, excludes: &[String]) -> bool {
    excludes.iter().any(|p| matches(path, p))
}

fn problems(excludes: &[String], layout: &Layout) -> Vec<String> {
    let (copies, kept) = places(layout);
    let text = |p: &PathBuf| p.display().to_string();
    let mut out = Vec::new();
    if copies.iter().any(|c| !excluded(&text(c), excludes)) {
        let glob = layout.trees_dir().join("*/CLAUDE.md");
        out.push(format!("a tree's root CLAUDE.md loads beside the checkout's - add \"{}\" to claudeMdExcludes in .claude/settings.json", glob.display()));
    }
    out.extend(kept.iter().map(text).filter(|k| excluded(k, excludes)).map(|k| {
        format!("{k} is excluded, and only a tree's copy of the ROOT file is a duplicate - narrow claudeMdExcludes in .claude/settings.json")
    }));
    out
}

// The scan: the settings exclude each tree's copy of the root file and nothing else, by the layout of the tree at `root`, and by the
// checkout's own with its coordinator's tree registered at `.worktrees/coordinator`.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let excludes = excludes(&read(&root.join(".claude/settings.json")));
    let mut bad = problems(&excludes, &layout_at(root));
    let checkout = problems(&excludes, &checkout_layout());
    let more: Vec<String> = checkout.into_iter().filter(|c| !bad.contains(c)).collect();
    bad.extend(more);
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    // A scratch checkout whose registry names its coordinator's tree at `.worktrees/coordinator`: the scratch directory held, the checkout and its layout.
    fn registered(name: &str) -> (impl Drop, PathBuf, Layout) {
        let dir = crate::checks::scratch(name);
        let checkout = std::fs::canonicalize(&*dir).unwrap().join("diagram");
        let common = checkout.join(".git");
        std::fs::create_dir_all(&common).unwrap();
        let entry = l7r_text::builder_pool::Tree {
            tree: checkout.join(WORKTREES).join("coordinator"),
            feature: String::new(),
            tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        };
        l7r_text::builder_pool::write(&common, &[entry]).unwrap();
        let layout = Layout::from_common(&common);
        (dir, checkout, layout)
    }

    #[test]
    fn the_worktrees_copies_are_the_duplicates() {
        let (_dir, checkout, layout) = registered("one-root-layout");
        let at = |rel: &str| format!("{}/{rel}", checkout.display());
        // the worktrees' own exclusion is enough, and the checkout's and the nested files stay loaded
        assert_eq!(
            problems(&[at(".worktrees/*/CLAUDE.md")], &layout),
            Vec::<String>::new()
        );
        // with no exclusion the coordinator's copy loads twice: the message names the worktrees' glob
        let got = problems(&[], &layout);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains(&at(".worktrees/*/CLAUDE.md")), "{got:?}");
        let wide = [at("*.md"), at(".worktrees/*/research/CLAUDE.md")];
        let got = problems(&wide, &layout);
        assert_eq!(got.len(), 3, "{got:?}");
        let named = (
            got[1].starts_with(&at("CLAUDE.md is excluded")),
            got[2].starts_with(&at(".worktrees/coordinator/research/CLAUDE.md is excluded")),
        );
        assert_eq!(named, (true, true), "{got:?}");
        // the map data's own index stays loaded at its new place
        let moved = [
            at(".worktrees/*/CLAUDE.md"),
            at(".worktrees/*/map-data/CLAUDE.md"),
        ];
        assert_eq!(problems(&moved, &layout).len(), 1);
    }

    #[test]
    fn a_seeded_exclusion_is_caught() {
        assert_eq!(excludes("{}"), Vec::<String>::new());
        assert_eq!(excludes("not json"), Vec::<String>::new());
        // a path with no `.git` above it is checked as the checkout `/diagram`
        let checkout = layout_at(Path::new("/nonexistent-463-t042"));
        let real = excludes(r#"{"claudeMdExcludes": ["/diagram/.worktrees/*/CLAUDE.md"]}"#);
        assert_eq!(problems(&real, &checkout), Vec::<String>::new());
        assert_eq!(problems(&[], &checkout), ["a tree's root CLAUDE.md loads beside the checkout's - add \"/diagram/.worktrees/*/CLAUDE.md\" to claudeMdExcludes in .claude/settings.json"]);
        let wide = [
            "/diagram/*.md".to_owned(),
            "/diagram/.worktrees/*/tests/CLAUDE.md".to_owned(),
        ];
        let got = problems(&wide, &checkout);
        assert_eq!(got.len(), 3, "{got:?}");
        assert!(
            got[1].starts_with("/diagram/CLAUDE.md is excluded")
                && got[2]
                    .starts_with("/diagram/.worktrees/coordinator/tests/CLAUDE.md is excluded")
        );
    }
}
