// The generated lists of a hand-in are written by the code its work carries. The hand-in runs on the coordinator's built tool, so a work
// that changes the lists' writer would have them written by the code it replaces. The tree's own launcher writes them then, by the build
// there is (`L7R_GATE_AS_BUILT`): the tree's own where it was built from the work's writer, else the one the launcher takes. A hand-in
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

use l7r_gate_comments::comment_form::strip;
use l7r_gate_core::build::runs_in;
use serde_json::Value;

use super::super::unfinished::git;
use super::super::Land;
use super::wording;

// The crates that hold the lists' writer.
const HOLD: [&str; 2] = ["rust/gate/crates/checks", "rust/gate/crates/process_checks"];

// The program that writes them, as the launcher builds it in a builder's tree, under the tree's build cache.
const PROGRAM: &str = "cheap/l7r-gate-checks";

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone
// `tree`'s own tools as they stand built, `cache` its build cache, where the work changes a source of the lists' writer; none where the
// hand-in's own answer is the same.
pub fn writer(tree: &Path, base: &str, cache: Option<&Path>) -> Option<Land> {
    let changed = sources(tree, wording::against(tree, base), base);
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
    own.export("L7R_GATE_AS_BUILT", build);
    own.warn(&format!("hand-in: the work changes what its refs.json lists are written by ({source}), so they are written by {by}"));
    Some(own)
}

// The sources of [`HOLD`] among `paths` changed but for their comments from the commit `old` to the working tree.
fn sources(tree: &Path, paths: Vec<String>, old: &str) -> Vec<String> {
    let held = |p: &String| {
        HOLD.iter().any(|d| p.starts_with(&format!("{d}/")))
            && runs_in(p, &HOLD)
            && !comments_alone(tree, p, old)
    };
    paths.into_iter().filter(held).collect()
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
    use l7r_gate_core::ci::fixtures::{git, put};

    use super::super::tests::pool;
    use super::writer;

    // The tree's own program is asked for a source of a crate that holds the writer, and for nothing else: not a directory's CLAUDE.md,
    // a crate it links, nor one whose name only begins with theirs.
    // Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
    #[test]
    fn the_own_program_is_asked_where_the_work_changes_a_crate_that_holds_the_writer() {
        let (_dir, _root, tree) = pool("hand-in-own-check");
        let dep = |name: &str| format!("[dependencies]\na = {{ path = \"../{name}\" }}\n");
        put(&tree, "rust/gate/crates/checks/Cargo.toml", &dep("claims"));
        put(&tree, "rust/gate/crates/claims/Cargo.toml", &dep("core"));
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "the crates"]);
        for other in [
            "rust/gate/crates/checks/CLAUDE.md",
            "rust/gate/crates/checks_more/src/a.rs",
            "rust/gate/crates/land/src/a.rs",
            "rust/gate/crates/core/src/a.rs",
        ] {
            put(&tree, other, "a\n");
            assert!(writer(&tree, "HEAD", None).is_none(), "{other}");
        }
        let held = "rust/gate/crates/process_checks/src/a.rs";
        put(&tree, held, "fn a() {}\n");
        let own = writer(&tree, "HEAD", None).expect("the tree's own program");
        // it is run as it stands, never built
        let (_, said) = own.run(&["env"], &[]).unwrap();
        assert!(said.lines().any(|l| l == "L7R_GATE_AS_BUILT=1"), "{said}");
        std::fs::remove_file(tree.join(held)).unwrap();
        put(&tree, "rust/gate/crates/checks/src/a.rs", "fn a() {}\n");
        assert!(writer(&tree, "HEAD", None).is_some());
    }

    // A source the same but for its comments is passed over; one that also changes code, is new, is gone or is no Rust file still asks.
    // Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
    #[test]
    fn a_change_of_comments_alone_is_no_change_of_the_writer() {
        let (_dir, _root, tree) = pool("hand-in-own-check-comments");
        let (a, b) = (
            "rust/gate/crates/checks/src/a.rs",
            "rust/gate/crates/checks/src/b.rs",
        );
        let manifest = "rust/gate/crates/checks/Cargo.toml";
        put(&tree, manifest, "[package]\n");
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
        // a new file of comments alone has no source to compare with; a manifest's `//` is no comment
        let new = "rust/gate/crates/checks/src/new.rs";
        put(&tree, new, "// a note\n");
        assert!(writer(&tree, "HEAD", None).is_some());
        std::fs::remove_file(tree.join(new)).unwrap();
        put(&tree, manifest, "[package]\n// x\n");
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
            "rust/gate/crates/checks/src/a.rs",
            "rust/gate/crates/process_checks/src/b.rs",
            "rust/gate/crates/checks/src/c.rs",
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
            put(&cache, "cheap/l7r-gate-checks", "");
            let id = format!("{{\"commit\": \"{commit}\", \"dirty\": {{{dirty}}}}}");
            put(&cache, "cheap/l7r-gate-checks.build.json", &id);
        };
        let asked = || {
            let own = writer(&tree, &old, Some(&cache)).unwrap();
            let (_, said) = own.run(&["env"], &[]).unwrap();
            let line = said
                .lines()
                .find_map(|l| l.strip_prefix("L7R_GATE_AS_BUILT="));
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
