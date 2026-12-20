// THE DIFF HELD TO THE OPENING CHECK'S SCOPE (485 T04, plan D6 as amended 2026-12-12): `make procedure-close` reads the task's
// commits - the own commits of every hand-in ref (`l7r_lane::task_refs`) standing for `<number>-<task>`, read from where it left the integration branches (485 T29, [`own_commits`]), and (485 T21: a carry
// settles the ref away, 483 T59's 7237f27e26) every commit but a merge on a branch, a remote branch or HEAD whose subject opens
// `<number> <task>` ([`carries`]), each against its first parent - and refuses each touched file that is neither in scope by its
// path nor a comment-only change of a file the task may touch.
//
// IN SCOPE BY ITS PATH ALONE: the ident's directory, `docs/process/<IDENT>/`; the records make targets write for the
// conversion, which stand outside the builder's own edits - `make queue-add`'s `specs/<feature>/queue.txt` entry (485 T21: the
// task's own commits carry its queuing, which declares the scope), `make task-add`'s `specs/<feature>/tasks.md` line and its
// `plan.md` stub, `make procedure-close`'s `specs/<feature>/plan-review.json` row, and the rest a filing writes (485 T15): the
// roll-over's `plan/` and `tasks/` parts, the archive step's `plan-done.md`, `tasks-done.md` and `archive/` parts - and the process
// claims triage's records, `docs/process/claims-index.json` and `docs/process/claims-blocks.json` (the triage's `w.save` writes both; D6
// names the index, the blocks file beside it this task's reading), the list `l7r_records::procedure::conversion_records` holds for
// the opening check and this one alike (485 T14). The check tells a make target's write from a hand edit by
// path alone (D6: "for the first cut that is enough"); the plan-text edit hold and the tick's line checks stand behind it.
//
// ANY OTHER FILE is refused unless it cites `PROCESS: <IDENT>` at the commit or its parent (a citation taken out is the conversion's
// too), is a test file of one that does, states a rule of it in an `Asserts` line (495 T60), or is in the queue entry's declared `files=` - built from the two commits as the opening
// check builds it at the tree's base (`l7r_gate_core::ident_scope`, 490 T72), the entry naming the ident's directory alone - AND every line it adds or removes is a comment line: `//` in a `.rs` file, `#` in a shell, Makefile, Python, TOML or YAML file (a
// script with no extension known by its `#!` line, 495 T66), `<!--` in a `.md` file (D6's GUESS of what a citing comment is). A blank line counts as no code (this task's reading); a
// binary change, or a file of any other kind, is no comment-only change.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK`

// ASKED AT THE HAND-IN TOO (495 T60, [`at_hand_in`]): the same reading of the work before it is committed, so a file out of scope is
// named to the builder who can still change it. WHY: trials 7 and 8 were each refused here after 30 to 45 review agents had run, their
// commits on `develop` and beyond change, and each took a round arbiter (ask:495-T46-close-scope, ask:495-T52-close-scope).

// WHAT THE CONVERSION'S OWN CHECKS WRITE (485 T51, T87, T89; ask:t64-procedure-close's tooling fix, after 485 T47, T67 and T64 each
// cost an arbiter ask for it) is in scope by what it changes, never by a ruling:
// - [`BASELINE`], where its change is row removals alone, each row's `file` citing `PROCESS: <IDENT>` at the commit - or, that file
//   gone there, its setting standing so cited in another ([`setting_cited`], 495 T21) - `check process-idents --prune`'s drop of the
//   settings the conversion now cites (a cited setting still listed is refused);
// - another ident's `docs/process/<OTHER>/refs.json`, where its bytes at the commit are what `make process-refs IDENT=<OTHER>`
//   writes in a clean checkout of that commit (the hand-in's regeneration, 486 T10, of the citations the conversion moved), or
//   (495 T50, ask:495-T46-close-scope) are that short of other idents' `refs.json` lines alone, which a later commit's copy holds
//   ([`later`]): a list written before the file it lists stood;
// - a month file of the review ledger, where its change is whole rows added ([`unlogged`], 490 T79): the hand-in writes them (486
//   T09), another task's among them.
//
// A SESSION'S COMMIT IS ABOUT THE TASK (490 T79): one read by its subject alone, with neither a hand-in ref nor the hand-in's mark
// ([`HAND_IN_MARK`]), is the session's, and the specs and reviewer notes it changes ([`session_record`]) are its paperwork, never the
// conversion's work; every other file it changes is read as a hand-in's is (a format fix round is such a commit). WHY: conversion
// trials 1 to 3 each needed a round arbiter's waiver for a session's paperwork or a tool's ledger row (ask:490-T01-close-scope,
// ask:490-T02-close-scope, ask:490-T03-close-scope), the subject's form (490 T56) telling one case of them.

