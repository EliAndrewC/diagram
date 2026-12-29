// The brief's refusals for a task's line: a ticked task ([`ticked`]), one that only ticks others ([`tick_task`]), one whose own wait has not landed ([`unlanded`]), one with no
// line ([`unlined`]) and one whose tree would start at a `develop` that lacks its line ([`unpromoted_wait`]); and where the builder
// reads a line its tree lacks ([`unpromoted`]). The last two are asked of the lines [`lines_to_start`] leaves.

use std::path::{Path, PathBuf};

use karo_lane_facts::builder_brief::{tick_only, TICKED};
use karo_queue::builder_queue::policy::tick_command;
use karo_records::features::tasks;

use super::{command, feature_dir, task_line, Ask, DEVELOP, STAGING};

// The refusal of a ticked task: the tasks of `lines` (feature `key`) whose box is ticked, open or archived, named with the lane
// repair's route and the filing of new work; none where every box is open.
pub(super) fn ticked(key: &str, lines: &[(&String, String)]) -> Option<String> {
    let done: Vec<&str> = lines
        .iter()
        .filter(|(_, l)| {
            let l = l.trim_start();
            l.starts_with("- [x]") || l.starts_with("- [X]")
        })
        .map(|(t, _)| t.as_str())
        .collect();
    (!done.is_empty()).then(|| format!("builder-brief: refused - {} {TICKED}, and a builder's tree for it would build beside that landing (470 T26). A lane repair is briefed for its entry: make builder-next prints its command whole, with REPAIR=<r<n>>. New work on a landed task is filed first: make task-add F={key} KIND=<kind>/<domain> TITLE=\"...\", then brief that task\n", done.join(", ")))
}

// PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
// The refusal of a brief naming a task that only ticks others (`tick_only`, the ranking's own reading): a pool tree may not run `make
// tick`, so the session does, by the command the ranking offers. The rest of a bundle is briefed without it. None where no line is one.
pub(super) fn tick_task(a: &Ask, key: &str, lines: &[(&String, String)]) -> Option<String> {
    let (ticks, rest): (Vec<_>, Vec<_>) = lines.iter().partition(|(_, l)| tick_only(l));
    let ids = |of: &[&(&String, String)]| of.iter().map(|(t, _)| (*t).clone()).collect::<Vec<_>>();
    let (ticks, rest) = (ids(&ticks), ids(&rest).join(","));
    if ticks.is_empty() {
        return None;
    }
    let others = if rest.is_empty() {
        String::new()
    } else {
        let a = Ask { task: &rest, ..*a };
        format!(
            "The rest is briefed without it:\n  {}\n",
            command(&a, key, a.kind)
        )
    };
    Some(format!("builder-brief: refused - {} only ticks other tasks, and make tick is refused in a builder's tree. Run it yourself:\n  {}\n{others}If the line is misread and names other work: SIZING_OK=\"<reason, two words or more>\"\n", ticks.join(", "), tick_command(key, &ticks)))
}

// PROCESS: BUILDER_SCHEDULING_POLICY.wait_never_passed
// The refusal of a task whose wait has not landed: the first task of `lines` (its feature's, not another's) whose line's `(waits: ...)`
// clause names a task whose box `all` (the feature's tasks) holds open, the bundle's own tasks aside, said with what it waits on; none
// where every wait has landed. The clause is read by `karo_records::features::waits::landing`, as the ranking reads it. It is asked
// whatever `SCHED_OK` passes: that sets aside the scheduling policy's pick, never a wait.
pub(super) fn unlanded(all: &str, lines: &[(&String, String)]) -> Option<String> {
    let open: Vec<&str> = all
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("- [ ] "))
        .filter_map(|l| l.split(' ').next())
        .collect();
    lines.iter().find_map(|(t, line)| {
        let rest = line.trim_start().strip_prefix("- [ ] ")?;
        let title = rest.strip_prefix(t.as_str())?.trim_start();
        let (_, named) = karo_records::features::waits::landing(title)?;
        let on: Vec<&str> = open
            .iter()
            .copied()
            .filter(|o| named(o) && !lines.iter().any(|(b, _)| b.as_str() == *o))
            .collect();
        (!on.is_empty()).then(|| {
            let on = on.join(", ");
            format!("builder-brief: refused - {t} waits on {on}, which its line's (waits: ...) names and whose box is open: not landed yet (499 T41). Brief it once {on} lands; a wait that no longer holds is reworded out of its line first\n")
        })
    })
}

