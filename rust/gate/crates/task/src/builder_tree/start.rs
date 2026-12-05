//! WHERE A HANDOUT STARTS, and the take's small steps beside it (split from `builder_tree.rs`, at the file-scale bar with 461
//! T155): the clone's HEAD or, for a batch's fix-up, the commit its ref names ([`Start`], [`start_of`], [`cold_at`]); and the trees
//! whose tasks landed, named and left held at a handout ([`landed_held`], 468 T172).
//!
//! AT `staging`'S TIP (468 T49): at start-base `develop`, a task whose line `staging` holds is `[blocking]` - it repairs what
//! `staging` holds - or names a commit `staging` holds and `develop` lacks starts at `staging`'s tip ([`staging_start`]), main
//! taken in first as at `develop` (`base.rs`). WHY: `develop` lacks the commits such a task repairs - 467 T52's builder detached its
//! tree at `staging` by hand before it could see the break, and 467 T34, T35 and T37 did the same for code only `staging` held.
//! The line is the only signal read (the easier route: the record is silent on a finer one); a word is taken as a commit where it
//! is 7 to 40 lowercase hex digits with a letter among them and names a commit - a number alone is never one.
//!
//! A TASK NAMED FOR ITS COMMIT (470 T34): a line naming another task (`T27`, `468 T58`, `468-T58`) whose done commit `staging` holds
//! and `develop` lacks starts there too ([`staging_task`]) - the commit found by its done ref or by its hand-in's subject
//! (`<feature> T<n>[, T<m>]: ...`). WHY: 470 T30's line named T27, whose done commit 0f4218b702 sat on staging alone; its tree was
//! handed out at develop and its builder brought T27 in by hand. A dependency the line does not name is not seen (the order half,
//! filed apart).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::Tree;

use super::{git, landed, refused, text, Env, Pool};

/// Where a handout starts: the clone's HEAD, `develop`'s tip at `start-base` = `develop` (461 T134), or for a batch's fix-up the
/// commit its ref names (461 T155).
pub(super) struct Start {
    /// The commit.
    pub sha: String,
    /// As a line names it: `the clone's HEAD`, or the ref with what it is.
    pub name: String,
    /// The handout builds on its tasks' done commits not yet carried ([`crate::builder_done::build_on`]): never at a batch's ref.
    pub builds: bool,
    /// At `develop`'s tip, main taken into `staging` and the tree's own base made there once held (`base.rs`).
    pub develop: bool,
    /// At `staging`'s tip in its place, and why ([`staging_start`], 468 T49): main taken in first, the tree brought to the tip
    /// that then stands (`base.rs`).
    pub staging: Option<String>,
}

/// `staging`'s branch.
pub(super) const STAGING: &str = "refs/heads/staging";