use std::path::Path;
use std::process::Command;

use l7r_gate_core::ident_scope::{self, cites};
use l7r_queue::builder_queue;
use l7r_records::ledger::{self, folder};

use super::super::HAND_IN_MARK;

// Whether `path` is paperwork a session writes about its tasks: any feature's specs (a queue entry, a request, a task line) or a
// reviewer note. Neither is a process decision's directory or code, so no conversion's work is passed unread.
fn session_record(path: &str) -> bool {
    path.starts_with("specs/")
        || path.starts_with(&format!("{}/", l7r_lane::pool_hold::reviewer::DIR))
}

// What the task may touch: its ident, its feature directory's name and its queue entry's declared `files=` with the files
// citing the ident and their tests.
pub(super) struct Scope<'a> {
    pub ident: &'a str,
    pub feature: &'a str,
    pub declared: &'a [String],
}

impl Scope<'_> {
    // Whether `path` is in scope by its path alone: the ident's directory, or a record a make target writes - the one list the
    // opening check reads too, `l7r_records::procedure::conversion_records` (485 T14), its directories' files with it (485 T15).
    fn by_path(&self, path: &str) -> bool {
        path.starts_with(&format!("docs/process/{}/", self.ident))
            || path == format!("specs/{}/{}", self.feature, l7r_base::names::QUEUE_FILE)
            || l7r_records::procedure::is_conversion_record(self.feature, path)
    }

    // Whether `path` is one the queue entry declares: the path itself or under a declared directory.
    fn declared(&self, path: &str) -> bool {
        self.declared.iter().any(|d| {
            let d = d.trim_end_matches('/');
            path == d || path.starts_with(&format!("{d}/"))
        })
    }

    // The ident `path` is the `refs.json` of, where that is another ident than the task's own (its own is in scope by path).
    fn other_refs<'p>(&self, path: &'p str) -> Option<&'p str> {
        path.strip_prefix("docs/process/")
            .and_then(|r| r.strip_suffix("/refs.json"))
            .filter(|x| !x.contains('/') && *x != self.ident)
    }
}

// The citation baseline `check process-idents` reads (its `settings.rs`'s `BASELINE`; the plan crate builds on no `checks`).
const BASELINE: &str = "docs/settings/process-citation-baseline.jsonl";

// The first line of `f`, a change of [`BASELINE`], that is no prune of a setting the conversion cites: a line added, a binary
// change, or a removed row whose `file` cites no `PROCESS: <ident>` at the commit (`text_of`); none where every line is one. A row
// whose file is gone there is read at the file its setting moved to: one of the scope's `declared` files (the files citing the
// ident among them) where the setting itself stands cited ([`setting_cited`]). WHY (495 T21, ask:t92-baseline-row-of-a-moved-file):
// 494 T40 moved the conflict-marker guard to another crate, so 490 T92's right prune of its row was refused; 197 of the baseline's
// 500 rows named a file no longer standing.
fn unpruned(
    f: &Touched,
    scope: &Scope,
    text_of: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    if f.binary {
        return Some("a binary change".to_owned());
    }
    let cited = |row: &String| {
        let row: serde_json::Value = serde_json::from_str(row).unwrap_or_default();
        row["file"].as_str().is_some_and(|file| {
            text_of(file).map_or_else(
                || {
                    let mut texts = scope.declared.iter().filter_map(|p| text_of(p));
                    texts.any(|t| setting_cited(&t, &row, scope.ident))
                },
                |t| cites(&t, scope.ident),
            )
        })
    };
    f.added
        .first()
        .or_else(|| f.removed.iter().find(|r| !r.trim().is_empty() && !cited(r)))
        .cloned()
}