// PROCESS: BUILDER_SCHEDULING_POLICY.wait_never_passed
// The refusal of a task whose time has not come: the first task of `lines` whose line's `(waits: <UTC time>)` clause
// (`until_waits`, the ranking's own reading) names a time still ahead; none where every one has come. Asked as [`unlanded`] is.
// PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
pub(super) fn untimely(lines: &[(&String, String)]) -> Option<String> {
    lines.iter().find_map(|(t, line)| {
        let rest = line.trim_start().strip_prefix("- [ ] ")?;
        let title = rest.strip_prefix(t.as_str())?.trim_start();
        let at = karo_queue::builder_queue::readings::until_waits(title)?;
        Some(format!("builder-brief: refused - {t} waits until {at}, which its line's (waits: ...) names (501 T51). Brief it from then; a wait that no longer holds is reworded out of its line first\n"))
    })
}

// Where the brief was asked, `cwd`'s tree, when it is not the clone and its own tasks.md holds `task` of feature `key`: the tree, that
// file's path in it, and whether its HEAD holds the line. A filing made there that never reached `staging` is seen by no other reading.
pub(super) fn own_line(
    cwd: &Path,
    clone: &Path,
    key: &str,
    task: &str,
) -> Option<(PathBuf, String, bool)> {
    let (_, top) = crate::git(cwd, &["rev-parse", "--show-toplevel"]);
    let tree = PathBuf::from(String::from_utf8_lossy(&top).trim());
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    if canon(&tree)? == canon(clone)? {
        return None;
    }
    let dir = feature_dir(&tree, key)?;
    task_line(&tasks::all_text(&dir).ok()?, task)?;
    let home = dir
        .strip_prefix(&tree)
        .unwrap_or(&dir)
        .display()
        .to_string();
    let committed = task_line(&tasks::all_text_at(&tree, "HEAD", key), task).is_some();
    Some((tree, home, committed))
}

// The file of the tree `tree` that holds `task` of the feature directory `d`, `home` its path there: the task's own, else its list.
fn held_in(tree: &Path, d: &Path, home: &str, task: &str) -> String {
    match karo_records::features::task_view::file_of(d, task) {
        Some((at, _)) => at.strip_prefix(tree).unwrap_or(&at).display().to_string(),
        None => format!("{home}/tasks.md"),
    }
}

// Why `task` has no line to brief from: where the clone has `staging`, a task that the clone's own tasks.md holds, or that of the tree the brief was asked
// in (`cwd`), is not yet filed onto `staging`; else it is not filed at all.
pub(super) fn unlined(
    (cwd, clone): (&Path, &Path),
    name: &str,
    key: &str,
    task: &str,
    staged: bool,
) -> String {
    let home = super::home_in(clone, name);
    let here = feature_dir(clone, key).and_then(|d| {
        task_line(&tasks::all_text(&d).ok()?, task)?;
        Some(held_in(clone, &d, &home, task))
    });
    if let Some(at) = here.filter(|_| staged) {
        return format!("builder-brief: refused - {task} is in the clone's {at} but not on {STAGING}: a task is briefed once it is filed - make file-staged MSG=\"<subject>\", then brief it again\n");
    }
    if let Some((tree, home, committed)) = own_line(cwd, clone, key, task).filter(|_| staged) {
        let first = if committed {
            ""
        } else {
            "It is not committed there: commit it first. "
        };
        let at = held_in(&tree, &tree.join(&home), &home, task);
        return format!("builder-brief: refused - {task} is in {}'s {at} but not on {STAGING}, where a brief reads it. {first}Run there: scripts/gates/karo-gate.sh land --file-onto-staging HEAD, then brief it again\n", tree.display());
    }
    // the standalone tasks' home has no list
    let list = if karo_records::features::lookup::is_home(name) {
        home
    } else {
        format!("{home}/tasks.md")
    };
    format!("builder-brief: refused - {list} has no task {task} (make task-add F={key} KIND=<kind>/<domain> TITLE=\"...\" files one)\n")
}

