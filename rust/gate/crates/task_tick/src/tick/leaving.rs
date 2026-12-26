// The tasks that leave a feature with its last tick. A feature's own open tasks that only look something up keep it open for nothing, so
// where a tick leaves nothing else open they become standalone tasks. Which tasks those are, and the move, are the `task_add` crate's
// (`task_add::lookups`), above this one, so whoever ticks hands them in ([`Lookups`]); a tick handed none lets nothing go.
//
// The tick judges its feature without them - their boxes are out of the text its closing check and the GM's box are asked of - and moves
// them once it is written. Every refusal therefore comes before anything is written, and a refused tick has nothing to put back.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.lookup_let_go

use std::collections::BTreeSet;
use std::path::Path;

use l7r_records::features::tasks::{id_key, line_id};

use super::{Ask, Raise};

// The lookups that leave a feature with a tick, by [`id_key`], and what is said where they stay for one that somebody is at work on.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Leaving {
    pub going: BTreeSet<String>,
    pub said: String,
}

// What a tick asks of the crate that moves tasks.
pub trait Lookups {
    // The open tasks of the feature at `dir` that go once `task` is ticked: all else it has open but the GM's box, or none.
    fn leaving(&self, dir: &Path, task: &str) -> Raise<Leaving>;

    // Those tasks made standalone, `task` being ticked: what the move said.
    fn let_go(&self, dir: &Path, task: &str) -> Raise<String>;
}

impl Leaving {
    // The move of what goes, the tick of `ask` being written: what it said on `out`, or the tick's words for a move that failed.
    pub(super) fn go(&self, ask: &Ask, out: &mut String) -> Result<(), String> {
        out.push_str(&self.said);
        let Some(lookups) = ask.lookups.filter(|_| !self.going.is_empty()) else {
            return Ok(());
        };
        let name = ask.dir.file_name().unwrap_or_default().to_string_lossy();
        let went = lookups.let_go(ask.dir, ask.task);
        out.push_str(&went.map_err(|why| stayed(&name, ask.task, &why))?);
        Ok(())
    }
}

// `text`, the feature's whole open tasks with the task of `ask` ticked, as the feature will stand once its lookups are gone; and those.
pub(super) fn judged(ask: &Ask, text: &str) -> Raise<(String, Leaving)> {
    let leaving = match ask.lookups {
        Some(lookups) => lookups.leaving(ask.dir, ask.task)?,
        None => Leaving::default(),
    };
    Ok((without(text, &leaving.going), leaving))
}

// `text`, a feature's whole open tasks, without the open boxes of `going`. They are files of their own, whose lines are never written back
// (`open_tasks::lists`).
fn without(text: &str, going: &BTreeSet<String>) -> String {
    let goes = |l: &str| {
        l.starts_with("- [ ] ") && line_id(l).is_some_and(|id| going.contains(&id_key(id)))
    };
    text.split_inclusive('\n').filter(|l| !goes(l)).collect()
}

// What a tick of `task` in the feature `name` that stands ticked says of a move that failed for `why`.
fn stayed(name: &str, task: &str, why: &str) -> String {
    let number = name.split('-').next().unwrap_or_default();
    format!(
        "tick: {task} stands ticked, nothing committed; {name}'s last open tasks only look something up, and could not be made standalone:\n{}\nanswer it, then: make task-move F={number} TO=standalone, and make file-staged MSG=\"<subject>\" files both\n",
        why.trim_end()
    )
}
