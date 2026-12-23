// A CHECK THE WORK ITSELF CHANGES IS ASKED OF THE WORK'S OWN BUILD (495 T16). WHY: at `staged` the hand-in runs on the coordinator's
// built tool (the Makefile's `L7R_GATE_STALE_OK`, 462 T592), so the checks it asks there - in process, or through the launcher its
// pins send to that build - judged the work by the reader the work replaces: 490 T96's hand-in (2026-12-19), whose reader finds more
// test cases, had its 10 corrected baseline rows (515 cases) refused as `admits n, 0 are`, where its tree's own build passed them.
// So where the work's delta holds a source of a crate that holds the checks ([`HOLD`]), every delta check is asked of the
// tree's own tools ([`Land::own_tools`], 477 T85), built first where stale. They are five: spec-lint, audit-register, md-size,
// comment-form and process-idents (`hand_in.rs`'s first pass at `staged`). Elsewhere nothing is built, as before: a tool build's
// median is 71 s and its ninetieth percentile 359 s (530 builds), and 71 of 1,428 commits since 2026-12-16 held such a source
// (observed 2026-12-19, method: the `tool-build` phase lines of `l7r-events/`, and `git log` of `staging` by path).
// A source the same but for its comments asks none (495 T35): the build would answer as the one there does. 496 T23's and 495 T23's
// hand-ins of 2026-12-19, 21 and 23 such files, built for 224 s and for 145 s and 123 s (two tries).

use std::path::Path;

use l7r_gate_core::build::runs_in;
use l7r_gate_core::comment_form::strip;
use l7r_gate_core::delta_base::{with, VAR as DELTA_BASE};

use super::super::unfinished::git;
use super::super::Land;
use super::{wording, Asked};

// The crates that hold the five checks and the lists' writer. A CRATE THEY ONLY LINK ASKS NO BUILD (516 T01; the GM, 2026-12-23: "we
// *never* recompile or retest our tooling unless there's a strong reason. And certainly not at builder hand-in"): asked for any crate
// they link, some 23, six hand-ins of 2026-12-23 from 11:07Z to 14:13Z built for 58 min. The work is still tested whole at promotion.
const HOLD: [&str; 2] = ["rust/gate/crates/checks", "rust/gate/crates/process_checks"];

// What marks a hand-in's builds, so each goes ahead of the builders' other builds for a common compiler token (502 T86;
// `scripts/hooks/lib/build-slot.sh`'s `_build_slot_gate`): it frees a tree, and one at the head of the line holds the others up. Never
// the tokens or the slot kept for promotion.
const HAND_IN: &str = "L7R_BUILD_HAND_IN";

// `tree`'s own tools, what they build marked [`HAND_IN`].
pub fn own(tree: &Path) -> Land {
    let own = Land::own_tools(tree);
    own.export(HAND_IN, "1");
    own
}

// THE CHECKS' PROGRAM BUILT ONCE (502 T86): `tool` the program `land`'s launcher built, asked of it where `stands` is false or none is
// named yet, and every call of `land` after this answered by it. `stands`: nothing the base gained since changes a source it is built
// from but for comments. The launcher alone cannot tell that - it reads a checked-out source as newer, whatever changed in it - so a
// move of comments alone built the program again. A build that fails is the error.
pub fn named(land: &Land, tool: &mut String, stands: bool) -> Result<(), String> {
    if !stands || tool.is_empty() {
        tool.clear();
        let gate = land.gate();
        let (code, said) = land
            .run(&[&gate, "check"], &[("L7R_GATE_PRINT_FRESH", "1")])
            .map_err(|why| {
                format!("the tree's own build could not be run to write the lists: {why}")
            })?;
        if code != 0 {
            return Err(format!(
                "the tree's own build could not write the lists (exit {code}): {}",
                said.trim()
            ));
        }
        let path = said.lines().find(|l| l.starts_with('/'));
        path.unwrap_or_default().clone_into(tool);
    }
    if !tool.is_empty() {
        land.export("L7R_GATE_FRESH", tool);
    }
    Ok(())
}

// The tree's own tools where the work changes a source the checks are built from; none where the hand-in's answer is the same. A
// test file counts, as everywhere the closure is read ([`runs_in`]): its name is no proof it is compiled for tests alone.
pub fn tools(asked: &Asked) -> Option<Land> {
    let source = source(asked.tree, wording::changed(asked), asked.base, None)?;
    let own = own(asked.tree);
    own.warn(&format!("hand-in: the work changes what its checks are built from ({source}), so its tree's own build answers them, built first where stale (495 T16)"));
    Some(own)
}

// THE LISTS' WRITER BY THE SAME RULE (497 T20): the hand-in writes the touched idents' `refs.json` (`generated.rs`) with `checks`'
// `refresh_since`, so where the work changes a source the checks are built from, the tree's own tools write them, as [`tools`]
// asks its checks; none elsewhere, nothing built.
pub fn writer(tree: &Path, base: &str) -> Option<Land> {
    let source = source(tree, wording::against(tree, base), base, None)?;
    let own = own(tree);
    own.warn(&format!("hand-in: the work changes what its refs.json lists are written by ({source}), so its tree's own build writes them, built first where stale (497 T20)"));
    Some(own)
}

// Whether the work, `paths` changed against `base`, changes a source of the lists' writer but for its comments.
pub fn writer_changed(tree: &Path, paths: &[String], base: &str) -> bool {
    source(tree, paths.to_vec(), base, None).is_some()
}

