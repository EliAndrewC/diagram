// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.carried_by_command
// `karo-gate land --carry <tree> [<commit>]` (`make carry FROM=<tree> [COMMIT=<sha>]`): a builder worktree's commit reaches the current
// tree by one command that carries it and verifies it. A `git cherry-pick` run by hand can be left unfinished on a conflict and landed
// over ([`super::unfinished`]), and side-by-side tasks conflict in the same few files, each time settled the same way.
//
// The commit carried is the tree's HEAD, or the one named. It is cherry-picked, never merged, since the worktree's branch is not the
// clone's; and it is picked uncommitted first, then committed with its own message and authorship, so that a task line the base already
// holds is dropped before the commit ([`taken`]). With no tree and a commit named (`make carry COMMIT=<sha>`) the commit is looked for
// where the carry runs: a linked worktree's commit is among the clone's own objects, and one `make builder-done` kept under
// `refs/karo/done/` stays there after its tree is handed out again.
//
// A conflict is resolved here only where the result is the one a person would write. `make carry` asks fewer of these rules than the
// hand-in, the filing and the taking of main do: only those a decision settles, listed in [`decided`]. In a feature's spec files:
//
// - `specs/open/features/*/tasks.md`, where every conflicting hunk is one both sides only added to (nothing of the base between them) and every
//   added line is a list line, its continuation or blank: ours, then what of theirs ours lacks. Two tasks' lines added after the same
//   line are the conflict side-by-side carries meet most. Theirs is kept by block, a list line with its continuation lines, and never
//   line by line: two filed boxes each have the same research line under them, and the second one's would be dropped. An open box left
//   bare is given back the lines a side holds under it ([`boxes`]). A hunk both sides changed is settled by the tick's rule
//   ([`settled`]): a task's block that one side removed or ticked wins over the other's edit of its open box; two different edits of
//   one task, or a change to anything but a task's block, stop.
// - `specs/open/features/*/plan.md`, by section from its three whole sides ([`sections`]), each section keyed by its whole heading line.
// - `specs/open/features/*/request.md`, where every conflicting hunk is one both sides only added to and each side's addition opens with a
//   `## ` heading, a dated section of the GM's words: ours, a blank line, then the sections of theirs that ours lacks. One heading over
//   different words on the two sides stops.
// - a page session's `specs/open/features/*/briefs/*-checks.md` that both sides added, one side's text opening with the other's whole: the longer
//   ([`crossed`]).
//
// And in other files:
//
// - `docs/generated/make-targets.html`, generated from the Makefile, is never merged: once every other conflict is resolved it is
//   regenerated (`make docs`' own code, `karo_gate_cohort::make_docs::write`) and staged. Where that fails, the carry stops with the
//   other files resolved and staged and says what to run.
// - a hunk with base lines, both sides having changed the passage, stops in prose as in code, but for a Makefile's list of names ([`added`]).
// - a hunk with no base lines, both sides having added whole lines at one place ([`added`]): two Makefile target blocks or two
//   Markdown bullets, both kept, the clone's first. Where one side's added lines hold the other's whole, the fuller side is taken,
//   also in a file no other rule names. Findings on an audit page and rows of a table that lists code are kept both. Comment lines that each only name a process rule are kept from both sides, each once.
// - a `.jsonl`, by record ([`records`]): each side's appended records kept, what either pruned dropped.
// - a file `.gitattributes` gives git's `union` merge ([`ledger`]): the pick runs with that driver failing too, so the file stops where
//   both sides changed it. A month file of the review ledger (`.tooling/logs/review-ledger/`) is merged by its rows, a row the clone
//   gained since the base never added again; any other, and the ledger where that rule does not apply, by git's own union.
// - a part of the process reviewer's notes, by item ([`notes`]).
// - a decision's history, its file and its rolled-over parts, by entry ([`history`]).
// - a task's own file, where a note folded in met its filled plan section ([`noted`]).
// - a task's own file, the lists `waits-on:` and `touches:` of its header, by entry ([`id_lists`]).
// - `docs/process/<IDENT>/ident.json` ([`ident_json`]): its lists by whole entry, each as a set, the rest as text. The
//   ident's `refs.json` is regenerated after it, conflicted or not.
// - the process claims' index and the decision blocks beside it, `docs/process/claims-index.json` and `claims-blocks.json`
//   ([`claims_rows`]): the index key by key, the blocks then those its rows cite. A row both sides changed stops only where one day's
//   checks gave it two verdicts.
// - every other file a tool writes as records under keys, by key ([`keyed`]): the research claims' index and its page snapshots, the guard
//   messages' verdicts, the task map, the glossary and its variants, `rust/Cargo.lock`, the builders' steps and the settings commands write. Git's driver for
//   these files fails in a pick, so a file both sides changed stops unmerged and is merged here.
//
// During a merge of two merge bases, a file's rule is asked of each real base first, and of git's virtual one only where those do not agree
// and it holds no conflict of its own ([`crossed`]).
//
// Any other conflict stops: nothing is resolved (but a feature's archive, whose own rule runs first), the files and the next command are
// printed, the pick is left standing, and `make land` refuses until it is finished. The carry ends by verifying: nothing in progress,
// nothing unmerged, nothing staged, and each non-spec file of the carried commit in HEAD ([`missing`]). Its last line says so, and names
// each file it resolved with the rule that did.
//
// A commit whose changes HEAD already holds - carried before under another sha, or its lines equal to ours once both sides are kept -
// makes an empty pick: it is skipped, verified the same way, and said to change nothing. At that verified end, empty or not, the ref
// `make builder-done` kept the commit under is deleted, where the carry ran in the coordinator's tree ([`spent`]).
//
// Exit: 0 carried and verified (or already in HEAD's history), 2 refused or stopped (the stop leaves the pick in progress), 1 the
// end's verification failed.
//
// `--no-commit` is the form a hand-in applies a commit by, [`apply`]: the same rules, the commit laid onto HEAD and left uncommitted,
// with its own verified end.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use karo_gate_core::{blobs, Reply};
use karo_records::features::marks;

