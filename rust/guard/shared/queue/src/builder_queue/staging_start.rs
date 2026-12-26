// PROCESS: WORK_COMPARED_WITH_DEVELOP.staging_start
// WHERE A HANDOUT AT `start-base` `develop` STARTS AT `staging`'S TIP INSTEAD. `develop` lacks what `staging` alone holds until the
// correctness tier promotes it, so a task that builds on such work would start in a tree without it, and its builder would have to lay
// `staging` in by hand and resolve the conflicts at the hand-in. Starting at `staging`'s tip costs no wait, where holding the task until
// the promotion would. The ranking asks the same rule as the handout (`policy::unpromoted`): a task whose line `develop` lacks is offered
// only where its tree starts at `staging`'s tip, which holds its line.
//
// A task starts there where its line, as `staging` holds it, says one of these:
// - it is `[blocking]`: it repairs what `staging` holds;
// - it names a commit `staging` holds and `develop` lacks ([`staging_only`]). A word is taken as a commit where it is 7 to 40 lowercase hex
//   digits and git knows it;
// - it names another task (`T27`, `468 T58`, `468-T58`) whose done commit is so held ([`staging_task`]), found by its done ref, a task
//   branch, or its hand-in's subject (`<feature> T<n>[, T<m>]: ...`).
// Or where something beside its line does:
// - it is one of the first names of the priority (`l7r_lane::pool_hold::first`): it waits for no promotion of its own filing;
// - its queue entry's `waits=` names such a task ([`waited`]), or its brief's `WAITS=` does ([`staging_start_waiting`]), the only place
//   beside its line where a task with no queue entry can say it;
// - its queue entry names a crate that the hand-in of another task of its feature changed on `develop..staging` ([`sibling`]): a step's
//   units in one crate build on each other's test helpers.
// - an earlier hand-in of its own is so held ([`own_part`]): a closing half changes its build half's code, which goes onto `staging` alone
//   at that half's hand-in (S1717, S1881).
// A task moved from another feature is one task under every id it has had ([`now`]): its commit may name the old one, its line the new.
// A dependency that none of these says is not seen.

use std::collections::HashMap;
use std::path::Path;

use super::facts::git_ok;
use l7r_text::names::STANDALONE;
use l7r_text::py_text::{is_standalone, is_task};

// `staging`'s branch.
pub const STAGING: &str = "refs/heads/staging";
// `develop`'s branch.
pub const DEVELOP: &str = "refs/heads/develop";

// The line of `task` in a feature's tasks text `all`: its box's line, whatever its mark.
#[must_use]
pub fn task_line(all: &str, task: &str) -> Option<String> {
    all.lines()
        .find(|l| task_of(l) == Some(task))
        .map(str::to_owned)
}

// The task a box line is of.
fn task_of(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix("- [")?;
    rest.get(3..)?.split_whitespace().next()
}

// [`task_line`] of every task of `all`, by its id, for a reader that asks many: each asking apart searches the whole text again.
#[must_use]
pub fn task_lines(all: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for l in all.lines() {
        if let Some(t) = task_of(l) {
            out.entry(t.to_owned()).or_insert_with(|| l.to_owned());
        }
    }
    out
}

// Whether `git merge-base --is-ancestor a b` holds in `clone`.
fn holds(clone: &Path, a: &str, b: &str) -> bool {
    git_ok(clone, &["merge-base", "--is-ancestor", a, b]).is_some()
}

// Why a handout of `tasks` (feature `key`; another feature's task as `<feature>:<task>`) starts at `staging`'s tip (the module's
// doc); none where `staging` does not exist or nothing says so.
#[must_use]
pub fn staging_start(clone: &Path, key: &str, tasks: &[String]) -> Option<String> {
    staging_start_waiting(clone, key, tasks, "")
}

