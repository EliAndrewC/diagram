// The generated lists of a hand-in are written by the code its work carries. The hand-in runs on the coordinator's built tool, so a work
// that changes the lists' writer would have them written by the code it replaces. The tree's own launcher writes them then, by the build
// there is (`L7R_GATE_AS_BUILT`): the tree's own where it is current, as `make process-refs` leaves it, else the newest kept one. A hand-in
// builds nothing (the GM, 2026-12-23: "we *never* recompile or retest our tooling unless there's a strong reason. And certainly not at
// builder hand-in"). A list written by an older build is refused at promotion, whose process-idents is built fresh.
//
// A source the same but for its comments counts as unchanged.

use std::path::Path;

use l7r_gate_comments::comment_form::strip;
use l7r_gate_core::build::runs_in;

use super::super::unfinished::git;
use super::super::Land;
use super::wording;

// The crates that hold the lists' writer.
const HOLD: [&str; 2] = ["rust/gate/crates/checks", "rust/gate/crates/process_checks"];

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
// `tree`'s own tools as they stand built, where the work changes a source of the lists' writer; none where the hand-in's own answer is the
// same.
pub fn writer(tree: &Path, base: &str) -> Option<Land> {
    let source = source(tree, wording::against(tree, base), base)?;
    let own = Land::own_tools(tree);
    own.export("L7R_GATE_AS_BUILT", "1");
    own.warn(&format!("hand-in: the work changes what its refs.json lists are written by ({source}), so its tree's own launcher writes them, by the build there is"));
    Some(own)
}

// The first source of [`HOLD`] among `paths` changed but for its comments from the commit `old` to the working tree.
fn source(tree: &Path, paths: Vec<String>, old: &str) -> Option<String> {
    paths.into_iter().find(|p| {
        HOLD.iter().any(|d| p.starts_with(&format!("{d}/")))
            && runs_in(p, &HOLD)
            && !comments_alone(tree, p, old)
    })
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
            assert!(writer(&tree, "HEAD").is_none(), "{other}");
        }
        let held = "rust/gate/crates/process_checks/src/a.rs";
        put(&tree, held, "fn a() {}\n");
        let own = writer(&tree, "HEAD").expect("the tree's own program");
        // it is run as it stands, never built
        let (_, said) = own.run(&["env"], &[]).unwrap();
        assert!(said.lines().any(|l| l == "L7R_GATE_AS_BUILT=1"), "{said}");
        std::fs::remove_file(tree.join(held)).unwrap();
        put(&tree, "rust/gate/crates/checks/src/a.rs", "fn a() {}\n");
        assert!(writer(&tree, "HEAD").is_some());
    }

    // A source the same but for its comments is passed over; one that also changes code, is new, is gone or is no Rust file still asks.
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
        assert!(writer(&tree, "HEAD").is_none());
        // beside it, a source whose code changes
        put(&tree, b, "fn b() { c() }\n");
        assert!(writer(&tree, "HEAD").is_some());
        std::fs::remove_file(tree.join(b)).unwrap();
        assert!(writer(&tree, "HEAD").is_some());
        put(&tree, b, "fn b() {}\n");
        assert!(writer(&tree, "HEAD").is_none());
        // a new file of comments alone has no source to compare with; a manifest's `//` is no comment
        let new = "rust/gate/crates/checks/src/new.rs";
        put(&tree, new, "// a note\n");
        assert!(writer(&tree, "HEAD").is_some());
        std::fs::remove_file(tree.join(new)).unwrap();
        put(&tree, manifest, "[package]\n// x\n");
        assert!(writer(&tree, "HEAD").is_some());
    }
}
