// The task's diff held to the scope its opening check declared. `make procedure-close` reads the task's commits and refuses each
// touched file that is neither in scope by its path nor a comment-only change of a file the task may touch. The task's commits are
// those of every hand-in ref (`l7r_lane::task_refs`) standing for `<number>-<task>`, from where it left the integration branches
// ([`own_commits`]), and, because a carry settles the ref away, every commit but a merge, on any ref, whose subject opens `<number>
// <task>` ([`carries`]) - under each id the task had before a move too (`moved::ids`). Each is read against its first parent, and
// held to the records of the home it was made under ([`home_of`]): a moved task's older commits wrote the records of its feature then.
//
// In scope by path alone are the ident's directory, `docs/process/<IDENT>/`, and what make targets write for the conversion: its
// queue entry, and the records `l7r_records::procedure` lists for the opening check and this one alike - its task lines and plan
// stubs, its close-out row, the arbiter's rulings, the archives' parts and the process claims triage's records. The check tells a
// make target's write from a hand edit by the path alone; the hold on edits of a plan's text and the tick's checks of a task line
// stand behind it.
//
// Any other file is refused unless it is the same file once its comments are taken out ([`commented`]), read as a light tree's hand-in
// and `make builder-checks` read it (`comment_form::only`), so that no change is a comment to one and code to the other; and the file is one the task may touch: it cites `PROCESS: <IDENT>` at the commit or its parent (taking a citation
// out is the conversion's work too), is a test file of one that does, states a rule of it in an `Asserts` line, or is declared in
// the queue entry's `files=`. `l7r_gate_comments::ident_scope` finds those files, as it does for the opening check. A binary change, or
// a change of a file whose kind has no comment form, is never comment-only.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK`

// The hand-in asks the same reading of the work before it is committed ([`at_hand_in`]), so a file out of scope is named to the
// builder who can still change it. At the close-out the commits have landed, the review agents have run, and only a round arbiter's
// ruling can let the file pass.

// What the conversion's own checks write is in scope by what it changes, so no ruling is needed for it:
// - [`BASELINE`], where its change only removes rows, and each row's `file` cites `PROCESS: <IDENT>` at the commit or, that file
//   gone, its setting stands so cited in another ([`setting_cited`]). `check process-idents --prune` drops the settings the
//   conversion now cites, since a cited setting still listed there is refused.
// - Another ident's `docs/process/<OTHER>/refs.json`, where its bytes at the commit are what `make process-refs IDENT=<OTHER>`
//   writes in a clean checkout of that commit: the hand-in regenerates the lists of the citations the conversion moved. A list
//   short only of other idents' `refs.json` lines passes too, where a later commit's copy holds them ([`later`]): it was written
//   before the file it lists stood.
// - A month file of the review ledger, where its change is whole rows added ([`unlogged`]): the hand-in writes them, another task's
//   among them. A row taken out passes where the same commit adds it to another month file: two parts merged over the md-size bar are
//   brought back under it by moving rows.
// - [`PAGE`], where the same change touches the Makefile: the hand-in writes the page again beside any change of the Makefile (the
//   `land_hand_in` crate's `hand_in/page.rs`). What it changes may be more than the conversion's own line, since a page stale on the
//   base is mended there too. The Makefile's own change is read as any other file's, and the push refuses a page that is not what
//   `make docs` writes.
//
// A commit read by its subject alone, with neither a hand-in ref nor the hand-in's mark ([`HAND_IN_MARK`]), is a session's commit
// about the task. The specs and reviewer notes it changes ([`session_record`]) are the session's paperwork and are passed over;
// every other file it changes is read as a hand-in's is, since a session also commits fixes of the conversion's work.

use std::path::Path;
use std::process::Command;

use l7r_gate_comments::comment_form::only::same_code;
use l7r_gate_comments::ident_scope::{self, asserts, cites};
use l7r_gate_comments::test_files;
use l7r_lane::queue_line;
use l7r_lane_facts::ref_names;
use l7r_records::features::{lookup, moved};
use l7r_records::ledger::{self, folder};