// `text` with its comments' tails and its white space dropped, as two spellings of one initializer are compared.
fn squeezed(text: &str) -> String {
    text.lines()
        .map(|l| l.split_once("//").map_or(l, |(code, _)| code))
        .flat_map(str::split_whitespace)
        .collect()
}

// Whether `text` holds the setting a baseline `row` lists - its `name` (past the functions it stands in, `run.STEP`) given its
// `init` in its `kind`'s form, as `check process-idents` reads a setting (`checks::process_idents::settings`, which builds on this
// crate) - cited under `ident` on its own line or in the comment and attribute lines directly above it. A spelling this reading
// cannot match is none, so refused.
fn setting_cited(text: &str, row: &serde_json::Value, ident: &str) -> bool {
    let field = |k: &str| row[k].as_str().unwrap_or_default();
    let name = field("name").rsplit('.').next().unwrap_or_default();
    let init = squeezed(field("init"));
    let part = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let given = |rest: &str, line: &str| match field("kind") {
        "rust" => squeezed(rest)
            .split_once('=')
            .is_some_and(|(kind, v)| kind.starts_with(':') && v.starts_with(&format!("{init};"))),
        "knob" => {
            let value = line.trim_start().trim_start_matches([':', '?', '+']);
            value.strip_prefix('=').is_some_and(|v| {
                let v = v.split_once('#').map_or(v, |(v, _)| v);
                v.trim() == init
            })
        }
        "default" => line
            .trim_start_matches(':')
            .starts_with(&format!("-{init}}}")),
        _ => false,
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut at = 0;
    for (i, line) in lines.iter().enumerate() {
        let stands = line.match_indices(name).any(|(k, _)| {
            let after = k + name.len();
            !line[..k].ends_with(part)
                && !line[after..].starts_with(part)
                && given(&text[at + after..], &line[after..])
        });
        if stands {
            let above = lines[..i].iter().rev().take_while(|l| {
                let l = l.trim_start();
                l.starts_with("//") || l.starts_with('#')
            });
            if cites(line, ident) || above.into_iter().any(|l| cites(l, ident)) {
                return true;
            }
        }
        at += line.len() + 1;
    }
    false
}

// The first line of `f`, a change of a review ledger month file, that is no row a tool appends (490 T79): a binary change, a line
// removed, or a line added that is neither a whole measured row ([`ledger::problems`], the check every written row passes) nor the
// opening of a new month file ([`folder::head`]); none where every line is one.
fn unlogged(f: &Touched) -> Option<String> {
    if f.binary {
        return Some("a binary change".to_owned());
    }
    let name = f.path.rsplit('/').next().unwrap_or_default();
    let head = folder::part(name).map_or_else(String::new, |(month, n)| folder::head(&month, n));
    let row = |l: &str| {
        let table = format!("{}\n{l}\n", ledger::MEASURED_HEADING);
        ledger::measured_rows(&table).len() == 1 && ledger::problems(&table).is_empty()
    };
    f.removed
        .first()
        .or_else(|| {
            f.added
                .iter()
                .find(|l| !head.lines().any(|h| h == l.as_str()) && !row(l))
        })
        .cloned()
}

// Whether `text` opens with the `#!` line of a shell or Python, run by its path or through `env` (495 T66).
fn hash_script(text: &str) -> bool {
    let line = text.lines().next().and_then(|l| l.strip_prefix("#!"));
    let mut words = line.unwrap_or_default().split_whitespace();
    let program = words
        .find(|w| !w.starts_with('-') && !w.ends_with("/env"))
        .and_then(|w| w.rsplit('/').next())
        .unwrap_or_default();
    ["sh", "bash", "dash", "ksh", "zsh"].contains(&program) || program.starts_with("python")
}

// The comment opener of `path`'s kind of file (D6), none where it has no comment form the check reads. A name with no extension is
// known by its first line, `text` giving the file's text (495 T66). WHY: 495 T62's hand-in was refused for comment lines alone in
// `scripts/git-hooks/pre-commit`, a bash script.
pub(in super::super) fn opener(
    path: &str,
    text: &dyn Fn() -> Option<String>,
) -> Option<&'static str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    match ext {
        "rs" => Some("//"),
        "sh" | "py" | "mk" | "toml" | "yml" | "yaml" => Some("#"),
        "md" => Some("<!--"),
        _ if name == "Makefile" => Some("#"),
        _ if !name.contains('.') && text().is_some_and(|t| hash_script(&t)) => Some("#"),
        _ => None,
    }
}

