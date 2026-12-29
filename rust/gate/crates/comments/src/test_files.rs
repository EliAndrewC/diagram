// Where the tests of a code file stand. The check `process-idents` reads the rules a card's tests assert from them ([`of`], in the
// working tree), and a conversion's scope holds them beside the files citing its ident ([`at`], in a commit: `ident_scope.rs`), so
// that its close-out may change a comment naming a rule in a test file too.
//
// They are a `.rs` file's own `#[test]`s, its module's `tests.rs` and `tests/` directory, its parent's `tests/<stem>.rs`, and for a
// guard's file ([`guard`]) its suite `tests/hooks/test-<guard>.sh`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use karo_gate_core::record::repo::{git_out, git_show};

// The guard a file belongs to, by which its suite under `tests/hooks/` is named: the first name under `src/guards/` in any crate of
// `rust/guard/` or in the package of the project's own guards, so that a guard moved to another crate keeps its suite.
fn guard(file: &str) -> Option<&str> {
    let own = || file.strip_prefix(karo_project::here().folder("guards")?);
    let within = file.strip_prefix("rust/guard/").or_else(own)?;
    let (_, module) = within.split_once("src/guards/")?;
    let name = module.split('/').next()?;
    Some(name.trim_end_matches(".rs"))
}

// Where the files are read: whether a path is a file, its text, and the `.rs` files under a directory, sorted.
struct Read<'a> {
    stands: &'a dyn Fn(&str) -> bool,
    text: &'a dyn Fn(&str) -> Option<String>,
    under: &'a dyn Fn(&Path) -> Vec<String>,
}

// The test files of `code` (paths from `root`) that stand under `root`, each once, in the order found.
#[must_use]
pub fn of(root: &Path, code: &[String]) -> Vec<String> {
    let read = Read {
        stands: &|rel| root.join(rel).is_file(),
        text: &|rel| std::fs::read_to_string(root.join(rel)).ok(),
        under: &|dir| {
            let mut under = Vec::new();
            rs_files(&root.join(dir), &mut under);
            under
                .iter()
                .map(|p| p.strip_prefix(root).unwrap_or(p).display().to_string())
                .collect()
        },
    };
    found(&read, code)
}

// [`of`] as commit `rev` of the repository `root` holds them; none where git cannot read it.
#[must_use]
pub fn at(root: &Path, rev: &str, code: &[String]) -> Vec<String> {
    let args = ["ls-tree", "-r", "-z", "--name-only", "--full-tree", rev];
    let listed = git_out(root, &args);
    let all: BTreeSet<&str> = listed.split('\0').collect();
    let read = Read {
        stands: &|rel| all.contains(rel),
        text: &|rel| git_show(root, rev, rel),
        under: &|dir| {
            all.iter()
                .filter(|p| p.ends_with(".rs") && Path::new(p).starts_with(dir))
                .map(|p| (*p).to_owned())
                .collect()
        },
    };
    found(&read, code)
}

// Whether [`of`] and [`at`] can name `path` at all: a Rust file, or a suite where the guards' stand. Any other is no code's test.
#[must_use]
pub fn may_be(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|e| e == "rs") || path.starts_with("tests/hooks/")
}

fn found(read: &Read, code: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |rel: String| {
        if (read.stands)(&rel) && !out.contains(&rel) {
            out.push(rel);
        }
    };
    for file in code {
        if let Some(name) = guard(file) {
            add(format!("tests/hooks/test-{}.sh", name.replace('_', "-")));
        }
        let Some(stem) = file.strip_suffix(".rs") else {
            continue;
        };
        if (read.text)(file).is_some_and(|t| t.contains("#[test]")) {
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
        for p in (read.under)(&module.join("tests")) {
            add(p);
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
    use super::{may_be, of};

    // Each place a test file stands, each once; a file with no tests of its own and a missing place bring nothing.
    #[test]
    fn a_code_file_s_test_files_are_found_in_each_place_once() {
        karo_project::testkit::shop();
        let dir = std::env::temp_dir().join(format!("karo-core-test-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (rel, text) in [
            ("rust/a/cites.rs", "#[test]\nfn t() {}\n"),
            ("rust/a/cites/tests.rs", ""),
            ("rust/a/cites/tests/deep/more.rs", ""),
            ("rust/a/cites/tests/notes.md", ""),
            ("rust/a/tests/cites.rs", ""),
            ("rust/m/mod.rs", ""),
            ("rust/m/tests.rs", ""),
            (
                "rust/guard/command_rules/src/guards/no_poll_hooks/check.rs",
                "",
            ),
            ("tests/hooks/test-no-poll-hooks.sh", ""),
            ("rust/guard/shared/hooks/src/guards/style_hooks.rs", ""),
            ("tests/hooks/test-style-hooks.sh", ""),
            ("rust/guard/shared/queue/src/guards/log_hooks/filed.rs", ""),
            ("tests/hooks/test-log-hooks.sh", ""),
            ("rust/guard/session/src/guards/stop_hooks/filed.rs", ""),
            ("tests/hooks/test-stop-hooks.sh", ""),
            ("rust/guard/shared/queue/src/handout.rs", ""),
            ("tests/hooks/test-handout.sh", ""),
            ("rust/quiet.rs", ""),
            ("tests/hooks/test-own-hooks.sh", ""),
        ] {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        // a guard of the project's own, by its path alone: its suite is one of the tools' harness
        let own = karo_project::here().folder("guards").unwrap();
        let guard = format!("{own}/src/guards/own_hooks/part.rs");
        assert_eq!(of(&dir, &[guard]), ["tests/hooks/test-own-hooks.sh"]);
        let code: Vec<String> = [
            "rust/a/cites.rs",
            "rust/m/mod.rs",
            "rust/guard/command_rules/src/guards/no_poll_hooks/check.rs",
            "rust/guard/shared/hooks/src/guards/style_hooks.rs",
            "rust/guard/shared/queue/src/guards/log_hooks/filed.rs",
            "rust/guard/session/src/guards/stop_hooks/filed.rs",
            "rust/guard/shared/queue/src/handout.rs",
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
                "tests/hooks/test-style-hooks.sh",
                "tests/hooks/test-log-hooks.sh",
                "tests/hooks/test-stop-hooks.sh",
            ]
        );
        assert!(of(&dir, &code).iter().all(|t| may_be(t)));
        assert!(!may_be("docs/x.md") && !may_be("tests/CLAUDE.md"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