// Whether what the base gained from `from` to `to` changes a source of the lists' writer but for its comments (501 T75): where it does
// not, the lists the work's own build wrote on `from` are the ones it would write on `to`, but for what the lists read.
pub fn writer_moved(tree: &Path, moved: Vec<String>, from: &str, to: &str) -> bool {
    source(tree, moved, from, Some(to)).is_some()
}

// The first source of [`HOLD`] among `paths` changed but for its comments from the commit `old` to `new`, or to the working
// tree where none; none where there is none.
fn source(tree: &Path, paths: Vec<String>, old: &str, new: Option<&str>) -> Option<String> {
    paths.into_iter().find(|p| {
        HOLD.iter().any(|d| p.starts_with(&format!("{d}/")))
            && runs_in(p, &HOLD)
            && !comments_alone(tree, p, old, new)
    })
}

// Is `path` a Rust source `old` holds too, the same there once both sides' comments are taken out? A source that is new, gone or
// cannot be read is none, so it asks for the build.
fn comments_alone(tree: &Path, path: &str, old: &str, new: Option<&str>) -> bool {
    let at = |rev: &str| match git(tree, &["show", &format!("{rev}:{path}")]) {
        Ok((0, text)) => Some(text),
        _ => None,
    };
    let after = match new {
        Some(rev) => at(rev),
        None => std::fs::read_to_string(tree.join(path)).ok(),
    };
    let (Some(old), Some(new)) = (at(old), after) else {
        return false;
    };
    path.ends_with(".rs") && strip(&old).is_some_and(|code| strip(&new) == Some(code))
}

// `l7r-gate check <args>` over the work against its base: its exit code and what it said, from `own` where [`tools`] gave it, else
// in process. A check that cannot be run is a refusal, never a clear.
pub fn ask(own: Option<&Land>, asked: &Asked, args: &[&str]) -> (i32, String) {
    let Some(land) = own else {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let said = with(asked.base, || {
            l7r_gate_checks::checks::cli(&args, asked.tree)
        });
        return (said.code, said.stdout + &said.stderr);
    };
    let gate = land.gate();
    let cmd = [&[gate.as_str(), "check"], args].concat();
    land.run(&cmd, &[(DELTA_BASE, asked.base)])
        .unwrap_or_else(|why| (2, format!("the tree's own build could not be run: {why}")))
}

#[cfg(test)]
mod tests {
    use l7r_gate_core::ci::fixtures::{git, put};

    use super::super::tests::pool;
    use super::{ask, tools, Asked};

    // The tree's own build is asked for a source of a crate that holds the checks, and for nothing else: not a directory's CLAUDE.md,
    // a crate they link (516 T01), nor one whose name only begins with theirs.
    #[test]
    fn the_own_build_is_asked_where_the_work_changes_a_crate_that_holds_the_checks() {
        let (_dir, _root, tree) = pool("hand-in-own-check");
        let dep = |name: &str| format!("[dependencies]\na = {{ path = \"../{name}\" }}\n");
        put(&tree, "rust/gate/crates/checks/Cargo.toml", &dep("claims"));
        put(&tree, "rust/gate/crates/claims/Cargo.toml", &dep("core"));
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "the crates"]);
        let asked = Asked {
            tree: &tree,
            base: "HEAD",
            feature: "9001",
            tasks: &[],
            note: "",
            message: "",
            kind: "",
            staged: true,
        };
        for other in [
            "rust/gate/crates/checks/CLAUDE.md",
            "rust/gate/crates/checks_more/src/a.rs",
            "rust/gate/crates/land/src/a.rs",
            "rust/gate/crates/core/src/a.rs",
        ] {
            put(&tree, other, "a\n");
            assert!(tools(&asked).is_none(), "{other}");
        }
        let held = "rust/gate/crates/process_checks/src/a.rs";
        put(&tree, held, "fn a() {}\n");
        let own = tools(&asked);
        assert!(own.is_some());
        // a tree whose tool cannot be run is refused, never cleared
        let (code, said) = ask(own.as_ref(), &asked, &["md-size"]);
        assert_eq!(code, 2);
        let why = "the tree's own build could not be run: ";
        assert!(said.starts_with(why), "{said}");
        std::fs::remove_file(tree.join(held)).unwrap();
        put(&tree, "rust/gate/crates/checks/src/a.rs", "fn a() {}\n");
        assert!(tools(&asked).is_some());
    }

    // 495 T35: a comment changes no build, so its hand-in asks none (496 T23's, comments alone, built for 224 s on 2026-12-19): a
    // linked source the same but for its comments is passed over, and one that also changes code, is new, is gone or is no Rust
    // file still asks.
    #[test]
    fn a_change_of_comments_alone_asks_no_build() {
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
        let asked = Asked {
            tree: &tree,
            base: "HEAD",
            feature: "9001",
            tasks: &[],
            note: "",
            message: "",
            kind: "",
            staged: true,
        };
        put(&tree, a, "// PROCESS: X.y\n// two\nfn a() {} // three\n");
        assert!(tools(&asked).is_none());
        // beside it, a source whose code changes
        put(&tree, b, "fn b() { c() }\n");
        assert!(tools(&asked).is_some());
        std::fs::remove_file(tree.join(b)).unwrap();
        assert!(tools(&asked).is_some());
        put(&tree, b, "fn b() {}\n");
        assert!(tools(&asked).is_none());
        // a new file of comments alone has no source to compare with; a manifest's `//` is no comment
        let new = "rust/gate/crates/checks/src/new.rs";
        put(&tree, new, "// a note\n");
        assert!(tools(&asked).is_some());
        std::fs::remove_file(tree.join(new)).unwrap();
        put(&tree, manifest, "[package]\n// x\n");
        assert!(tools(&asked).is_some());
    }
}
