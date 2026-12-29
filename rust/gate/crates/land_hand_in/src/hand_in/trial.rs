// A TIMED TRIAL'S HAND-IN: a task filed with the field `trial` in its header is built only to be timed (`make standard-change`), and its
// code is to reach neither `staging` nor `develop`, which takes what stands on `staging` within seconds. Its hand-in runs every step a
// task's does, the swap of `staging` too. Only the commit it swaps in is another: the task's own file, closed, and nothing else ([`aside`]).
// The whole commit is kept at [`TRIALS`]`<task>`. So the task ends as any other does and no runner takes it again.
//
// The field is read from the base, as the task was filed: a builder that writes it into its own task's file sets nothing aside.
// PROCESS: LANDING_TAKES_FINISHED_WORK.trial_code_kept_off

use karo_gate_core::Reply;

use super::super::unfinished::{git, lines};
use super::{must, rerun, said, Hand};

// Where each trial's whole commit is kept.
const TRIALS: &str = "refs/karo/trial/";
// The field of a task's header that says it is a trial, its value the trial's name.
const FIELD: &str = "trial";
const HOMES: [&str; 2] = [
    "specs/open/standalone-tasks",
    "specs/closed/standalone-tasks",
];

// Whether each task handed in is filed as a trial, in their order.
fn marks(hand: &Hand) -> Result<Vec<bool>, String> {
    let marked = |task: &String| {
        let filed = format!("{}:{}/{task}.md", hand.base, HOMES[0]);
        let (rc, text) = git(&hand.tree, &["show", &filed])?;
        let read = karo_records::features::task_file::read(&format!("{task}.md"), &text);
        Ok(rc == 0 && read.is_ok_and(|t| t.other(FIELD).is_some()))
    };
    hand.f.tasks().iter().map(marked).collect()
}

// The refusal of a trial handed in with a task that is none: one commit holds both, and its code can go only one way.
pub(super) fn mixed(hand: &Hand) -> Result<Option<Reply>, String> {
    let marks = marks(hand)?;
    let mixed = marks.contains(&true) && marks.contains(&false);
    Ok(mixed.then(|| said(format!("hand-in: refused - nothing committed: a timed trial's code is kept off staging, and this hand-in holds a trial and another task; take the trial's code out of {} and hand the other in alone: {}\n", hand.tree.display(), rerun(hand)), 2)))
}

// The commit to swap in for `sha`, where every task handed in is a trial: its tree is the base's with the tasks' own files as `sha` has
// them. None where one is no trial, and `sha` goes as it stands.
pub(super) fn aside(hand: &Hand, sha: &str) -> Result<Option<String>, String> {
    let (tree, tasks) = (&hand.tree, hand.f.tasks());
    if marks(hand)?.contains(&false) {
        return Ok(None);
    }
    let changed = must(
        tree,
        &["diff", "--no-renames", "--name-only", &hand.base, sha],
    )?;
    let own = |p: &String| {
        tasks
            .iter()
            .any(|t| HOMES.iter().any(|h| *p == format!("{h}/{t}.md")))
    };
    let work: Vec<String> = lines(&changed).into_iter().filter(|p| !own(p)).collect();
    // a carry's commit is the closed file already
    if work.is_empty() {
        return Ok(None);
    }
    for task in tasks {
        must(tree, &["update-ref", &format!("{TRIALS}{task}"), sha])?;
    }
    let mut back = vec!["reset", "-q", hand.base.as_str(), "--"];
    back.extend(work.iter().map(String::as_str));
    must(tree, &back)?;
    let files = must(tree, &["write-tree"])?;
    let message = must(tree, &["log", "-1", "--format=%B", sha])?;
    let closed = must(
        tree,
        &["commit-tree", &files, "-p", &hand.base, "-m", &message],
    )?;
    must(tree, &["checkout", "-q", "-f", "--detach", &closed])?;
    Ok(Some(closed))
}

// The line the hand-in's end says of it.
pub(super) fn line(hand: &Hand) -> String {
    let at = hand.f.tasks().iter().map(|t| format!("{TRIALS}{t}"));
    let at: Vec<String> = at.collect();
    format!("hand-in: a timed trial - staging took its closed task file alone; its code is kept at {} and lands nowhere\n", at.join(", "))
}
