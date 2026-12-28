// `l7r-gate check make-lists --delta ROOT`, a step of `make builder-checks` where a make file under `scripts/make/` changed: each target and
// each form of a gate command the change adds there, against the lists they must stand in (`l7r_gate_core::make_files`). It compiles
// nothing and reads the lists from the tree. The base is the hand-in's (`L7R_DELTA_BASE`), else the merge base with `develop`. A line that
// stood at the base is another change's to mend, so it is not read here; `core`'s own tests hold every line at promotion.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder

use std::path::Path;

use l7r_gate_core::make_files::unlisted;

use super::{git_z, Outcome};

// The name the runs of `cli` are recorded under in the `usage_log`.
pub(super) const USAGE_LOG_TOOL: &str = "check-make-lists";
const USAGE: &str = "usage: l7r-gate check make-lists --delta ROOT\n";
const DIR: &str = "scripts/make/";

// Each make file under `scripts/make/` with the lines the change since `base` adds to it, a file new to git whole; none where git cannot
// say.
fn added(root: &Path, base: &str) -> Option<Vec<(String, String)>> {
    let pieces = format!("{DIR}*.mk");
    let named = git_z(
        root,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            "-z",
            base,
            "--",
            &pieces,
        ],
    )?;
    let mut out = Vec::new();
    for path in named {
        let diff = git_z(
            root,
            &[
                "diff",
                "--no-renames",
                "--no-color",
                "--no-ext-diff",
                "-U0",
                base,
                "--",
                &path,
            ],
        )?;
        let lines = diff.iter().flat_map(|d| d.lines());
        let new: Vec<&str> = lines
            .filter(|l| !l.starts_with("+++ "))
            .filter_map(|l| l.strip_prefix('+'))
            .collect();
        out.push((path, new.join("\n")));
    }
    for path in l7r_base::untracked::under(root, &[&pieces]) {
        let text = std::fs::read_to_string(root.join(&path)).ok()?;
        out.push((path, text));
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
    use crate::checks::tests::{commit, put, repo};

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
        assert!(asked(&dir).stderr.contains("the target `unlisted`"));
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
