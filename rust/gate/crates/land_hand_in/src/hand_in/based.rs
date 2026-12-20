// WHICH BASE A HAND-IN GOES ONTO (step 2 of the hand-in; split from `hand_in.rs` at 497 T09, the 1,000-line bar): the base as it is
// now, and the one the tree's recorded start names over the knob `hand-in-base`.

use std::path::Path;
use std::time::SystemTime;

use l7r_base::builder_pool::{self, Base};
use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::Found;
use l7r_gate_task_tree::builder_tree;

use super::super::unfinished::git;
use super::{base_of, common_of, lined, must, said, staged, stepped};

// THE HAND-IN BASE AS IT IS NOW (step 2; 461 T146), the one reading a fresh hand-in and a resume share: `origin/main` after `git
// fetch origin`, the clone's HEAD as the tree was just found, or (461 T133) `staging`'s tip - a build half's own HEAD
// ([`staged::base`]). A fetch that fails is the refusal to say, nothing done; so is a `staging` that does not exist.
pub(super) fn base_now(
    f: &Found,
    tree: &Path,
    base: Base,
) -> Result<Result<String, Reply>, String> {
    match base {
        Base::Clone => Ok(Ok(f.clone_head().to_owned())),
        Base::Origin => {
            let began = SystemTime::now();
            let (rc, out) = git(tree, &["fetch", "-q", "origin"])?;
            stepped(f, "fetch", began, rc);
            if rc != 0 {
                return Ok(Err(said(
                    format!(
                        "hand-in: refused - nothing done: git fetch origin failed in {}: {}\n",
                        tree.display(),
                        out.trim()
                    ),
                    2,
                )));
            }
            must(tree, &["rev-parse", "origin/main"]).map(Ok)
        }
        // 461 T133, plan D17 step 2: no fetch - `staging` is the clone's own ref, and nothing here reads `origin/main`
        Base::Staged => lined(f, "base", || staged::base(f, tree)),
    }
}

// THE BASE THE TREE'S START NAMES (461 plan D18, D24's way-back row; 464's tier review f5): a tree the registry records started at
// `develop` rests on work develop holds and `origin/main` may lack, so it hands in onto `staging` whatever the knob `hand-in-base`
// says - and one started at `staging`'s tip (468 T49) rests on `staging` itself, so it does too; any other tree, or one the
// registry records no start for, hands in where the knob names.
pub(super) fn followed(f: &Found, knob: Base) -> Base {
    from_start(builder_pool::started(f.common(), f.tree()), knob)
}

// [`followed`]'s rule over the start the registry records.
fn from_start(started: Option<builder_pool::Started>, knob: Base) -> Base {
    match started {
        Some(at) if at.start == "develop" || at.start == "staging" => Base::Staged,
        _ => knob,
    }
}

// THE BASE A HAND-IN GOES TO, READ BEFORE IT RUNS (464 T40): the binary's runner start (`land_or_hand_in`) asks this, not
// [`base`] alone, so a tree started at `develop` - handed in onto `staging` whatever the knob says ([`followed`]) - starts the
// correctness tier's runner as the knob `staged` would. `args` the landing's (`--hand-in <tasks> <feature>`): the tree held by
// those tasks in the clone's registry, read before the hand-in releases it; a landing's arguments, or tasks that hold no tree,
// read the knob.
//
// # Errors
// [`base`]'s.
pub fn followed_base(args: &[String], cwd: &Path) -> Result<Base, String> {
    followed_base_of(
        args,
        cwd,
        std::env::var(builder_pool::HAND_IN_BASE).ok().as_deref(),
    )
}

// [`followed_base`] with the variable's value given.
pub(super) fn followed_base_of(
    args: &[String],
    cwd: &Path,
    var: Option<&str>,
) -> Result<Base, String> {
    let knob = base_of(cwd, var)?;
    let [flag, tasks, feature, ..] = args else {
        return Ok(knob);
    };
    if flag != "--hand-in" {
        return Ok(knob);
    }
    let common = common_of(cwd)?;
    let common = common.as_path();
    let (tasks, feature) = (
        builder_tree::task_list(tasks),
        builder_tree::feature_key(feature),
    );
    let held = builder_pool::read(common)
        .into_iter()
        .find(|t| builder_tree::holds(t, &tasks, &feature));
    Ok(held.map_or(knob, |t| {
        from_start(builder_pool::started(common, &t.tree), knob)
    }))
}
