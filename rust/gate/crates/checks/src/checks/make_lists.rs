// `l7r-gate check make-lists --delta ROOT`, a step of `make builder-checks` where a make file under `scripts/make/` changed: each target and
// each form of a gate command the change adds there, against the lists they must stand in (`l7r_gate_core::make_files`). It compiles
// nothing and reads the lists from the tree. The base is the hand-in's (`L7R_DELTA_BASE`), else the merge base with `develop`. A line that
// stood at the base is another change's to mend, so it is not read here; `core`'s own tests hold every line at promotion.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder

use std::path::Path;

use l7r_base::diff::{rows, Row};
use l7r_gate_core::make_files::unlisted;

use super::{git_z, Outcome};

// The name the runs of `cli` are recorded under in the `usage_log`.
pub(super) const USAGE_LOG_TOOL: &str = "check-make-lists";
const USAGE: &str = "usage: l7r-gate check make-lists --delta ROOT\n";
const DIR: &str = "scripts/make/";

// Each make file under `scripts/make/` with the lines the change since `base` adds to it, a file new to git whole; none where git cannot
// say. One diff names them all: against the tree a builder's checks have read (`l7r_base::untracked`) it holds the new files too, and only
// with no such reading are they looked for on the disk.
fn added(root: &Path, base: &str) -> Option<Vec<(String, String)>> {
    let pieces = format!("{DIR}*.mk");
    let since = l7r_base::untracked::since(root, base);
    let mut args = vec!["diff", "--no-renames", "--no-color", "--no-ext-diff", "-U0"];
    args.extend(since.iter().map(String::as_str));
    args.extend(["--", &pieces]);
    let mut out: Vec<(String, String)> = Vec::new();
    for row in rows(&git_z(root, &args)?.concat()) {
        match (row, out.last_mut()) {
            (Row::New(Some(path)), _) => out.push((path.to_owned(), String::new())),
            (Row::Added(_, line), Some((_, text))) => {
                text.push_str(line);
                text.push('\n');
            }
            _ => {}
        }
    }
    if since.len() == 1 {
        for path in l7r_base::untracked::under(root, &[&pieces]) {
            let text = std::fs::read_to_string(root.join(&path)).ok()?;
            out.push((path, text));
        }
    }
    let name = |(path, text): (String, String)| (path.trim_start_matches(DIR).to_owned(), text);
    Some(out.into_iter().map(name).collect())
}

