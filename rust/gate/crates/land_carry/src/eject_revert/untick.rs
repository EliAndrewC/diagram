// The tick taken back with its work. The revert of an eject keeps the record as the tip has it, which would leave a task ticked, and
// the arbiter fix that its tick settled recorded as done, over work that is no longer there. So each task of the change that the tip
// holds ticked, where the tick is in the change itself (a hand-in carries its own) or in a later commit, is unticked in the same
// revert commit. The task may be of the ejection's own feature, or of another that the change names as `<key>:<id>`.
//
// - Its own file goes back among the open tasks as the tick's parent held it, with the rulings recorded in it since ([`file_reopened`]).
//   A task that was ticked as a line of a list stays ticked, and no list is written: every tick has moved a task's own file since
//   2026-12-25, and an eject reverts only what `develop` lacks, so none is met but in a closed feature
//   (`tests/untick_line.rs`).
// - The rows that the tick added to a file of rulings for that task are taken out, so the fix reads as open until the repair's own
//   hand-in carries it ([`settled_for`]). A tick of several tasks keeps the rows of the tasks that stay ticked.
// - The plan section that the tick archived goes back to the open plan ([`plan`]), where the repair's own tick will look for its
//   Approach block.
//
// A feature that the tick closed is found in `specs/closed/features/`, its files at the tick's parent in the open folder; with its task open
// again it moves back there in the same commit (`features::shelf`, 498 FR-012).
//
// None of this is a text revert of the tick, because the files it changed move on between the tick and the eject and the reverse of the
// tick's diff may no longer apply. A task whose tick or open file cannot be found is left ticked, and the eject still names it as
// `ticked`.
// PROCESS: TASK_TICK_BRANCH.eject_unticks

mod plan;

use std::path::Path;

use karo_gate_core::spec_dir;
use karo_records::features::{lookup, rulings, shelf, tasks};

use super::super::branches::short;
use super::super::unfinished::{git, lines};
use super::{must, task_now, ticked_at, touched, Ejection};

// What the untick did: the tasks it unticked, the arbiter fixes it reopened and the tick commits it took back, in short form.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Untick {
    pub tasks: Vec<String>,
    pub reopened: Vec<String>,
    pub ticks: Vec<String>,
}

// `path` as `rev` holds it, or None where `rev` lacks it. A feature's file is read where `rev` keeps that feature: the tick that closed it
// moved its directory to the closed features (`features::shelf`), so its parent holds the file in the other folder.
fn show(tree: &Path, rev: &str, path: &str) -> Option<String> {
    let read = |path: &str| {
        git(tree, &["show", &format!("{rev}:{path}")])
            .ok()
            .filter(|(rc, _)| *rc == 0)
            .map(|(_, text)| text)
    };
    read(path).or_else(|| {
        let (name, file) = spec_dir::feature_of(path)?;
        let stood = format!("{}/{file}", spec_dir::rel_at(tree, rev, name));
        (stood != path).then(|| read(&stood))?
    })
}

// `paths`, what a tick changed, each file of a feature named where the tree keeps that feature now, once.
fn now_at(tree: &Path, paths: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for path in paths {
        let now = match spec_dir::feature_of(&path) {
            Some((name, file)) => spec_dir::file_rel(tree, name, file),
            None => path,
        };
        if !out.contains(&now) {
            out.push(now);
        }
    }
    out
}

// Writes `text` to `path` of the tree. An error names the path.
pub fn put(tree: &Path, path: &str, text: &str) -> Result<(), String> {
    std::fs::write(tree.join(path), text).map_err(|why| format!("{path}: {why}"))
}

// A tick commit, the paths it changed, and the change's tasks that it had ticked, each as spec directory and id.
type Tick = (String, Vec<String>, Vec<(String, String)>);

// The spec directory that `key` names at `tip`: the one `specs/open/features/<key>-*` where there is no `specs/open/features/<key>`, else `key` itself.
fn spec_dir(tree: &Path, tip: &str, key: &str) -> Result<String, String> {
    // asked first for its error, since the listing below gives none for a `tip` that git cannot read
    must(
        tree,
        &["rev-parse", "--verify", "-q", &format!("{tip}^{{tree}}")],
    )?;
    let names: Vec<String> = spec_dir::all_at(tree, tip)
        .iter()
        .map(|p| p.rsplit('/').next().unwrap_or_default().to_owned())
        .collect();
    let like: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|n| n.starts_with(&format!("{key}-")))
        .collect();
    let own = names.iter().any(|n| n == key);
    Ok(match like[..] {
        [one] if !own => one.to_owned(),
        _ => key.to_owned(),
    })
}