// The block's line for the tasks of `lines` (the brief's feature `key`, directory `name`) whose line `staging` holds and `develop`
// lacks yet: where the builder, their tree at `develop`, reads it; none where `develop` holds them all.
pub(super) fn unpromoted(
    clone: &Path,
    key: &str,
    name: &str,
    lines: &[(&String, String)],
) -> String {
    let on_develop = tasks::all_text_at(clone, DEVELOP, key);
    let ids: Vec<&str> = lines
        .iter()
        .map(|(t, _)| t.as_str())
        .filter(|t| !t.contains(':') && task_line(&on_develop, t).is_none())
        .collect();
    if ids.is_empty() {
        return String::new();
    }
    let home = karo_gate_task_base::feature_path_at(clone, STAGING, name)
        .unwrap_or_else(|| super::home_in(clone, name));
    // each task by the file that holds it: its own, else the list
    let own = karo_records::features::task_view::of_named(clone, STAGING, name);
    let mut at: Vec<String> = Vec::new();
    for id in &ids {
        let file = karo_records::features::task_view::holding(&own, id)
            .map_or_else(|| format!("{home}/tasks.md"), |f| f.path.clone());
        let shown = format!("`git show {STAGING}:{file}`");
        if !at.contains(&shown) {
            at.push(shown);
        }
    }
    format!(
        "{}'s line is filed on staging, not yet in your tree: {}.\n",
        ids.join(","),
        at.join(", ")
    )
}

// The refusal of a brief whose tree would start at `develop` lacking a task's line: the first task of `lines` (feature `key`; another
// feature's as `<feature>:<task>`) whose line `develop` lacks, with its wait as the ranking names it; none where `develop` holds them
// all, or does not stand (the handout refuses that on its own).
pub(super) fn unpromoted_wait(
    clone: &Path,
    key: &str,
    lines: &[(&String, String)],
) -> Option<String> {
    let verify = format!("{DEVELOP}^{{commit}}");
    if crate::git(clone, &["rev-parse", "-q", "--verify", &verify]).0 != Some(0) {
        return None;
    }
    lines.iter().find_map(|(t, _)| {
        let (f, id) = karo_text::names::own(key, t.as_str());
        let on = tasks::all_text_at(clone, DEVELOP, f);
        task_line(&on, id).is_none().then(|| {
            let wait = karo_queue::builder_queue::policy::unpromoted::wait(clone, f, id);
            format!("builder-brief: refused - {t}: {wait}. A tree starts at develop's tip, so a task is briefed once develop holds its line (468 T186); make builder-next offers the work it holds\n")
        })
    })
}

// PROCESS: WORK_COMPARED_WITH_DEVELOP.staging_start
// Those of `lines` (feature `key`) whose tree is still to start, or lacks the task's line: all but a task whose own tree, held for it
// (`common`'s registry), holds its line at its HEAD. Where a new tree would start says nothing of that one: its builder goes on in it,
// even where the task has left the first of the priority since and `develop` lacks its line still (S1987).
pub(super) fn lines_to_start<'a>(
    common: &Path,
    key: &str,
    lines: &[(&'a String, String)],
) -> Vec<(&'a String, String)> {
    let stands = |t: &str| {
        let (f, id) = karo_text::names::own(key, t);
        karo_text::builder_pool::holding(common, f, id)
            .is_some_and(|tree| task_line(&tasks::all_text_at(&tree, "HEAD", f), id).is_some())
    };
    lines.iter().filter(|(t, _)| !stands(t)).cloned().collect()
}
