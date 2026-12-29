// `karo-gate check make-lists --delta ROOT`, a step of `make builder-checks` where a make file under `scripts/make/` changed: each target and
// each form of a gate command the change adds there, against the lists they must stand in (`karo_gate_core::make_files`), and each verb of
// the gate it adds, takes out or lists anew against the two lists of verbs (532 T88): their own test stands in `rust/gate`, which a change
// of a program's `VERBS` does not test. So it is asked where one of those files moved as well. It compiles
// nothing and reads the lists from the tree. The base is the hand-in's (`KARO_DELTA_BASE`), else the merge base with `develop`. A line that
// stood at the base is another change's to mend, so it is not read here; `core`'s own tests hold every line at promotion.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder

use std::collections::BTreeSet;
use std::path::Path;

use karo_base::diff::{rows, Row};
use karo_gate_core::make_files::{unlisted, unsided, VERB_FILES};

use super::{git_z, Outcome};

// The name the runs of `cli` are recorded under in the `usage_log`.
pub(super) const USAGE_LOG_TOOL: &str = "check-make-lists";
const USAGE: &str = "usage: karo-gate check make-lists --delta ROOT\n";
const DIR: &str = "scripts/make/";

// What the change adds: each make file under `scripts/make/` with its lines, and the words of each line it adds to a file of the gate's
// verbs or takes out of one.
#[derive(Debug, Default, PartialEq)]
struct Change {
    pieces: Vec<(String, String)>,
    words: BTreeSet<String>,
}

impl Change {
    // One line of the file `path`, `added` or taken out.
    fn line(&mut self, path: &str, added: bool, line: &str) {
        let Some(piece) = path.strip_prefix(DIR) else {
            // the strings of the line, each by its first word, as a row of OPERATIONS is read
            let strings = line.split('"').skip(1).step_by(2);
            let firsts = strings.filter_map(|s| s.split(' ').next());
            self.words.extend(firsts.map(str::to_owned));
            return;
        };
        if added {
            let text = &mut self.piece(piece).1;
            text.push_str(line);
            text.push('\n');
        }
    }

    // The make file `name`, put last where the change had not named it.
    fn piece(&mut self, name: &str) -> &mut (String, String) {
        if self.pieces.last().is_none_or(|(last, _)| last != name) {
            self.pieces.push((name.to_owned(), String::new()));
        }
        self.pieces.last_mut().expect("one was just put there")
    }
}

// What the change since `base` adds, a file new to git whole; none where git cannot say. One diff names them all: against the tree a
// builder's checks have read (`karo_base::untracked`) it holds the new files too, and only with no such reading are they looked for on the
// disk.
fn added(root: &Path, base: &str) -> Option<Change> {
    let pieces = format!("{DIR}*.mk");
    let mut paths = vec![pieces.as_str()];
    paths.extend(VERB_FILES);
    let since = karo_base::untracked::since(root, base);
    let mut args = vec!["diff", "--no-renames", "--no-color", "--no-ext-diff", "-U0"];
    args.extend(since.iter().map(String::as_str));
    args.push("--");
    args.extend(&paths);
    let mut out = Change::default();
    // a file that is gone has its lines under its old name
    let mut at = String::new();
    for row in rows(&git_z(root, &args)?.concat()) {
        match row {
            Row::Old(Some(path)) => path.clone_into(&mut at),
            Row::New(Some(path)) => {
                path.clone_into(&mut at);
                if let Some(piece) = path.strip_prefix(DIR) {
                    out.piece(piece);
                }
            }
            Row::Added(_, line) => out.line(&at, true, line),
            Row::Removed(_, line) => out.line(&at, false, line),
            _ => {}
        }
    }
    if since.len() == 1 {
        for path in karo_base::untracked::under(root, &paths) {
            let text = std::fs::read_to_string(root.join(&path)).ok()?;
            for line in text.lines() {
                out.line(&path, true, line);
            }
        }
    }
    Some(out)
}