/// Why a handout of `tasks` (feature `key`; another feature's task as `<feature>:<task>`) starts at `staging`'s tip (the module's
/// doc), as its line reads on `staging`: `[blocking]`, naming a commit `staging` holds and `develop` lacks, or naming a task whose
/// done commit is so held; none where `staging` does not exist or no line says so.
pub(crate) fn staging_start(clone: &Path, key: &str, tasks: &[String]) -> Option<String> {
    let tip = format!("{STAGING}^{{commit}}");
    if git(clone, &["rev-parse", "-q", "--verify", &tip]).0 != Some(0) {
        return None;
    }
    tasks.iter().find_map(|t| {
        let (f, id) = t.split_once(':').unwrap_or((key, t));
        let all = l7r_shared::speckit::tasks::all_text_at(clone, STAGING, f);
        let line = crate::builder_brief::task_line(&all, id)?;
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

/// `T<n>`, a letter after it allowed (`T12a`).
fn is_task(w: &str) -> bool {
    w.strip_prefix('T').is_some_and(|n| {
        let digits = n.trim_end_matches(|c: char| c.is_ascii_lowercase());
        !digits.is_empty()
            && n.len() - digits.len() <= 1
            && digits.bytes().all(|b| b.is_ascii_digit())
    })
}

/// The tasks a done commit's subject is for, by the hand-in's form `<feature> T<n>[, T<m>, <feature> T<k>]: <what>`; none where
/// the head before `: ` is anything else (a filing, a tag, a tick, a take of main).
fn subject_tasks(subject: &str) -> Vec<(String, String)> {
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
/// done ref (`refs/l7r/done/<feature>-<task>`) or a task branch naming it (463 T152) at a commit so held, else by a commit of `develop..staging` whose subject is that
/// task's hand-in (`subject_tasks`): `(<feature> <task>, its short sha)`. WHY: 470 T30's line named T27, whose done commit sat on
/// staging alone, and its tree was handed out at develop without it - its builder brought T27 in by hand.
fn staging_task(clone: &Path, key: &str, id: &str, line: &str) -> Option<(String, String)> {
    let named = named_tasks(key, id, line);
    if named.is_empty() {
        return None;
    }
    let range = format!("{}..{STAGING}", super::base::DEVELOP);
    let log = text(&git(clone, &["log", "--format=%H%x09%s", &range]).1);
    let short = |sha: &str| sha.get(..10).unwrap_or(sha).to_owned();
    // its done ref or a task branch naming it (463 T152, by T148's reader); an unreadable read finds none, as a failed rev-parse did
    let refs = l7r_shared::builder_queue::task_refs::read(clone).unwrap_or_default();
    named.into_iter().find_map(|(f, t)| {
        let name = format!("{f}-{t}");
        let held = refs.iter().filter(|r| r.name == name).find(|r| {
            git(clone, &["merge-base", "--is-ancestor", &r.commit, STAGING]).0 == Some(0)
                && git(
                    clone,
                    &[
                        "merge-base",
                        "--is-ancestor",
                        &r.commit,
                        super::base::DEVELOP,
                    ],
                )
                .0 != Some(0)
        });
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
            let (code, out) = git(
                clone,
                &["rev-parse", "-q", "--verify", &format!("{w}^{{commit}}")],
            );
            let sha = text(&out);
            let holds = |branch: &str| {
                git(clone, &["merge-base", "--is-ancestor", &sha, branch]).0 == Some(0)
            };
            code == Some(0) && holds(STAGING) && !holds(super::base::DEVELOP)
        })
        .map(str::to_owned)
}

/// The start `at` asks for `tasks` of `feature`: for none, `develop`'s tip where the knob says so - `staging`'s where
/// [`staging_start`] gives a reason - else the clone's HEAD; else the commit that ref names (a fix-up's batch, whatever the knob
/// says), or the refusal where it names none.
pub(super) fn start_of(
    p: &Pool,
    at: Option<&str>,
    tasks: &[String],
    feature: &str,
    env: &Env,
) -> Result<Start, Reply> {
    let Some(name) = at else {
        if env.develop {
            let sha = super::base::develop_tip(p).map_err(refused)?;
            let Some(why) = staging_start(&p.clone, feature, tasks) else {
                return Ok(Start {
                    sha,
                    name: "develop's tip".to_owned(),
                    builds: true,
                    develop: true,
                    staging: None,
                });
            };
            return Ok(Start {
                sha: super::base::staging_tip(p).map_err(refused)?,
                name: "staging's tip".to_owned(),
                builds: true,
                develop: true,
                staging: Some(why),
            });
        }
        return Ok(Start {
            sha: p.head.clone(),
            name: "the clone's HEAD".to_owned(),
            builds: true,
            develop: false,
            staging: None,
        });
    };
    let commit = format!("{name}^{{commit}}");
    let (code, out) = git(&p.clone, &["rev-parse", "-q", "--verify", &commit]);
    if code != Some(0) {
        return Err(refused(format!("builder-tree: refused - no tree handed out: {name} names no commit in {} - the batch it kept has ended or was never kept (make lane says where the lane stands)\n", p.clone.display())));
    }
    Ok(Start {
        sha: text(&out),
        // a fix-up's batch, or (464 T03) `staging`, where a staged integrate repair's handout stands
        name: if name.starts_with("refs/l7r/batch/") {
            format!("{name}, the batch as the lane carried it")
        } else {
            format!("{name}'s tip")
        },
        builds: false,
        develop: false,
        staging: None,
    })
}

/// Each tree of `trees` whose every holding task has landed (ticked), named with its release and LEFT HELD (468 T172): a ticked
/// task's builder may still be working - a repair or `ALREADY_BUILT` builder whose task the lane, a hand or a moot tick ticked
/// under it - and its `make builder-done` needs the tree, so only that or `make builder-tree-release` frees it (`pushed.rs`).
pub(super) fn landed_held(p: &Pool, trees: &[Tree]) -> String {
    let mut notes = String::new();
    for t in trees.iter().filter(|t| landed(p, t)) {
        let _ = writeln!(
            notes,
            "builder-tree: {} is held by {}, whose tasks are all ticked: left held - its builder's make builder-done frees it, or make builder-tree-release T={} F={} once that builder has ended",
            t.tree.display(),
            t.holder(),
            t.tasks.join(","),
            t.feature
        );
    }
    notes
}

/// A cold handout of a batch's fix-up (461 T155): the new tree, made at the clone's HEAD, brought to the batch's commit.
pub(super) fn cold_at(mut cold: Reply, start: &Start) -> Reply {
    if cold.code == 0 {
        let tree = PathBuf::from(cold.stdout.trim());
        git(&tree, &["checkout", "-q", "-f", "--detach", &start.sha]);
        let _ = writeln!(
            cold.stderr,
            "builder-tree: it stands at {} ({})",
            start.name,
            start.sha.get(..10).unwrap_or(&start.sha)
        );
    }
    cold
}
