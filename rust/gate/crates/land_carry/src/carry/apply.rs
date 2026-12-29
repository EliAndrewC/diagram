// The carry's no-commit form: a commit applied onto the tree's HEAD with the carry's rules and left uncommitted (`git cherry-pick -n`,
// never `git rebase`), so that `make builder-done`'s hand-in can lay a builder's scratch commit onto the base, run the landing's first
// pass over the tree as it then stands, and commit it there itself.
//
// It has an end of its own because the carry's ([`super::end`]) asks that nothing is staged, and here every path applied stands staged.
// A `-n` pick writes no `CHERRY_PICK_HEAD` and no `sequencer/`, on a conflict as on a clean apply, so nothing stands to `--continue` or
// `--skip`, and an empty pick (every change already in HEAD) exits 0 with nothing staged. This form's end is verified on three things:
// nothing in progress, nothing unmerged, and each non-spec file of the applied commit held by the working tree ([`super::missing`]).
// HEAD never moves here, so it is the base that check compares against.
//
// It shares with the carry the refusal of unfinished work first ([`refusals`]) and all the conflict rules ([`super::resolve_all`]). It
// has no `--continue` and no `--skip`, and deletes no done ref ([`super::spent`]): nothing is carried into a commit here, a
// hand-in's scratch commit is under `refs/karo/hand-in/`, and a done ref over an earlier half of the work is superseded by the hand-in
// that builds on it.
//
// A conflict no rule resolves is left in the tree and named, with every other path unmerged too but for a feature's archive, whose own
// rule runs first and stages what it resolves. The builder resolves the paths and `git add`s them, and the hand-in goes on from its
// first pass, asking [`verified`] again.

use std::path::Path;

use super::super::unfinished::{
    as_arguments, asked_of, git, index_paths, lines, merge_tree, refusals,
};
use super::keyed::NO_KEYED;
use super::ledger::NO_UNION;
use super::{resolve_all, Form, Rules, Said};

// What a no-commit apply came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Applied {
    // Applied and verified: its non-spec files' count, and each file a rule resolved with the rule's name.
    Verified {
        files: usize,
        resolved: Vec<String>,
    },
    // Stopped on a conflict no rule resolves, the tree left with it: each path with why it stops.
    Conflict(Vec<String>),
    // Refused before anything was applied: why (unfinished work in the tree, no such commit, a pick that did not start).
    Refused(String),
    // Applied, but its end did not verify: what failed, and each file a rule resolved with the rule's name. The list is kept because a
    // resume asks the end again, and only this list tells a file a rule resolved back to the base's own text from one missing.
    NotVerified {
        fails: Vec<String>,
        resolved: Vec<String>,
    },
}

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.carry_verified
// The no-commit form's verified end, asked on its own too when a hand-in goes on after a hand resolution: the count of the commit's
// non-spec files, or what fails - something in progress, a path unmerged, a non-spec file of `sha` the working tree does not hold.
pub fn verified(
    root: &Path,
    sha: &str,
    kept: &[String],
) -> Result<Result<usize, Vec<String>>, String> {
    // the staged paths are the apply's own, so they fail nothing. The unmerged paths are said in this form's words, since the carry's
    // tell their reader to commit too, which would move HEAD off the base the caller commits onto. One question of the index answers
    // both, so it is not read twice
    let (stops, unmerged) = asked_of(root)?;
    let mut every: Vec<String> = stops
        .into_iter()
        .filter(|r| {
            ![STAGED, " path(s) unmerged in "]
                .iter()
                .any(|w| r.contains(w))
        })
        .collect();
    if !unmerged.is_empty() {
        let (tree, names) = (root.display(), unmerged.join(" "));
        every.push(format!("{} path(s) unmerged in {tree} ({names}) - resolve each and `git -C {tree} add -- {}`, committing nothing: the no-commit form's caller commits", unmerged.len(), as_arguments(&unmerged)));
    }
    let (count, lacks) = super::missing(root, sha, "HEAD", kept, Form::NoCommit)?;
    if !lacks.is_empty() {
        every.push(format!(
            "the working tree does not hold the applied commit's {}",
            lacks.join(", ")
        ));
    }
    Ok(if every.is_empty() {
        Ok(count)
    } else {
        Err(every)
    })
}

