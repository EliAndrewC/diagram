// The carry's NO-COMMIT form (feature 461 T05, plan D3): a commit applied onto the tree's HEAD with the carry's rules and left
// uncommitted - `git cherry-pick -n`, never `git rebase` - so `make builder-done`'s hand-in (461 T07) can apply a builder's scratch
// commit onto the base, run the landing's first pass over the tree as it then stands, and commit it there itself.
//
// WHY ITS OWN END (D3, "the no-commit form's own verified end"): the carry's end ([`super::end`]) asks "nothing staged", which a
// no-commit apply contradicts by design - every path it applied stands staged. Probed 2026-11-27 (method: `git cherry-pick -n` in
// scratch repositories, git 2.x of the container): a `-n` pick writes no `CHERRY_PICK_HEAD` and no `sequencer/`, on a conflict as on a
// clean apply, so nothing stands to `--continue` or `--skip`, and an empty pick (every change already in HEAD) exits 0 with nothing
// staged. So this form ends verified on: nothing in progress (no pick, merge, revert, sequence or rebase standing), nothing unmerged,
// and each non-spec file of the applied commit present in the WORKING TREE - changed there against HEAD, or already holding the
// commit's content (a file the commit deletes is present as absent; a file a rule resolved is held whatever its text, as in the
// carry; an ident's generated `refs.json` the pick did not lose too, 497 T24). HEAD never moves here, so the base the check compares against is HEAD.
//
// What it shares with the carry: the refusal of unfinished work first ([`refusals`]), and the conflict rules whole
// ([`super::resolve_all`]), the cleanly merged tasks.md's boxes restored from the applied commit (the carry reads it as
// `CHERRY_PICK_HEAD`, which a `-n` pick never writes - so both forms now name the sha). What it does not: `--continue`, the empty
// pick's `--skip`, the done ref's deletion ([`super::spent`]: nothing is carried into a commit here, and a hand-in's scratch commit is
// under `refs/l7r/hand-in/`, a successor's earlier half under a done ref its own hand-in supersedes, D14).
//
// A conflict no rule resolves is LEFT IN THE TREE, its paths unmerged (nothing of it resolved), and named: the builder resolves them,
// `git add`s them, and the hand-in resumes at its first pass, asking [`verified`] again (D3 step 3).

use std::path::Path;

use super::super::unfinished::{asked_of, git, index_paths, lines, refusals};
use super::ledger::NO_UNION;
use super::{resolve_all, Form, Said, NO_DRIVER};

// What a no-commit apply came to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Applied {
    // Applied and verified: its non-spec files' count, and each file a rule resolved with the rule's name.
    Verified {
        files: usize,
        resolved: Vec<String>,
    },
    // Stopped on a conflict no rule resolves, the tree left with it: each path with why it stops.
    Conflict(Vec<String>),
    // Refused before anything was applied: why (unfinished work in the tree, no such commit, a pick that did not start).
    Refused(String),
    // Applied, but its end did not verify: what failed, and each file a rule resolved with the rule's name - kept, since a resume
    // asks the end again and only this list tells a file a rule resolved back to the base's own text from one missing (461 T39).
    NotVerified {
        fails: Vec<String>,
        resolved: Vec<String>,
    },
}

