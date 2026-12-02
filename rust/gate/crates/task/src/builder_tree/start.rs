//! WHERE A HANDOUT STARTS, and the take's small steps beside it (split from `builder_tree.rs`, at the file-scale bar with 461
//! T155): the clone's HEAD or, for a batch's fix-up, the commit its ref names ([`Start`], [`start_of`], [`cold_at`]); and the trees
//! whose tasks landed, freed before a handout ([`freed_landed`]).
//!
//! AT `staging`'S TIP (468 T49): at start-base `develop`, a task whose line `staging` holds is `[blocking]` - it repairs what
//! `staging` holds - or names a commit `staging` holds and `develop` lacks starts at `staging`'s tip ([`staging_start`]), main
//! taken in first as at `develop` (`base.rs`). WHY: `develop` lacks the commits such a task repairs - 467 T52's builder detached its
//! tree at `staging` by hand before it could see the break, and 467 T34, T35 and T37 did the same for code only `staging` held.
//! The line is the only signal read (the easier route: the record is silent on a finer one); a word is taken as a commit where it
//! is 7 to 40 lowercase hex digits with a letter among them and names a commit - a number alone is never one.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::Tree;

use super::{git, landed, note, refused, text, Env, Pool};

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
/// doc), as its line reads on `staging`: `[blocking]`, or naming a commit `staging` holds and `develop` lacks; none where `staging`
/// does not exist or no line says so.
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
                sha: text(&git(&p.clone, &["rev-parse", STAGING]).1),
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

/// Each tree of `trees` whose every holding task has landed, freed: what is said of them.
pub(super) fn freed_landed(p: &Pool, trees: &mut [Tree], env: &Env) -> String {
    let mut notes = String::new();
    for t in trees {
        if landed(p, t) {
            let _ = writeln!(
                notes,
                "builder-tree: {} was held by {}, which has landed: free",
                t.tree.display(),
                t.holder()
            );
            note(p, env, "landed", &t.tree, &t.holder());
            notes.push_str(&super::unended_fixes(p, &t.tree));
            super::base::unbase(p, &t.feature, &t.tasks);
            t.feature.clear();
            t.tasks.clear();
            t.since.clone_from(&env.now);
        }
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