use super::unfinished::{git, git_dir, index_paths, lines, refusals};

mod added;
pub mod apply;
mod boxes;
mod claims_rows;
mod crossed;
pub mod decided;
mod deleted;
pub mod foresee;
mod generated;
pub use generated::anew;
mod history;
mod id_lists;
pub mod keyed;
pub mod ledger;
mod once;
pub mod overlap;
mod paths;
pub use paths::tasks_md;
pub use paths::{feature_dir, plan_file, spec_file};
mod noted;
mod notes;
pub use notes::{holds_itself as notes_hold_themselves, is_part as is_notes_part};
pub mod pick;
pub mod pull_plan;
pub mod pull_stubs;
pub mod pull_tasks;
mod records;
pub mod relaid;
mod resolve;
pub mod sections;
mod settled;
mod taken;
pub use taken::pick_copy;
pub use taken::{held_at, stale_stubs};
mod words;

pub(super) use added::hunks;
pub use decided::Rules;
pub(super) use resolve::new_layout;
use resolve::resolve_parts;
pub use resolve::{clean_boxes, resolve_all};

mod both_sides;
mod standing;
use both_sides::{blocks, both, head, keep_both, listed, merge_file, Kind, CHANGED};
use standing::{change_held, holds_change, skipped_empty, spent, standing, text_at};

const USAGE: &str =
    "usage: karo-gate land --carry [--no-commit [--stacked]] <tree> [<commit>]   (make carry FROM=<builder's worktree> [COMMIT=<sha>]; COMMIT=<sha> alone for a commit this clone's objects hold, as make builder-done keeps one; --no-commit applies it onto HEAD uncommitted; --stacked lays it over the staged paths an earlier no-commit apply left)";
// The arguments that continue a stopped pick with no editor opened.
const CONTINUE: &str = "-c core.editor=true cherry-pick --continue";