// One file of a diff: its path, its added and removed lines (the `+` or `-` dropped) and whether git called it binary.
#[derive(Default)]
struct Touched {
    path: String,
    added: Vec<String>,
    removed: Vec<String>,
    binary: bool,
}

// The files of `diff` (`git diff -U0 --no-renames` text), each with its changed lines.
fn files_of(diff: &str) -> Vec<Touched> {
    let mut out: Vec<Touched> = Vec::new();
    let mut in_hunk = false;
    for l in diff.lines() {
        if let Some(rest) = l.strip_prefix("diff --git a/") {
            let path = rest.split_once(" b/").map_or(rest, |(a, _)| a);
            out.push(Touched {
                path: path.to_owned(),
                ..Touched::default()
            });
            in_hunk = false;
            continue;
        }
        let Some(f) = out.last_mut() else { continue };
        if l.starts_with("@@") {
            in_hunk = true;
        } else if l.starts_with("Binary files ") {
            f.binary = true;
        } else if in_hunk && l.starts_with('+') {
            f.added.push(l[1..].to_owned());
        } else if in_hunk && l.starts_with('-') {
            f.removed.push(l[1..].to_owned());
        }
    }
    out
}

// Each file of `diff` out of `scope`, a refusal line each; `text_of` gives a file's text at the commit, none where it is gone.
#[cfg(test)]
pub(super) fn out_of_scope(
    diff: &str,
    scope: &Scope,
    text_of: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    out_of_scope_at(diff, scope, text_of, &|_| false, false)
        .into_iter()
        .map(|(_, w)| w)
        .collect()
}

// [`out_of_scope`], each refusal with the path it refuses (485 T31: a ruling's waiver is by path); `regenerated` says whether
// another ident's `refs.json` is, at the commit, what `make process-refs` writes there ([`regenerated`]), and `session` whether the
// commit is a session's, its own paperwork ([`session_record`]) passed over (490 T79).
fn out_of_scope_at(
    diff: &str,
    scope: &Scope,
    text_of: &dyn Fn(&str) -> Option<String>,
    regenerated: &dyn Fn(&str) -> bool,
    session: bool,
) -> Vec<(String, String)> {
    let mut why = Vec::new();
    for f in files_of(diff) {
        if scope.by_path(&f.path) || (session && session_record(&f.path)) {
            continue;
        }
        if f.path == BASELINE {
            if let Some(row) = unpruned(&f, scope, text_of) {
                why.push((f.path.clone(), format!("{BASELINE} changes more than the prune's removal of rows whose file - or, that gone, whose setting where it moved - cites `PROCESS: {}` at the commit (`{row}`) - take that change out (check process-idents --prune drops a cited setting's row alone), or run it as a default task (485 T51)", scope.ident)));
            }
            continue;
        }
        if folder::is_ledger(&f.path) {
            if let Some(line) = unlogged(&f) {
                why.push((f.path.clone(), format!("{} changes more than whole rows added (`{line}`) - take that change out (the tools append the ledger's rows), or run it as a default task (490 T79)", f.path)));
            }
            continue;
        }
        if let Some(other) = scope.other_refs(&f.path) {
            if !regenerated(&f.path) {
                why.push((f.path.clone(), format!("{} is not what make process-refs IDENT={other} writes at the commit - regenerate it there (make process-refs IDENT={other}) in place of the hand edit, or take the change out (485 T89)", f.path)));
            }
            continue;
        }
        let allowed =
            scope.declared(&f.path) || text_of(&f.path).is_some_and(|t| cites(&t, scope.ident));
        if !allowed {
            why.push((f.path.clone(), format!("{} is outside docs/process/{}/, cites no `PROCESS: {}`, is no test file of one that does, states no rule of it in an `Asserts` line and is not in its queue entry's files= - take the change out, or run it as a default task (the opening check's scope, plan D4)", f.path, scope.ident, scope.ident)));
            continue;
        }
        // a `#!` line names what runs the file, so it is no comment (495 T66)
        let form = opener(&f.path, &|| text_of(&f.path));
        let comment = form.filter(|_| !f.binary).is_some_and(|o| {
            f.added.iter().chain(&f.removed).all(|l| {
                let t = l.trim();
                t.is_empty() || (t.starts_with(o) && !t.starts_with("#!"))
            })
        });
        if !comment {
            why.push((f.path.clone(), format!("{} changes more than comment lines (`//` in .rs, `#` in a shell, Makefile, Python, TOML or YAML file, `<!--` in .md) - outside docs/process/{}/ a conversion changes its citing comments alone; take the code change out, or run it as a default task", f.path, scope.ident)));
        }
    }
    why
}

