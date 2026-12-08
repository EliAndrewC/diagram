//! WHERE A HANDOUT AT `start-base` `develop` STARTS AT `staging`'S TIP INSTEAD (468 T49, T186): moved here from the task crate's
//! `builder_tree/start.rs` so the ranking asks the same rule the handout does - a task whose line `develop` lacks is offered only
//! where its tree starts at `staging`'s tip, which holds its line (`policy::unpromoted`, 468 T186).
//!
//! AT `staging`'S TIP (468 T49): at start-base `develop`, a task whose line `staging` holds is `[blocking]` - it repairs what
//! `staging` holds - or names a commit `staging` holds and `develop` lacks starts at `staging`'s tip ([`staging_start`]), main
//! taken in first as at `develop`. WHY: `develop` lacks the commits such a task repairs - 467 T52's builder detached its tree at
//! `staging` by hand before it could see the break, and 467 T34, T35 and T37 did the same for code only `staging` held. The line is
//! the only signal read (the easier route: the record is silent on a finer one); a word is taken as a commit where it is 7 to 40
//! lowercase hex digits and names a commit.
//!
//! A TASK NAMED FOR ITS COMMIT (470 T34): a line naming another task (`T27`, `468 T58`, `468-T58`) whose done commit `staging` holds
//! and `develop` lacks starts there too ([`staging_task`]) - the commit found by its done ref or by its hand-in's subject
//! (`<feature> T<n>[, T<m>]: ...`). WHY: 470 T30's line named T27, whose done commit 0f4218b702 sat on staging alone; its tree was
//! handed out at develop and its builder brought T27 in by hand. A dependency the line does not name is not seen, but for:
//!
//! A WAITED-ON TASK (477 T167): a task whose queue entry's `waits=` names a task whose done commit is so held starts there too
//! ([`waited`]) - 484 T11's line said only "after (a)" of T10, handed in onto staging alone - and so does one a brief says waits
//! on such a task (`make builder-brief WAITS=`, [`staging_start_waiting`], 477 T169), for a task with no queue entry. And:
//!
//! A SAME-CRATE SIBLING (477 T17): a task whose queue entry names a crate that another task of its feature's hand-in on
//! `develop..staging` changed starts there too ([`sibling`]) - a step's units in one crate build on each other's test helpers.
// GUARD_EDIT_OK: feature 468 T186 - 468 T49's staging start moved here unchanged, so the ranking and the handout share it

use std::path::Path;

use super::facts::git_ok;
// GUARD_EDIT_OK: feature 477 T161 - the one task-id reading, shared with the queue's
use super::is_task;

/// `staging`'s branch.
pub const STAGING: &str = "refs/heads/staging";
/// `develop`'s branch.
pub const DEVELOP: &str = "refs/heads/develop";

/// The line of `task` in a feature's tasks text `all`: its box's line, whatever its mark.
#[must_use]
pub fn task_line(all: &str, task: &str) -> Option<String> {
    all.lines()
        .find(|l| {
            let rest = l.trim_start().strip_prefix("- [");
            rest.and_then(|r| r.get(3..))
                .and_then(|r| r.split_whitespace().next())
                == Some(task)
        })
        .map(str::to_owned)
}

/// Whether `git merge-base --is-ancestor a b` holds in `clone`.
fn holds(clone: &Path, a: &str, b: &str) -> bool {
    git_ok(clone, &["merge-base", "--is-ancestor", a, b]).is_some()
}

/// Why a handout of `tasks` (feature `key`; another feature's task as `<feature>:<task>`) starts at `staging`'s tip (the module's
/// doc), as its line reads on `staging`: `[blocking]`, naming a commit `staging` holds and `develop` lacks, or naming a task whose
/// done commit is so held - or its queue entry waiting on such a task ([`waited`]), or naming a crate a sibling's staging-only
/// hand-in changed ([`sibling`]); none where
/// `staging` does not exist or nothing says so.
#[must_use]
pub fn staging_start(clone: &Path, key: &str, tasks: &[String]) -> Option<String> {
    staging_start_waiting(clone, key, tasks, "")
}

