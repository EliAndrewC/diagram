// `l7r-gate task-tag <feature> <task> <blocking|bugfix>` - `make task-tag F= T= TAG=blocking|bugfix`: the scheduling policy's class
// mark written into an EXISTING open task, as `make task-add`'s `BLOCKING=1` and `BUGFIX=1` write it into a new one. The ranking
// takes a task's class from its header, so without this one filed untagged could be raised only by editing the file by hand.
//
// WHAT IT WRITES: the class's field in the header of the task's file, `blocking: yes`. The rest of the file is kept, and nothing is staged or
// committed. A task already carrying the field is left as it is (exit 0, "nothing written").
// The filing lock (`task_add`'s) is held from the read to the write, so that a `make task-add` or `make task-withdraw` beside it
// loses nothing.
//
// REFUSED, nothing written (exit 2): a tag other than the two classes, a task id that is no `T<n>` or, a standalone task's, `S<n>`, a feature with no single
// directory of tasks, a finished task, and an id with no open file (`make task-add` with the class's flag named).

use std::path::Path;

use l7r_queue::builder_queue::policy::{BLOCKING_TAG, BUGFIX_TAG};
use l7r_records::features::{task_file, task_view};
use l7r_text::py_text::strip;

use crate::task_add::designated::marked;
use crate::tick::{repo_root, spec_dir, Env, Raise};
use crate::{raised, read_strict, reply, write_file, Reply};

const USAGE: &str = "usage: make task-tag F=<feature> T=<task id> TAG=blocking|bugfix\n";

// The task's file `text` with the class's field in its header (`blocking: yes`), `Ok(None)` where it has it already, or why it cannot be.
fn with_tag(text: &str, task: &str, mark: &str, open: bool) -> Result<Option<String>, String> {
    if !open {
        return Err(format!(
            "{task} is finished: a closed task is ranked by nothing"
        ));
    }
    let key = mark.trim_matches(['[', ']']);
    let faults = |why: Vec<String>| why.join("; ");
    let (fields, _) = task_file::split(text).map_err(faults)?;
    if fields.iter().any(|(k, _)| *k == key) {
        return Ok(None);
    }
    task_file::with_field(text, key, "yes")
        .map(Some)
        .map_err(faults)
}

// The task `task` of the feature at `d` just tagged `mark`: where that makes it a showstopper while designated work stands, it is in
// (`make designate`), said.
fn designated(root: &Path, d: &Path, task: &str, mark: &str) -> String {
    let key = l7r_text::names::key_of(&d.file_name().unwrap_or_default().to_string_lossy());
    let lines = l7r_gate_core::change_kind::lines(root, &key);
    let line = lines.get(&l7r_records::features::tasks::id_key(task));
    let words = line
        .and_then(|l| l.split_once(task))
        .map_or(mark, |(_, t)| t.trim_start());
    let common = l7r_text::layout::common_dir(root)
        .filter(|_| l7r_queue::builder_queue::policy::ranks_blocking(words));
    let said = common.map_or(Ok(String::new()), |c| {
        marked(&c, root, (&format!("{key} {task}"), words), &[])
    });
    said.unwrap_or_else(|e| format!("task-tag: not written into the designated work - {e}\n"))
}

// The id as the boxes write it: `T<n>`, zero-padded as the feature pads it, with an optional letter (`T07b`), or a standalone task's `S<n>`. `None` for anything
// else: a bare `7` would not match a box written `T07`, so it is refused, never guessed at.
fn id_of(task: &str) -> Option<String> {
    let id = strip(task);
    let digits = id.strip_prefix(['T', 'S'])?;
    let (num, suffix) = digits.split_at(
        digits
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(digits.len()),
    );
    (!num.is_empty() && suffix.chars().all(|c| c.is_ascii_lowercase()) && suffix.len() <= 1)
        .then(|| id.to_owned())
}