// `git -C root <args>`'s output, none where it did not run or failed.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let o = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

// Whether commit `subject` carries task `task` of feature `number`: it opens `<number> <task>` and no digit or letter follows
// (`483 T59: ...`, `483 T59 (fix round 1): ...`; never `483 T590`), and it is no session's commit ABOUT the task (490 T56): its
// possessive (`490 T01's pre-brief format runs ...`, 72a9aae008, whose review-ledger rows refused T01's close-out) or its filing
// (`490 T01 filed from ...`; a `file-staged: ...` subject opens with no task). Any other form is read, so an odd one is refused,
// never passed unread; a hand-in is read from its ref whatever its subject says ([`own_commits`]).
pub(super) fn carries(subject: &str, number: &str, task: &str) -> bool {
    subject
        .strip_prefix(&format!("{number} {task}"))
        .is_some_and(|rest| {
            let word = rest.split_whitespace().next().unwrap_or_default();
            let about = rest.starts_with(['\'', '\u{2019}'])
                || word.trim_end_matches([':', ';']) == "filed";
            !about && !rest.starts_with(|c: char| c.is_ascii_alphanumeric())
        })
}

// The branches a task's work leaves from and lands on: a hand-in ref's own commits are those none of them holds (485 T29).
const INTEGRATION: [&str; 3] = [
    "refs/heads/staging",
    "refs/heads/develop",
    "refs/remotes/origin/main",
];

// The task's own commits on the hand-in ref at `commit` (485 T29, ask:t24-procedure-close's tooling fix (a)): every commit but a
// merge reachable from it and from none of `tips`, the [`INTEGRATION`] branches the repository has - the diff from where it left
// them, never its tip against its first parent, which for a task branch standing at its handout's base (485 T24's, a `take main`
// merge) is another lane's merged work. With no tip, the commit itself alone (`--no-walk`), a merge none; the refusal where git
// fails.
fn own_commits(root: &Path, commit: &str, tips: &[&str]) -> Result<Vec<String>, String> {
    let mut args = vec!["rev-list", "--no-merges", commit];
    if tips.is_empty() {
        args.insert(2, "--no-walk");
    } else {
        args.push("--not");
        args.extend(tips);
    }
    let out = git(root, &args).ok_or_else(|| format!("the task's diff could not be read: the commits of hand-in {commit} were not read (git rev-list failed in {})", root.display()))?;
    Ok(out.lines().map(str::to_owned).collect())
}

// The commits carrying `<number> <task>` under `root`: its hand-in refs' own ([`own_commits`]) and every commit but a merge on
// any ref whose subject [`carries`] it, each once; the refusal where a read fails (462 T650's rule: never read as none).
pub(in super::super) fn commits_of(
    root: &Path,
    number: &str,
    task: &str,
) -> Result<Vec<String>, String> {
    let read = read_commits(root, number, task)?;
    Ok(read.into_iter().map(|(c, _)| c).collect())
}

