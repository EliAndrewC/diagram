// Which base a hand-in goes onto (step 2 of the hand-in): the base as it is now, and the one the tree's recorded start names over
// the knob `hand-in-base`.

use std::path::Path;
use std::time::SystemTime;

use l7r_base::builder_pool::{self, Base};
use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::Found;
use l7r_gate_task_tree::builder_tree;

use super::super::unfinished::git;
use super::{base_of, common_of, lined, must, said, staged, stepped};

// The hand-in base as it is now, the one reading a fresh hand-in and a resume share: `origin/main` after `git fetch origin`, the
// clone's HEAD as the tree was just found, or `staging`'s tip (a build half's own HEAD, [`staged::base`]). A fetch that fails, or a
// `staging` that does not exist, is the refusal to say, nothing done.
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
        // no fetch: `staging` is the clone's own ref, and nothing here reads `origin/main`
        Base::Staged => lined(f, "base", || staged::base(f, tree)),
    }
}

// The base the tree's start names. A tree the registry records started at `develop` or `staging` rests on work `origin/main` may
// lack, so it hands in onto `staging` whatever the knob `hand-in-base` says. Any other tree, or one the registry records no start
// for, hands in where the knob names.
pub(super) fn followed(f: &Found, knob: Base) -> Base {
    from_start(builder_pool::started(f.common(), f.tree()), knob)
}

// [`followed`]'s rule over the start the registry records.
pub(super) fn from_start(started: Option<builder_pool::Started>, knob: Base) -> Base {
    match started {
        Some(at) if at.start == "develop" || at.start == "staging" => Base::Staged,
        _ => knob,
    }
}

// The base a hand-in goes to, read before it runs. The binary's runner start (`land_or_hand_in`) asks this and not [`base`] alone,
// so that a tree handed in onto `staging` against the knob ([`followed`]) starts the correctness tier's runner as the knob `staged`
// would. `args` are the landing's (`--hand-in <tasks> <feature>`): the tree is the one those tasks hold in the clone's registry,
// read before the hand-in releases it. A landing's arguments, or tasks that hold no tree, read the knob.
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