// The stops no rule of the carry can lift. This one: a file no rule names that is no text, or that one of the three stages lacks.
// The next three: a file with a rule that a stage lacks, said by which stages stand ([`lacking`]). Every other stop is a rule's, and may pass on another pair of sides.
pub const NO_RULE: &str = "a file the carry has no rule for";
// See [`NO_RULE`].
pub const ONE_SIDE: &str = "added or deleted by one side";
// See [`NO_RULE`].
pub const BOTH_ADDED: &str = "added by both sides, with no base to merge from";
// See [`NO_RULE`]. Git leaves the base alone at a path that each side moved to another name.
pub const BOTH_GONE: &str = "moved or deleted by both sides";
// The stop of a file that no other rule takes, where its conflict is not one side's added lines holding the other's
// ([`added::held_only`]). It is a rule's stop, which another pair of sides may pass.
pub const NOT_HELD: &str =
    "a file whose one rule - one side's added lines holding the other's - does not hold";

// The carry's two forms: the pick committed (`make carry`), or applied and left uncommitted ([`apply`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Commit,
    NoCommit,
}

impl Form {
    // What finishes a pick whose other conflicts are resolved and staged, once its generated page is regenerated by hand.
    fn then(self) -> String {
        match self {
            Self::Commit => format!("`git {CONTINUE}`"),
            Self::NoCommit => "nothing to continue (the no-commit form commits nothing)".to_owned(),
        }
    }
}

// What the carry printed, and its exit.
pub struct Said {
    out: String,
    err: String,
}

impl Said {
    // Text on stdout, as written.
    fn say(&mut self, text: &str) {
        self.out.push_str(text);
    }

    // Text on stderr, as written.
    fn warn(&mut self, text: &str) {
        self.err.push_str(text);
    }

    fn reply(self, code: i32) -> Reply {
        Reply {
            stdout: self.out,
            stderr: self.err,
            code,
        }
    }
}

mod union;
pub use union::tasks_union;

// The name of a plan's rule, as the carry's last line gives it.
const BY_SECTION: &str = "by section";

// The page `make docs` generates from the Makefile: regenerated after a conflict, never merged.
pub(super) const PAGE: &str = "docs/generated/make-targets.html";

// The ident whose generated `docs/process/<IDENT>/refs.json` `path` is, where it is one. After a conflict it is regenerated from the
// merged tree and never merged: `main` and `staging` each commit their own, so taking main conflicts in it.
pub(super) fn refs_ident(path: &str) -> Option<&str> {
    ident_file(path, "refs.json")
}
// The ident whose `docs/process/<IDENT>/ident.json` `path` is, where it is one: its lists of untested tests and of triggers are merged
// by whole entry, the rest as text, and its `refs.json`, which lists the paths it names, regenerated after.
pub(super) fn ident_json(path: &str) -> Option<&str> {
    ident_file(path, "ident.json")
}
// The ident whose file `name` `path` is, `docs/process/<IDENT>/<name>`, where it is one.
fn ident_file<'a>(path: &'a str, name: &str) -> Option<&'a str> {
    use karo_gate_process_checks::checks::process_idents::DIR;
    path.strip_prefix(DIR)?
        .strip_prefix('/')?
        .strip_suffix(name)?
        .strip_suffix('/')
        .filter(|ident| !ident.contains('/'))
}
// The refs a hand-in keeps the full sha `sha` under in `root`, done refs and task branches, one entry for each name a ref stands for
// ([`karo_lane::task_refs::read`]).
pub(super) fn kept_at(
    root: &Path,
    sha: &str,
) -> Result<Vec<karo_lane::task_refs::TaskRef>, String> {
    Ok(karo_lane::task_refs::read(root)?
        .into_iter()
        .filter(|r| r.commit == sha)
        .collect())
}

// What the rules of a pick's unmerged paths read of its index, read once for them all.
struct Unmerged {
    // Each path's base, ours and theirs, for a path all three stages stand of.
    sides: HashMap<String, Vec<String>>,
    // Why every other path stops, by the stages it lacks ([`lacking`]).
    lacks: HashMap<String, &'static str>,
    // The paths of git's union merge.
    union: HashSet<String>,
}