// [`commits_of`], each with whether it is a session's (490 T79): read by its subject, no hand-in ref standing for it and no
// [`HAND_IN_MARK`] among its message's trailers.
fn read_commits(root: &Path, number: &str, task: &str) -> Result<Vec<(String, bool)>, String> {
    let name = format!("{number}-{task}");
    // both reads are `git for-each-ref` in `root`, so one fails where the other does: their refusals share one give-back
    let (tips, refs) = git(
        root,
        &[
            &["for-each-ref", "--format=%(refname)"][..],
            &INTEGRATION[..],
        ]
        .concat(),
    )
    .ok_or_else(|| {
        format!(
            "the integration branches were not read (git for-each-ref failed in {})",
            root.display()
        )
    })
    .and_then(|tips| l7r_lane::task_refs::read(root).map(|refs| (tips, refs)))
    .map_err(|e| format!("the task's diff could not be read: {e}"))?;
    let tips: Vec<&str> = tips.lines().collect();
    let mut commits: Vec<(String, bool)> = Vec::new();
    for r in refs.into_iter().filter(|r| r.name == name) {
        for c in own_commits(root, &r.commit, &tips)? {
            if !commits.iter().any(|(k, _)| *k == c) {
                commits.push((c, false));
            }
        }
    }
    let log = git(root, &["log", "--all", "--no-merges", "-E", &format!("--grep=^{number} {task}([^0-9A-Za-z]|$)"), "--format=%H%x09%(trailers:key=Ledger-rows,separator=%x2C)%x09%s"])
        .ok_or_else(|| format!("the task's diff could not be read: the commits carrying {name} were not read (git log --all failed in {})", root.display()))?;
    for l in log.lines() {
        let mut parts = l.splitn(3, '\t');
        let mut part = || parts.next().unwrap_or_default();
        let (c, mark, subject) = (part(), part(), part());
        if carries(subject, number, task) && !commits.iter().any(|(k, _)| k == c) {
            commits.push((c.to_owned(), !mark.contains(HAND_IN_MARK)));
        }
    }
    Ok(commits)
}

// The paths `task`'s queue entries in feature directory `dir` declare (`files=`).
fn listed(dir: &Path, task: &str) -> Vec<String> {
    let queue = std::fs::read_to_string(dir.join(l7r_base::names::QUEUE_FILE)).unwrap_or_default();
    builder_queue::parse(&queue)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.tasks.iter().any(|t| t == task))
        .flat_map(|e| e.files)
        .collect()
}

// One change of a conversion's, read for its scope: the two revisions it lies between, its ident, its feature directory's name and
// the paths its queue entries declare ([`listed`]).
struct Work<'a> {
    revs: (&'a str, &'a str),
    ident: &'a str,
    feature: &'a str,
    listed: &'a [String],
}

impl Work<'_> {
    // Each file out of scope with its refusal ([`out_of_scope_at`]), the citing files and their tests read at both revisions; none
    // where git gives no diff. `commit` is the commit another ident's `refs.json` is regenerated at ([`regenerated`]); with none, at a
    // hand-in, each stands.
    fn refused(
        &self,
        root: &Path,
        commit: Option<&str>,
        session: bool,
    ) -> Option<Vec<(String, String)>> {
        let (was, now) = self.revs;
        let args = ["diff", "-U0", "--no-color", "--no-renames", was, now];
        let diff = git(root, &args)?;
        let mut declared = self.listed.to_vec();
        for rev in [now, was] {
            declared.extend(ident_scope::files(root, rev, self.ident));
        }
        let scope = Scope {
            ident: self.ident,
            feature: self.feature,
            declared: &declared,
        };
        let same = commit.map(|c| regenerated(root, c, &diff, &scope).unwrap_or_default());
        Some(out_of_scope_at(
            &diff,
            &scope,
            &|p| git(root, &["show", &format!("{now}:{p}")]),
            &|p| same.as_ref().is_none_or(|s| s.iter().any(|x| x == p)),
            session,
        ))
    }
}