pub(super) fn cli(args: &[String]) -> Outcome {
    let root = match args {
        [flag, root] if flag == "--delta" => Path::new(root),
        _ => return Outcome::usage(USAGE),
    };
    let base = Some(l7r_gate_core::delta_base::of(root))
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "HEAD".to_owned());
    let Some(added) = added(root, &base) else {
        return Outcome::refuse(format!(
            "check-make-lists: git could not say what the change since {base} adds to {DIR}\n"
        ));
    };
    match unlisted(root, &added) {
        Ok(none) if none.is_empty() => Outcome::out(format!(
            "check-make-lists: {} make file(s) changed, each target and command added stands in its list\n",
            added.len()
        )),
        Ok(found) => Outcome::refuse(
            found
                .iter()
                .map(|f| format!("check-make-lists: {f}\n"))
                .collect(),
        ),
        Err(why) => Outcome::refuse(format!("check-make-lists: {why}\n")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::tests::{commit, put, reading, repo};

    // A repository whose one make file and lists agree but for the target `stood`, which has no row.
    fn listed(tag: &str) -> l7r_os::tempdir::TempDir {
        let dir = repo(tag);
        put(&dir, "scripts/make/a.mk", "stood: x\none: x\n");
        put(
            &dir,
            "scripts/make/CLAUDE.md",
            "| `a.mk` | x | one |\n| `new.mk` | x | fresh |\n",
        );
        put(
            &dir,
            "rust/gate/crates/core/make-forms.json",
            "{\"it answers\": [\"task list\"]}",
        );
        let table =
            "pub const OPERATIONS: &[(&str, &str)] = &[\n    (\"task add\", \"task-add\"),\n];\n";
        put(&dir, "rust/gate/crates/core/src/via_make.rs", table);
        commit(&dir);
        dir
    }

    fn asked(root: &Path) -> Outcome {
        cli(&["--delta".to_owned(), root.display().to_string()])
    }

    // Would catch a target or a command added with no line in its list handed in, and a builder refused for one that stood before its
    // change.
    // Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
    #[test]
    fn what_a_change_adds_is_held_to_the_lists_and_what_stood_is_not() {
        let dir = listed("make-lists-delta");
        assert_eq!(asked(&dir).stdout, "check-make-lists: 0 make file(s) changed, each target and command added stands in its list\n");
        let grown = "stood: x\none: x\n\t@l7r-gate.sh task fresh\ntwo: x\n";
        put(&dir, "scripts/make/a.mk", grown);
        let got = asked(&dir);
        assert_eq!((got.code, got.stdout.as_str()), (1, ""));
        assert_eq!(got.stderr.lines().count(), 2, "{}", got.stderr);
        assert!(got
            .stderr
            .contains("check-make-lists: scripts/make/a.mk: the target `two`"));
        assert!(got.stderr.contains("`l7r-gate task fresh`"));
        // the lists mended in the tree, and a file new to git beside it
        put(
            &dir,
            "scripts/make/CLAUDE.md",
            "| `a.mk` | x | one two |\n| `new.mk` | x | fresh |\n",
        );
        put(
            &dir,
            "rust/gate/crates/core/make-forms.json",
            "{\"it answers\": [\"task list\", \"task fresh\"]}",
        );
        put(&dir, "scripts/make/new.mk", "fresh: x\n");
        let got = asked(&dir);
        assert_eq!((got.code, got.stderr.as_str()), (0, ""));
        assert!(got.stdout.contains(" 2 make file(s) changed"));
        put(&dir, "scripts/make/new.mk", "fresh: x\nunlisted: x\n");
        let by_disk = asked(&dir);
        assert!(by_disk.stderr.contains("the target `unlisted`"));
        assert_eq!(by_disk.stderr.lines().count(), 1, "{}", by_disk.stderr);
        // by the reading of the tree handed on: the same answer, a new file named once, and the disk not scanned for one
        let told = reading(&dir);
        l7r_base::untracked::scans();
        let by_read = l7r_base::untracked::given(&told, || asked(&dir));
        assert_eq!((by_read.code, &by_read.stderr), (1, &by_disk.stderr));
        assert_eq!(l7r_base::untracked::scans(), 0);
    }

    // Would catch a line that opens `++ ` taken for a file's name, and one a make file lost, or a file that is gone, read as added.
    // Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
    #[test]
    fn only_the_lines_a_change_adds_are_read_each_for_its_own_file() {
        let dir = listed("make-lists-lines");
        put(&dir, "scripts/make/b.mk", "gone: x\n");
        put(&dir, "scripts/make/c.mk", "old: x\nkept = 1\n");
        commit(&dir);
        std::fs::remove_file(dir.join("scripts/make/b.mk")).unwrap();
        put(&dir, "scripts/make/c.mk", "kept = 1\n");
        put(
            &dir,
            "scripts/make/a.mk",
            "stood: x\none: x\n++ x\ntwo: x\n",
        );
        let want = [("a.mk", "++ x\ntwo: x\n"), ("c.mk", "")];
        let want = want.map(|(file, text)| (file.to_owned(), text.to_owned()));
        assert_eq!(added(&dir, "HEAD"), Some(want.to_vec()));
    }

    // Would catch a change git could not read, or a list that is gone, passed as one with nothing amiss.
    // Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
    #[test]
    fn a_base_git_does_not_know_and_a_list_that_is_gone_are_refused() {
        let empty = repo("make-lists-no-base");
        let got = asked(&empty);
        assert_eq!((got.code, got.stderr.as_str()), (1, "check-make-lists: git could not say what the change since HEAD adds to scripts/make/\n"));
        let dir = listed("make-lists-gone");
        std::fs::remove_file(dir.join("scripts/make/CLAUDE.md")).unwrap();
        let got = asked(&dir);
        assert_eq!(got.code, 1);
        let why = got.stderr;
        let named = why.starts_with("check-make-lists: scripts/make/CLAUDE.md: ");
        assert!(named, "{why}");
        assert_eq!(cli(&["--delta".to_owned()]).code, 2);
        assert_eq!(cli(&["--all".to_owned(), ".".to_owned()]).code, 2);
    }
}
