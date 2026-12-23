// THE TICK TAKEN BACK WITH ITS WORK (477 T354): a task's box ticks at its promotion onto develop (477 T198), so an eject after it
// reverted the work and left the box ticked, and the round arbiter's fix the tick settled recorded done (2026-12-10: lane-382
// ejected 477 T151's 034e01d555 as r443, T151 ticked by fe913f3c0f and `ask:t151-hold-three-occurrences` done). The revert keeps
// the record as the tip has it (D21 step 3) but for this: each task of the change the tip holds ticked, whose tick is a commit
// after the change or the change itself (486 T08: the hand-in carries its tick), is unticked in the same revert commit - its own
// feature's, or another's the change names `<key>:<id>`, in that feature's spec directory -
//
// - its block put back where the tick took it from (tasks.md or its part, as the tick's parent held it, open), in task order among
//   the boxes the tip holds there, and taken out of wherever the tip holds it ticked; an archive part left with no box is removed,
//   the index and note written again (`l7r_records`'s `archive::take_out`);
// - the rows the tick added to an `arbiter.jsonl` FOR THAT TASK taken out, so the fix reads open again until the repair's own
//   hand-in carries it: the hand-in's own `done` or `pending` row naming its task (486 T16, plan D8; spec FR-004), or a `done`
//   row a landing's settling wrote before 486 T16, its note ending `(<how> with <feature> <task>)`, so a tick of several tasks
//   keeps the rows of the tasks left ticked.
//
// Not text reverts of the tick: tasks.md moves between the tick and the eject (477 T343's kind tags did, and the reverse of
// fe913f3c0f's tasks.md hunk did not apply at the eject's tip 27ff9e48f4). A task whose tick or blocks cannot be found is left
// ticked, as before, and named `ticked` (477 T264). The plan section the tick archived goes back to the open plan with the box
// ([`plan`], 477 T380), so the repair's re-tick finds its Approach block there.
// PROCESS: TASK_TICK_BRANCH.eject_unticks

mod plan;

use std::path::Path;

use l7r_gate_core::spec_dir;
use l7r_records::features::{archive, lookup, tasks};

use super::super::branches::short;
use super::super::unfinished::{git, lines};
use super::{must, task_now, ticked_at, touched, Ejection};

// What the untick did: the tasks unticked, the arbiter fixes reopened, and the tick commits taken back (short).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Untick {
    pub tasks: Vec<String>,
    pub reopened: Vec<String>,
    pub ticks: Vec<String>,
}

// `path` as `rev` holds it, none where it lacks it.
fn show(tree: &Path, rev: &str, path: &str) -> Option<String> {
    git(tree, &["show", &format!("{rev}:{path}")])
        .ok()
        .filter(|(rc, _)| *rc == 0)
        .map(|(_, text)| text)
}

// `text` written to `path` of the tree, a failure named with its path.
pub fn put(tree: &Path, path: &str, text: &str) -> Result<(), String> {
    std::fs::write(tree.join(path), text).map_err(|why| format!("{path}: {why}"))
}

// A tick commit, the paths it changed and the tasks of the change it unticked (spec directory, id).
type Tick = (String, Vec<String>, Vec<(String, String)>);

// A task's place in task order: its number, then its letter.
fn order(id: &str) -> (u64, &str) {
    let end = id[1..]
        .find(|c: char| !c.is_ascii_digit())
        .map_or(id.len(), |i| i + 1);
    (id[1..end].parse().unwrap_or(u64::MAX), &id[end..])
}

// The byte span of `id`'s block in `text` - its box (open where `open`, else ticked) and the lines under it, up to the next
// column-0 box, heading or blank line.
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

// Where `id`'s block goes in `text`: before the first column-0 box whose id orders after it or that has none (the GM review box),
// else at the end.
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