// The words of `unfinished::refusals` for staged paths, by which [`verified`] and a stacked [`apply`] know that refusal and pass it over.
// This form's tests hold the two equal.
const STAGED: &str = " staged path(s) stand uncommitted in ";

// `sha` applied onto `root`'s HEAD without committing, by the carry's rules, and its end verified. `stacked`: laid over the paths
// earlier no-commit applies left staged. `git cherry-pick -n` picks against the index, so a repair's several changes, or a bundle's
// several done commits, can stand one over the other uncommitted. Only the staged paths are passed over; a pick in progress or an
// unmerged path is still refused. The hand-in asks it unstacked, since its base is clean.
pub fn apply(root: &Path, sha: &str, stacked: bool) -> Result<Applied, String> {
    let stops: Vec<String> = refusals(root)?
        .into_iter()
        .filter(|r| !(stacked && r.contains(STAGED)))
        .collect();
    if !stops.is_empty() {
        return Ok(Applied::Refused(format!(
            "{} holds unfinished work: {}",
            root.display(),
            stops.join("; ")
        )));
    }
    let (rc, out) = git(
        root,
        &["rev-parse", "-q", "--verify", &format!("{sha}^{{commit}}")],
    )?;
    if rc != 0 {
        return Ok(Applied::Refused(format!(
            "{} holds no commit {sha}",
            root.display()
        )));
    }
    let lay = Lay::of(root, out.trim(), "HEAD")?;
    let (rc, out) = git(
        root,
        &[
            "-c",
            NO_KEYED,
            "-c",
            NO_UNION,
            "cherry-pick",
            "-n",
            &lay.sha,
        ],
    )?;
    if rc == 0 {
        return lay.clean(root);
    }
    let unmerged = index_paths(root)?.0;
    if unmerged.is_empty() {
        return Ok(Applied::Refused(format!(
            "git cherry-pick -n said: {}",
            lines(&out).join(" | ")
        )));
    }
    match resolve_all(root, &unmerged, &lay.sha, Form::NoCommit)? {
        Err(stops) => {
            // asked again: the archive's rule may have staged what it resolved before another path stopped
            let still = index_paths(root)?.0;
            lay.logged(root, Applied::Conflict(left(&still, &stops)), &unmerged)
        }
        Ok(kept) => lay.ended(root, kept, &unmerged),
    }
}

// `sha`, the commit `root` stands at with nothing uncommitted, applied onto `tip` as [`apply`] leaves it: HEAD at `tip`, the work staged.
// The two are joined in git's store and the tree is brought to what they come to by one checkout, where checking `tip` out and picking the
// work back reads the whole index and looks at every file twice, and writes each file of the work twice. A join that is not clean, or that
// git cannot lay, is left to that older way, whose rules resolve conflicts. `force` is given to a checkout as its `-f`.
pub fn apply_onto(root: &Path, sha: &str, tip: &str, force: bool) -> Result<Applied, String> {
    let go: &[&str] = if force {
        &["checkout", "-q", "-f", "--detach"]
    } else {
        &["checkout", "-q", "--detach"]
    };
    if refusals(root)?.is_empty() {
        let lay = Lay::of(root, sha, tip)?;
        if let Some(both) = joined(root, &lay)? {
            if git(root, &[go, &[&both]].concat())?.0 == 0 {
                asked(root, &["reset", "-q", "--soft", &lay.base])?;
                return lay.clean(root);
            }
        }
    }
    asked(root, &[go, &[tip]].concat())?;
    apply(root, sha, false)
}

// A commit on the base holding what the base and the work come to; none where they do not join clean. The attributes are the base's, as a
// pick made there reads them: the tree still stands at the work, whose own could lack a file's merge driver.
fn joined(root: &Path, lay: &Lay) -> Result<Option<String>, String> {
    let (sha, base) = (lay.sha.as_str(), lay.base.as_str());
    let (from, attributes) = (format!("{sha}^"), format!("attr.tree={base}"));
    let config = [NO_KEYED, NO_UNION, &attributes];
    let both = merge_tree(root, &config, Some(&from), [base, sha])?;
    if both.rc != 0 {
        return Ok(None);
    }
    let words = "the work and its base joined, to be checked out";
    let args = ["commit-tree", &both.tree, "-p", base, "-m", words];
    asked(root, &args).map(Some)
}