// [`staging_start`] with `waits`, the tasks a brief says its tasks wait on (`make builder-brief WAITS=`) as written, read after the
// queue entry's `waits=` in the same way ([`staging_task`]): a task briefed with no queue entry has nowhere else to say it.
#[must_use]
pub fn staging_start_waiting(
    clone: &Path,
    key: &str,
    tasks: &[String],
    waits: &str,
) -> Option<String> {
    l7r_os::ref_tips::id(clone, STAGING)?;
    tasks.iter().find_map(|t| {
        let (f, id) = l7r_text::names::own(key, t);
        let all = l7r_records::features::tasks::all_text_at(clone, STAGING, f);
        let line = task_line(&all, id)?;
        if line.contains("[blocking]") {
            return Some(format!("{t}'s line is [blocking]"));
        }
        if l7r_lane::pool_hold::first::holds(&super::common_of(clone), f, id) {
            return Some(format!("{t} is among the first of the priority, make prioritize"));
        }
        staging_only(clone, &line)
            .map(|sha| format!("{t}'s line names {sha}, which staging holds and develop lacks"))
            .or_else(|| {
                staging_task(clone, f, id, &line).map(|(named, sha)| {
                    format!("{t}'s line names {named}, whose done commit {sha} staging holds and develop lacks")
                })
            })
            .or_else(|| {
                waited(clone, f, id).map(|(named, sha)| {
                    format!("{t}'s queue entry waits on {named}, whose done commit {sha} staging holds and develop lacks")
                })
            })
            .or_else(|| {
                staging_task(clone, f, id, waits).map(|(named, sha)| {
                    format!("{t}'s brief waits on {named} (WAITS=), whose done commit {sha} staging holds and develop lacks")
                })
            })
            .or_else(|| {
                sibling(clone, f, id).map(|(krate, named, sha)| {
                    format!("{t}'s queue entry names crate {krate}, which {named}'s hand-in {sha} changed - staging holds it and develop lacks it")
                })
            })
            .or_else(|| {
                own_part(clone, f, id).map(|sha| {
                    format!("{t}'s own earlier hand-in {sha} staging holds and develop lacks")
                })
            })
    })
}

// The queue entry of task `id` (the `queue.txt` of the feature keyed `key` as the ranking reads it, [`super::staged_waits`]); none where no entry
// names it or the file cannot be read or parsed.
pub(super) fn entry_of(clone: &Path, key: &str, id: &str) -> Option<super::Entry> {
    let text = l7r_records::features::spec_dir::matching(clone, key)
        .into_iter()
        .find_map(|d| super::staged_waits::read(&d).ok())
        .unwrap_or_default();
    super::parse(&text)
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.tasks.iter().any(|t| t == id))
}

// The first task the queue entry of task `id` (feature `key`) names in its `waits=` whose done commit `staging` holds and `develop`
// lacks, found as a task its line names is ([`staging_task`]): `(<feature> <task>, its short sha)`.
fn waited(clone: &Path, key: &str, id: &str) -> Option<(String, String)> {
    let waits = entry_of(clone, key, id)?.waits;
    staging_task(clone, key, id, &waits.join(" "))
}

// The first crate task `id`'s queue entry names that a hand-in of another task of its feature `key` changed on `develop..staging`, by the
// commit's subject ([`subject_tasks`]): `(crate, <feature> <task>, its short sha)`. A step's units seldom name each other on their lines,
// and one started at `develop` would write again the test helper its sibling has just handed in.
fn sibling(clone: &Path, key: &str, id: &str) -> Option<(String, String, String)> {
    let range = format!("{DEVELOP}..{STAGING}");
    let crates = entry_of(clone, key, id)
        .map(|e| e.crates)
        .unwrap_or_default();
    crates.into_iter().find_map(|krate| {
        let log = git_ok(clone, &["log", "--format=%H%x09%s", &range, "--", &krate])?;
        let found = log.lines().find_map(|l| {
            let (sha, subject) = l.split_once('\t')?;
            subject_tasks(subject)
                .into_iter()
                .map(|(f, t)| now(clone, &f, &t))
                .find(|(f, t)| f == key && t != id)
                .map(|(f, t)| (format!("{f} {t}"), short(sha)))
        });
        found.map(|(named, sha)| (krate, named, sha))
    })
}

// The short sha of the newest hand-in of task `id` (feature `key`) on `develop..staging`, by the commit's subject alone ([`handed_in`]): a
// tree released with no hand-in may leave the task's branch at the commit it started from, which is no part of the task.
fn own_part(clone: &Path, key: &str, id: &str) -> Option<String> {
    let sha = handed_in(clone, &staging_log(clone), &now(clone, key, id))?;
    Some(short(&sha))
}

// The commits `staging` holds and `develop` lacks, newest first, each `<sha>\t<subject>`; empty where git cannot say.
fn staging_log(clone: &Path) -> String {
    let range = format!("{DEVELOP}..{STAGING}");
    git_ok(clone, &["log", "--format=%H%x09%s", &range]).unwrap_or_default()
}

// The first commit of `log` ([`staging_log`]) whose subject is the hand-in ([`subject_tasks`]) of the task that now stands at `at`.
fn handed_in(clone: &Path, log: &str, at: &(String, String)) -> Option<String> {
    log.lines().find_map(|l| {
        let (sha, subject) = l.split_once('\t')?;
        subject_tasks(subject)
            .iter()
            .any(|(f, t)| now(clone, f, t) == *at)
            .then(|| sha.to_owned())
    })
}