// Why a path stops that lacks a stage, by which of its base, ours and theirs stand.
fn lacking(stand: [bool; 3]) -> &'static str {
    match stand {
        [false, true, true] => BOTH_ADDED,
        [true, false, false] => BOTH_GONE,
        _ => ONE_SIDE,
    }
}

impl Unmerged {
    fn read(root: &Path, paths: &[&String]) -> Result<Self, String> {
        let stages = |p: &&String| [1, 2, 3].map(|n| format!(":{n}:{p}"));
        let names: Vec<String> = paths.iter().flat_map(stages).collect();
        let texts = karo_gate_plan::plan::blobs(root, &names);
        let sides = paths.iter().zip(texts.chunks_exact(3));
        let lacks = sides
            .clone()
            .filter(|(_, of)| of.iter().any(Option::is_none))
            .map(|(p, of)| ((*p).clone(), lacking([0, 1, 2].map(|n| of[n].is_some()))));
        Ok(Self {
            lacks: lacks.collect(),
            sides: sides
                .filter_map(|(p, of)| {
                    Some(((*p).clone(), of.iter().cloned().collect::<Option<_>>()?))
                })
                .collect(),
            union: ledger::unions(root, paths)?,
        })
    }
}

// One unmerged path resolved by its file's rule: its merged text and the rule's name, or why it is left to a hand. `sha` is the
// commit picked.
fn resolved(
    root: &Path,
    scratch: &Path,
    (path, read): (&str, &Unmerged),
    sha: &str,
) -> Result<(String, &'static str), String> {
    let named = spec_file(path, "request.md")
        || tasks_md(path)
        || plan_file(path)
        || keyed::is_keyed(path)
        || ident_json(path).is_some();
    let prose = words::kind(path);
    let records = Path::new(path)
        .extension()
        .is_some_and(|ext| ext == "jsonl");
    // a file of git's union merge, which the pick's failing driver stopped: never left to a hand where all three stages stand
    let union = read.union.contains(path);
    // a file no rule names is still taken where one side's added lines hold the other's ([`added::held_only`]); one that a side lacks, or
    // that is no text, stops for good
    let none = !named && !records && prose.is_none() && !union;
    // a page session's checks brief both sides added, the session having appended to the stub
    if let Some(done) = crossed::checks_brief(root, path)? {
        return Ok(done);
    }
    // a part of a decision's history both sides rolled over
    if read.lacks.get(path) == Some(&BOTH_ADDED) {
        if let Some(done) = history::part(root, path, sha)? {
            return Ok(done);
        }
    }
    let sides = match read.sides.get(path) {
        Some(sides) if !(none && sides.iter().any(|t| t.contains('\0'))) => sides.clone(),
        _ => {
            let lacks = read.lacks.get(path).filter(|_| !none);
            return Err((*lacks.unwrap_or(&NO_RULE)).to_owned());
        }
    };
    // two hand-ins' first ticks each add the pointer line to tasks.md: laid on all three sides, they differ in their boxes alone
    let sides = if tasks_md(path) {
        union::pointed_sides(sides)
    } else {
        sides
    };
    let rule = |sides: Vec<String>| ruled(root, scratch, path, (sha, union), &sides);
    // in a merge of two merge bases stage 1 is git's virtual base, so the rule is asked of each real base
    match crossed::by_real_bases(root, path, &sides, &rule)? {
        crossed::Bases::Agreed(text, name) => Ok((text, name)),
        crossed::Bases::Differ if crossed::conflicted(&sides[0]) => {
            Err(crossed::VIRTUAL.to_owned())
        }
        crossed::Bases::One | crossed::Bases::Differ => rule(sides),
    }
}