// What `git args` said, trimmed; its words where it failed.
fn asked(root: &Path, args: &[&str]) -> Result<String, String> {
    let (rc, out) = git(root, args)?;
    let said = out.trim().to_owned();
    (rc == 0).then_some(said.clone()).ok_or_else(|| {
        let (words, at) = (args.join(" "), root.display());
        format!("git {words} failed in {at}: {said}")
    })
}

// One commit being applied: as it is laid (`relaid.rs`), the base it goes onto, whose hand-in it is, and when it began.
struct Lay {
    sha: String,
    base: String,
    owner: Option<(String, String)>,
    began: std::time::SystemTime,
}

impl Lay {
    fn of(root: &Path, sha: &str, onto: &str) -> Result<Self, String> {
        Ok(Self {
            began: karo_event_log::guards::event_log_hooks::began(),
            base: git(root, &["rev-parse", onto])?.1.trim().to_owned(),
            owner: super::overlap::owner(root, sha)?,
            sha: super::relaid::onto(root, sha, onto)?,
        })
    }

    // A clean apply's end: bare open boxes are given their lines back, as `resolve_all` does beside a conflict.
    fn clean(&self, root: &Path) -> Result<Applied, String> {
        self.ended(root, super::clean_boxes(root, &self.sha, &[])?, &[])
    }

    // The end verified, `kept` what the rules resolved of `unmerged`. A task line the base already holds is not filed again, as when a
    // repair re-applies an ejected change.
    fn ended(
        &self,
        root: &Path,
        mut kept: Vec<String>,
        unmerged: &[String],
    ) -> Result<Applied, String> {
        kept.extend(super::taken::again(root, &self.sha)?);
        let end = ended(verified(root, &self.sha, &kept)?, kept);
        self.logged(root, end, unmerged)
    }

    // The carry-over's line on the event log, its conflicted files by class; its code is the exit `told` gives: 0 verified, 1 not
    // verified, 2 stopped on a conflict.
    fn logged(
        &self,
        root: &Path,
        applied: Applied,
        unmerged: &[String],
    ) -> Result<Applied, String> {
        let code = match applied {
            Applied::Conflict(_) => 2,
            Applied::NotVerified { .. } => 1,
            _ => 0,
        };
        super::overlap::carried(
            root,
            (Form::NoCommit, self.owner.as_ref()),
            (&self.sha, &self.base),
            unmerged,
            code,
            self.began,
        )?;
        Ok(applied)
    }
}

// Every path a stopped apply leaves unmerged, each with why. The rules resolve all of a pick's conflicts or none (but the archive's, whose
// staged paths are no longer among `unmerged`), so a path its rule would resolve is left with the rest, and that is said. A stop that names no unmerged path (a rule's own error, such as the archive
// rule's failed git call) is said whole after them: without it every path would read as one its rule would resolve, and the cause of
// the stop would not be told.
#[must_use]
pub fn left(unmerged: &[String], stops: &[String]) -> Vec<String> {
    let opens = |s: &String, path: &String| s.starts_with(&format!("{path} ("));
    let why = |path: &String| {
        let own = stops.iter().find(|s| opens(s, path));
        own.cloned()
            .unwrap_or_else(|| format!("{path} (its rule would resolve it; left with the rest)"))
    };
    let unplaced = stops
        .iter()
        .filter(|s| !unmerged.iter().any(|p| opens(s, p)))
        .cloned();
    unmerged.iter().map(why).chain(unplaced).collect()
}

// An apply's verified end as what it came to.
#[must_use]
pub fn ended(end: Result<usize, Vec<String>>, resolved: Vec<String>) -> Applied {
    match end {
        Ok(files) => Applied::Verified { files, resolved },
        Err(fails) => Applied::NotVerified { fails, resolved },
    }
}

// `karo-gate land --carry --no-commit [--stacked] <tree> [<commit>]`: `commit` of `from` applied onto `root` and said; its exit.
pub fn cli(
    root: &Path,
    from: &Path,
    commit: &str,
    stacked: bool,
    said: &mut Said,
) -> Result<i32, String> {
    let Some(sha) = super::located(root, from, commit, said)? else {
        return Ok(2);
    };
    let applied = apply(root, &sha, stacked)?;
    Ok(told(root, &sha, &applied, said))
}

