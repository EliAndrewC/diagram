//! `l7r-gate layout <name>` (feature 463 T076, step 4's unit S0): THE LAYOUT RESOLVER FOR THE SHELL SCRIPTS. A shell script cannot
//! call the Rust resolver (`l7r_shared::layout`, T002), so step 4's six units (T069 to T074) ask this command where something is in
//! place of their own `${x%/.clones/*}`, `"$clone-land"` and `$(git rev-parse --git-common-dir)/..` derivations. It reads through
//! `l7r_shared::layout` alone and derives nothing itself, so both shapes answer as the guards and the gate crates do.
//!
//! THE CONTRACT (the six units call it so): asked in any directory of any tree (the working directory, which the wrapper keeps),
//! it prints one path and a newline, exit 0:
//!
//! - `common` - the git common directory; `main-checkout` - the mirror (`/diagram`); `coordinator` - the coordinator's tree;
//!   `switch-home` - where `docs/settings/switches.json` lives; `carry-tree` - the tree a carry runs in;
//! - `role-tree <role>` - where the tree of a role is made (`land`, `check`, `b<N>`, `pages`), whether or not it exists;
//! - `shape` - the word `clone` or `layout` in place of a path.
//!
//! A name it does not know, a missing or extra word, or a role that is no single path part, exits 2 with the usage on stderr; a
//! directory in no git tree exits 1 with nothing on stdout. The exit codes are the drafter's choice (the task line). The ruling's
//! "pool root" is no name of T002's interface and is not added here (the plan's step 4, S0).

use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::layout::{Layout, Shape};

const USAGE: &str = "usage: l7r-gate layout common|main-checkout|coordinator|switch-home|carry-tree|shape|role-tree <role> - one path (shape: clone or layout) for the tree the working directory stands in\n";

/// What a command line asks: one of the resolver's answers.
enum Name {
    Common,
    MainCheckout,
    Coordinator,
    SwitchHome,
    CarryTree,
    Shape,
    RoleTree(String),
}

/// The command line read, or None where it is no form the usage names. A role is one path part: not empty, no `/`, not `.` or `..`.
fn parse(args: &[String]) -> Option<Name> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    Some(match words.as_slice() {
        ["common"] => Name::Common,
        ["main-checkout"] => Name::MainCheckout,
        ["coordinator"] => Name::Coordinator,
        ["switch-home"] => Name::SwitchHome,
        ["carry-tree"] => Name::CarryTree,
        ["shape"] => Name::Shape,
        ["role-tree", role]
            if !role.is_empty() && !role.contains('/') && *role != "." && *role != ".." =>
        {
            Name::RoleTree((*role).to_owned())
        }
        _ => return None,
    })
}

/// The resolver's answer to `name`, as the line printed.
fn answer(layout: &Layout, name: &Name) -> String {
    let p: PathBuf = match name {
        Name::Common => layout.common().to_path_buf(),
        Name::MainCheckout => layout.main_checkout(),
        Name::Coordinator => layout.coordinator(),
        Name::SwitchHome => layout.switch_home(),
        Name::CarryTree => layout.carry_tree(),
        Name::RoleTree(role) => layout.role_tree(role),
        Name::Shape => {
            return match layout.shape() {
                Shape::Clone => "clone".to_owned(),
                Shape::Layout => "layout".to_owned(),
            }
        }
    };
    p.display().to_string()
}

/// The command line after `layout`, answered for the tree holding `here`.
#[must_use]
pub fn cli(args: &[String], here: &Path) -> Reply {
    let Some(name) = parse(args) else {
        return Reply {
            stdout: String::new(),
            stderr: USAGE.to_owned(),
            code: 2,
        };
    };
    match Layout::of(here) {
        Some(layout) => Reply {
            stdout: format!("{}\n", answer(&layout, &name)),
            stderr: String::new(),
            code: 0,
        },
        None => Reply {
            stdout: String::new(),
            stderr: format!(
                "l7r-gate layout: no git tree holds {} - run it from inside a tree of the repository\n",
                here.display()
            ),
            code: 1,
        },
    }
}

#[cfg(test)]
mod tests;