// One unmerged path's three sides - base, ours, theirs - merged by its file's rule, written under `scratch` and merged there.
fn ruled(
    root: &Path,
    scratch: &Path,
    path: &str,
    (sha, union): (&str, bool),
    sides: &[String],
) -> Result<(String, &'static str), String> {
    let prose = words::kind(path);
    let records = Path::new(path)
        .extension()
        .is_some_and(|ext| ext == "jsonl");
    let mut files = Vec::new();
    for (stage, text) in ["1", "2", "3"].iter().zip(sides) {
        let file = scratch.join(stage);
        std::fs::write(&file, text).map_err(super::io)?;
        files.push(file.to_string_lossy().into_owned());
    }
    if union {
        let by_row = Some(path)
            .filter(|p| karo_records::ledger::folder::is_ledger(p))
            .and_then(|_| ledger::merged(&sides[0], &sides[1], &sides[2]).ok());
        return Ok(match by_row {
            Some(text) => (text, ledger::BY_ROW),
            None => (ledger::union(root, &files)?, ledger::UNION),
        });
    }
    if plan_file(path) {
        return Ok((
            sections::archived::by_section(
                root,
                path,
                "HEAD",
                sha,
                [&sides[0], &sides[1], &sides[2]],
            )?,
            BY_SECTION,
        ));
    }
    if spec_file(path, "request.md") {
        let merged = merge_file(root, &files)?;
        return Ok((
            keep_both(&merged, Kind::Request)?,
            "both sides' dated sections",
        ));
    }
    if tasks_md(path) {
        let kept = keep_both(&merge_file(root, &files)?, Kind::Tasks)?;
        return Ok((
            boxes::restored(&kept, [&sides[1], &sides[2]]),
            "both sides' list lines",
        ));
    }
    if records {
        let text = records::merged(&sides[0], &sides[1], &sides[2])?;
        return Ok((text, "both sides' records"));
    }
    if notes::is_part(path) {
        return Ok((
            notes::merged(&sides[0], &sides[1], &sides[2])?,
            notes::BY_ITEM,
        ));
    }
    if let Some(text) = keyed::merged(path, [&sides[0], &sides[1], &sides[2]]) {
        return Ok((text?, keyed::BY_KEY));
    }
    if ident_json(path).is_some() {
        let rest = |texts: &[String; 3]| {
            for (file, text) in files.iter().zip(texts) {
                std::fs::write(file, text).map_err(super::io)?;
            }
            added::held_only(&merge_file(root, &files)?).map(|(text, _)| text)
        };
        let sides = [&*sides[0], &*sides[1], &*sides[2]];
        let text =
            karo_gate_process_checks::checks::process_idents::merge_ident_json(sides, &rest)?;
        return Ok((text, "its lists by entry"));
    }
    // PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped
    // an ident's history: two tasks' entries are both kept, beside what either rolled over
    if history::dir(path).is_some() {
        let sides = [&*sides[0], &*sides[1], &*sides[2]];
        return Ok((history::merged(root, path, sha, sides)?, history::BY_ENTRY));
    }
    if noted::is_task(path) {
        if let Some(laid) = id_lists::laid(sides) {
            for (file, text) in files.iter().zip(&laid) {
                std::fs::write(file, text).map_err(super::io)?;
            }
            let text = merge_file(root, &files)?;
            if !crossed::conflicted(&text) {
                return Ok((text, id_lists::LISTS));
            }
        }
        if let Some(text) = noted::merged(&merge_file(root, &files)?) {
            return Ok((text, noted::NOTES));
        }
    }
    if let Some(kind) = prose {
        return added::merged(&merge_file(root, &files)?, kind);
    }
    added::held_only(&merge_file(root, &files)?)
}

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.carry_verified
// The carried commit's files outside `specs/`: how many there are, and those the tree does not hold. A file is held where it has changed
// since `before`, stands at the commit's content, or holds the commit's change among others ([`change_held`]); and also where:
//
// - a rule resolved it, whatever its text: the rule's result can be the clone's own (a page regenerated to what the clone had, records
//   the clone already held), which the pick's commit then does not touch;
// - the base deleted it where the commit changed it, or moved it and changed its paths alone, and the resolution kept it deleted
//   ([`deleted::kept`]);
// - it is an ident's generated `refs.json` that the pick did not lose ([`generated::kept`]);
// - it is a decision's history, and each entry the commit wrote stands in one of its files ([`history::kept`]).
//
// The tree asked is HEAD, or in the no-commit form, where HEAD never moves, the working tree: there `before` is HEAD, and a file the
// commit deletes is held where the working tree lacks it too. That form is given the commit as [`relaid::onto`] laid it, which is not asked again.
pub fn missing(
    root: &Path,
    sha: &str,
    before: &str,
    kept: &[String],
    form: Form,
) -> Result<(usize, Vec<String>), String> {
    // a commit cut before the features moved is asked as it was picked
    let sha = &*match form {
        Form::Commit => relaid::onto(root, sha, before)?,
        Form::NoCommit => sha.to_owned(),
    };
    let names = lines(
        &git(
            root,
            &["diff-tree", "--no-commit-id", "--name-only", "-r", sha],
        )?
        .1,
    );
    let to: &[&str] = match form {
        Form::Commit => &["HEAD"],
        Form::NoCommit => &[],
    };
    let own: Vec<String> = names
        .into_iter()
        .filter(|n| !n.starts_with("specs/"))
        .collect();
    // asked of the commit's own files alone, by their literal paths: the no-commit form's `diff` stats only the files it is given, where
    // a `diff` of the whole tree takes a tenth of a second or more
    let moved: HashSet<String> = if own.is_empty() {
        HashSet::new()
    } else {
        let ask = [
            &[
                "--literal-pathspecs",
                "diff",
                "--name-only",
                "--no-renames",
                before,
            ],
            to,
            &["--"],
        ]
        .concat();
        let paths: Vec<&str> = own.iter().map(String::as_str).collect();
        lines(&git(root, &[ask, paths].concat())?.1)
            .into_iter()
            .collect()
    };
    let ruled = |path: &str| kept.iter().any(|k| k.starts_with(&format!("{path} (")));
    // the files neither settles, whose blobs are asked together: a git for each took 43 s of one hand-in (S1605)
    let left: Vec<&str> = own
        .iter()
        .map(String::as_str)
        .filter(|p| !moved.contains(*p) && !ruled(p))
        .collect();
    let held = match form {
        Form::Commit => blobs::at(root, "HEAD", &left)?,
        Form::NoCommit => blobs::here(root, &left)?,
    };
    let theirs = blobs::at(root, sha, &left)?;
    let mut lacks = Vec::new();
    for ((path, held), theirs) in left.into_iter().zip(held).zip(theirs) {
        let stands = held == theirs
            || change_held(root, sha, path, form)?
            || (held.is_none() && deleted::kept(root, before, sha, path)?)
            || history::kept(root, sha, path, form)?
            || generated::kept(root, before, sha, path, &standing(root, path, form)?)?;
        if !stands {
            lacks.push(path.to_owned());
        }
    }
    Ok((own.len(), lacks))
}