// A sha as a reason says it.
fn short(sha: &str) -> String {
    sha.get(..10).unwrap_or(sha).to_owned()
}

// The tasks `line` names (`T<n>`, of the line's feature `key`, or `<feature> T<n>` / `<feature>-T<n>` of another), as
// `(feature, task)`, `own` left out.
pub(super) fn named_tasks(key: &str, own: &str, line: &str) -> Vec<(String, String)> {
    let words: Vec<&str> = line.split(|c: char| !c.is_ascii_alphanumeric()).collect();
    let mut named = Vec::new();
    for (i, w) in words.iter().enumerate() {
        if !is_task(w) {
            continue;
        }
        let f = i
            .checked_sub(1)
            .map(|j| words[j])
            .filter(|p| l7r_text::names::is_key(p))
            .unwrap_or(l7r_text::names::key_for(key, w));
        let pair = (f.to_owned(), (*w).to_owned());
        if (f, *w) != (key, own) && !named.contains(&pair) {
            named.push(pair);
        }
    }
    named
}

// The tasks a done commit's subject is for, by the hand-in's form `<feature> T<n>[, T<m>, <feature> T<k>]: <what>`, or `S<n>: <what>` of
// a standalone task; none where
// the head before `: ` is anything else (a filing, a tag, a tick, a take of main).
#[must_use]
pub fn subject_tasks(subject: &str) -> Vec<(String, String)> {
    let Some((head, _)) = subject.split_once(": ") else {
        return Vec::new();
    };
    let mut feature: Option<&str> = None;
    let mut tasks = Vec::new();
    for item in head.split(',').map(str::trim) {
        let (f, t) = match item.split_once(' ') {
            Some((f, t)) if l7r_text::names::is_key(f) => (Some(f), t),
            _ => (feature, item),
        };
        let f = match f {
            _ if is_standalone(t) => STANDALONE,
            Some(f) if is_task(t) => f,
            _ => return Vec::new(),
        };
        feature = Some(f);
        tasks.push((f.to_owned(), t.to_owned()));
    }
    tasks
}

// The feature and task `f` `t` stands under now, by the task map.
pub(super) fn now(clone: &Path, f: &str, t: &str) -> (String, String) {
    l7r_records::features::moved::resolve(clone, f, t)
}

// The first task `line` names (other than `id` of `key`) whose done commit `staging` holds and `develop` lacks: by its done ref
// (`refs/l7r/done/<feature>-<task>`) or a task branch naming it, at a commit so held, else by a commit of `develop..staging` whose
// subject is that task's hand-in ([`subject_tasks`]): `(<feature> <task>, its short sha)`.
fn staging_task(clone: &Path, key: &str, id: &str, line: &str) -> Option<(String, String)> {
    let named = named_tasks(key, id, line);
    if named.is_empty() {
        return None;
    }
    let log = staging_log(clone);
    // refs that cannot be read name none, and the subjects are read all the same
    let refs = l7r_lane::task_refs::read(clone).unwrap_or_default();
    named.into_iter().find_map(|(f, t)| {
        let at = now(clone, &f, &t);
        let held = refs
            .iter()
            .filter(|r| {
                r.name
                    .split_once('-')
                    .is_some_and(|(rf, rt)| now(clone, rf, rt) == at)
            })
            .find(|r| holds(clone, &r.commit, STAGING) && !holds(clone, &r.commit, DEVELOP));
        let found = held.map_or_else(|| handed_in(clone, &log, &at), |r| Some(r.commit.clone()));
        found.map(|sha| (format!("{f} {t}"), short(&sha)))
    })
}

// The first word of `line` that names a commit `staging` holds and `develop` lacks, as written.
fn staging_only(clone: &Path, line: &str) -> Option<String> {
    // digits alone count too: about one sha in a hundred abbreviates to ten digits and one in thirty to seven. A plain number is ruled out
    // by naming no commit that `staging` holds and `develop` lacks
    let hexish = |w: &&str| {
        (7..=40).contains(&w.len())
            && w.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    };
    line.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(hexish)
        .find(|w| {
            let at = format!("{w}^{{commit}}");
            git_ok(clone, &["rev-parse", "-q", "--verify", &at])
                .map(|s| s.trim().to_owned())
                .is_some_and(|sha| holds(clone, &sha, STAGING) && !holds(clone, &sha, DEVELOP))
        })
        .map(str::to_owned)
}

#[cfg(test)]
mod tests;