// The no-commit form's verified end, asked on its own too (a hand-in resumed after a hand resolution): the commit's non-spec file
// count, or what fails - something in progress, a path unmerged, a non-spec file of `sha` the working tree does not hold.
pub(crate) fn verified(
    root: &Path,
    sha: &str,
    kept: &[String],
) -> Result<Result<usize, Vec<String>>, String> {
    // the staged paths are the apply's own: only what stands in progress, and what is unmerged, fails it - the unmerged in this
    // form's words, since the carry's say "and commit", which would move HEAD off the base the caller commits onto (the refusals'
    // words are `unfinished::refusals`' own, asserted by this form's tests); ONE question of the index for both (462 T594), the
    // refusals' read of the unmerged paths this end's own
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
        every.push(format!("{} path(s) unmerged in {tree} ({names}) - resolve each and `git -C {tree} add -- {names}`, committing nothing: the no-commit form's caller commits", unmerged.len()));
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

// The refusal's words for staged paths (`unfinished::refusals`' own), which a stacked apply passes over.
const STAGED: &str = " staged path(s) stand uncommitted in ";

// `sha` applied onto `root`'s HEAD without committing, with the carry's rules, and its end verified. `stacked` (461 T96): laid over
// the staged paths earlier no-commit applies left - `git cherry-pick -n` picks against the index, so a repair's several changes, or
// a bundle's several done commits, stand one over the other uncommitted on the HEAD they were handed out at; only the staged paths
// are passed over, a pick in progress or a path unmerged refused as unstacked. The hand-in asks it unstacked: its base is clean.
pub(crate) fn apply(root: &Path, sha: &str, stacked: bool) -> Result<Applied, String> {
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
    let sha = out.trim().to_owned();
    let (base, began) = (
        git(root, &["rev-parse", "HEAD"])?.1.trim().to_owned(),
        std::time::SystemTime::now(),
    );
    let owner = super::overlap::owner(root, &sha)?;
    // the carry-over's line, its conflicted files by class (468 T42)
    // `code` its exit as `told` gives it: 0 verified, 1 not verified, 2 stopped on a conflict
    let logged = |applied: Applied, unmerged: &[String], code: i32| -> Result<Applied, String> {
        super::overlap::carried(
            root,
            (Form::NoCommit, owner.as_ref()),
            (&sha, &base),
            unmerged,
            code,
            began,
        )?;
        Ok(applied)
    };
    let (rc, out) = git(
        root,
        &["-c", NO_DRIVER, "-c", NO_UNION, "cherry-pick", "-n", &sha],
    )?;
    let mut unmerged = Vec::new();
    let mut kept = if rc != 0 {
        unmerged = index_paths(root)?.0;
        if unmerged.is_empty() {
            return Ok(Applied::Refused(format!(
                "git cherry-pick -n said: {}",
                lines(&out).join(" | ")
            )));
        }
        match resolve_all(root, &unmerged, &sha, Form::NoCommit)? {
            Err(stops) => return logged(Applied::Conflict(left(&unmerged, &stops)), &unmerged, 2),
            Ok(paths) => paths,
        }
    } else {
        // a clean apply's bare open boxes given their lines back, as `resolve_all` gives them beside a conflict (468 T05)
        super::clean_boxes(root, &sha, &[])?
    };
    // a task line the base already holds is not filed again (464 T134: a repair's re-apply of an ejected change)
    kept.extend(super::taken::again(root, &sha)?);
    let end = ended(verified(root, &sha, &kept)?, kept);
    let code = i32::from(matches!(end, Applied::NotVerified { .. }));
    logged(end, &unmerged, code)
}

// Every path a stopped apply leaves unmerged, each with why: the rules resolve all of a pick's conflicts or none, so a path its rule
// would resolve is left with the rest, and said so. A stop that names no unmerged path (a rule's own error, the archive rule's
// failed git call) is said after them whole - WHY (477 T717): it was dropped, so a hand-in stuck on the archive rule's `git mv ...
// failed: fatal: conflicted` printed every path "its rule would resolve it" and never the error.
pub(super) fn left(unmerged: &[String], stops: &[String]) -> Vec<String> {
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
pub(crate) fn ended(end: Result<usize, Vec<String>>, resolved: Vec<String>) -> Applied {
    match end {
        Ok(files) => Applied::Verified { files, resolved },
        Err(fails) => Applied::NotVerified { fails, resolved },
    }
}

// `l7r-gate land --carry --no-commit [--stacked] <tree> [<commit>]`: `commit` of `from` applied onto `root` and said; its exit.
pub(super) fn cli(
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

// The words for what [`apply`] came to, and its exit: 0 applied and verified, 2 refused or stopped (a stop leaves the conflict in
// the tree), 1 the end's verification failed - the carry's exits.
pub(super) fn told(root: &Path, commit: &str, applied: &Applied, said: &mut Said) -> i32 {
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
            said.warn(&format!("carry: STOPPED - {short} is applied onto {tree} uncommitted, with a conflict this command does not resolve - nothing was resolved, every path left unmerged: {} - resolve each, `git -C {tree} add -- <path>`, and nothing to continue or commit (the no-commit form's caller commits)\n", stops.join(", ")));
            2
        }
        Applied::Refused(why) => {
            said.warn(&format!("carry: refused - nothing applied: {why}\n"));
            2
        }
        Applied::NotVerified { fails, .. } => {
            said.warn(&format!(
                "carry: NOT VERIFIED - {short} applied onto {tree} uncommitted:\n  {}\n",
                fails.join("\n  ")
            ));
            1
        }
    }
}

// A stopped no-commit apply of `sha` in `root` RESOLVED AS FAR AS ITS RULES GO (468 T51, the keep's `resolve` form): where
// [`super::resolve_all`] stops, all or none, the paths no rule resolves are set aside and the rest asked again - a review record beside
// a plan.md set aside, and the generated page beside a Makefile set aside, set aside with it (each rule reads the other) - until a
// pass resolves what is asked or nothing more can be told apart. What was resolved, each with its rule; the paths still unmerged.
pub(in super::super) fn resolve_kept(
    root: &Path,
    sha: &str,
) -> Result<(Vec<String>, Vec<String>), String> {
    // the pick's own unmerged paths, for its cleanly merged tasks.md alone; each pass asks what is STILL unmerged (lane-85's tier
    // review, f134: a pass that stopped had already written and staged the archive's index, which asked again read as an empty one)
    let every = index_paths(root)?.0;
    let mut aside: Vec<String> = Vec::new();
    let mut done = Vec::new();
    // a pass whose stops name none of what it asked (the archive's merge) ends it: nothing more can be told apart
    let mut more = true;
    while more {
        let reads_aside = |p: &String| {
            (p == super::PAGE && aside.iter().any(|a| a == "Makefile"))
                // an ident's refs.json reads its own directory (483 T32)
                || super::refs_ident(p).is_some_and(|name| {
                    let own = format!("{}/{name}/", l7r_gate_checks::checks::process_idents::DIR);
                    aside.iter().any(|a| a.starts_with(&own))
                })
                || p.strip_suffix(super::RECORD)
                    .is_some_and(|dir| aside.contains(&format!("{dir}plan.md")))
        };
        let asked: Vec<String> = index_paths(root)?
            .0
            .into_iter()
            .filter(|p| !aside.contains(p) && !reads_aside(p))
            .collect();
        if asked.is_empty() {
            break;
        }
        let (archived, said) = super::resolve_parts(root, &asked, &every, sha, Form::NoCommit)?;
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