// `commit` of `from` as a sha `root`'s objects hold - fetched from `from` where they do not - or None with the refusal said.
fn located(
    root: &Path,
    from: &Path,
    commit: &str,
    said: &mut Said,
) -> Result<Option<String>, String> {
    let (rc, out) = git(
        from,
        &[
            "rev-parse",
            "-q",
            "--verify",
            &format!("{commit}^{{commit}}"),
        ],
    )?;
    if rc != 0 {
        said.warn(&format!(
            "carry: refused - nothing carried: {} holds no commit {commit}\n{USAGE}\n",
            from.display()
        ));
        return Ok(None);
    }
    let sha = out.trim().to_owned();
    let short: String = sha.chars().take(10).collect();
    let known = |root: &Path| git(root, &["cat-file", "-e", &format!("{sha}^{{commit}}")]);
    // a linked worktree shares the clone's objects; another clone's commit is fetched from it
    if known(root)?.0 != 0 {
        git(root, &["fetch", "-q", &from.to_string_lossy(), "HEAD"])?;
        if known(root)?.0 != 0 {
            said.warn(&format!("carry: refused - nothing carried: {short} is not HEAD of {} nor in its history, so it cannot be fetched from there\n", from.display()));
            return Ok(None);
        }
    }
    Ok(Some(sha))
}