// The newest commit that ticked `id` in the spec directory `dir`, its parent holding it open: one after the change, else the change
// itself, since a hand-in carries its own tick.
fn tick_of(
    tree: &Path,
    e: &Ejection,
    tip: &str,
    dir: &str,
    id: &str,
) -> Result<Option<String>, String> {
    let range = format!("{}..{tip}", e.change);
    // in either folder: a feature closed or reopened since the tick was in the other one then
    let [flat, open, closed] = spec_dir::places(dir, "");
    let mut commits = lines(&must(
        tree,
        &[
            "rev-list",
            "--no-merges",
            &range,
            "--",
            &flat,
            &open,
            &closed,
        ],
    )?);
    commits.push(e.change.clone());
    for c in commits {
        let now = tasks::all_text_at(tree, &c, dir);
        let before = tasks::all_text_at(tree, &format!("{c}^1"), dir);
        if tasks::archived(&now, id) && !tasks::archived(&before, id) {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

// Unticks `id` of the spec directory `dir` in the tree, its own file found in the `paths` that its tick `k` changed. False, with
// nothing written, where they hold none.
fn one(tree: &Path, dir: &str, k: &str, paths: &[String], id: &str) -> Result<bool, String> {
    let dir = format!("{}/", spec_dir::rel(tree, dir));
    own_file(paths, &dir, id).map_or(Ok(false), |file| file_reopened(tree, k, &dir, file))
}

// The folders of the open and the finished files of the feature directory `dir`'s tasks: its `tasks/` and `tasks/closed/`, or the two
// `standalone-tasks/` where `dir` is the standalone tasks' home.
fn folders(dir: &str) -> (String, String) {
    if lookup::is_home_dir(Path::new(dir)) {
        return (dir.to_owned(), dir.replacen("/open/", "/closed/", 1));
    }
    (format!("{dir}tasks/"), format!("{dir}tasks/closed/"))
}

// The name of `id`'s own file among `paths`, which are what a tick changed in the feature directory `dir`: the one it moved among the
// finished ones ([`folders`]). None for a task that is a line of a list.
fn own_file<'p>(paths: &'p [String], dir: &str, id: &str) -> Option<&'p str> {
    let (_, closed) = folders(dir);
    paths.iter().find_map(|p| {
        let name = p.strip_prefix(&closed)?;
        if lookup::is_standalone(id) {
            return (name == format!("{id}.md")).then_some(name);
        }
        let (_, own) = lookup::task_file(name)?;
        (tasks::id_key(own) == tasks::id_key(id)).then_some(name)
    })
}

// Puts the task file `name` of `dir` back among the open ones, as the parent of the tick `k` held it. False, with nothing written,
// where that commit or the tree lacks it.
fn file_reopened(tree: &Path, k: &str, dir: &str, name: &str) -> Result<bool, String> {
    let (open, closed) = folders(dir);
    let (open, closed) = (format!("{open}{name}"), format!("{closed}{name}"));
    let Some(text) = show(tree, &format!("{k}^1"), &open).filter(|_| tree.join(&closed).is_file())
    else {
        return Ok(false);
    };
    // git keeps no empty folder, so the open one is gone where the ticked task was its last
    if let Some(folder) = tree.join(&open).parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("{open}: {e}"))?;
    }
    // with the rulings that the finished file holds now, one recorded since the tick among them; [`reopen`] takes out the tick's own
    let now = std::fs::read_to_string(tree.join(&closed)).unwrap_or_default();
    put(tree, &open, &rulings::carried(&text, &now))?;
    std::fs::remove_file(tree.join(&closed)).map_err(|e| format!("{closed}: {e}"))?;
    must(tree, &["add", "-A", "--", &open, &closed]).map(|_| true)
}

// Whether `row` is a row that a tick wrote for the fix of one of `mine` (spec directory and id), so that a tick of several tasks
// reopens only the fixes of the tasks that are unticked. Two forms count. The hand-in's own row, `done` or `pending`, names its task as
// `<feature number> <task>` or `<spec directory> <task>`. Older `done` rows, written by a landing or a hand tick, have a note that ends
// `(<how> with <feature> <task>)`.
fn settled_for(row: &str, mine: &[(String, String)]) -> bool {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(row) else {
        return false;
    };
    let (note, task) = (
        v["note"].as_str().unwrap_or_default(),
        v["task"].as_str().unwrap_or_default(),
    );
    let named = |dir: &str, id: &str| {
        let number = dir.split('-').next().unwrap_or(dir);
        task == format!("{number} {id}") || task == format!("{dir} {id}")
    };
    let status = v["status"].as_str().unwrap_or_default();
    v["fix_of"].is_string()
        && mine.iter().any(|(dir, id)| {
            (status == "done" && note.ends_with(&format!(" with {dir} {id})")))
                || (matches!(status, "done" | "pending") && named(dir, id))
        })
}