// THE SCOPE AT THE HAND-IN (495 T60): the files out of `task`'s scope, each its refusal, where its work changes `base` into `work` (the
// tree the hand-in is about to commit) under `root`, `dir` its feature directory; those `waived` names left out, as the close-out's
// `RULED=` leaves them. Another ident's `refs.json` is not regenerated again: the hand-in writes each one the work touches into its commit
// (`land`'s `hand_in/generated.rs`), and the close-out still compares it.
pub(super) fn at_hand_in(
    root: &Path,
    dir: &Path,
    (base, work): (&str, &str),
    (task, ident): (&str, &str),
    waived: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let work = Work {
        revs: (base, work),
        ident,
        feature: &dir.file_name().unwrap_or_default().to_string_lossy(),
        listed: &listed(dir, task),
    };
    work.refused(root, None, false).map_or_else(
        || {
            vec![format!(
                "the work's diff could not be read (git diff {base})"
            )]
        },
        |out| {
            let left = out.into_iter().filter(|(path, _)| !waived(path));
            left.map(|(_, w)| w).collect()
        },
    )
}

// The refusals of the diffs of the commits carrying the task under `root` ([`commits_of`]), `dir` its feature directory, nothing
// waived (the close-out itself asks [`waived_refusals`]).
#[cfg(test)]
pub(super) fn refusals(root: &Path, dir: &Path, task: &str, ident: &str) -> Vec<String> {
    waived_refusals(root, dir, task, ident, &|_| false).0
}

// [`refusals`], a file `waived` names (485 T31: a round arbiter's accept, `RULED=`) left out: (the refusals, the paths waived,
// sorted, each once).
pub(super) fn waived_refusals(
    root: &Path,
    dir: &Path,
    task: &str,
    ident: &str,
    waived: &dyn Fn(&str) -> bool,
) -> (Vec<String>, Vec<String>) {
    let feature = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let number = feature.split('-').next().unwrap_or_default();
    let name = format!("{number}-{task}");
    let commits = match read_commits(root, number, task) {
        Ok(c) => c,
        Err(e) => return (vec![e], Vec::new()),
    };
    if commits.is_empty() {
        return (vec![format!("no commit carries {name} (a hand-in ref refs/l7r/done/{name} or task/ branch, or a commit whose subject opens `{number} {task}`) - the close-out reads the task's diff, so run it after make builder-done")], Vec::new());
    }
    let declared = listed(dir, task);
    let mut why = Vec::new();
    let mut gone: Vec<String> = Vec::new();
    for (c, session) in commits {
        let was = format!("{c}^");
        let work = Work {
            revs: (&was, &c),
            ident,
            feature: &feature,
            listed: &declared,
        };
        let Some(out) = work.refused(root, Some(&c), session) else {
            why.push(format!(
                "the diff of commit {c}, carrying {name}, could not be read (git diff {c}^ {c})"
            ));
            continue;
        };
        for (path, w) in out {
            if waived(&path) {
                gone.push(path);
            } else {
                why.push(w);
            }
        }
    }
    why.sort();
    why.dedup();
    gone.sort();
    gone.dedup();
    (why, gone)
}