// GUARD_EDIT_OK: feature 477 T169 - a new operation: a brief's WAITS= read beside the queue entry's waits=
/// [`staging_start`] with `waits`, the tasks a brief says its tasks wait on (`make builder-brief WAITS=`, 477 T169) as
/// written, read after the queue entry's `waits=` as it is ([`staging_task`]). WHY: 484 T11 had no queue entry - the session's
/// `make queue-add ... WAITS=T10` failed, its refusal unread - and was briefed unlisted on `SCHED_OK`, its line saying only
/// "after (a)": with nowhere a tool reads to name T10, its tree started at `develop`.
#[must_use]
pub fn staging_start_waiting(
    clone: &Path,
    key: &str,
    tasks: &[String],
    waits: &str,
) -> Option<String> {
    let tip = format!("{STAGING}^{{commit}}");
    git_ok(clone, &["rev-parse", "-q", "--verify", &tip])?;
    tasks.iter().find_map(|t| {
        let (f, id) = t.split_once(':').unwrap_or((key, t));
        let all = crate::speckit::tasks::all_text_at(clone, STAGING, f);
        let line = task_line(&all, id)?;
        if line.contains("[blocking]") {
            return Some(format!("{t}'s line is [blocking]"));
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
    })
}

/// The queue entry of task `id` (`specs/<feature keyed key>/queue.txt` in the clone, as the ranking reads it); none where no entry
/// names it or the file cannot be read or parsed.
fn entry_of(clone: &Path, key: &str, id: &str) -> Option<super::Entry> {
    let dirs = std::fs::read_dir(clone.join("specs")).ok()?;
    let mut dirs: Vec<std::path::PathBuf> = dirs
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|d| super::key_of(d) == key && d.join(super::FILE).is_file())
        .collect();
    dirs.sort();
    let text = dirs
        .first()
        .and_then(|d| std::fs::read_to_string(d.join(super::FILE)).ok())
        .unwrap_or_default();
    super::parse(&text)
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.tasks.iter().any(|t| t == id))
}

// GUARD_EDIT_OK: feature 477 T167 - a new operation: a queue entry's waits= task handed in onto staging alone starts the tree there
/// A WAITED-ON TASK (477 T167): the first task the queue entry of task `id` (feature `key`) names in its `waits=` whose done commit
/// `staging` holds and `develop` lacks, found as a task its line names is ([`staging_task`]): `(<feature> <task>, its short sha)`.
/// WHY: 484 T11's line said only "after (a)", its wait on T10 (6b5c607486, on `staging` alone) written nowhere a tool reads; its
/// tree was handed out at `develop` and its builder laid `staging` in by hand, resolving 36 hand-in conflicts. As for a sibling
/// (477 T17), starting at `staging`'s tip costs no wait, where holding the task until the correctness tier promotes would.
fn waited(clone: &Path, key: &str, id: &str) -> Option<(String, String)> {
    let waits = entry_of(clone, key, id)?.waits;
    staging_task(clone, key, id, &waits.join(" "))
}

// GUARD_EDIT_OK: feature 477 T17 - a new operation: a same-crate sibling's staging-only hand-in starts the tree at staging's tip
/// A SAME-CRATE SIBLING (477 T17): the first crate task `id`'s queue entry names that a hand-in of another task of its feature
/// `key` changed on `develop..staging` (by its subject, [`subject_tasks`]): `(crate, <feature> <task>, its short sha)`. WHY: 476
/// T33, T35 and T41 each needed a test helper its same-crate sibling (T32, T34, T40) had handed in onto staging minutes before,
/// named on no line; their trees started at develop, and one fast-forwarded to staging by hand, one reused another helper, one
/// copied the helper byte for byte. Starting such a tree at staging's tip costs no wait, where holding it until the correctness
/// tier promotes staging would hold every same-crate unit of a step behind each promotion.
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
                .find(|(f, t)| f == key && t != id)
                .map(|(f, t)| (format!("{f} {t}"), sha.get(..10).unwrap_or(sha).to_owned()))
        });
        found.map(|(named, sha)| (krate, named, sha))
    })
}

