//! A FILING'S FOLLOW PARENTS (477 T344): the tasks a `make pool-run FOLLOW=1` list takes a filing as a follow-up of - those its
//! pool tree is held for, and those its caller names (the tier review's carry: the tasks of the commit a finding is on).

use std::path::Path;

use super::{cli_wrote_with, process_env, wrote, Env, Reply};

/// The variable naming a filing's FOLLOW parents beside its tree's (477 T344): `477 T343, 477 T151`, set by [`cli_wrote_by`] - the
/// tier review's carry names the tasks of the commit a finding is on, so a finding carried from a listed task's commit joins a
/// `make pool-run FOLLOW=1` list as one its builder filed does.
pub const PARENTS: &str = "L7R_TASK_ADD_PARENTS";

/// [`super::cli_wrote`] for a filing whose FOLLOW parents are `parents` (477 T344, [`PARENTS`]) beside its tree's.
#[must_use]
pub fn cli_wrote_by(
    words: &[String],
    cwd: &Path,
    title: &str,
    parents: &[String],
) -> (Reply, wrote::Wrote) {
    let named = parents.join(", ");
    cli_wrote_with(words, cwd, title, &|k| {
        if k == PARENTS {
            Some(named.clone())
        } else {
            process_env(k)
        }
    })
}

/// THE FILING'S PARENTS (477 T344): the tasks the pool tree at `root` is held for, as `<feature key> T<n>` - a task filed there is
/// its builder's follow-up, which a run list under `FOLLOW=1` takes; none where `root` is no held pool tree (the coordinator's) - and after them each
/// task `env` names under [`PARENTS`].
pub(super) fn parents(common: &Path, root: &Path, env: Env) -> Vec<String> {
    let named: Vec<String> = env(PARENTS)
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect();
    let same =
        |t: &Path| t == root || std::fs::canonicalize(t).ok() == std::fs::canonicalize(root).ok();
    l7r_shared::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free() && same(&t.tree))
        .flat_map(|t| {
            let key = crate::builder_tree::feature_key(&t.feature);
            t.tasks.into_iter().map(move |id| format!("{key} {id}"))
        })
        .chain(named)
        .collect()
}
