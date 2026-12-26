// PROCESS: FEATURE_TASK_CAP.one_task_moved
//
// `make task-move T=<id> F=<feature|standalone> TO=<feature|standalone>`: ONE NAMED TASK moved out of its feature, or out of the standalone
// tasks, into another, neither of them closing. It is the closing move ([`super::run`]) with every other task staying, so what goes with
// the task is what goes there: its file with its title, text and rulings, its reviews, its queue entry, its place on the run list, its
// holds and its owed repairs.
//
// WHAT DIFFERS, since the task's old feature goes on:
// - its old file is taken out and not closed as withdrawn: the map says where it went;
// - what it waited on there is open still, so the wait is kept, by the whole id;
// - THE WAITS THAT NAME IT are renamed ([`waits_renamed`]): `waits-on:` of every open task, `waits=` of every open feature's queue; and an
//   open task that waited on it in words alone (`after T5`) gets the wait in its header, as those words read only its own feature.
//
// REFUSED, nothing written: a task that is no open file there, one that a builder's tree or a waiting hand-in holds, whose work would come
// back under the old id, and a feature that is closed or full, as `make task-add` refuses it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use l7r_records::features::archive::stage_paths;
use l7r_records::features::lookup::is_home_dir;
use l7r_records::features::tasks::id_key;
use l7r_records::features::{feature_dirs, moved, task_file, task_view};
use l7r_text::names::{key_for, own, STANDALONE};

use super::records::FILES;
use super::rewrite::{once, said, waited, waited_in, Moved};
use super::{answered, finished, gather, held, number, run, Settings, Settled, USAGE};
use crate::tick::{spec_dir, Env};
use crate::{now_secs, reply, utc_text, write_file, Reply};

// The word before one task's arguments.
pub(super) const WORD: &str = "--one";

fn refused(why: &str) -> Reply {
    let said = format!("task-move: refused, nothing written - {why}\n");
    reply(String::new(), said, 2)
}

// Why no task `task` of the feature at `d` can be moved: where it stands.
fn absent(root: &Path, d: &Path, task: &str) -> String {
    let from = number(d);
    let name = said(&from, task);
    if let Some((f, t)) = moved::moved_to(root, &from, task) {
        let now = said(&f, &t);
        return format!("{name} was moved already: it is {now} ({})", super::MAP);
    }
    match task_view::file_of(d, task) {
        Some((_, false)) => format!("{name} is closed"),
        _ => format!("{name} is no open task that is a file of its own"),
    }
}

// The command, its words the task, where it is and where it goes.
pub(super) fn cli(args: &[String], root: &Path, env: Env) -> Reply {
    let [task, from, to] = args else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    let place = |name: &str| {
        spec_dir(root, name)
            .filter(|_| !name.is_empty())
            .ok_or_else(|| refused(&format!("no single feature `{name}`")))
    };
    let (d, to) = match place(key_for(from, task)).and_then(|d| Ok((d, place(to)?))) {
        Ok(both) => both,
        Err(no) => return no,
    };
    if d == to {
        return refused(&format!("{task} is in {} already", number(&d)));
    }
    let mut locks = Vec::new();
    for home in [&d, &to] {
        match super::super::lock(root, home, env) {
            Ok(held) => locks.push(held),
            Err(no) => return no,
        }
    }
    let common = l7r_text::layout::common_dir(root);
    if let Err(no) = may_move(root, (&d, &to), task, common.as_deref()) {
        return no;
    }
    let key = id_key(task);
    let every = gather::gather(&d, "").open.into_iter();
    let stay: BTreeSet<String> = every.map(|b| id_key(&b.id)).filter(|k| *k != key).collect();
    let repairs = l7r_queue::builder_queue::repairs::open;
    let s = Settings {
        fill: usize::MAX,
        cap: usize::MAX,
        date: utc_text(now_secs())[..10].to_owned(),
        open_repairs: common.as_deref().map_or_else(Vec::new, repairs),
        common,
        stay,
        one: true,
        // never asked: one task goes whole into the feature named
        claim: &super::unclaimed,
    };
    finished(root, &d, answered(run(root, &d, &[to], &s)), env)
}

// Whether `task` may go from the first of `dirs` to the second, by what stands in the tree and in the git common directory; else the
// refusal.
fn may_move(
    root: &Path,
    (d, to): (&Path, &Path),
    task: &str,
    common: Option<&Path>,
) -> Result<(), Reply> {
    let key = id_key(task);
    let files = task_view::of_dir(d);
    let mut open = files.iter().filter(|f| f.open);
    if !open.any(|f| id_key(task_view::own_id(f)) == key) {
        return Err(refused(&absent(root, d, task)));
    }
    let from = number(d);
    if common.is_some_and(|c| held(c, &from).contains(&key)) {
        return Err(refused(&format!("a builder's tree or a hand-in on the lane holds {}: move it once that has landed or is let go (make builder-trees, make lane)", said(&from, task))));
    }
    if is_home_dir(to) {
        return Ok(());
    }
    super::super::cap::refusal(to).map_or(Ok(()), |mut full| {
        full.stderr = full.stderr.replacen("task-add:", "task-move:", 1);
        Err(full)
    })
}

