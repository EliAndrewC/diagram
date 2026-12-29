// The likely root of a repair's red crates. One shared crate's error turns every crate built on it red, and a wake that names each
// alone hides which to mend. Where every red crate but one builds on that one by path, directly or through others, as
// `Cargo.toml`'s `path = "..."` dependencies say, that one is named, so that the fix-up's builder mends it first. Only a red crate
// is named: one that is not red has no error of its own to mend, and naming it would guess at the cause. The manifests are read as
// text, with no `cargo metadata` run, the algorithmically easier route.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

// The directories of the red crates that `units` name: those of a crate's `lint` or `format` unit that hold a `Cargo.toml` in
// `tree`.
fn crates(tree: &Path, units: &[String]) -> BTreeSet<String> {
    units
        .iter()
        .filter_map(|u| {
            u.strip_suffix(" lint")
                .or_else(|| u.strip_suffix(" format"))
        })
        .flat_map(|dirs| dirs.split(", "))
        .filter(|d| !d.contains(' ') && tree.join(d).join("Cargo.toml").is_file())
        .map(str::to_owned)
        .collect()
}

// `path` with its `.` and `..` resolved without touching the disk.
fn normal(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

// The crate directories (relative to `tree`) that crate `dir` builds on by path, directly or through others.
fn depends(tree: &Path, dir: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut todo = vec![dir.to_owned()];
    while let Some(at) = todo.pop() {
        let text = std::fs::read_to_string(tree.join(&at).join("Cargo.toml")).unwrap_or_default();
        for rest in text.split("path").skip(1) {
            let Some(quoted) = rest.trim_start().strip_prefix('=') else {
                continue;
            };
            let Some(value) = quoted
                .trim_start()
                .strip_prefix('"')
                .and_then(|v| v.split('"').next())
            else {
                continue;
            };
            let dep = normal(&Path::new(&at).join(value));
            let dep = dep.to_string_lossy().into_owned();
            if dep != dir
                && tree.join(&dep).join("Cargo.toml").is_file()
                && found.insert(dep.clone())
            {
                todo.push(dep);
            }
        }
    }
    found
}

// The one red crate of `units` that every other red crate builds on, where two or more are red and there is one. There is at most
// one: two such crates would build on each other.
pub fn of(tree: &Path, units: &[String]) -> Option<String> {
    let red = crates(tree, units);
    if red.len() < 2 {
        return None;
    }
    let deps: Vec<(&String, BTreeSet<String>)> =
        red.iter().map(|c| (c, depends(tree, c))).collect();
    red.iter()
        .find(|root| {
            deps.iter()
                .all(|(c, d)| c == root || d.contains(root.as_str()))
        })
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use karo_gate_core::ci::fixtures::{put, scratch};
    use std::fmt::Write as _;

    // A tree of crates, each `(dir, its path dependencies)`.
    fn tree(crates: &[(&str, &[&str])]) -> karo_os::tempdir::TempDir {
        let t = scratch("lane-root");
        for (dir, deps) in crates {
            let lines = deps.iter().fold(String::new(), |mut out, d| {
                let _ = writeln!(
                    out,
                    "x_{} = {{ path = \"{d}\" }}",
                    d.replace(['.', '/'], "")
                );
                out
            });
            put(
                t.path(),
                &format!("{dir}/Cargo.toml"),
                &format!("[package]\nname = \"x\"\n\n[dependencies]\n{lines}\n[[bin]]\npath = \"src/main.rs\"\n"),
            );
        }
        t
    }

    fn units(u: &[&str]) -> Vec<String> {
        u.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn every_red_crate_building_on_one_red_crate_names_it_through_a_chain_too() {
        let t = tree(&[
            ("lib", &[]),
            ("a", &["../lib"]),
            ("b", &["../a"]),
            ("c/d", &["../../lib"]),
        ]);
        let red = units(&[
            "a lint",
            "lib lint",
            "b lint",
            "c/d lint",
            "lib/x.rs cover-run",
        ]);
        assert_eq!(of(t.path(), &red), Some("lib".to_owned()));
    }

    #[test]
    fn no_root_where_a_red_crate_builds_on_none_of_the_others_or_one_crate_alone_is_red() {
        let t = tree(&[("lib", &[]), ("a", &["../lib"]), ("z", &[])]);
        assert_eq!(
            of(t.path(), &units(&["lib lint", "a lint", "z lint"])),
            None
        );
        assert_eq!(of(t.path(), &units(&["lib lint"])), None);
        // the shared crate not red: nothing named, though both build on it
        let t = tree(&[("lib", &[]), ("a", &["../lib"]), ("b", &["../lib"])]);
        assert_eq!(of(t.path(), &units(&["a lint", "b format"])), None);
    }

    #[test]
    fn a_several_crate_unit_and_a_directory_without_a_manifest_are_read_as_they_stand() {
        let t = tree(&[("lib", &[]), ("a", &["./../lib"]), ("b", &["../lib"])]);
        let red = units(&["lib, a, b lint", "gone lint", "a, b, c (+2 more) lint"]);
        assert_eq!(of(t.path(), &red), Some("lib".to_owned()));
    }

    // A unit named from `./`, a `path` that no `=` follows and a path value not in double quotes: the directory's `.` is dropped,
    // and the word and the value are passed over.
    #[test]
    fn a_dotted_crate_a_bare_path_word_and_an_unquoted_path_are_read_as_they_stand() {
        let t = tree(&[("lib", &[]), ("a", &["../lib"])]);
        put(
            t.path(),
            "b/Cargo.toml",
            "[package]\nname = \"xpath\"\n\n[dependencies]\nx_lib = { path = \"../lib\" }\nx_a = { path = '../a' }\n",
        );
        let red = units(&["./a lint", "lib lint", "b lint"]);
        assert_eq!(of(t.path(), &red), Some("lib".to_owned()));
        assert_eq!(depends(t.path(), "b"), BTreeSet::from(["lib".to_owned()]));
    }
    // Two ways to one crate read it once, and a crate built on itself through another ends.
    #[test]
    fn a_crate_met_by_two_ways_is_read_once_and_one_built_on_itself_ends() {
        let t = tree(&[
            ("lib", &["../a"]),
            ("x", &["../lib"]),
            ("y", &["../lib"]),
            ("a", &["../x", "../y"]),
        ]);
        let on: Vec<String> = depends(t.path(), "a").into_iter().collect();
        assert_eq!(on, ["lib", "x", "y"]);
    }
}