// The carry, after its arguments: what it printed and its exit code. It asks the rules a decision settles alone ([`decided`]).
pub fn carry(root: &Path, from: &Path, commit: &str, said: &mut Said) -> Result<i32, String> {
    carried_by(root, (from, commit), Rules::Decided, said)
}

// [`carry`] of a tree's commit, its conflicts given to `rules`.
fn carried_by(
    root: &Path,
    (from, commit): (&Path, &str),
    rules: Rules,
    said: &mut Said,
) -> Result<i32, String> {
    let tree = root.display();
    let stops = refusals(root)?;
    if !stops.is_empty() {
        said.warn(&format!(
            "carry: refused - nothing carried; {tree} holds unfinished work:\n  {}\n",
            stops.join("\n  ")
        ));
        return Ok(2);
    }
    let Some(sha) = located(root, from, commit, said)? else {
        return Ok(2);
    };
    let short: String = sha.chars().take(10).collect();
    if git(root, &["merge-base", "--is-ancestor", &sha, "HEAD"])?.0 == 0 {
        let spent = spent(root, &sha)?;
        said.say(&format!(
            "carry: {short} is already in {tree}'s history - nothing to carry{spent}\n"
        ));
        return Ok(0);
    }
    let before = git(root, &["rev-parse", "HEAD"])?.1.trim().to_owned();
    let (began, owner) = (std::time::SystemTime::now(), overlap::owner(root, &sha)?);
    // each carry-over's line on the event log, its conflicted files by class ([`overlap`])
    let logged = |code: i32, conflicted: &[String]| -> Result<i32, String> {
        overlap::carried(
            root,
            (Form::Commit, owner.as_ref()),
            (&sha, &before),
            conflicted,
            code,
            began,
        )?;
        Ok(code)
    };
    // PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped
    // a pick that stopped, said with what stopped it and what the tree still holds unfinished
    let stopped = |said: &mut Said, what: &str| -> Result<i32, String> {
        said.warn(&format!(
            "carry: STOPPED - {short} is NOT carried into {tree}: {what}\n  {}\n",
            refusals(root)?.join("\n  ")
        ));
        Ok(2)
    };
    match pick::pick(root, &sha, pick::Lines::Dropped, rules)? {
        pick::Picked::Done { kept, conflicted } => {
            logged(end(root, &sha, &before, &kept, said)?, &conflicted)
        }
        // a pick that refused to start (a local edit in its way) is no carry-over, and is never logged
        pick::Picked::Stopped {
            why: pick::Stop::Refused(why),
            ..
        } => stopped(said, &format!("git cherry-pick said: {why}")),
        pick::Picked::Stopped {
            why: pick::Stop::Unresolved(stops),
            conflicted,
        } => {
            // the archive's rule runs first, and may have staged what it resolved before another path stopped
            let still = index_paths(root)?.0;
            let staged: Vec<&str> = conflicted
                .iter()
                .filter(|p| !still.contains(p))
                .map(String::as_str)
                .collect();
            let done = if staged.is_empty() {
                "nothing was resolved".to_owned()
            } else {
                format!("its rule already resolved and staged {}", staged.join(", "))
            };
            let what = format!(
                "a conflict this command does not resolve, in {} - {done}",
                stops.join(", ")
            );
            let code = stopped(said, &what)?;
            logged(code, &conflicted)
        }
        pick::Picked::Stopped {
            why: pick::Stop::Continue(why),
            conflicted,
        } => {
            let code = stopped(said, &format!("its continue failed: {why}"))?;
            logged(code, &conflicted)
        }
    }
}

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.carry_verified
// The way on from an end that does not verify, as the card gives it. Nothing was taken back, so the reader mends what stands. The check
// counts a file's own lines, and hand-ins have met it refusing a right resolution, so the first thing said is when nothing is missing.
fn way_on(root: &Path, short: &str, form: Form) -> String {
    let (held, finish, again) = match form {
        Form::Commit => ("HEAD", "commit it", "carry"),
        Form::NoCommit => (
            "the tree",
            "`git add` it, committing nothing",
            "carry-stacked",
        ),
    };
    let tree = root.display();
    format!("finish first what a line above calls unfinished. For a file not held, read its change (`git -C {tree} show {short} -- <file>`): where {held} has it in another file or another form, nothing is owed; otherwise write it in and {finish}, then `make {again} COMMIT={short}`, which verifies it")
}

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.carry_verified
// The carry's end, verified and never assumed: nothing in progress, unmerged or staged, and the carried commit's non-spec files in HEAD.
fn end(
    root: &Path,
    sha: &str,
    before: &str,
    kept: &[String],
    said: &mut Said,
) -> Result<i32, String> {
    let tree = root.display();
    let short: String = sha.chars().take(10).collect();
    let mut every = refusals(root)?;
    let (count, lacks) = missing(root, sha, before, kept, Form::Commit)?;
    if !lacks.is_empty() {
        every.push(format!(
            "HEAD does not hold the carried commit's {}",
            lacks.join(", ")
        ));
    }
    if !every.is_empty() {
        said.warn(&format!(
            "carry: NOT VERIFIED - {short} into {tree}:\n  {}\n{}\n",
            every.join("\n  "),
            way_on(root, &short, Form::Commit)
        ));
        return Ok(1);
    }
    let head: String = git(root, &["rev-parse", "HEAD"])?
        .1
        .trim()
        .chars()
        .take(10)
        .collect();
    let both = if kept.is_empty() {
        String::new()
    } else {
        format!("; resolved {}", kept.join(", "))
    };
    // HEAD where the carry found it: the pick came out empty and was skipped
    let how = if before.starts_with(&head) {
        format!("changes nothing in {tree}, whose HEAD {head} already holds its changes - nothing to carry")
    } else {
        format!("carried into {tree} as {head}")
    };
    let spent = spent(root, sha)?;
    said.say(&format!("carry: {short} {how} - verified: nothing in progress, nothing unmerged, nothing staged, its {count} non-spec file(s) in HEAD{both}{spent}\n"));
    Ok(0)
}

