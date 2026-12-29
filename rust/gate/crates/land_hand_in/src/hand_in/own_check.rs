// The generated lists of a hand-in are written by the code its work carries. The hand-in runs on the coordinator's built tool, so a work
// that changes the lists' writer would have them written by the code it replaces. The tree's own launcher writes them then, by the build
// there is (`KARO_GATE_AS_BUILT`): the tree's own where it was built from the work's writer, else the one the launcher takes. A hand-in
// builds nothing (the GM, 2026-12-23: "we *never* recompile or retest our tooling unless there's a strong reason. And certainly not at
// builder hand-in"). Of a list written by an older build, promotion's fresh process-idents refuses the `names` alone, so the hand-in says
// what wrote it.
//
// The tree's own build is told by what its sources held, never by their times: the apply onto `staging` writes anew each file `staging`
// moved, so the launcher finds that build older than its sources though the work's writer stands in it as it was built, and passes it
// over for a kept one, which lacks the work (S1852). What `staging` alone moved is not asked for: a kept build may lack that too.
//
// A source the same but for its comments counts as unchanged.

use std::path::{Path, PathBuf};

use karo_gate_comments::comment_form::strip;
use karo_gate_process_checks::checks::process_idents::WRITER;
use serde_json::Value;

use super::super::unfinished::git;
use super::super::Land;

// The program that writes them, as the launcher builds it in a builder's tree, under the tree's build cache.
const PROGRAM: &str = "cheap/karo-gate-checks";

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone
// `tree`'s own tools as they stand built, `cache` its build cache, where `work`, its paths changed from `base`, changes a source of the lists' writer; none where the
// hand-in's own answer is the same.
pub fn writer(tree: &Path, base: &str, work: &[String], cache: Option<&Path>) -> Option<Land> {
    let changed = sources(tree, work, base);
    let source = changed.first()?;
    let own = Land::own_tools(tree);
    let built = cache.and_then(|c| holding(tree, &c.join(PROGRAM), &changed));
    let (by, build) = match &built {
        Some(program) => (
            "the tree's own build, which holds that change",
            &*program.to_string_lossy(),
        ),
        None => (
            "the build its launcher finds, the tree having none that is known to hold that change (a list left stale: `make process-refs IDENT=<it>` once develop's tools hold it)",
            "1",
        ),
    };
    own.export("KARO_GATE_AS_BUILT", build);
    own.warn(&format!("hand-in: the work changes what its refs.json lists are written by ({source}), so they are written by {by}"));
    Some(own)
}

// Whether `path` is one of the lists' writer's sources ([`WRITER`]).
pub fn writes(path: &str) -> bool {
    WRITER
        .iter()
        .any(|w| path == *w || w.ends_with('/') && path.starts_with(w))
}

// The writer's sources among `paths` changed but for their comments from the commit `old` to the working tree.
fn sources(tree: &Path, paths: &[String], old: &str) -> Vec<String> {
    let held = |p: &&String| writes(p) && !comments_alone(tree, p, old);
    paths.iter().filter(held).cloned().collect()
}

// `program` where it was built from each of `changed` as it stands in `tree` now, by the id the launcher writes beside it (`build_id`): a
// commit, and each file then uncommitted at its blob, or "deleted". An id that cannot be read, or that counts its files and names none,
// holds nothing.
fn holding(tree: &Path, program: &Path, changed: &[String]) -> Option<PathBuf> {
    let id = std::fs::read_to_string(program.with_extension("build.json")).ok()?;
    let id: Value = serde_json::from_str(&id).ok()?;
    let (commit, dirty) = (id["commit"].as_str()?, id["dirty"].as_object()?);
    let same = |p: &String| {
        let now = git(tree, &["hash-object", "--", p]);
        let now = now.ok().filter(|(code, _)| *code == 0);
        let now = now.map_or_else(|| "deleted".to_owned(), |(_, blob)| blob.trim().to_owned());
        match dirty.get(p) {
            Some(then) => then.as_str() == Some(now.as_str()),
            None => comments_alone(tree, p, commit) || at(tree, commit, p) == now,
        }
    };
    let known = dirty.keys().all(|p| !p.starts_with('('));
    (program.is_file() && known && changed.iter().all(same)).then(|| program.to_owned())
}

