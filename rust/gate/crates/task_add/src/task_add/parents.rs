// A FILING'S FOLLOW PARENTS: the tasks that a `make pool-run FOLLOW=1` list counts a filing as a follow-up of. They are the tasks its
// pool tree is held for, and those its caller names.

use std::path::Path;

use super::{cli_wrote_with, process_env, wrote, Env, Reply};

// The variable that names a filing's parents beside its tree's, as `477 T343, 477 T151`. The tier review's carry sets it by
// [`cli_wrote_by`] to the tasks of the commit a finding is on, so that a finding on a listed task's commit joins the list as one its
// builder filed does.
pub const PARENTS: &str = "KARO_TASK_ADD_PARENTS";

// [`super::cli_wrote`] for a filing whose parents are `parents` beside its tree's.
#[must_use]
pub fn cli_wrote_by(
    words: &[String],
    cwd: &Path,
    title: &str,
    parents: &[String],
) -> (Reply, wrote::Wrote) {
    cli_wrote_by_with(words, cwd, title, parents, &process_env)
}

// [`cli_wrote_by`] with the environment read through `env`.
pub(super) fn cli_wrote_by_with(
    words: &[String],
    cwd: &Path,
    title: &str,
    parents: &[String],
    env: Env,
) -> (Reply, wrote::Wrote) {
    let named = parents.join(", ");
    cli_wrote_with(words, cwd, title, &|k| {
        if k == PARENTS {
            Some(named.clone())
        } else {
            env(k)
        }
    })
}

// The filing's parents, each as `<feature key> T<n>`: the tasks the pool tree at `root` is held for, none where it is no held pool tree,
// and after them those `env` names under [`PARENTS`] and by `OF=`.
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
    karo_text::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free() && same(&t.tree))
        .flat_map(|t| {
            let key = crate::builder_tree::feature_key(&t.feature);
            t.tasks.into_iter().map(move |id| format!("{key} {id}"))
        })
        .chain(named)
        .chain(super::designated::of(env).unwrap_or_default())
        .collect()
}
