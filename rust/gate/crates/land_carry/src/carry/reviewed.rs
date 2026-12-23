// A plan review record left unmerged by a pick, merged in process beside the merged plan.md: the carried commit's own entries told from
// the rest (461 T147), and what was recorded in the tree while the file stood unmerged kept (499 T07).

use std::path::Path;

use l7r_records::features::archive::plan_parts;

use super::super::unfinished::{git, lines};
use super::{kept_at, RECORD};

// What tells the carried commit's OWN record entries from the rest (461 T147, `plan/merge.rs`): the plan.md beside the record at
// `path` as the commit's parent holds it and as the commit does (empty where one holds none), and the tasks of its feature the
// commit is kept for - each `refs/l7r/done/<n>-<task>` or `refs/l7r/hand-in/<n>-<task>` at the commit, `<n>` the feature's number
// (no ref - a commit carried from a tree by hand - names none, and its own are what its plan changed).
fn own_sides(root: &Path, path: &str, sha: &str) -> Result<(String, String, Vec<String>), String> {
    let dir = path.strip_suffix(RECORD).unwrap_or_default();
    // the whole plan at `rev`, its rolled-over parts too (477 T329); "" where it holds no plan.md
    let at = |rev: String| -> Result<String, String> {
        let show = |rel: &str| git(root, &["show", &format!("{rev}:{dir}{rel}")]);
        if show(plan_parts::PLAN)?.0 != 0 {
            return Ok(String::new());
        }
        let read = |rel: &str| show(rel).ok().filter(|(rc, _)| *rc == 0).map(|(_, t)| t);
        Ok(plan_parts::full_at(&read, root, &rev, dir))
    };
    // the feature's name read from its path, either layout (498 T03)
    let number = l7r_gate_core::spec_dir::feature_of(dir)
        .map_or(dir, |(f, _)| f)
        .split('-')
        .next()
        .unwrap_or_default();
    let standing = git(
        root,
        &[
            "for-each-ref",
            "--points-at",
            sha,
            "--format=%(refname:lstrip=3)",
            super::super::REFS,
        ],
    )?
    .1;
    // the done refs and task branches at it by the names they stand for (463 T153), then the hand-ins standing
    let names: Vec<String> = kept_at(root, sha)?
        .into_iter()
        .map(|r| r.name)
        .chain(lines(&standing))
        .collect();
    let tasks = names
        .iter()
        .filter_map(|name| name.strip_prefix(number)?.strip_prefix('-'))
        .map(str::to_owned)
        .collect();
    Ok((at(format!("{sha}^"))?, at(sha.to_owned())?, tasks))
}

// The record of `path` merged from its three sides, written at `files` (base, ours, theirs), beside the merged plan where it is known;
// then THE TREE'S OWN ENTRIES laid over it (499 T07). A stop leaves the tree's file at ours' text (`stood`, the pick's driver failing)
// or at the merge the stop showed (`resolve.rs`'s `shown`), so an entry there that is neither side's was recorded since: `make
// plan-verdict`, run while the record stood unmerged beside a conflict. The file is merged as a further side over ours, so an entry
// the tree left alone is the three sides', and a newer verdict there wins a same-day tie. One that is blank or no JSON says nothing.
// WHY: 497 T90 (2026-12-20) had round 2's CLEAR recorded so; the next `make builder-done` merged the index's sides alone, round 1's
// entry came back, and the tick refused the task as unreviewed.
pub(super) fn merged(
    root: &Path,
    (path, sha): (&str, &str),
    plan: Option<&str>,
    files: &[String],
    stood: &str,
) -> Result<String, String> {
    let (base, theirs, tasks) = own_sides(root, path, sha)?;
    let carried = plan.map(|plan| l7r_gate_plan::plan::Carried {
        plan,
        base: &base,
        theirs: &theirs,
        tasks: &tasks,
    });
    let at = |i: usize| Path::new(&files[i]);
    let said = l7r_gate_plan::plan::merge_carried(at(0), at(1), at(2), plan, carried.as_ref());
    if said.code != 0 {
        return Err("a side is not JSON".to_owned());
    }
    let tree = std::fs::read_to_string(root.join(path)).unwrap_or_default();
    if tree != stood && !tree.trim().is_empty() {
        std::fs::write(at(0), stood).map_err(super::super::io)?;
        std::fs::write(at(2), tree).map_err(super::super::io)?;
        // a tree's file that is no JSON leaves the three sides' merge as written
        let _ = l7r_gate_plan::plan::merge_files(at(0), at(1), at(2), plan);
    }
    std::fs::read_to_string(at(1)).map_err(super::super::io)
}
