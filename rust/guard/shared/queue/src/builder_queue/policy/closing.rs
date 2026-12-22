// A CLOSE-OUT UNDER WAY ELSEWHERE IS NOT OFFERED TWICE (500 T62): the rollout's script closes a conversion out in a paperwork tree
// made for `close-out-<feature>-<task>` (`make paperwork-tree FOR=`), started by no builder's tree, so nothing in the pool's
// registry shows it. While that tree stands, the conversion's own close-out task (`l7r_records::procedure::close_out`) is passed
// over, said with the tree's name.
// GUARD_EDIT_OK: feature 500 T62 - adding an operation, a conversion already being closed out passed over

use std::path::Path;

use l7r_base::names::PAPERWORK_PREFIX;
use l7r_records::procedure::close_out;

use super::passed::Passed;

// The dispatch a paperwork tree closing a conversion out is made for, before its `<feature>-<task>`.
pub const DISPATCH: &str = "close-out-";

// The paperwork trees closing a conversion out, each its git name, feature and task, by their directories under the git common
// directory `common`: git drops a tree's as `make paperwork-tree-drop` removes it.
fn standing(common: &Path) -> Vec<(String, String, String)> {
    let mut found: Vec<_> = std::fs::read_dir(common.join("worktrees"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|d| {
            let name = d.file_name().to_string_lossy().into_owned();
            let (feature, task) = name
                .strip_prefix(PAPERWORK_PREFIX)?
                .strip_prefix(DISPATCH)?
                .split_once('-')?;
            let (feature, task) = (feature.to_owned(), task.to_owned());
            Some((name, feature, task))
        })
        .collect();
    found.sort();
    found
}

// The paperwork tree closing `task` of feature `feature` out, by its name; none where none stands.
#[must_use]
pub fn elsewhere(common: &Path, feature: &str, task: &str) -> Option<String> {
    standing(common)
        .into_iter()
        .find(|(_, f, t)| f == feature && t == task)
        .map(|(name, ..)| name)
}

// The open close-out task of `task` of feature `feature` as `staging` holds it, with the feature it stands in: a successor's, where
// the conversion's own feature was at its task cap (`close_out::keys`).
#[must_use]
pub fn own_task(clone: &Path, feature: &str, task: &str) -> Option<(String, String)> {
    close_out::keys(clone, feature).into_iter().find_map(|k| {
        let text = super::super::light::text(clone, &k);
        close_out::task_for(&text, feature, task).map(|own| (k, own))
    })
}

// Each piece of `out` holding the close-out task of a conversion a paperwork tree closes out, dropped and said in `passed`.
pub(super) fn held_back(out: &mut Vec<super::Work>, g: &super::Ground, passed: &mut Vec<Passed>) {
    let under: Vec<(String, String, String)> = standing(&super::super::common_of(g.clone))
        .into_iter()
        .filter_map(|(name, f, t)| {
            let (home, own) = own_task(g.clone, &f, &t)?;
            Some((home, own, format!("{f} {t} is being closed out in {name}")))
        })
        .collect();
    out.retain(|w| {
        let found = under
            .iter()
            .find(|(f, t, _)| *f == w.key && w.tasks.contains(t));
        if let Some((_, _, why)) = found {
            passed.push(Passed {
                name: w.name(),
                why: why.clone(),
            });
        }
        found.is_none()
    });
}
