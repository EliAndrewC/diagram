//! A session loads the project's root instructions once (feature 383 amendment 6, FR-037, plan D40) - the port of
//! `tests/test_one_root_claude_md.py` by feature 449 T133, `ask:449-phase3-remainder` Q3.
//!
//! The GM, 2026-10-17: a session started in the checkout that works in its clone loaded CLAUDE.md twice - the checkout's at launch and
//! the clone's own copy, ~9k tokens, when it first touched a file there. `claudeMdExcludes` skips the clone's copy and leaves its nested
//! files to load where they are needed (specs/383 research R15).
//!
//! The paths come from the layout resolver (463 T042, `l7r_shared::layout`): today's trees stand under `/diagram/.clones/`, the develop
//! branch layout's under `/diagram/.worktrees/`, and the check asks the copies of the layout the tree stands in.

use std::path::{Path, PathBuf};

use l7r_shared::layout::Layout;

use super::super::rust_tooling::fnmatches;
use super::{read, root};

/// Today's clone, the layout a tree with no `.git` above it is checked as (a scratch copy of the tree, T133's proof of sameness).
const CLONE_COMMON: &str = "/diagram/.clones/diagram-performance/.git";

/// The layout of the tree at `at`, else today's clone's.
fn layout_at(at: &Path) -> Layout {
    Layout::of(at).unwrap_or_else(|| Layout::from_common(Path::new(CLONE_COMMON)))
}

/// The directory the layout's trees stand in: `/diagram/.clones` today, `/diagram/.worktrees` in the new layout.
fn trees_dir(layout: &Layout) -> PathBuf {
    let b1 = layout.role_tree("b1");
    b1.parent().map_or(b1.clone(), Path::to_path_buf)
}

/// The copies of the ROOT file a session must not load twice - the coordinator's tree's and a builder's tree's - and the files it
/// must still load once: the checkout's root and the coordinator's nested ones.
fn places(layout: &Layout) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let coordinator = layout.coordinator();
    let copies = vec![
        coordinator.join("CLAUDE.md"),
        layout.role_tree("b1").join("CLAUDE.md"),
    ];
    let mut kept = vec![layout.main_checkout().join("CLAUDE.md")];
    kept.extend(
        ["tests", "l7r/diagram", "research"]
            .iter()
            .map(|d| coordinator.join(d).join("CLAUDE.md")),
    );
    (copies, kept)
}

/// `claudeMdExcludes` of the settings, [] where it is absent.
fn excludes(settings: &str) -> Vec<String> {
    serde_json::from_str::<serde_json::Value>(settings)
        .ok()
        .and_then(|v| v.get("claudeMdExcludes").cloned())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// A glob over absolute paths where `*` stays within one directory, as the settings' globs do: the same number of parts, each matched
/// by `fnmatch`.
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
        let glob = trees_dir(layout).join("*/CLAUDE.md");
        out.push(format!("the clone's root CLAUDE.md loads beside the checkout's - add \"{}\" to claudeMdExcludes in .claude/settings.json", glob.display()));
    }
    out.extend(kept.iter().map(text).filter(|k| excluded(k, excludes)).map(|k| {
        format!("{k} is excluded, and only the clone's copy of the ROOT file is a duplicate - narrow claudeMdExcludes in .claude/settings.json")
    }));
    out
}

#[test]
fn in_the_develop_branch_layout_the_worktrees_copies_are_the_duplicates() {
    let dir = crate::checks::scratch("one-root-layout");
    let root = std::fs::canonicalize(&*dir).unwrap();
    let checkout = root.join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let entry = l7r_shared::builder_pool::Tree {
        tree: checkout.join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![l7r_shared::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_shared::builder_pool::write(&common, &[entry]).unwrap();
    let layout = l7r_shared::layout::Layout::from_common(&common);
    let at = |rel: &str| format!("{}/{rel}", checkout.display());
    // the new layout's own exclusion is enough, and the checkout's and the nested files stay loaded
    assert_eq!(
        problems(&[at(".worktrees/*/CLAUDE.md")], &layout),
        Vec::<String>::new()
    );
    // today's glob no longer covers the coordinator's copy: the message names the new glob
    let got = problems(&[at(".clones/*/CLAUDE.md")], &layout);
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
}

#[test]
fn the_clones_copy_of_the_root_claude_md_is_excluded_and_nothing_needed_once_is() {
    assert_eq!(
        problems(
            &excludes(&read(&root().join(".claude/settings.json"))),
            &layout_at(&root())
        ),
        Vec::<String>::new()
    );
}

/// The real settings' excludes, their `/diagram/` moved to `checkout`: the same globs as they would read in a scratch world.
fn rebased(excludes: &[String], checkout: &Path) -> Vec<String> {
    excludes
        .iter()
        .map(|e| match e.strip_prefix("/diagram/") {
            Some(rest) => format!("{}/{rest}", checkout.display()),
            None => e.clone(),
        })
        .collect()
}

#[test]
fn an_exclude_outside_the_mirror_is_kept_as_written() {
    let got = rebased(
        &["**/x".to_owned(), "/diagram/a".to_owned()],
        Path::new("/c"),
    );
    assert_eq!(got, ["**/x", "/c/a"]);
}

#[test]
fn the_real_settings_exclude_the_worktrees_copy_once_the_coordinator_is_registered() {
    // 463 T80: step 8 names the coordinator at `/diagram/.worktrees/coordinator`; the real settings must already cover its copy
    let dir = crate::checks::scratch("one-root-real-layout");
    let checkout = std::fs::canonicalize(&*dir).unwrap().join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let entry = l7r_shared::builder_pool::Tree {
        tree: checkout.join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![l7r_shared::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_shared::builder_pool::write(&common, &[entry]).unwrap();
    let layout = Layout::from_common(&common);
    let real = excludes(&read(&root().join(".claude/settings.json")));
    assert_eq!(
        problems(&rebased(&real, &checkout), &layout),
        Vec::<String>::new()
    );
    // and today's clones stay excluded beside them
    assert_eq!(
        problems(&real, &layout_at(Path::new("/nonexistent-463-t80"))),
        Vec::<String>::new()
    );
}

#[test]
fn a_seeded_exclusion_is_caught() {
    assert_eq!(excludes("{}"), Vec::<String>::new());
    assert_eq!(excludes("not json"), Vec::<String>::new());
    // a path with no `.git` above it is checked as today's clone
    let today = layout_at(Path::new("/nonexistent-463-t042"));
    let real = excludes(r#"{"claudeMdExcludes": ["/diagram/.clones/*/CLAUDE.md"]}"#);
    assert_eq!(problems(&real, &today), Vec::<String>::new());
    assert_eq!(problems(&[], &today), ["the clone's root CLAUDE.md loads beside the checkout's - add \"/diagram/.clones/*/CLAUDE.md\" to claudeMdExcludes in .claude/settings.json"]);
    let wide = [
        "/diagram/*.md".to_owned(),
        "/diagram/.clones/*/tests/CLAUDE.md".to_owned(),
    ];
    let got = problems(&wide, &today);
    assert_eq!(got.len(), 3, "{got:?}");
    assert!(
        got[1].starts_with("/diagram/CLAUDE.md is excluded")
            && got[2]
                .starts_with("/diagram/.clones/diagram-performance/tests/CLAUDE.md is excluded")
    );
}