/// The tasks `line` names (`T<n>`, of the line's feature `key`, or `<feature> T<n>` / `<feature>-T<n>` of another), as
/// `(feature, task)`, `own` left out.
fn named_tasks(key: &str, own: &str, line: &str) -> Vec<(String, String)> {
    let words: Vec<&str> = line.split(|c: char| !c.is_ascii_alphanumeric()).collect();
    let mut named = Vec::new();
    for (i, w) in words.iter().enumerate() {
        if !is_task(w) {
            continue;
        }
        let f = i
            .checked_sub(1)
            .map(|j| words[j])
            .filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
            .unwrap_or(key);
        let pair = (f.to_owned(), (*w).to_owned());
        if (f, *w) != (key, own) && !named.contains(&pair) {
            named.push(pair);
        }
    }
    named
}

/// The tasks a done commit's subject is for, by the hand-in's form `<feature> T<n>[, T<m>, <feature> T<k>]: <what>`; none where
/// the head before `: ` is anything else (a filing, a tag, a tick, a take of main).
#[must_use]
pub fn subject_tasks(subject: &str) -> Vec<(String, String)> {
    let Some((head, _)) = subject.split_once(": ") else {
        return Vec::new();
    };
    let mut feature: Option<&str> = None;
    let mut tasks = Vec::new();
    for item in head.split(',').map(str::trim) {
        let (f, t) = match item.split_once(' ') {
            Some((f, t)) if !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()) => (Some(f), t),
            _ => (feature, item),
        };
        let Some(f) = f.filter(|_| is_task(t)) else {
            return Vec::new();
        };
        feature = Some(f);
        tasks.push((f.to_owned(), t.to_owned()));
    }
    tasks
}

/// The first task `line` names (other than `id` of `key`) whose done commit `staging` holds and `develop` lacks (470 T34): by its
/// done ref (`refs/l7r/done/<feature>-<task>`) or a task branch naming it (463 T152) at a commit so held, else by a commit of
/// `develop..staging` whose subject is that task's hand-in ([`subject_tasks`]): `(<feature> <task>, its short sha)`.
fn staging_task(clone: &Path, key: &str, id: &str, line: &str) -> Option<(String, String)> {
    let named = named_tasks(key, id, line);
    if named.is_empty() {
        return None;
    }
    let range = format!("{DEVELOP}..{STAGING}");
    let log = git_ok(clone, &["log", "--format=%H%x09%s", &range]).unwrap_or_default();
    let short = |sha: &str| sha.get(..10).unwrap_or(sha).to_owned();
    // its done ref or a task branch naming it (463 T152, by T148's reader); an unreadable read finds none
    let refs = super::task_refs::read(clone).unwrap_or_default();
    named.into_iter().find_map(|(f, t)| {
        let name = format!("{f}-{t}");
        let held = refs
            .iter()
            .filter(|r| r.name == name)
            .find(|r| holds(clone, &r.commit, STAGING) && !holds(clone, &r.commit, DEVELOP));
        let found = if let Some(r) = held {
            Some(r.commit.clone())
        } else {
            log.lines().find_map(|l| {
                let (sha, subject) = l.split_once('\t')?;
                subject_tasks(subject)
                    .iter()
                    .any(|(sf, st)| (sf.as_str(), st.as_str()) == (f.as_str(), t.as_str()))
                    .then(|| sha.to_owned())
            })
        };
        found.map(|sha| (format!("{f} {t}"), short(&sha)))
    })
}

/// The first word of `line` that names a commit `staging` holds and `develop` lacks, as written.
fn staging_only(clone: &Path, line: &str) -> Option<String> {
    // digits alone count too (r122): about one sha in a hundred abbreviates to ten digits, one in thirty to seven, and such a
    // line started at develop; a plain number is ruled out by naming no commit staging holds and develop lacks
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
