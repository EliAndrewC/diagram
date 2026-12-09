//! `l7r-gate task-tag <feature> <task> <blocking|bugfix>` - `make task-tag F= T= TAG=blocking|bugfix` (461 T236): the scheduling
//! policy's class mark written into an EXISTING open box, as `make task-add`'s `BLOCKING=1` and `BUGFIX=1` write it into a new one.
//!
//! WHY. 461 T224's builder: the deferred-defect Stop rule (461 T229) told the session to rank a filed defect by writing `[blocking]`
//! after its id by hand, and the ranking (461 T228) reads only that tag - so a box filed without it had no command to raise it.
//!
//! WHAT IT WRITES: the tag among the box's leading tags, where [`l7r_shared::builder_queue::policy::blocking`] and `bugfix` read
//! them - `[blocking]` right after the id (first, as task-add writes it), `[bugfix]` after a leading `[blocking]`, else right after
//! the id. The rest of the line and of the file are kept byte for byte; nothing is staged or committed. A box already carrying the
//! tag is left as it is (exit 0, "nothing written"). The filing lock (`task_add`'s) is held from the read to the write, so a `make
//! task-add` or `make task-withdraw` beside it loses nothing.
//!
//! REFUSED, nothing written (exit 2): a tag other than the two classes, a task id that is no `T<n>`, a feature with no single
//! tasks.md, a box already ticked, and an id with no open box (naming `make task-add` with the class's flag).

use std::path::Path;

use l7r_shared::builder_queue::policy::{BLOCKING_TAG, BUGFIX_TAG};
use l7r_shared::py_text::strip;

use crate::tick::text::task_line;
use crate::tick::{repo_root, spec_dir, Env, Raise};
use crate::{raised, read_strict, reply, write_file, Reply};

const USAGE: &str = "usage: make task-tag F=<feature> T=<task id> TAG=blocking|bugfix\n";

/// `text` with `mark` written into `task`'s open box (`Ok(Some)`), `Ok(None)` where the box carries it already, or why not.
fn with_tag(text: &str, task: &str, mark: &str) -> Result<Option<String>, String> {
    let open = task_line(" ", task);
    let ticked = task_line("[xX]", task);
    let is = |re: &fancy_regex::Regex, l: &str| re.is_match(l).unwrap_or(false);
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let Some(at) = lines.iter().position(|l| is(&open, l)) else {
        if lines.iter().any(|l| is(&ticked, l)) {
            return Err(format!(
                "{task}'s box is ticked: a closed task is ranked by nothing"
            ));
        }
        return Err(format!("{task} has no open box"));
    };
    let lead = format!("- [ ] {task}");
    let rest = lines[at][lead.len()..].trim_start_matches(' ');
    let policy = l7r_shared::builder_queue::policy::blocking;
    let has = if mark == BLOCKING_TAG {
        policy(rest)
    } else {
        l7r_shared::builder_queue::policy::bugfix(rest)
    };
    if has {
        return Ok(None);
    }
    let (before, after) = match rest.strip_prefix(BLOCKING_TAG) {
        Some(tail) if mark == BUGFIX_TAG && (tail.is_empty() || tail.starts_with(' ')) => {
            (format!("{BLOCKING_TAG} "), tail.trim_start_matches(' '))
        }
        _ => (String::new(), rest),
    };
    let line = format!("{lead} {before}{mark} {after}");
    line.trim_end_matches(' ').clone_into(&mut lines[at]);
    Ok(Some(lines.join("\n")))
}

/// The id as the boxes write it, `T<n>` with an optional letter (`T07b`), zero-padded as the feature pads it; `None` for anything
/// else (a bare `7` would not match a box written `T07`, so it is refused, never guessed).
fn id_of(task: &str) -> Option<String> {
    let digits = strip(task).strip_prefix('T')?;
    let (num, suffix) = digits.split_at(
        digits
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(digits.len()),
    );
    (!num.is_empty() && suffix.chars().all(|c| c.is_ascii_lowercase()) && suffix.len() <= 1)
        .then(|| format!("T{digits}"))
}

/// The class's tag for `TAG=`: `blocking` or `bugfix`, bracketed or not.
fn mark_of(tag: &str) -> Option<&'static str> {
    match strip(tag).trim_start_matches('[').trim_end_matches(']') {
        "blocking" => Some(BLOCKING_TAG),
        "bugfix" => Some(BUGFIX_TAG),
        _ => None,
    }
}

/// The box tagged: what was printed, or the refusal.
fn tag(
    cwd: &Path,
    feature: &str,
    task: &str,
    mark: &str,
    env: Env,
) -> Raise<Result<String, Reply>> {
    let root = repo_root(cwd);
    let Some(d) = spec_dir(&root, feature).filter(|d| d.join("tasks.md").is_file()) else {
        return Ok(Err(reply(
            String::new(),
            format!(
                "task-tag: no single specs/{feature}* directory with a tasks.md under {}\n",
                root.display()
            ),
            2,
        )));
    };
    let _held = match crate::task_add::lock(&root, &d, env) {
        Ok(held) => held,
        Err(refused) => return Ok(Err(refused)),
    };
    // the file holding the task's box: tasks.md or a rolled-over part (477 T330)
    let path = l7r_shared::speckit::archive::tasks_parts::holding(&d, task);
    let shown = path
        .strip_prefix(&root)
        .unwrap_or(&path)
        .display()
        .to_string();
    let text = read_strict(&path)?;
    let flag = if mark == BLOCKING_TAG {
        "BLOCKING=1"
    } else {
        "BUGFIX=1"
    };
    match with_tag(&text, task, mark) {
        Err(why) => Ok(Err(reply(
            String::new(),
            format!("task-tag: refused, nothing written - {why} in {shown}. A defect with no box is filed in the class: make task-add F={feature} {flag} TITLE=\"<title, paths, figures>\"\n"),
            2,
        ))),
        Ok(None) => Ok(Ok(format!("task-tag: {feature} {task} is already tagged {mark}: nothing written\n"))),
        Ok(Some(out)) => {
            write_file(&path, out.as_bytes())?;
            let class = if mark == BLOCKING_TAG {
                "the scheduling policy ranks it above every class and its hand-in lands by the direct route"
            } else {
                "the scheduling policy's bugfix class ranks it before ordinary work"
            };
            let staged = l7r_shared::tiers::value(&root, l7r_shared::tiers::HAND_IN_BASE).is_ok_and(|v| v == "staged");
            let then = if staged {
                "file it onto staging so the queue reads it: make file-staged MSG=\"<subject>\""
            } else {
                "commit it with your next filing"
            };
            Ok(Ok(format!("task-tag: {feature} {task} tagged {mark} in {shown}: {class}; nothing staged or committed - {then}\n")))
        }
    }
}

/// `l7r-gate task-tag <feature> <task> <tag>` from `cwd`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_with(args, cwd, &|k| std::env::var(k).ok())
}

/// [`cli`] with the environment's variables read through `env` (a closure in the tests).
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