// `karo-gate land --carry [--no-commit [--stacked]] <tree> [<commit>]`, run in `root`.
pub fn cli(args: &[String], root: &Path) -> Reply {
    let mut said = Said {
        out: String::new(),
        err: String::new(),
    };
    // the no-commit form: applied onto HEAD and left uncommitted, with its own verified end
    let no_commit = args.first().is_some_and(|a| a == "--no-commit");
    let args = &args[usize::from(no_commit)..];
    // several changes stacked onto one tree: the paths the earlier applies staged are the stack, not unfinished work
    let stacked = no_commit && args.first().is_some_and(|a| a == "--stacked");
    let args = &args[usize::from(stacked)..];
    // with no tree named, the commit is one that this clone's own objects hold, as `make builder-done` keeps one
    let first = args.first().map_or("", String::as_str);
    let named = args.get(1).filter(|c| !c.is_empty());
    if args.len() > 2 || (first.is_empty() && named.is_none()) {
        said.err = format!("{USAGE}\n");
        return said.reply(2);
    }
    let from = if first.is_empty() {
        root
    } else {
        Path::new(first)
    };
    let commit = named.map_or("HEAD", String::as_str);
    let run = if no_commit {
        apply::cli(root, from, commit, stacked, &mut said)
    } else {
        carry(root, from, commit, &mut said)
    };
    match run {
        Ok(code) => said.reply(code),
        Err(why) => {
            said.warn(&format!("carry: {why}\n"));
            said.reply(2)
        }
    }
}

#[cfg(test)]
mod tests;