// The class's tag for `TAG=`: `blocking` or `bugfix`, bracketed or not.
fn mark_of(tag: &str) -> Option<&'static str> {
    match strip(tag).trim_start_matches('[').trim_end_matches(']') {
        "blocking" => Some(BLOCKING_TAG),
        "bugfix" => Some(BUGFIX_TAG),
        _ => None,
    }
}

// Tags the box: what was printed, or the refusal.
fn tag(
    cwd: &Path,
    feature: &str,
    task: &str,
    mark: &str,
    env: Env,
) -> Raise<Result<String, Reply>> {
    let root = repo_root(cwd);
    let Some(d) =
        spec_dir(&root, feature).filter(|d| l7r_records::features::spec_dir::has_tasks(d))
    else {
        return Ok(Err(reply(
            String::new(),
            format!(
                "task-tag: no single feature {feature} with a task under {}\n",
                root.display()
            ),
            2,
        )));
    };
    let _held = match crate::task_add::lock(&root, &d, env) {
        Ok(held) => held,
        Err(refused) => return Ok(Err(refused)),
    };
    let own = task_view::file_of(&d, task);
    let path = own.as_ref().map_or(&d, |(path, _)| path);
    let shown = path
        .strip_prefix(&root)
        .unwrap_or(path)
        .display()
        .to_string();
    let flag = if mark == BLOCKING_TAG {
        "BLOCKING=1"
    } else {
        "BUGFIX=1"
    };
    let tagged = match own {
        Some((_, open)) => with_tag(&read_strict(path)?, task, mark, open),
        None => Err(format!("{task} has no open box")),
    };
    match tagged {
        Err(why) => Ok(Err(reply(
            String::new(),
            format!("task-tag: refused, nothing written - {why} in {shown}. A defect with no box is filed in the class: make task-add F={feature} {flag} TITLE=\"<title, paths, figures>\"\n"),
            2,
        ))),
        Ok(None) => Ok(Ok(format!("task-tag: {feature} {task} is already tagged {mark}: nothing written\n"))),
        Ok(Some(out)) => {
            write_file(path, out.as_bytes())?;
            let marked = designated(&root, &d, task, mark);
            let class = if mark == BLOCKING_TAG {
                "the scheduling policy ranks it above every class and its hand-in lands by the direct route"
            } else {
                "the scheduling policy's bugfix class ranks it before ordinary work"
            };
            let staged = l7r_lane_facts::knobs::value(&root, l7r_lane_facts::knobs::HAND_IN_BASE).is_ok_and(|v| v == "staged");
            let then = if staged {
                "file it onto staging so the queue reads it: make file-staged MSG=\"<subject>\""
            } else {
                "commit it with your next filing"
            };
            Ok(Ok(format!("task-tag: {feature} {task} tagged {mark} in {shown}: {class}; nothing staged or committed - {then}\n{marked}")))
        }
    }
}

// `l7r-gate task-tag <feature> <task> <tag>` from `cwd`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_with(args, cwd, &|k| std::env::var(k).ok())
}

// [`cli`] with the environment's variables read through `env` (a closure in the tests).
pub(crate) fn cli_with(args: &[String], cwd: &Path, env: Env) -> Reply {
    let [feature, task, tag_word] = args else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    let Some(task) = id_of(task) else {
        return reply(
            String::new(),
            format!("task-tag: T={task} is no task id\n{USAGE}"),
            2,
        );
    };
    let Some(mark) = mark_of(tag_word) else {
        return reply(String::new(), format!("task-tag: TAG={tag_word} is no class the policy ranks: TAG=blocking|bugfix\n{USAGE}"), 2);
    };
    match tag(cwd, strip(feature), &task, mark, env) {
        Ok(Ok(out)) => reply(out, String::new(), 0),
        Ok(Err(refused)) => refused,
        Err(raise) => raised("task-tag", String::new(), "", &raise),
    }
}

#[cfg(test)]
mod tests;