// What the move leaves to do in the tree at `root` once the task has left `d`: the waits that name it renamed, each file said on `out`, and
// every file the move wrote staged, since `make file-staged` commits what is staged and leaves another change as it stands.
pub(super) fn settled(root: &Path, d: &Path, m: &Settled, out: &mut String) -> Result<(), String> {
    let mut wrote = waits_renamed(root, m)?;
    for path in &wrote {
        let line = format!("task-move: {path}: its waits name the task by its new id\n");
        out.push_str(&line);
    }
    wrote.push(super::MAP.to_owned());
    let records = ["queue.txt", "tasks.md"].into_iter().chain(FILES);
    for name in records {
        for home in [d].into_iter().chain(m.dirs.iter().map(PathBuf::as_path)) {
            let at = home.join(name);
            let path = at.strip_prefix(root).unwrap_or(&at);
            wrote.push(path.to_string_lossy().into_owned());
        }
    }
    let wrote: Vec<&str> = wrote.iter().map(String::as_str).collect();
    stage_paths(root, &wrote)
}

// The waits of every open task that name the moved one renamed, in the tasks' files and the queues: the paths written, from `root`.
fn waits_renamed(root: &Path, m: &Settled) -> Result<Vec<String>, String> {
    let specs = root.join("specs");
    let mut dirs = feature_dirs(&specs);
    dirs.retain(|d| !d.starts_with(specs.join("closed")));
    let home = spec_dir(root, STANDALONE).filter(|d| !dirs.contains(d));
    dirs.extend(home);
    let mut out = Vec::new();
    for d in dirs {
        let mut texts: Vec<(PathBuf, String)> = Vec::new();
        for file in task_view::of_dir(&d).iter().filter(|f| f.open) {
            let at = task_view::on_disk(&d, file);
            let text = std::fs::read_to_string(&at).unwrap_or_default();
            // the waits that its words said, and can say no more
            let words = m.crossing.get(&id_key(task_view::own_id(file)));
            let words = words.filter(|_| number(&d) == m.closing);
            texts.extend(header(&text, words, m).map(|new| (at, new)));
        }
        let at = d.join("queue.txt");
        let was = std::fs::read_to_string(&at).unwrap_or_default();
        let new = queue(&was, &number(&d), m);
        if new != was {
            texts.push((at, new));
        }
        for (at, text) in texts {
            write_file(&at, text.as_bytes())?;
            let path = at.strip_prefix(root).unwrap_or(&at);
            out.push(path.to_string_lossy().into_owned());
        }
    }
    Ok(out)
}

// The task's file `text` with its `waits-on` renamed, and `words` after it; none where nothing changes, or its header does not read.
fn header(text: &str, words: Option<&Vec<String>>, m: &Settled) -> Option<String> {
    let (fields, _) = task_file::split(text).ok()?;
    let listed = fields.iter().find(|(key, _)| *key == "waits-on");
    let was = listed.map_or("", |(_, value)| *value);
    let same = waited(was, &m.closing, &Moved::new());
    let mut now = waited(was, &m.closing, &m.moved);
    now.extend(words.into_iter().flatten().cloned());
    if now == same {
        return None;
    }
    task_file::with_field(text, "waits-on", &once(now)).ok()
}

// The queue `text` of the feature numbered `of` with each `waits=` on the moved task by its new reference.
fn queue(text: &str, of: &str, m: &Settled) -> String {
    let renamed = |wait: &str| {
        let (f, id) = own(of, wait);
        let at = m.moved.get(&id_key(id)).filter(|_| f == m.closing);
        at.map_or_else(|| wait.to_owned(), |(f, n)| waited_in(of, f, n))
    };
    let line = |l: &str| {
        let head = l.find(" note=").unwrap_or(l.len());
        let at = l[..head].find(" waits=").filter(|_| !l.starts_with('#'));
        let Some(at) = at.map(|at| at + " waits=".len()) else {
            return l.to_owned();
        };
        let to = l[at..].find([' ', '\n']).map_or(l.len(), |n| at + n);
        let waits: Vec<String> = l[at..to].split(',').map(renamed).collect();
        format!("{}{}{}", &l[..at], waits.join(","), &l[to..])
    };
    text.split_inclusive('\n').map(line).collect()
}
