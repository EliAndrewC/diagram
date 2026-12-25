// The tick taken back with its work. The revert of an eject keeps the record as the tip has it, which would leave a task ticked, and
// the arbiter fix that its tick settled recorded as done, over work that is no longer there. So each task of the change that the tip
// holds ticked, where the tick is in the change itself (a hand-in carries its own) or in a later commit, is unticked in the same
// revert commit. The task may be of the ejection's own feature, or of another that the change names as `<key>:<id>`.
//
// - Its block goes back as the tick's parent held it, open, to the file the tick took it from, tasks.md or a part of it, in task order
//   among the boxes the tip holds there. An edit made since in the archive is lost. It is taken out of the file that holds it ticked,
//   among those the tick changed. An archive part left with no box is removed, and the archive's index and note are written again
//   (`archive::take_out`).
// - The rows that the tick added to a file of rulings for that task are taken out, so the fix reads as open until the repair's own
//   hand-in carries it ([`settled_for`]). A tick of several tasks keeps the rows of the tasks that stay ticked.
// - The plan section that the tick archived goes back to the open plan ([`plan`]), where the repair's own tick will look for its
//   Approach block.
//
// A feature that the tick closed is found in `specs/closed/features/`, its files at the tick's parent in the open folder; with its task open
// again it moves back there in the same commit (`features::shelf`, 498 FR-012).
//
// None of this is a text revert of the tick, because tasks.md moves on between the tick and the eject and the reverse of the tick's
// diff may no longer apply. A task whose tick or blocks cannot be found is left ticked, and the eject still names it as `ticked`.
// PROCESS: TASK_TICK_BRANCH.eject_unticks

mod plan;

use std::path::Path;

use l7r_gate_core::spec_dir;
use l7r_records::features::{archive, lookup, rulings, shelf, tasks};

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

// A task's place in task order: its number, then the letter after it.
fn order(id: &str) -> (u64, &str) {
    let end = id[1..]
        .find(|c: char| !c.is_ascii_digit())
        .map_or(id.len(), |i| i + 1);
    (id[1..end].parse().unwrap_or(u64::MAX), &id[end..])
}

// The byte span of `id`'s block in `text`: its box, open or ticked as `open` says, with the lines under it up to the next box or
// heading at the line's start or the next blank line.
fn block(text: &str, id: &str, open: bool) -> Option<(usize, usize)> {
    let (mut at, mut start) = (0, None);
    for line in text.split_inclusive('\n') {
        match start {
            Some(s)
                if line.starts_with("- [") || line.starts_with('#') || line.trim().is_empty() =>
            {
                return Some((s, at))
            }
            Some(_) => {}
            None => {
                let ticked = line.starts_with("- [x]") || line.starts_with("- [X]");
                if tasks::line_id(line) == Some(id)
                    && (if open {
                        line.starts_with("- [ ]")
                    } else {
                        ticked
                    })
                {
                    start = Some(at);
                }
            }
        }
        at += line.len();
    }
    start.map(|s| (s, at))
}

// Where `id`'s block goes in `text`: before the first box whose id orders after it or that has no id (the GM review box), else at the
// end.
fn place(text: &str, id: &str) -> usize {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with("- [")
            && tasks::line_id(line).is_none_or(|other| order(other) > order(id))
        {
            return at;
        }
        at += line.len();
    }
    text.len()
}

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

// Unticks `id` of the spec directory `dir` in the tree, finding its blocks in the `paths` that its tick `k` changed. False, with
// nothing written, where a block is not found.
fn one(tree: &Path, dir: &str, k: &str, paths: &[String], id: &str) -> Result<bool, String> {
    let dir = format!("{}/", spec_dir::rel(tree, dir));
    let open_file = |p: &str| {
        p == format!("{dir}tasks.md")
            || (p.starts_with(&format!("{dir}tasks/"))
                && Path::new(p).extension().is_some_and(|x| x == "md"))
    };
    let done_file = |p: &str| {
        p == format!("{dir}tasks-done.md") || p.starts_with(&format!("{dir}archive/tasks-done/"))
    };
    let read = |p: &str| std::fs::read_to_string(tree.join(p)).ok();
    if let Some(file) = own_file(paths, &dir, id) {
        return file_reopened(tree, k, &dir, file);
    }
    let opened = paths.iter().filter(|p| open_file(p)).find_map(|p| {
        let text = show(tree, &format!("{k}^1"), p)?;
        let (s, end) = block(&text, id, true)?;
        Some((p.clone(), text[s..end].to_owned()))
    });
    let held = paths
        .iter()
        .filter(|p| open_file(p) || done_file(p))
        .find_map(|p| {
            let text = read(p)?;
            block(&text, id, false).map(|span| (p.clone(), text, span))
        });
    let (Some((to, open)), Some((from, text, (s, end)))) = (opened, held) else {
        return Ok(false);
    };
    if read(&to).is_none() {
        return Ok(false);
    }
    let rest = format!("{}{}", &text[..s], &text[end..]);
    let write = |p: &str, t: &str| put(tree, p, t);
    write(&from, &rest)?;
    if let Some(name) = from.strip_prefix(&format!("{dir}{}/", archive::DIR)) {
        archive::take_out(&tree.join(&dir), archive::TASKS_DONE, name, id)?;
    }
    let mut text = read(&to).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.insert_str(place(&text, id), &open);
    write(&to, &text)?;
    Ok(true)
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