// Says what [`apply`] came to and returns its exit, the same as the carry's: 0 applied and verified, 2 refused or stopped (a stop leaves
// the conflict in the tree), 1 the end's verification failed.
pub fn told(root: &Path, commit: &str, applied: &Applied, said: &mut Said) -> i32 {
    let tree = root.display();
    let short: String = commit.chars().take(10).collect();
    match applied {
        Applied::Verified { files, resolved } => {
            let both = if resolved.is_empty() {
                String::new()
            } else {
                format!("; resolved {}", resolved.join(", "))
            };
            said.say(&format!("carry: {short} applied onto {tree}'s HEAD, uncommitted (the no-commit form) - verified: nothing in progress, nothing unmerged, its {files} non-spec file(s) in the working tree{both}\n"));
            0
        }
        Applied::Conflict(stops) => {
            said.warn(&format!("carry: STOPPED - {short} is applied onto {tree} uncommitted, with a conflict this command does not resolve - the paths left unmerged: {} - resolve each, `git -C {tree} add -- <path>`, and nothing to continue or commit (the no-commit form's caller commits)\n", stops.join(", ")));
            2
        }
        Applied::Refused(why) => {
            said.warn(&format!("carry: refused - nothing applied: {why}\n"));
            2
        }
        Applied::NotVerified { fails, .. } => {
            said.warn(&format!(
                "carry: NOT VERIFIED - {short} applied onto {tree} uncommitted:\n  {}\n{} (a handout that puts the tree back names its own way)\n",
                fails.join("\n  "),
                super::way_on(root, &short, Form::NoCommit)
            ));
            1
        }
    }
}

// A stopped no-commit apply of `sha` in `root` resolved as far as its rules go. [`super::resolve_all`] resolves all or none, so here the
// paths no rule resolves are set aside and the rest asked again, until a pass resolves what is asked or nothing more can be told apart.
// A file whose rule reads one set aside is set aside with it: the generated page beside the
// Makefile, the process claims' blocks beside their index, an ident's `refs.json` beside a file of its directory. Returns what was resolved, each with its rule, and the paths still
// unmerged.
pub(in super::super) fn resolve_kept(
    root: &Path,
    sha: &str,
) -> Result<(Vec<String>, Vec<String>), String> {
    // the pick's own unmerged paths, by which a cleanly merged tasks.md is told. Each pass asks only what is still unmerged: a pass that
    // stopped may already have written and staged the archive's index, which would then read as an empty one
    let every = index_paths(root)?.0;
    let mut aside: Vec<String> = Vec::new();
    let mut done = Vec::new();
    // a pass whose stops name nothing it asked, as when the archive's rule itself fails, ends it: nothing more can be told apart
    let mut more = true;
    while more {
        let reads_aside = |p: &String| {
            (p == super::PAGE && aside.iter().any(|a| karo_text::makefile::holds(a)))
                || (p == super::claims_rows::BLOCKS
                    && aside.iter().any(|a| a == super::claims_rows::INDEX))
                // an ident's refs.json reads its own directory
                || super::refs_ident(p).is_some_and(|name| {
                    let own = format!("{}/{name}/", karo_gate_process_checks::checks::process_idents::DIR);
                    aside.iter().any(|a| a.starts_with(&own))
                })
        };
        let asked: Vec<String> = index_paths(root)?
            .0
            .into_iter()
            .filter(|p| !aside.contains(p) && !reads_aside(p))
            .collect();
        if asked.is_empty() {
            break;
        }
        let (archived, said) =
            super::resolve_parts(root, &asked, &every, sha, (Form::NoCommit, Rules::Every))?;
        done.extend(archived);
        match said {
            Ok(resolved) => {
                done.extend(resolved);
                more = false;
            }
            Err(stops) => {
                let stopped: Vec<String> = asked
                    .iter()
                    .filter(|p| stops.iter().any(|s| s.starts_with(&format!("{p} ("))))
                    .cloned()
                    .collect();
                more = !stopped.is_empty();
                aside.extend(stopped);
            }
        }
    }
    Ok((done, index_paths(root)?.0))
}