// The blob of `path` at `commit`, "deleted" where it holds none.
fn at(tree: &Path, commit: &str, path: &str) -> String {
    match git(
        tree,
        &["rev-parse", "-q", "--verify", &format!("{commit}:{path}")],
    ) {
        Ok((0, blob)) => blob.trim().to_owned(),
        _ => "deleted".to_owned(),
    }
}

// Is `path` a Rust source the commit `old` holds too, the same there once both sides' comments are taken out? A source that is new,
// gone or cannot be read is none.
fn comments_alone(tree: &Path, path: &str, old: &str) -> bool {
    let old = match git(tree, &["show", &format!("{old}:{path}")]) {
        Ok((0, text)) => text,
        _ => return false,
    };
    let Ok(new) = std::fs::read_to_string(tree.join(path)) else {
        return false;
    };
    path.ends_with(".rs") && strip(&old).is_some_and(|code| strip(&new) == Some(code))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use karo_gate_core::ci::fixtures::{git, put};

    use super::super::super::Land;
    use super::super::changed::against;
    use super::super::tests::pool;

    fn writer(tree: &Path, base: &str, cache: Option<&Path>) -> Option<Land> {
        super::writer(tree, base, &against(tree, base), cache)
    }

    // The tree's own program is asked for a source of the lists' writer, and for nothing else: not another check of its crates, which
    // sent one hand-in in six to a whole reading of the tree, nor a file whose name only begins with one's.
    // Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
    #[test]
    fn the_own_program_is_asked_where_the_work_changes_the_writer_and_nowhere_else() {
        let (_dir, _root, tree) = pool("hand-in-own-check");
        for other in [
            "rust/gate/crates/checks/src/a.rs",
            "rust/gate/crates/process_checks/Cargo.toml",
            "rust/gate/crates/process_checks/src/checks/process_idents/named.rs",
            "rust/gate/crates/process_checks/src/checks/process_idents/refs.rs.md",
        ] {
            put(&tree, other, "a\n");
            assert!(writer(&tree, "HEAD", None).is_none(), "{other}");
        }
        for held in super::WRITER {
            // a directory of the writer's, by a file in it
            let held = if held.ends_with('/') {
                format!("{held}new.rs")
            } else {
                held.to_owned()
            };
            put(&tree, &held, "fn a() {}\n");
            let own = writer(&tree, "HEAD", None).expect("the tree's own program");
            // it is run as it stands, never built
            let (_, said) = own.run(&["env"], &[]).unwrap();
            assert!(said.lines().any(|l| l == "KARO_GATE_AS_BUILT=1"), "{said}");
            std::fs::remove_file(tree.join(held)).unwrap();
        }
    }

    // A source the same but for its comments is passed over; one that also changes code, is new, is gone or is no Rust file still asks.
    // Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
    #[test]
    fn a_change_of_comments_alone_is_no_change_of_the_writer() {
        let (_dir, _root, tree) = pool("hand-in-own-check-comments");
        let (a, b) = (
            "rust/gate/crates/process_checks/src/checks/process_idents/refs.rs",
            "rust/gate/crates/process_checks/src/checks/process_idents/refs/b.rs",
        );
        put(&tree, a, "// one\nfn a() {}\n");
        put(&tree, b, "fn b() {}\n");
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "the crates"]);
        put(&tree, a, "// PROCESS: X.y\n// two\nfn a() {} // three\n");
        assert!(writer(&tree, "HEAD", None).is_none());
        // beside it, a source whose code changes
        put(&tree, b, "fn b() { c() }\n");
        assert!(writer(&tree, "HEAD", None).is_some());
        std::fs::remove_file(tree.join(b)).unwrap();
        assert!(writer(&tree, "HEAD", None).is_some());
        put(&tree, b, "fn b() {}\n");
        assert!(writer(&tree, "HEAD", None).is_none());
        // a new file of comments alone has no source to compare with; a file of the writer's directory that is no Rust has no such comments
        let new = "rust/gate/crates/process_checks/src/checks/process_idents/refs/new.rs";
        put(&tree, new, "// a note\n");
        assert!(writer(&tree, "HEAD", None).is_some());
        std::fs::remove_file(tree.join(new)).unwrap();
        let other = "rust/gate/crates/process_checks/src/checks/process_idents/refs/data.json";
        put(&tree, other, "{}\n");
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "no Rust"]);
        put(&tree, other, "{}\n// x\n");
        assert!(writer(&tree, "HEAD", None).is_some());
    }

    // The tree's own build is named to the launcher where it was built from the work's writer, whatever the files' times say; one built
    // from other text, one whose id cannot be read or names no file, and one that is gone leave the choice to the launcher. Would catch
    // the lists written by develop's older build after an apply that gave the work's sources a new time.
    // Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
    #[test]
    fn the_tree_s_own_build_writes_the_lists_where_it_holds_the_work_s_writer() {
        let (dir, _root, tree) = pool("hand-in-own-check-built");
        let (a, b, c) = (
            "rust/gate/crates/process_checks/src/checks/process_idents/refs.rs",
            "rust/gate/crates/process_checks/src/checks/process_idents/refs/b.rs",
            "rust/gate/crates/process_checks/src/checks/process_idents/rules.rs",
        );
        for p in [a, b, c] {
            put(&tree, p, "fn old() {}\n");
        }
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "the writer"]);
        let old = git(&tree, &["rev-parse", "HEAD"]);
        // the work: `a` and `b` changed, `c` taken out, built with `b` in a commit already
        put(&tree, b, "fn new() {}\n");
        git(&tree, &["commit", "-qam", "half of it"]);
        let half = git(&tree, &["rev-parse", "HEAD"]);
        put(&tree, a, "fn new() {}\n");
        std::fs::remove_file(tree.join(c)).unwrap();
        let blob = git(&tree, &["hash-object", "--", a]);
        let cache = dir.path().join("cache");
        let program = cache.join(super::PROGRAM);
        let build = |commit: &str, dirty: &str| {
            put(&cache, "cheap/karo-gate-checks", "");
            let id = format!("{{\"commit\": \"{commit}\", \"dirty\": {{{dirty}}}}}");
            put(&cache, "cheap/karo-gate-checks.build.json", &id);
        };
        let asked = || {
            let own = writer(&tree, &old, Some(&cache)).unwrap();
            let (_, said) = own.run(&["env"], &[]).unwrap();
            let line = said
                .lines()
                .find_map(|l| l.strip_prefix("KARO_GATE_AS_BUILT="));
            line.unwrap().to_owned()
        };
        assert_eq!(asked(), "1");
        let work = format!("\"{a}\": \"{blob}\", \"{c}\": \"deleted\"");
        build(&half, &work);
        assert_eq!(asked(), program.to_string_lossy());
        // a comment `staging` brought to a committed source is no other writer
        put(&tree, b, "// why\nfn new() {}\n");
        assert_eq!(asked(), program.to_string_lossy());
        for (commit, dirty) in [
            (&old, work.as_str()),
            (&half, &format!("\"{a}\": \"{blob}\"")),
            (&half, &work.replace(&blob, &old)),
            (&half, &format!("{work}, \"(9 uncommitted files)\": \"x\"")),
            (&half, "no object"),
        ] {
            build(commit, dirty);
            assert_eq!(asked(), "1", "{dirty}");
        }
        build(&half, &work);
        std::fs::remove_file(&program).unwrap();
        assert_eq!(asked(), "1");
    }
}