use l7r_gate_plan::plan::HAND_IN_MARK;

// Whether `path` is paperwork a session writes about its tasks: any feature's specs (a queue entry, a request, a task line) or a
// reviewer note. Neither is a process decision's directory or code, so no conversion's work is passed unread.
fn session_record(path: &str) -> bool {
    path.starts_with("specs/")
        || path.starts_with(&format!("{}/", l7r_lane::pool_hold::reviewer::DIR))
}

// What the task may touch: its ident, its feature directory's name, and in `declared` the paths its queue entry's `files=` names
// with the files citing the ident and their tests.
pub(super) struct Scope<'a> {
    pub ident: &'a str,
    pub feature: &'a str,
    pub declared: &'a [String],
}

impl Scope<'_> {
    // Whether `path` is in scope by its path alone: the ident's directory, the feature's queue file, or a record a make target
    // writes (`l7r_records::procedure::is_conversion_record`, the list the opening check reads too).
    fn by_path(&self, path: &str) -> bool {
        path.starts_with(&format!("docs/process/{}/", self.ident))
            || l7r_records::procedure::file_in(self.feature, path)
                == Some(l7r_text::names::QUEUE_FILE)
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

// The citation baseline `check process-idents` reads. Its name is repeated here because the plan crate cannot build on the checks,
// which build on it.
const BASELINE: &str = "docs/settings/process-citation-baseline.jsonl";

// The page generated from the Makefile, repeated here for the same reason: `make_docs`, which writes it, is in a crate this one does
// not build on.
const PAGE: &str = "docs/generated/make-targets.html";

// The first line of `f`, a change of [`BASELINE`], that does not belong to the prune of a setting the conversion cites; none where
// every line does. What does not belong is a line added, a binary change, or a removed row whose `file` cites no `PROCESS: <ident>`
// at the commit (`text_of`). A row whose file is gone there is looked for where its setting moved to: in one of the scope's
// `declared` files, the setting itself cited ([`setting_cited`]). Code moves between crates more often than the baseline's rows are
// rewritten, so many rows name a file that no longer stands.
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

// Whether `text` holds the setting a baseline `row` lists, cited under `ident` on its own line or in the comment and attribute
// lines directly above it. The setting is its `name` (without the functions it stands in, `run.STEP`) given its `init` in the form
// of its `kind`, as `check process-idents` reads a setting; that reader is in a crate that builds on this one, so its forms are
// repeated here. A spelling this reading cannot match counts as not found, and so is refused.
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

// The first line of `f`, a change of a review ledger month file, that is no row a tool appends; none where every line is one. What
// is no such row is a binary change, a line removed that is not a row in `moved` (the lines the commit adds to the ledger's other month
// files), or a line added that is neither a whole measured row ([`ledger::problems`],
// the check every written row passes) nor part of the opening of a new month file ([`folder::head`]).
fn unlogged(f: &Touched, moved: &[String]) -> Option<String> {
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
        .iter()
        .find(|l| !(row(l) && moved.contains(l)))
        .or_else(|| {
            f.added
                .iter()
                .find(|l| !head.lines().any(|h| h == l.as_str()) && !row(l))
        })
        .cloned()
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

// Whether the change of `f` from `was` to `now` is comments alone: a `.md`'s changed lines each blank or opening `<!--`, any other file
// the same once its comments are taken out.
fn commented(f: &Touched, was: &str, now: &str) -> bool {
    if f.binary {
        return false;
    }
    if Path::new(&f.path).extension().is_some_and(|e| e == "md") {
        let mut lines = f.added.iter().chain(&f.removed).map(|l| l.trim());
        return lines.all(|t| t.is_empty() || t.starts_with("<!--"));
    }
    same_code(&f.path, was, now)
}

// Each file of `diff` out of `scope`, a refusal line each; `text_of` gives a file's text at the commit, none where it is gone. Its text
// before and after are that text with the diff's removed and added lines put after it.
#[cfg(test)]
pub(super) fn out_of_scope(
    diff: &str,
    scope: &Scope,
    text_of: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    let files = files_of(diff);
    let sides = |path: &str| {
        let f = files.iter().find(|f| f.path == path);
        let with = |lines: &[String]| {
            format!(
                "{}{}\n",
                text_of(path).unwrap_or_default(),
                lines.join("\n")
            )
        };
        f.map_or_else(Default::default, |f| (with(&f.removed), with(&f.added)))
    };
    out_of_scope_at(diff, scope, (text_of, &sides), &|_| false, false)
        .into_iter()
        .map(|(_, w)| w)
        .collect()
}

// [`out_of_scope`], each refusal with the path it refuses, since a ruling's waiver is by path. `regenerated` says whether another
// ident's `refs.json` is, at the commit, what `make process-refs` writes there ([`regenerated`]); `session` whether the commit is a
// session's, its own paperwork ([`session_record`]) passed over; `sides` gives a file's text before and after, "" where it is gone.
fn out_of_scope_at(
    diff: &str,
    scope: &Scope,
    (text_of, sides): (
        &dyn Fn(&str) -> Option<String>,
        &dyn Fn(&str) -> (String, String),
    ),
    regenerated: &dyn Fn(&str) -> bool,
    session: bool,
) -> Vec<(String, String)> {
    let mut why = Vec::new();
    let files = files_of(diff);
    let makefile = files.iter().any(|f| l7r_text::makefile::holds(&f.path));
    for f in &files {
        if scope.by_path(&f.path)
            || (session && session_record(&f.path))
            || (makefile && f.path == PAGE)
        {
            continue;
        }
        if l7r_text::settings_dir::named(&f.path) == BASELINE {
            if let Some(row) = unpruned(f, scope, text_of) {
                why.push((f.path.clone(), format!("{BASELINE} changes more than the prune's removal of rows whose file - or, that gone, whose setting where it moved - cites `PROCESS: {}` at the commit (`{row}`) - take that change out (check process-idents --prune drops a cited setting's row alone), or run it as a default task (485 T51)", scope.ident)));
            }
            continue;
        }
        if folder::is_ledger(&f.path) {
            let others = files
                .iter()
                .filter(|o| folder::is_ledger(&o.path) && o.path != f.path);
            let moved: Vec<String> = others.flat_map(|o| o.added.iter().cloned()).collect();
            if let Some(line) = unlogged(f, &moved) {
                why.push((f.path.clone(), format!("{} changes more than whole rows added, or moved whole to another month file (`{line}`) - take that change out (the tools append the ledger's rows), or run it as a default task (490 T79)", f.path)));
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
        let (was, now) = sides(&f.path);
        if !commented(f, &was, &now) {
            why.push((f.path.clone(), format!("{} changes more than comments (`//` in .rs, `#` in a shell, Makefile, Python, TOML or YAML file, `<!--` in .md) - outside docs/process/{}/ a conversion changes its citing comments alone; take the code change out, or run it as a default task", f.path, scope.ident)));
        }
    }
    why
}

// `git -C root <args>`'s output, none where it did not run or failed.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let o = l7r_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args)).ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

// Whether commit `subject` carries task `task` of feature `number`: it opens `<number> <task>`, no digit or letter following (`483
// T59: ...` or `483 T59 (fix round 1): ...`, never `483 T590`), and it is no session's commit about the task, told by the task's
// possessive (`490 T01's format runs ...`) or its filing (`490 T01 filed from ...`). Any other form is read, so an odd one may be
// refused but is never passed unread. A standalone task's opens with its id alone (`S1010: ...`), or with its home's key before it, as
// the close-out's own commits do. A hand-in is read from its ref whatever its subject says ([`own_commits`]).
pub(super) fn carries(subject: &str, number: &str, task: &str) -> bool {
    let alone = subject
        .strip_prefix(task)
        .filter(|_| number == l7r_text::names::STANDALONE);
    subject
        .strip_prefix(&format!("{number} {task}"))
        .or(alone)
        .is_some_and(|rest| {
            let word = rest.split_whitespace().next().unwrap_or_default();
            let about = rest.starts_with(['\'', '\u{2019}'])
                || word.trim_end_matches([':', ';']) == "filed";
            !about && !rest.starts_with(|c: char| c.is_ascii_alphanumeric())
        })
}

// The branches a task's work leaves from and lands on: a hand-in ref's own commits are those none of them holds.
const INTEGRATION: [&str; 3] = [
    "refs/heads/staging",
    "refs/heads/develop",
    "refs/remotes/origin/main",
];

// The task's own commits on the hand-in ref at `commit`: every commit but a merge that is reachable from it and from none of
// `tips`, the [`INTEGRATION`] branches the repository has. Reading the tip against its first parent instead would be wrong for a
// task branch that stands at a merge of the main line, whose diff is other tasks' work. With no tip, the commit itself alone
// (`--no-walk`), and nothing where it is a merge; the refusal where git fails.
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

// The commits carrying `<number> <task>` under `root`: its hand-in refs' own ([`own_commits`]) and every commit but a merge on any
// ref whose subject [`carries`] it, each once. A read that fails is a refusal, never an empty list.
pub(in super::super) fn commits_of(
    root: &Path,
    number: &str,
    task: &str,
) -> Result<Vec<String>, String> {
    let read = read_commits(root, number, task)?;
    Ok(read.into_iter().map(|c| c.sha).collect())
}

// One commit carrying a task: its sha; whether it is a session's, read by its subject, no hand-in ref standing for it and no
// [`HAND_IN_MARK`] among its message's trailers; and the feature (a number, or [`l7r_text::names::STANDALONE`]) it names the task under.
#[derive(Debug, PartialEq, Eq)]
struct Carrying {
    sha: String,
    session: bool,
    under: String,
}

// [`commits_of`], each as [`Carrying`]. The feature is that of the id its subject opens with, since a branch may hold commits made
// before a move and after it; where the subject carries none, that of the hand-in ref's name.
fn read_commits(root: &Path, number: &str, task: &str) -> Result<Vec<Carrying>, String> {
    let moves = moved::read(root).unwrap_or_default();
    let ids = moved::ids(&moves, number, task);
    // by the ref's name as it was written, not as `task_refs` resolves it: the resolved one loses the home the work was made under
    let named = |refname: &str| {
        let names = ref_names::names(refname);
        ids.iter()
            .find(|(n, t)| names.contains(&format!("{n}-{t}")))
    };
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
    let mut commits: Vec<Carrying> = Vec::new();
    for r in refs {
        let Some((under, _)) = named(&r.refname) else {
            continue;
        };
        for sha in own_commits(root, &r.commit, &tips)? {
            if !commits.iter().any(|k| k.sha == sha) {
                commits.push(Carrying {
                    sha,
                    session: false,
                    under: under.clone(),
                });
            }
        }
    }
    let subjects: Vec<String> = ids
        .iter()
        .map(|(n, t)| {
            let optional = if n == l7r_text::names::STANDALONE {
                "?"
            } else {
                ""
            };
            format!("--grep=^({n} ){optional}{t}([^0-9A-Za-z]|$)")
        })
        .collect();
    let mut args = vec![
        "log",
        "--all",
        "--no-merges",
        "-E",
        "--format=%H%x09%(trailers:key=Ledger-rows,separator=%x2C)%x09%s",
    ];
    args.extend(subjects.iter().map(String::as_str));
    let log = git(root, &args)
        .ok_or_else(|| format!("the task's diff could not be read: the commits carrying {number}-{task} were not read (git log --all failed in {})", root.display()))?;
    for l in log.lines() {
        let mut parts = l.splitn(3, '\t');
        let mut part = || parts.next().unwrap_or_default();
        let (c, mark, subject) = (part(), part(), part());
        let Some((under, _)) = ids.iter().find(|(n, t)| carries(subject, n, t)) else {
            continue;
        };
        if let Some(read) = commits.iter_mut().find(|k| k.sha == c) {
            read.under.clone_from(under);
        } else {
            commits.push(Carrying {
                sha: c.to_owned(),
                session: !mark.contains(HAND_IN_MARK),
                under: under.clone(),
            });
        }
    }
    Ok(commits)
}

// The directory name of the home a commit was made under, `under` the feature it names its task by: `feature`, the task's present
// home, where that is its number; else the directory `under` has in the tree `root`, open or closed. Where the tree holds none, the
// present home's, so its records are refused and never passed unread.
fn home_of(root: &Path, under: &str, (number, feature): (&str, &str)) -> String {
    let stood = (under != number)
        .then(|| lookup::feature(lookup::At::Tree(root), under).ok())
        .flatten();
    stood
        .and_then(|f| f.path.rsplit('/').next().map(str::to_owned))
        .unwrap_or_else(|| feature.to_owned())
}

// The paths `task`'s queue entries in feature directory `dir` declare (`files=`).
fn listed(dir: &Path, task: &str) -> Vec<String> {
    let queue = std::fs::read_to_string(dir.join(l7r_text::names::QUEUE_FILE)).unwrap_or_default();
    queue_line::parse(&queue)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.tasks.iter().any(|t| t == task))
        .flat_map(|e| e.files)
        .collect()
}

// The directory name of each successor that the spec of the feature directory named `feature` names, in the tree `root`: where the
// feature is at its task cap, a conversion's hand-in files its close-out task and its findings there.
fn successors(root: &Path, feature: &str) -> Vec<String> {
    let number = feature.split('-').next().unwrap_or_default();
    let homes = l7r_records::procedure::close_out::homes(root, number);
    let names = homes.iter().skip(1).filter_map(|(_, d)| d.file_name());
    names.map(|n| n.to_string_lossy().into_owned()).collect()
}

// Whether `path` is a record of one of the successors `next`, taken by the same list as the feature's own (`make task-add` writes a
// section of `plan.md` with each task).
fn of_successor(next: &[String], path: &str) -> bool {
    next.iter()
        .any(|f| l7r_records::procedure::is_conversion_record(f, path))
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
    // The files of `diff` that cite the ident or state a rule of it at either revision, where every file of it is told in or out of scope
    // by its path, the queue's `files=` or its own lines, or is read by another rule ([`out_of_scope_at`]). None where some file is told
    // only by the citing files of the whole tree: a file that may be a test of one of them, a binary one, and the baseline, since its
    // prune may ask where a setting moved to. Any other file with no such line is no citing file's, so it stands out of scope.
    fn told(&self, root: &Path, diff: &str, next: &[String]) -> Option<Vec<String>> {
        let scope = Scope {
            ident: self.ident,
            feature: self.feature,
            declared: self.listed,
        };
        let mut stating = Vec::new();
        for f in files_of(diff) {
            let p = f.path.as_str();
            if scope.by_path(p)
                || folder::is_ledger(p)
                || scope.other_refs(p).is_some()
                || of_successor(next, p)
            {
                continue;
            }
            if p == BASELINE {
                return None;
            }
            if scope.declared(p) {
                continue;
            }
            let at = |rev: &str| git(root, &["show", &format!("{rev}:{p}")]).unwrap_or_default();
            let now = at(self.revs.1);
            if cites(&now, self.ident) {
                continue;
            }
            let was = at(self.revs.0);
            let says = |t: &str| asserts(t, self.ident) || cites(t, self.ident);
            let named = says(&was) || says(&now);
            if f.binary || (!named && test_files::may_be(p)) {
                return None;
            }
            if named {
                stating.push(f.path);
            }
        }
        Some(stating)
    }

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
        let next = successors(root, self.feature);
        let mut declared = self.listed.to_vec();
        // a hand-in whose every file is told by its path or its own lines reads neither revision whole, each read a grep of every file
        let told = commit
            .is_none()
            .then(|| self.told(root, &diff, &next))
            .flatten();
        declared.extend(told.unwrap_or_else(|| {
            let files = |rev| ident_scope::files(root, rev, self.ident);
            [now, was].into_iter().flat_map(files).collect()
        }));
        let scope = Scope {
            ident: self.ident,
            feature: self.feature,
            declared: &declared,
        };
        let same = commit.map(|c| regenerated(root, c, &diff, &scope).unwrap_or_default());
        let at = |rev: &str, p: &str| git(root, &["show", &format!("{rev}:{p}")]);
        let sides = |p: &str| {
            let side = |rev| at(rev, p).unwrap_or_default();
            (side(was), side(now))
        };
        let mut out = out_of_scope_at(
            &diff,
            &scope,
            (&|p| at(now, p), &sides),
            &|p| same.as_ref().is_none_or(|s| s.iter().any(|x| x == p)),
            session,
        );
        out.retain(|(path, _)| !of_successor(&next, path));
        Some(out)
    }
}

// The files out of `task`'s scope, each its refusal, where its work changes `base` into `work` (the tree the hand-in is about to
// commit) under `root`, `dir` its feature directory; those `waived` names left out, as the close-out's `RULED=` leaves them out.
// Another ident's `refs.json` is not checked here: the hand-in writes each one the work touches into its commit (the `land_hand_in`
// crate's `hand_in/generated.rs`), and the close-out still compares it.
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

// [`refusals`], the files `waived` names (a round arbiter's accept, `RULED=`) left out: (the refusals, the paths waived, sorted,
// each once).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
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
    for Carrying {
        sha: c,
        session,
        under,
    } in commits
    {
        let was = format!("{c}^");
        let home = home_of(root, &under, (number, &feature));
        let work = Work {
            revs: (&was, &c),
            ident,
            feature: &home,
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

// The other idents' `refs.json` files that `diff` (commit `commit`'s) touches and whose bytes at the commit are what `make
// process-refs IDENT=<OTHER>` writes. The check runs the tree's own `scripts/gates/l7r-gate.sh check process-idents --refs <OTHER>
// <checkout>` in a clean detached checkout of the commit, made under the git common directory and removed after, because the
// regeneration reads the whole tree at the commit and the plan crate cannot build on the checks, which build on it. None where
// nothing is touched (no checkout is made) or the checkout cannot be made; a run that fails admits nothing.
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
            let mut run = Command::new(&script);
            run.args(["check", "process-idents", "--refs", x])
                .arg(&aside);
            let ran = l7r_os::spawn::output(&mut run).is_ok_and(|o| o.status.success());
            let same = ran
                && git(root, &["show", &format!("{commit}:{path}")]).is_some_and(|stood| {
                    std::fs::read_to_string(aside.join(path)).is_ok_and(|now| {
                        now == stood || later(root, commit, path, removed, &stood, &now)
                    })
                });
            // each ident is asked of the commit as it stands, so whatever this one's run wrote, other idents' lists too, is put
            // back
            let _ = git(&aside, &["checkout", "-q", "--", "."]);
            same
        })
        .map(|(_, path, _)| path)
        .collect();
    let _ = git(root, &["worktree", "remove", "--force", &place]);
    // a command run in the checkout may have built into the build cache, in a directory named for the checkout: that is removed too
    let built = l7r_os::tool::gate_binary_in(&aside.join("scripts/gates/l7r-gate.sh"), None);
    if let Some(target) = built.as_deref().and_then(|b| b.ancestors().nth(2)) {
        let _ = std::fs::remove_dir_all(target);
    }
    Some(same)
}

// The text of `refs`, a `refs.json`, as its writer lays it out (`text` in the `process_checks` crate's `process_idents/refs.rs`).
fn laid_out(refs: &serde_json::Value) -> String {
    serde_json::to_string_pretty(refs).unwrap_or_default() + "\n"
}

// The files `refs` lists as naming its ident.
fn named_by(refs: &serde_json::Value) -> Vec<&str> {
    let files = refs["named_by"].as_array().into_iter().flatten();
    files.filter_map(serde_json::Value::as_str).collect()
}

// Whether `stood`, the `refs.json` at `path` in `commit`, differs from `now`, what the regeneration writes there, by missing
// `named_by` lines alone, each naming another ident's `refs.json` and none of them a line `commit` took out (`removed`), and a
// commit made on it since holds them all. A hand-in that adds a new `refs.json` can write the lists that are to name it before it
// stands, and the missing lines come with a later commit. Any other difference is a hand edit's.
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
