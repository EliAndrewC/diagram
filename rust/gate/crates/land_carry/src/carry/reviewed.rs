// A plan review record a pick left unmerged, merged in process beside the merged plan.md: the carried commit's own entries are told from
// the rest, and what was recorded in the tree while the file stood unmerged is kept.

use std::collections::HashMap;
use std::path::Path;

use l7r_base::names::STANDALONE;
use l7r_gate_plan::plan::blobs;
use l7r_records::features::archive::plan_parts;
use l7r_records::features::task_file::Listed;
use l7r_records::features::{lookup, task_view};

use super::super::unfinished::{git, lines};
use super::{kept_at, RECORD};

// What tells the carried commit's own entries of the record from the rest (`rust/gate/crates/plan/src/plan/merge.rs`): the plan beside the
// record at `path` as the commit's parent holds it and as the commit does (empty where one holds none), and the tasks of its feature the
// commit is kept for. Those are read from each done, task or hand-in ref at the commit, `<n>-<task>` with `<n>` the feature's number. A
// commit carried from a tree by hand has no ref and names none, and its own entries are those its plan changed.
fn own_sides(root: &Path, path: &str, sha: &str) -> Result<(String, String, Vec<String>), String> {
    let dir = path.strip_suffix(RECORD).unwrap_or_default();
    let sides = [format!("{sha}^"), sha.to_owned()];
    let files = plans_read(root, dir, &sides);
    let home = lookup::is_home_dir(Path::new(dir));
    let within = dir.trim_end_matches('/');
    let within = within.strip_prefix("specs/").unwrap_or(within);
    // the whole plan at `rev`, its rolled-over parts too, with the section of each of its open `tasks`; "" where a feature holds no plan.md
    let at = |rev: &str, tasks: &[Listed]| -> Result<String, String> {
        let show = |rel: &str| {
            let name = format!("{rev}:{dir}{rel}");
            match files.get(&name) {
                Some(text) => Ok((0, text.clone())),
                None => git(root, &["show", &name]),
            }
        };
        if !home && show(plan_parts::PLAN)?.0 != 0 {
            return Ok(String::new());
        }
        let read = |rel: &str| show(rel).ok().filter(|(rc, _)| *rc == 0).map(|(_, t)| t);
        Ok(task_view::with_sections(
            plan_parts::full_with(&read),
            tasks,
            true,
        ))
    };
    let filed = |rev: &str| task_view::of_revision(root, rev, &[within]).concat();
    let (was, mut now) = (filed(&sides[0]), filed(&sides[1]));
    // a task whose file the commit closes was reviewed as the commit fills it, its headings in no open text of either side
    for file in now.iter_mut().filter(|f| !f.open) {
        file.open = was.iter().any(|w| w.open && w.id() == file.id());
    }
    // the feature's name read from its path, in either layout of the spec directories; the standalone tasks' refs open with their key
    let number = l7r_gate_core::spec_dir::feature_of(dir)
        .map_or(dir, |(f, _)| f)
        .split('-')
        .next()
        .unwrap_or_default();
    let number = if home { STANDALONE } else { number };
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
    // the done refs and task branches at it by the names they stand for, then the hand-ins standing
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
    Ok((at(&sides[0], &was)?, at(&sides[1], &now)?, tasks))
}

// The plan.md of `dir` at each of `revs` and the parts it lists, by `<rev>:<path>`, in two processes: a plan of many parts, a process
// a part, took longer than the rest of a merge. A file that could not be read is left out.
fn plans_read(root: &Path, dir: &str, revs: &[String]) -> HashMap<String, String> {
    let texts = |names: Vec<String>| {
        let read = blobs(root, &names);
        let whole = names.into_iter().zip(read);
        whole.filter_map(|(name, text)| Some((name, text?)))
    };
    let plan = |rev: &String| format!("{rev}:{dir}{}", plan_parts::PLAN);
    let mut files: HashMap<String, String> = texts(revs.iter().map(plan).collect()).collect();
    let mut parts = Vec::new();
    for rev in revs {
        let listed = files.get(&plan(rev)).map(|text| plan_parts::listed(text));
        let listed = listed.unwrap_or_default().into_iter();
        parts.extend(listed.map(|part| format!("{rev}:{dir}{part}")));
    }
    files.extend(texts(parts));
    files
}

// The record of `path` merged from its three sides, written at `files` (base, ours, theirs), beside the merged plan where it is known; then
// the tree's own entries laid over it. A stop leaves the tree's file at ours' text (`stood`, the pick's driver failing) or at the merge the
// stop showed (`shown` in `rust/gate/crates/land_carry/src/carry/resolve.rs`), so an entry there that is neither side's was recorded since:
// `make plan-verdict` run while the record stood unmerged beside a conflict. Merged from the index's sides alone, that verdict would be
// lost and the task refused as unreviewed. So the tree's file is merged as a further side over ours: an entry the tree left alone is the
// three sides', and a newer verdict there wins a tie on the same day. A tree's file that is blank or no JSON says nothing.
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