pub(super) fn cli(args: &[String]) -> Outcome {
    let root = match args {
        [flag, root] if flag == "--delta" => Path::new(root),
        _ => return Outcome::usage(USAGE),
    };
    let base = Some(karo_gate_core::delta_base::of(root))
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "HEAD".to_owned());
    let Some(added) = added(root, &base) else {
        return Outcome::refuse(format!(
            "check-make-lists: git could not say what the change since {base} adds to {DIR}\n"
        ));
    };
    let found = unlisted(root, &added.pieces).and_then(|mut found| {
        found.extend(unsided(root, &added.words)?);
        Ok(found)
    });
    match found {
        Ok(none) if none.is_empty() => Outcome::out(format!(
            "check-make-lists: {} make file(s) changed, each target, command and verb added stands in its list\n",
            added.pieces.len()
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
    fn listed(tag: &str) -> karo_os::tempdir::TempDir {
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
        assert_eq!(asked(&dir).stdout, "check-make-lists: 0 make file(s) changed, each target, command and verb added stands in its list\n");
        let grown = "stood: x\none: x\n\t@karo-gate.sh task fresh\ntwo: x\n";
        put(&dir, "scripts/make/a.mk", grown);
        let got = asked(&dir);
        assert_eq!((got.code, got.stdout.as_str()), (1, ""));
        assert_eq!(got.stderr.lines().count(), 2, "{}", got.stderr);
        assert!(got
            .stderr
            .contains("check-make-lists: scripts/make/a.mk: the target `two`"));
        assert!(got.stderr.contains("`karo-gate task fresh`"));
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
        karo_base::untracked::scans();
        let by_read = karo_base::untracked::given(&told, || asked(&dir));
        assert_eq!((by_read.code, &by_read.stderr), (1, &by_disk.stderr));
        assert_eq!(karo_base::untracked::scans(), 0);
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
        let got = added(&dir, "HEAD").unwrap();
        assert_eq!((got.pieces, got.words.len()), (want.to_vec(), 0));
    }

    // Would catch the fault of r765 handed in: a verb put in a program's `VERBS` and on neither list, beside its recipe; one taken out of
    // `VERBS` and left on a list; a verb that stood on neither before the change refused; and a program new to git not read.
    // Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
    #[test]
    fn a_verb_the_change_moves_is_held_to_the_two_lists_and_one_that_stood_is_not() {
        let dir = listed("make-lists-verbs");
        let lib = "rust/gate/programs/rest/src/lib.rs";
        let verbs = |inner: &str| format!("pub const VERBS: &[&str] = &[\n{inner}];\n");
        let list = "const BARE: [(&str, &[&str]); 1] = [\n    (\"it answers\", &[\"find\"]),\n];\n";
        put(&dir, "rust/gate/src/tests/operations.rs", list);
        let arm = "    task|stood|dropped) GATE_AREA=rest ;;\n";
        put(&dir, "scripts/gates/karo-gate.sh", arm);
        put(
            &dir,
            lib,
            &verbs("    \"task\",\n    \"find\",\n    \"stood\",\n"),
        );
        commit(&dir);
        put(
            &dir,
            "scripts/make/a.mk",
            "stood: x\none: x\n\t@karo-gate.sh dropped\n",
        );
        assert_eq!(asked(&dir).code, 0);
        put(
            &dir,
            lib,
            &verbs("    \"task\",\n    \"stood\",\n    \"dropped\",\n"),
        );
        let got = asked(&dir);
        let said = got.stderr.lines().count();
        assert_eq!((got.code, said), (1, 2), "{}", got.stderr);
        let neither = format!("check-make-lists: {lib}: the verb `dropped` belongs in one list");
        assert!(got.stderr.starts_with(&neither), "{}", got.stderr);
        let left = "check-make-lists: rust/gate/src/tests/operations.rs: `find` is listed";
        assert!(got.stderr.contains(left), "{}", got.stderr);
        // the lists mended, then a program new to git with a verb of its own
        put(
            &dir,
            "rust/gate/src/tests/operations.rs",
            &list.replace("find", "dropped"),
        );
        assert_eq!(asked(&dir).stderr, "");
        let new = "rust/gate/programs/new/src/lib.rs";
        put(&dir, new, "pub const VERBS: &[&str] = &[\"anew\"];\n");
        let by_disk = asked(&dir).stderr;
        assert!(by_disk.contains("the verb `anew`"), "{by_disk}");
        let told = reading(&dir);
        let by_read = karo_base::untracked::given(&told, || asked(&dir));
        assert_eq!(by_read.stderr, by_disk);
        // a list that is gone is said
        std::fs::remove_file(dir.join("rust/gate/src/tests/operations.rs")).unwrap();
        assert!(asked(&dir).stderr.contains("operations.rs: No such file"));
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