// THE OTHER IDENTS' `refs.json` AS REGENERATED (485 T89): of each other ident's `refs.json` `diff` (commit `commit`'s) touches,
// those whose bytes at the commit are what `make process-refs IDENT=<OTHER>` writes - the tree's own `scripts/gates/l7r-gate.sh
// check process-idents --refs <OTHER> <checkout>` run in a clean detached checkout of the commit under the common git directory,
// removed after. None where nothing is touched (no checkout made), or the checkout cannot be made; a run that fails admits nothing.
// WHY a checkout: the regeneration reads the whole tree at the commit, and the plan crate builds on no `checks` (which builds on it).
fn regenerated(root: &Path, commit: &str, diff: &str, scope: &Scope) -> Option<Vec<String>> {
    let touched: Vec<(String, String, Vec<String>)> = files_of(diff)
        .into_iter()
        .filter_map(|f| {
            scope
                .other_refs(&f.path)
                .map(|x| (x.to_owned(), f.path.clone(), f.removed.clone()))
        })
        .collect();
    if touched.is_empty() {
        return None;
    }
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    let aside = Path::new(common.trim()).join(format!("l7r-close-refs-{}", std::process::id()));
    let place = aside.to_string_lossy().into_owned();
    git(root, &["worktree", "add", "-q", "--detach", &place, commit])?;
    let script = root.join("scripts/gates/l7r-gate.sh");
    let same = touched
        .into_iter()
        .filter(|(x, path, removed)| {
            let ran = Command::new(&script)
                .args(["check", "process-idents", "--refs", x])
                .arg(&aside)
                .output()
                .is_ok_and(|o| o.status.success());
            let same = ran
                && git(root, &["show", &format!("{commit}:{path}")]).is_some_and(|stood| {
                    std::fs::read_to_string(aside.join(path)).is_ok_and(|now| {
                        now == stood || later(root, commit, path, removed, &stood, &now)
                    })
                });
            // each ident is asked of the commit as it stands: what this one's run wrote, other idents' lists too, put back
            let _ = git(&aside, &["checkout", "-q", "--", "."]);
            same
        })
        .map(|(_, path, _)| path)
        .collect();
    let _ = git(root, &["worktree", "remove", "--force", &place]);
    // and what a command built in it, under its name in the build cache (494 T70, as the land crate's `scratch_tree.rs`)
    let built = l7r_base::tool::gate_binary_in(&aside.join("scripts/gates/l7r-gate.sh"), None);
    if let Some(target) = built.as_deref().and_then(|b| b.ancestors().nth(2)) {
        let _ = std::fs::remove_dir_all(target);
    }
    Some(same)
}

// The text of `refs`, a `refs.json`, as its writer lays it out (`checks`' `process_idents/refs.rs`'s `text`).
fn laid_out(refs: &serde_json::Value) -> String {
    serde_json::to_string_pretty(refs).unwrap_or_default() + "\n"
}

// The files `refs` lists as naming its ident.
fn named_by(refs: &serde_json::Value) -> Vec<&str> {
    let files = refs["named_by"].as_array().into_iter().flatten();
    files.filter_map(serde_json::Value::as_str).collect()
}

// Whether `stood`, the `refs.json` at `path` in `commit`, is `now`, what the regeneration writes there, short of `named_by` lines
// alone, each another ident's `refs.json` and none a line `commit` took out (`removed`), and a commit made on it since holds them
// all (495 T50). WHY: 495 T46's hand-in wrote two lists before the new `refs.json` they were to name; `make file-staged` added each
// line ten minutes later, and the close-out, reading the task's commit, refused them until an arbiter ruled. Any other difference
// is a hand edit's.
fn later(
    root: &Path,
    commit: &str,
    path: &str,
    removed: &[String],
    stood: &str,
    now: &str,
) -> bool {
    let read = |t: &str| serde_json::from_str::<serde_json::Value>(t).unwrap_or_default();
    let (was, mut whole) = (read(stood), read(now));
    let had = named_by(&was);
    let short: Vec<String> = named_by(&whole)
        .into_iter()
        .filter(|f| !had.contains(f))
        .map(str::to_owned)
        .collect();
    let by_order = |f: &String| {
        let line = format!("\"{f}\"");
        f.starts_with("docs/process/")
            && f.ends_with("/refs.json")
            && !removed
                .iter()
                .any(|r| r.trim().trim_end_matches(',') == line)
    };
    if short.is_empty() || !short.iter().all(by_order) {
        return false;
    }
    if let Some(files) = whole["named_by"].as_array_mut() {
        files.retain(|f| !short.iter().any(|s| f == s.as_str()));
    }
    if laid_out(&whole) != stood {
        return false;
    }
    let since = [
        "rev-list",
        "--all",
        "--ancestry-path",
        &format!("^{commit}"),
        "--",
        path,
    ];
    git(root, &since).unwrap_or_default().lines().any(|c| {
        let copy = read(&git(root, &["show", &format!("{c}:{path}")]).unwrap_or_default());
        let holds = named_by(&copy);
        short.iter().all(|s| holds.contains(&s.as_str()))
    })
}

#[cfg(test)]
mod tests;
