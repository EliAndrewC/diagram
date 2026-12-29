// The wait a builder writes for its own task (`make builder-done WAITS="T<n>"`): the task's own file as `staging` holds it, the tasks
// waited on added to its `waits-on`. Only a wait on a task is taken: a GM question, a lane batch or the session's own step is a hold,
// `make pool-hold ON=`, the session's to set, since a builder can neither ask nor form one.

use karo_records::features::{task_file, task_view};
use karo_text::names::STANDALONE;

use super::{boxes, dir_of, waits};
use crate::builder_tree::{feature_key, Pool};

// The field of a task's file that names what it waits on.
const WAITS_ON: &str = "waits-on";

// The tasks' files with the wait written.
#[derive(Debug)]
pub struct Written {
    // Each file whose text changes, by its path from the root; none where every one already held the wait.
    pub files: Vec<(String, String)>,
    // The files the wait stands in, as the reply names them.
    pub said: String,
    // The tasks waited on, as given.
    pub on: String,
}

// The files of `tasks` of the feature keyed `key` at revision `rev`, each waiting on `on`.
pub fn written(
    p: &Pool,
    (key, tasks): (&str, &[String]),
    on: &str,
    rev: &str,
) -> Result<Written, String> {
    let on = asked(key, tasks, on)?;
    let dir = dir_of(p, key)?;
    let (open, done) = boxes(p, &dir);
    if let Some(why) = waits::refused(p, key, (&open, &done), &waits::list_of(p, &dir), &on) {
        return Err(why);
    }
    let spec = karo_gate_task_base::feature_path_at(&p.clone, rev, key)
        .ok_or_else(|| format!("staging holds no directory of feature {key}"))?;
    let name = spec.rsplit('/').next().unwrap_or_default();
    let listed = task_view::of_named(&p.clone, rev, name);
    let refs: Vec<String> = on.iter().map(|w| reference(p, key, w)).collect();
    let (mut files, mut said) = (Vec::new(), Vec::new());
    for t in tasks {
        let file = task_view::holding(&listed, t)
            .filter(|f| f.open)
            .ok_or_else(|| format!("{t} has no open file of its own on staging to write the wait in: say in your report what it waits on"))?;
        let shown = crate::git_out(&p.clone, &["show", &format!("{rev}:{}", file.path)])
            .map_err(|e| format!("{}: {e}", file.path))?;
        let old = String::from_utf8_lossy(&shown.stdout).into_owned();
        let text = with(&old, &refs).map_err(|why| format!("{}: {why}", file.path))?;
        if text != old {
            files.push((file.path.clone(), text));
        }
        said.push(file.path.clone());
    }
    Ok(Written {
        files,
        said: said.join(", "),
        on: on.join(","),
    })
}

// The wait `w` (`T<n>` of the feature keyed `key`, or `<feature>:T<n>`) as a task's file names it, by the id it stands under now:
// `F123.T04`, a standalone one `S118`.
fn reference(p: &Pool, key: &str, w: &str) -> String {
    let (f, t) = w.split_once(':').unwrap_or((key, w));
    let (f, t) = karo_records::features::moved::resolve(&p.clone, f, t);
    if f == STANDALONE || karo_text::py_text::is_standalone(&t) {
        t
    } else {
        format!("F{f}.{t}")
    }
}

// The words of `on`, a wait of `tasks` of the feature keyed `key`, that feature's own tasks bare; why they are none.
fn asked(key: &str, tasks: &[String], on: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for w in on.split([' ', ',']).filter(|w| !w.is_empty()) {
        let (f, t) = match karo_lane::piece::qualified(w) {
            Some((f, t)) => (feature_key(f), t),
            None => (key.to_owned(), w),
        };
        if !karo_text::py_text::is_task(t) {
            return Err(format!("WAITS={w} is no task: name the task waited on, T<n> of feature {key} or <feature>:T<n>; a wait on the GM, the lane or the session is a hold, the session's to set (make pool-hold ON=), so say it in your report"));
        }
        if f == key && tasks.iter().any(|o| o == t) {
            return Err(format!("WAITS={w} is the task itself"));
        }
        let w = if f == key { t.to_owned() } else { w.to_owned() };
        if !out.contains(&w) {
            out.push(w);
        }
    }
    if out.is_empty() {
        return Err("WAITS= names no task: T<n> or <feature>:T<n>".to_owned());
    }
    Ok(out)
}

// The task file's text `old` with each of `refs` its `waits-on` lacks added after those it has; as it was where it lacks none.
fn with(old: &str, refs: &[String]) -> Result<String, String> {
    let faults = |all: Vec<String>| all.join("; ");
    let (fields, _) = task_file::split(old).map_err(faults)?;
    let had = fields
        .iter()
        .find(|(k, _)| *k == WAITS_ON)
        .map_or("", |(_, v)| *v);
    let mut all: Vec<&str> = had.split([',', ' ']).filter(|w| !w.is_empty()).collect();
    let stood = all.len();
    for r in refs {
        if !all.contains(&r.as_str()) {
            all.push(r);
        }
    }
    if all.len() == stood {
        return Ok(old.to_owned());
    }
    task_file::with_field(old, WAITS_ON, &all.join(", ")).map_err(faults)
}

#[cfg(test)]
mod tests;
