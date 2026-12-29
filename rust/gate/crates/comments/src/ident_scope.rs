// WHAT A DECISION'S CONVERSION MAY TOUCH OUTSIDE ITS DIRECTORY: the files citing `PROCESS: <IDENT>`, those files' tests and the
// tests stating a rule of it in an `Asserts` line. It is built from a commit when it is asked - `make builder-brief`'s opening
// check at the tree's base, the close-out's scope at the task's own commits - since a list written at filing would go stale.
// The records the make targets write are `karo_records::procedure::conversion_records`'s.
// PROCESS: PROCEDURE_BY_TASK_KIND.one_decision_in_scope

use std::path::Path;

use crate::test_files;
use karo_gate_core::record::repo::git_out;

// Whether `text` names `ident` as a whole word.
fn names(text: &str, ident: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .any(|w| w == ident)
}

// Whether `text` has a `PROCESS:` line citing `ident` as a whole word (`NO_POLLING_TOO` is no citation of `NO_POLLING`).
#[must_use]
pub fn cites(text: &str, ident: &str) -> bool {
    text.lines()
        .filter_map(|l| l.split_once("PROCESS:").map(|(_, rest)| rest))
        .any(|rest| names(rest, ident))
}

// What follows `Asserts` on a comment's line opening with it (`// Asserts X_Y.one.`, its marker there or already cut); none for
// any other line. The one reading of the form, for the conversion's scope ([`asserts`]) and `check process-idents` alike: read
// two ways, the check would pass a line whose file the hand-in then refuses as out of scope.
#[must_use]
pub fn asserted(line: &str) -> Option<&str> {
    line.trim_start_matches(['/', '#', ' '])
        .strip_prefix("Asserts ")
}

// Whether `text` has a comment line opening `Asserts` that names a rule of `ident` (`// Asserts X_Y.one and Z.two.`), the form
// a conversion cites a test's rule in. The test it stands in may be one that no citing file owns, so the scope finds it by this
// line alone.
#[must_use]
pub fn asserts(text: &str, ident: &str) -> bool {
    text.lines()
        .map(str::trim_start)
        .filter(|l| l.starts_with("//") || l.starts_with('#'))
        .filter_map(asserted)
        .any(|rest| names(rest, ident))
}

// The files of commit `rev` under `root` citing `ident`, then their tests ([`test_files::at`]), then the files that state a rule of it
// in an `Asserts` line alone ([`asserts`]), each once, those under the ident's own directory left out; none where git cannot read the commit.
#[must_use]
pub fn files(root: &Path, rev: &str, ident: &str) -> Vec<String> {
    // `-z`: each line `<rev>:<path>\0<the line>`, so a path is read whole whatever it holds
    let args = [
        "grep",
        "-I",
        "-z",
        "--no-color",
        "--no-line-number",
        "-F",
        "-e",
        ident,
        rev,
    ];
    let found = git_out(root, &args);
    let head = format!("{rev}:");
    let own = format!("docs/process/{ident}/");
    let mut out: Vec<String> = Vec::new();
    let mut stating: Vec<String> = Vec::new();
    for (path, line) in found.lines().filter_map(|l| l.split_once('\0')) {
        let path = path.strip_prefix(&head).unwrap_or(path);
        let list = if cites(line, ident) {
            &mut out
        } else if asserts(line, ident) {
            &mut stating
        } else {
            continue;
        };
        if !path.starts_with(&own) && !list.iter().any(|p| p == path) {
            list.push(path.to_owned());
        }
    }
    let mut tests = test_files::at(root, rev, &out);
    tests.retain(|t| !out.contains(t));
    out.extend(tests);
    stating.retain(|s| !out.contains(s));
    out.extend(stating);
    out
}

#[cfg(test)]
mod tests {
    use super::{asserts, cites, files};
    use karo_gate_core::ci::fixtures::{git, put, scratch};

    // Read at the commit asked, never the working tree: a citation as a whole word, the citing files' tests beside them, the
    // ident's own directory left out; a commit git cannot read brings none.
    // Asserts PROCEDURE_BY_TASK_KIND.one_decision_in_scope.
    #[test]
    fn the_citing_files_and_their_tests_are_read_at_the_commit_asked() {
        let dir = scratch("ident-scope");
        let root = dir.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "user.email", "t@t"]);
        git(&root, &["config", "user.name", "t"]);
        for (rel, text) in [
            ("docs/process/X_Y/why.md", "<!-- PROCESS: X_Y -->\n"),
            (
                "rust/a/cites.rs",
                "// PROCESS: `X_Y.one`\n// PROCESS: X_Y\n",
            ),
            ("rust/a/cites/tests.rs", "x\n"),
            ("rust/a/cites/tests/deep/more.rs", "x\n"),
            ("rust/a/cites/tests/notes.md", "x\n"),
            (
                "rust/b/other.rs",
                "// PROCESS: X_Y_TOO\n// X_Y named, not cited\n",
            ),
            ("rust/b/other/tests.rs", "x\n"),
            (
                "rust/c/tests.rs",
                "    // Asserts Z.one and X_Y.two.\n// Asserts X_Y.one.\n",
            ),
            ("rust/a/cites/tests/states.rs", "// Asserts X_Y.one.\n"),
            ("rust/d/tests.rs", "// Asserts X_Y_TOO.one.\n"),
            (
                "rust/guard/src/guards/no_x_hooks.rs",
                "// PROCESS: X_Y\n#[test]\n",
            ),
            ("tests/hooks/test-no-x-hooks.sh", "# PROCESS: X_Y\n"),
        ] {
            put(&root, rel, text);
        }
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "base"]);
        // the working tree moved on
        std::fs::remove_dir_all(root.join("rust/a")).unwrap();
        put(&root, "rust/b/late.rs", "// PROCESS: X_Y\n");
        let want = [
            "rust/a/cites.rs",
            "rust/guard/src/guards/no_x_hooks.rs",
            "tests/hooks/test-no-x-hooks.sh",
            "rust/a/cites/tests.rs",
            "rust/a/cites/tests/deep/more.rs",
            "rust/a/cites/tests/states.rs",
            "rust/c/tests.rs",
        ];
        assert_eq!(files(&root, "HEAD", "X_Y"), want);
        assert!(files(&root, "no-such-rev", "X_Y").is_empty());
        assert!(cites("// PROCESS: A_B, `X_Y`", "X_Y"));
        assert!(!cites("X_Y\n// PROCESS: X_Y_TOO", "X_Y"));
        assert!(asserts("x\n# Asserts X_Y.one", "X_Y"));
        assert!(!asserts("Asserts X_Y.one\n// it Asserts X_Y.one", "X_Y"));
    }
}