// Takes out of the tree's files the rows that the tick `k` added for the tasks `mine` to each file of rulings it changed. Returns the
// fixes those rows had settled.
fn reopen(
    tree: &Path,
    k: &str,
    paths: &[String],
    mine: &[(String, String)],
) -> Result<Vec<String>, String> {
    // a task's own file moved by its tick is one path before it and another after, so the rows are asked of all of them together
    let rows = |rev: &str| -> String {
        let at = |p: &String| rulings::in_file(p, &show(tree, rev, p).unwrap_or_default());
        paths.iter().map(at).collect()
    };
    let (before, after) = (rows(&format!("{k}^1")), rows(k));
    let added: Vec<&str> = after
        .lines()
        .filter(|l| !before.lines().any(|b| b == *l) && settled_for(l, mine))
        .collect();
    let mut fixes = Vec::new();
    for p in paths.iter().filter(|p| rulings::is_place(p)) {
        let now = std::fs::read_to_string(tree.join(p)).unwrap_or_default();
        let kept = rulings::without(p, &now, &|l| added.contains(&l));
        if kept != now {
            put(tree, p, &kept)?;
            let was = rulings::in_file(p, &now);
            for a in added.iter().filter(|a| was.lines().any(|l| l == **a)) {
                let v: serde_json::Value = serde_json::from_str(a).unwrap_or_default();
                fixes.push(v["fix_of"].as_str().unwrap_or_default().to_owned());
            }
        }
    }
    Ok(fixes)
}

// Unticks in the tree each of `e`'s tasks that `tip` holds ticked by a tick in the change or after it, reopens the fixes those ticks
// settled for them (see the top of this file), and stages what it changed. The tree stands at `tip` with the revert staged.
pub(super) fn untick(tree: &Path, tip: &str, e: &Ejection) -> Result<Untick, String> {
    let mut out = Untick::default();
    let mut ticks: Vec<Tick> = Vec::new();
    let mut texts = tasks::TextsAt::new(tree, tip);
    for task in ticked_at(tree, tip, e) {
        // a task that the task map moved is unticked where it stands now
        let (key, id) = task_now(&mut texts, &e.feature, &task);
        let (key, id) = (key.as_str(), id.as_str());
        let dir = spec_dir(tree, tip, key)?;
        let Some(k) = tick_of(tree, e, tip, &dir, id)? else {
            continue;
        };
        let paths = now_at(tree, touched(tree, &k)?);
        if one(tree, &dir, &k, &paths, id)? {
            plan::back(tree, &dir, &k, id)?;
            let mine = (dir, id.to_owned());
            out.tasks.push(task.clone());
            match ticks.iter_mut().find(|(c, _, _)| *c == k) {
                Some(slot) => slot.2.push(mine),
                None => ticks.push((k, paths, vec![mine])),
            }
        }
    }
    for (k, paths, mine) in &ticks {
        out.ticks.push(short(k));
        out.reopened.extend(reopen(tree, k, paths, mine)?);
    }
    if !out.tasks.is_empty() {
        must(tree, &["add", "-A", "--", "specs"])?;
        // a feature whose close is taken back with its task goes back among the open ones
        let dirs: Vec<String> = ticks
            .iter()
            .flat_map(|(_, _, mine)| mine)
            .map(|(dir, _)| spec_dir::rel(tree, dir))
            .collect();
        shelf::settle(tree, dirs.iter().map(String::as_str))?;
    }
    Ok(out)
}

#[cfg(test)]
mod rows {
    // The hand-in's own row, done or pending, is the task's where it names it by its feature's number or its directory's name.
    // Another task's row, a declined one, a ruling and a line that cannot be read are not.
    // Asserts TASK_TICK_BRANCH.eject_unticks.
    #[test]
    fn a_hand_in_s_own_row_done_or_pending_is_its_task_s() {
        let mine = [("486-one".to_owned(), "T16".to_owned())];
        let of = |status: &str, task: &str| {
            format!("{{\"fix_of\":\"ask:x\",\"status\":\"{status}\",\"task\":\"{task}\",\"note\":\"built\"}}")
        };
        assert!(super::settled_for(&of("done", "486 T16"), &mine));
        assert!(super::settled_for(&of("pending", "486-one T16"), &mine));
        assert!(!super::settled_for(&of("pending", "486 T15"), &mine));
        assert!(!super::settled_for(&of("declined", "486 T16"), &mine));
        assert!(!super::settled_for(
            "{\"trigger\":\"ask:x\",\"task\":\"486 T16\"}",
            &mine
        ));
        assert!(!super::settled_for("not json", &mine));
    }
}