// The spec directory `key` names at `tip` (as `TextsAt` reads it): the one `specs/<key>-*` where `specs/<key>` is none, else `key`.
fn spec_dir(tree: &Path, tip: &str, key: &str) -> Result<String, String> {
    // every feature `tip` holds, either layout (498 T03); its git error said as the listing's was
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

// The newest commit that ticked `id` in spec directory `dir` (its parent holding it open): one after the change, else the change
// itself - a hand-in carries its own tick (486 T08, plan D4), which the revert's kept record would otherwise leave standing.
fn tick_of(
    tree: &Path,
    e: &Ejection,
    tip: &str,
    dir: &str,
    id: &str,
) -> Result<Option<String>, String> {
    let range = format!("{}..{tip}", e.change);
    let spec = format!("{}/", spec_dir::rel_at(tree, tip, dir));
    let mut commits = lines(&must(
        tree,
        &["rev-list", "--no-merges", &range, "--", &spec],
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

// `id` of spec directory `dir` unticked in the tree by the paths its tick `k` changed (`paths`): false, nothing written, where a
// block is not found.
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

// The name of `id`'s own file among `paths`, those a tick changed in the feature directory `dir`: one it moved to `tasks/closed/`
// (498 T07).
fn own_file<'p>(paths: &'p [String], dir: &str, id: &str) -> Option<&'p str> {
    let closed = format!("{dir}tasks/closed/");
    paths.iter().find_map(|p| {
        let name = p.strip_prefix(&closed)?;
        let (_, own) = lookup::task_file(name)?;
        (tasks::id_key(own) == tasks::id_key(id)).then_some(name)
    })
}

// The task file `name` of `dir` put back among the open ones as the tick `k`'s parent held it: false, nothing written, where that
// commit or the tree lacks it.
fn file_reopened(tree: &Path, k: &str, dir: &str, name: &str) -> Result<bool, String> {
    let (open, closed) = (
        format!("{dir}tasks/{name}"),
        format!("{dir}tasks/closed/{name}"),
    );
    let Some(text) = show(tree, &format!("{k}^1"), &open).filter(|_| tree.join(&closed).is_file())
    else {
        return Ok(false);
    };
    put(tree, &open, &text)?;
    std::fs::remove_file(tree.join(&closed)).map_err(|e| format!("{closed}: {e}"))?;
    must(tree, &["add", "-A", "--", &open, &closed]).map(|_| true)
}

// Whether `row` is a fix's row the tick wrote for one of `mine` (spec directory, id), so a tick of several tasks reopens only the
// unticked tasks' fixes: a `done` row whose note ends `(<how> with <feature> <task>)` (a landing's or a hand tick's settling
// before 486 T16), or - the hand-in's own row (486 T16, plan D8; spec FR-004), which names its task `<feature number> <task>`
// (486 T11) - a `done` or `pending` row of that task.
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

// The rows tick `k` added for the tasks `mine` to each `arbiter.jsonl` it changed, taken out of the tree's: the fixes they
// settled.
fn reopen(
    tree: &Path,
    k: &str,
    paths: &[String],
    mine: &[(String, String)],
) -> Result<Vec<String>, String> {
    let mut fixes = Vec::new();
    for p in paths
        .iter()
        .filter(|p| p.starts_with("specs/") && p.ends_with("/arbiter.jsonl"))
    {
        let before = show(tree, &format!("{k}^1"), p).unwrap_or_default();
        let added: Vec<String> = show(tree, k, p)
            .unwrap_or_default()
            .lines()
            .filter(|l| !before.lines().any(|b| b == *l) && settled_for(l, mine))
            .map(str::to_owned)
            .collect();
        let now = std::fs::read_to_string(tree.join(p)).unwrap_or_default();
        let kept: String = now
            .split_inclusive('\n')
            .filter(|l| !added.iter().any(|a| a == l.trim_end_matches('\n')))
            .collect();
        if kept != now {
            put(tree, p, &kept)?;
            for a in &added {
                let v: serde_json::Value = serde_json::from_str(a).unwrap_or_default();
                fixes.push(v["fix_of"].as_str().unwrap_or_default().to_owned());
            }
        }
    }
    Ok(fixes)
}

// Each of `e`'s tasks `tip` holds ticked by a tick after the change - its own feature's, or another's named `<key>:<id>` -
// unticked in the tree (checked out at `tip`, the revert staged), and the fixes those ticks settled for them reopened (the module's
// doc); what it changed staged.
pub(super) fn untick(tree: &Path, tip: &str, e: &Ejection) -> Result<Untick, String> {
    let mut out = Untick::default();
    let mut ticks: Vec<Tick> = Vec::new();
    let mut texts = tasks::TextsAt::new(tree, tip);
    for task in ticked_at(tree, tip, e) {
        // a task the map moved is unticked where it stands now (489 T27)
        let (key, id) = task_now(&mut texts, &e.feature, &task);
        let (key, id) = (key.as_str(), id.as_str());
        let dir = spec_dir(tree, tip, key)?;
        let Some(k) = tick_of(tree, e, tip, &dir, id)? else {
            continue;
        };
        let paths = touched(tree, &k)?;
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
    }
    Ok(out)
}

#[cfg(test)]
mod rows {
    // 486 T16: the hand-in's own row, done or pending, naming its task by its feature's number or its directory's name, is the
    // task's; another task's, a ruling's or an unread line is not.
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
