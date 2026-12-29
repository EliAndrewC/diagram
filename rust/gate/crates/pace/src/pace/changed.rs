// THE LINES THAT GIVEN TASKS CHANGED, by commit, for `make busy-spend` (S2823), which sets work done beside what it cost. A task's commits are
// those that [`Done::owns`] finds and their lines those of [`code_lines`], code and tests both.
//
// UNKNOWN IS TOLD APART FROM NOTHING CHANGED: a task whose commits hold documents alone changed 0 lines, and one with no commit of its work has
// none to read. The commit that filed a task names it too and is no work of it, so a task is known by the commit that closed it, or by one of its
// own that changed a file outside `specs/`.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved

use std::path::Path;

use super::finished::{branch, closings, commits, Commit, Done};
use super::minutes::code_lines;

// A task: its feature and its ids, several where they were handed in as one.
pub type Key = (String, Vec<String>);
// The commits of a task, each with the lines it changed; none where no commit of its work is found.
pub type Own = Option<Vec<(String, usize)>>;

// The commits of each of `tasks`, in their order, among those made since `since`.
//
// # Errors
// Git's own words.
pub fn changed(common: &Path, since: &str, tasks: &[Key]) -> Result<Vec<Own>, String> {
    let done = |(feature, tasks): &Key| Done {
        feature: feature.clone(),
        tasks: tasks.clone(),
        utc: String::new(),
        turns: 0.0,
        of_builders: None,
        clock: None,
    };
    let done: Vec<Done> = tasks.iter().map(done).collect();
    let rev = branch(common);
    let on = (rev.as_str(), since);
    let closings = closings(common, on)?;
    let all = commits(common, on, (&done, &closings))?;
    let hashes: Vec<&str> = all.iter().map(|c| c.0.as_str()).collect();
    let lines = code_lines(common, &hashes)?;
    let of = |d: &Done| {
        let own = all.iter().filter(|c| d.owns(&c.0, &c.1, &closings));
        let own: Vec<&Commit> = own.collect();
        let work = |c: &&Commit| {
            d.closed_by(&c.0, &closings) || c.2.iter().any(|f| !f.starts_with("specs/"))
        };
        let size = |c: &&Commit| {
            let lines = lines.get(&c.0).copied().unwrap_or_default();
            (c.0.clone(), lines.code + lines.tests())
        };
        let known = own.iter().any(work);
        known.then(|| own.iter().map(size).collect())
    };
    Ok(done.iter().map(of).collect())
}
