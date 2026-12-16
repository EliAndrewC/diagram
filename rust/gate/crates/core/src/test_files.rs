// The test files of code files (485 T169, moved here from `check process-idents`' `tested.rs`, 485 T131): what the checked rule
// `tested_behaviors_stated` reads a card's rules from, and what `make task-add`'s conversion queue entry lists in its `files=`, so
// the close-out's scope takes a comment naming a rule in a test file as one the task declared - 485 T140 added
// builder_confine_hooks/tests.rs and spec_commit_hooks/tests.rs by hand. A `.rs` file's own `#[test]`s, its module's `tests.rs` and
// `tests/` directory, its parent's `tests/<stem>.rs`, and for a guard's file (`rust/guard/src/guards/<guard>`) its suite
// `tests/hooks/test-<guard>.sh`.

use std::path::{Path, PathBuf};

// The guards' own directory: a file under it has a suite under `tests/hooks/`.
const GUARDS: &str = "rust/guard/src/guards/";

// The test files of `code` (paths from `root`) that stand under `root`, each once, in the order found.
#[must_use]
pub fn of(root: &Path, code: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |rel: String| {
        if root.join(&rel).is_file() && !out.contains(&rel) {
            out.push(rel);
        }
    };
    for file in code {
        if let Some(guard) = file.strip_prefix(GUARDS) {
            let name = guard.split('/').next().unwrap_or_default();
            add(format!(
                "tests/hooks/test-{}.sh",
                name.trim_end_matches(".rs").replace('_', "-")
            ));
        }
        let Some(stem) = file.strip_suffix(".rs") else {
            continue;
        };
        if std::fs::read_to_string(root.join(file)).is_ok_and(|t| t.contains("#[test]")) {
            add(file.clone());
        }
        let path = Path::new(stem);
        let parent = path.parent().unwrap_or(Path::new(""));
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let module = if ["mod", "lib", "main"].contains(&name.as_ref()) {
            parent.to_path_buf()
        } else {
            path.to_path_buf()
        };
        add(module.join("tests.rs").display().to_string());
        let mut under = Vec::new();
        rs_files(&root.join(module.join("tests")), &mut under);
        for p in under {
            add(p.strip_prefix(root).unwrap_or(&p).display().to_string());
        }
        add(parent
            .join("tests")
            .join(format!("{name}.rs"))
            .display()
            .to_string());
    }
    out
}

// Every `.rs` file under `dir`, sorted.
fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::of;

    // Each place a test file stands, each once; a file with no tests of its own and a missing place bring nothing.
    #[test]
    fn a_code_file_s_test_files_are_found_in_each_place_once() {
        let dir = std::env::temp_dir().join(format!("l7r-core-test-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (rel, text) in [
            ("rust/a/cites.rs", "#[test]\nfn t() {}\n"),
            ("rust/a/cites/tests.rs", ""),
            ("rust/a/cites/tests/deep/more.rs", ""),
            ("rust/a/cites/tests/notes.md", ""),
            ("rust/a/tests/cites.rs", ""),
            ("rust/m/mod.rs", ""),
            ("rust/m/tests.rs", ""),
            ("rust/guard/src/guards/no_poll_hooks/check.rs", ""),
            ("tests/hooks/test-no-poll-hooks.sh", ""),
            ("rust/quiet.rs", ""),
        ] {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        let code: Vec<String> = [
            "rust/a/cites.rs",
            "rust/m/mod.rs",
            "rust/guard/src/guards/no_poll_hooks/check.rs",
            "rust/quiet.rs",
            "docs/x.md",
            "rust/a/cites.rs",
        ]
        .map(str::to_owned)
        .into();
        assert_eq!(
            of(&dir, &code),
            [
                "rust/a/cites.rs",
                "rust/a/cites/tests.rs",
                "rust/a/cites/tests/deep/more.rs",
                "rust/a/tests/cites.rs",
                "rust/m/tests.rs",
                "tests/hooks/test-no-poll-hooks.sh",
            ]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
