// The wait a builder writes for its own task (`make builder-done WAITS="T<n>"`): the feature's queue as `staging` holds it, with the
// task's entry amended or added as `make queue-add` writes one. Only a wait on a task is taken: a GM question, a lane batch or the
// session's own step is the session's to write, since a builder can neither ask nor form one.

use std::fmt::Write as _;

use l7r_queue::builder_queue as queue;

use super::{boxes, dir_of, under, waits, HEADER};
use crate::builder_tree::{feature_key, Pool};

// A queue's file and its text with the wait written.
#[derive(Debug)]
pub struct Written {
    // Its path from the root.
    pub path: String,
    pub text: String,
    // Whether the text already held the wait.
    pub stood: bool,
    // The tasks waited on, as the line names them.
    pub on: String,
}

// The queue of the feature keyed `key` at revision `rev`, its `tasks` waiting on `on`; `kind` is the kind they were briefed as.
pub fn written(
    p: &Pool,
    (key, tasks, kind): (&str, &[String], Option<&str>),
    on: &str,
    rev: &str,
) -> Result<Written, String> {
    let on = asked(key, tasks, on)?;
    let kind = kind.filter(|k| l7r_lane::queue_line::KINDS.contains(k));
    let line = format!(
        "{} {} crates=- files=- waits={}",
        tasks.join(","),
        kind.unwrap_or("fix"),
        on.join(",")
    );
    let read = queue::parse(&line)?.into_iter().next();
    let new = read.ok_or("T=<task(s)> names no task")?;
    let dir = dir_of(p, key)?;
    let (open, done) = boxes(p, &dir);
    if let Some(why) = waits::refused(p, key, (&open, &done), &under(p, &dir), &new) {
        return Err(why);
    }
    let spec = l7r_gate_task_base::feature_path_at(&p.clone, rev, key);
    let spec = spec.ok_or_else(|| format!("staging holds no directory of feature {key}"))?;
    let path = format!("{spec}/{}", l7r_base::names::QUEUE_FILE);
    let shown = crate::git_out(&p.clone, &["show", &format!("{rev}:{path}")]);
    let held = shown.ok().filter(|o| o.status.success());
    let old = held.map_or_else(
        || HEADER.to_owned(),
        |o| String::from_utf8_lossy(&o.stdout).into_owned(),
    );
    let (text, stood) = with(&old, &new).map_err(|why| format!("{path}: {why}"))?;
    let on = on.join(",");
    Ok(Written {
        path,
        text,
        stood,
        on,
    })
}

// The words of `on`, a wait of `tasks` of the feature keyed `key`, that feature's own tasks bare; why they are none.
fn asked(key: &str, tasks: &[String], on: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for w in on.split([' ', ',']).filter(|w| !w.is_empty()) {
        let (f, t) = match l7r_lane::queue_line::qualified(w) {
            Some((f, t)) => (feature_key(f), t),
            None => (key.to_owned(), w),
        };
        if !l7r_base::py_text::is_task(t) {
            return Err(format!("WAITS={w} is no task: name the task waited on, T<n> of feature {key} or <feature>:T<n>; a wait on the GM, the lane or the session is the session's to write (make queue-add WAITS=), so say it in your report"));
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

// The queue's text `old` with the waits of `new` joined to the last line that holds its tasks, one of its kind before any other, else
// with its line added; and whether they stood there already.
fn with(old: &str, new: &queue::Entry) -> Result<(String, bool), String> {
    let entries = queue::parse(old)?;
    let holds = |e: &&queue::Entry| new.tasks.iter().all(|t| e.tasks.contains(t));
    let mine = |e: &&queue::Entry| holds(e) && e.kind == new.kind;
    let of = entries.iter().rfind(mine);
    let Some(e) = of.or_else(|| entries.iter().rfind(holds)) else {
        let mut text = old.to_owned();
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        let _ = writeln!(text, "{}", new.text());
        return Ok((text, false));
    };
    let mut e = e.clone();
    let had = e.waits.len();
    for w in &new.waits {
        if !e.waits.contains(w) {
            e.waits.push(w.clone());
        }
    }
    let line = e.text();
    let mut text = String::new();
    for (i, l) in old.lines().enumerate() {
        let _ = writeln!(text, "{}", if i + 1 == e.line { &line } else { l });
    }
    let stood = e.waits.len() == had;
    Ok((if stood { old.to_owned() } else { text }, stood))
}

#[cfg(test)]
mod tests;
