// A CHECK THE WORK ITSELF CHANGES IS ASKED OF THE WORK'S OWN BUILD (495 T16). WHY: at `staged` the hand-in runs on the coordinator's
// built tool (the Makefile's `L7R_GATE_STALE_OK`, 462 T592), so the checks it asks there - in process, or through the launcher its
// pins send to that build - judged the work by the reader the work replaces: 490 T96's hand-in (2026-12-19), whose reader finds more
// test cases, had its 10 corrected baseline rows (515 cases) refused as `admits n, 0 are`, where its tree's own build passed them.
// So where the work's delta holds a source of the `checks` crate, or of a crate it links by path, every delta check is asked of the
// tree's own tools ([`Land::own_tools`], 477 T85), built first where stale. Elsewhere nothing is built, as before: a tool build's
// median is 71 s and its ninetieth percentile 359 s (530 builds), and 71 of 1,428 commits since 2026-12-16 held such a source
// (observed 2026-12-19, method: the `tool-build` phase lines of `l7r-events/`, and `git log` of `staging` by path).

use l7r_gate_core::build::{closure, runs_in};
use l7r_gate_core::delta_base::{with, VAR as DELTA_BASE};

use super::super::Land;
use super::Asked;

// The crate that answers `l7r-gate check <name>`.
const CHECKS: &str = "rust/gate/crates/checks";

// The tree's own tools where the work changes a source the checks are built from; none where the hand-in's answer is the same. A
// test file counts, as everywhere the closure is read ([`runs_in`]): its name is no proof it is compiled for tests alone.
pub(super) fn tools(asked: &Asked) -> Option<Land> {
    let linked = closure::reached(asked.tree, &[CHECKS]);
    let dirs: Vec<String> = linked.iter().map(|d| format!("{d}/")).collect();
    let table: Vec<&str> = linked.iter().map(String::as_str).collect();
    let source = super::wording::changed(asked)
        .into_iter()
        .find(|p| dirs.iter().any(|d| p.starts_with(d)) && runs_in(p, &table))?;
    let own = Land::own_tools(asked.tree);
    own.warn(&format!("hand-in: the work changes what its checks are built from ({source}), so its tree's own build answers them, built first where stale (495 T16)"));
    Some(own)
}

// `l7r-gate check <args>` over the work against its base: its exit code and what it said, from `own` where [`tools`] gave it, else
// in process. A check that cannot be run is a refusal, never a clear.
pub(super) fn ask(own: Option<&Land>, asked: &Asked, args: &[&str]) -> (i32, String) {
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

    // The tree's own build is asked for a source of the checks crate or of one it links, through any number of others, and for
    // nothing else: not a directory's CLAUDE.md, a crate it does not link, nor one whose name only begins with its own.
    #[test]
    fn the_own_build_is_asked_where_the_work_changes_a_source_the_checks_link() {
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
        ] {
            put(&tree, other, "a\n");
            assert!(tools(&asked).is_none(), "{other}");
        }
        let linked = "rust/gate/crates/core/src/a.rs";
        put(&tree, linked, "fn a() {}\n");
        let own = tools(&asked);
        assert!(own.is_some());
        // a tree whose tool cannot be run is refused, never cleared
        let (code, said) = ask(own.as_ref(), &asked, &["md-size"]);
        assert_eq!(code, 2);
        let why = "the tree's own build could not be run: ";
        assert!(said.starts_with(why), "{said}");
        std::fs::remove_file(tree.join(linked)).unwrap();
        put(&tree, "rust/gate/crates/checks/src/a.rs", "fn a() {}\n");
        assert!(tools(&asked).is_some());
    }
}
