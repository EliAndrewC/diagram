// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.carried_by_command
// `l7r-gate land --carry <tree> [<commit>]` (`make carry FROM=<tree> [COMMIT=<sha>]`): a builder worktree's commit reaches the current
// tree by one command that carries it and verifies it. A `git cherry-pick` run by hand can be left unfinished on a conflict and landed
// over ([`super::unfinished`]), and side-by-side tasks conflict in the same few files, each time settled the same way.
//
// The commit carried is the tree's HEAD, or the one named. It is cherry-picked, never merged, since the worktree's branch is not the
// clone's; and it is picked uncommitted first, then committed with its own message and authorship, so that a task line the base already
// holds is dropped before the commit ([`taken`]). With no tree and a commit named (`make carry COMMIT=<sha>`) the commit is looked for
// where the carry runs: a linked worktree's commit is among the clone's own objects, and one `make builder-done` kept under
// `refs/l7r/done/` stays there after its tree is handed out again.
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
// - `specs/open/features/*/plan-review.json` and the one beside the standalone tasks, three-way by the record's own merge, always in process:
//   the pick runs with the record's git driver failing, so that the merge can be given the merged plan.md and keep the
//   verdict on the text there. It is also told which entries are the carried commit's own, and a verdict recorded in the tree while the
//   file stood unmerged wins over both sides' ([`reviewed`]).
// - a page session's `specs/open/features/*/briefs/*-checks.md` that both sides added, one side's text opening with the other's whole: the longer
//   ([`crossed`]).
//
// And in other files:
//
// - `docs/generated/make-targets.html`, generated from the Makefile, is never merged: once every other conflict is resolved it is
//   regenerated (`make docs`' own code, `l7r_gate_cohort::make_docs::write`) and staged. Where that fails, the carry stops with the
//   other files resolved and staged and says what to run.
// - a hunk of prose with base lines - a `.md` line, a Makefile comment or ` ## ` help line, a `.rs` comment line - by words against
//   the merge base ([`words`]): both sides' changes made where they do not overlap, stopped where they do.
// - a hunk with no base lines, both sides having added whole lines at one place ([`added`]): two Makefile target blocks or two
//   Markdown bullets, both kept, the clone's first. Where one side's added lines hold the other's whole, the fuller side is taken,
//   also in a file no other rule names. Comment lines that each only name a process rule are kept from both sides, each once.
// - a `.jsonl`, by record ([`records`]): each side's appended records kept, what either pruned dropped.
// - a file `.gitattributes` gives git's `union` merge ([`ledger`]): the pick runs with that driver failing too, so the file stops where
//   both sides changed it. A month file of the review ledger (`docs/records/review-ledger/`) is merged by its rows, a row the clone
//   gained since the base never added again; any other, and the ledger where that rule does not apply, by git's own union.
// - a part of the process reviewer's notes, by item ([`notes`]).
// - `docs/process/<IDENT>/ident.json` ([`ident_json`]): its `untested_by_design` list by whole entry, as a set, the rest as text. The
//   ident's `refs.json` is regenerated after it, conflicted or not.
// - the process claims' index and the decision blocks beside it, `docs/process/claims-index.json` and `claims-blocks.json`
//   ([`claims_rows`]): the index key by key, the blocks then those its rows cite. A row both sides changed stops only where one day's
//   checks gave it two verdicts.
// - every other file a tool writes as records under keys, by key ([`keyed`]): the research claims' index and its page snapshots, the guard
//   messages' verdicts, a feature's `queue.txt`, the task map, the glossary and its variants, and `rust/Cargo.lock`. Git's driver for
//   these files fails in a pick, as the review record's does.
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

use l7r_gate_core::Reply;
use l7r_records::features::archive::plan_parts;
use l7r_records::features::{lookup, marks, task_file, task_view};

use super::unfinished::{git, git_dir, lines, refusals};

mod added;
pub mod apply;
mod boxes;
mod claims_rows;
mod crossed;
pub mod decided;
mod deleted;
pub mod foresee;
mod generated;
pub mod keyed;
pub mod ledger;
pub mod once;
pub mod overlap;
mod paths;
pub use paths::tasks_md;
pub use paths::{feature_dir, plan_file, record_file, spec_file};
mod notes;
pub use notes::{holds_itself as notes_hold_themselves, is_part as is_notes_part};
pub mod pick;
pub mod pull_plan;
pub mod pull_stubs;
pub mod pull_tasks;
mod records;
pub mod relaid;
mod resolve;
mod reviewed;
pub mod rolled;
pub mod sections;
mod settled;
mod taken;
pub use taken::pick_copy;
pub use taken::{held_at, stale_stubs};
mod words;

pub use decided::Rules;
use resolve::resolve_parts;
pub use resolve::{clean_boxes, resolve_all};

const USAGE: &str =
    "usage: l7r-gate land --carry [--no-commit [--stacked]] <tree> [<commit>]   (make carry FROM=<builder's worktree> [COMMIT=<sha>]; COMMIT=<sha> alone for a commit this clone's objects hold, as make builder-done keeps one; --no-commit applies it onto HEAD uncommitted; --stacked lays it over the staged paths an earlier no-commit apply left)";
// The arguments that continue a stopped pick with no editor opened.
const CONTINUE: &str = "-c core.editor=true cherry-pick --continue";

// The two stops no rule of the carry can lift. This one: a file no rule names that is no text, or that one of the three stages lacks.
// [`ONE_SIDE`]: a file with a rule that a stage lacks, since a side deleted it or it was added after the base (but a review record both
// sides added, [`whole`]). Every other stop is a rule's, and may pass on another pair of sides.
pub const NO_RULE: &str = "a file the carry has no rule for";
// See [`NO_RULE`].
pub const ONE_SIDE: &str = "added or deleted by one side";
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

// A line both sides may add at one place of a tasks.md and keep: a list line (an Occasions line, a task's line), its continuation,
// or a blank.
fn listed(line: &str) -> bool {
    line.starts_with("- ") || line.starts_with([' ', '\t']) || line.trim().is_empty()
}

// The kind of file whose added lines are kept from both sides, which decides what each side may add at one place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    // `specs/open/features/*/tasks.md`: list lines, each with its continuation lines - an Occasions line, a task's box with its research line.
    Tasks,
    // `specs/open/features/*/request.md`: whole `## ` sections, each a dated section of the GM's words.
    Request,
}

// One side's added lines as its blocks: in a tasks.md a list line with its continuation lines (a blank its own block), in a
// request.md a `## ` heading with the lines under it.
fn blocks(lines: &[&str], kind: Kind) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in lines {
        let opens = match kind {
            Kind::Tasks => line.starts_with("- ") || line.trim().is_empty(),
            Kind::Request => line.starts_with("## "),
        };
        match out.last_mut() {
            Some(last) if !opens => last.push_str(line),
            _ => out.push((*line).to_owned()),
        }
    }
    out
}

// A block's first line.
fn head(block: &str) -> &str {
    block.split_inclusive('\n').next().unwrap_or("")
}

// One conflicting hunk both sides only added to, with both kept: ours, then the blocks of theirs that ours lacks - or why it is left
// to a hand.
//
// It works by block and never by line: two filed boxes have the same `      research: rendering` line under them, and dropping theirs'
// lines that ours holds too would leave the second box without it. A block of theirs is dropped where ours has it whole, and in a
// tasks.md also where theirs is the bare list line of a block ours has. One list line with different lines under it on each side
// stops, as one heading of a request over different words does: that is a choice between the sides, not an addition. A request's
// sections stand a blank line apart.
fn both(ours: &[&str], theirs: &[&str], kind: Kind) -> Result<String, String> {
    for side in [ours, theirs] {
        let odd = match kind {
            Kind::Tasks => side
                .iter()
                .find(|l| !listed(l))
                .map(|l| ("line", "list line", l)),
            // a side opens with a section's heading, so what it added is whole sections and nothing of another's
            Kind::Request => side
                .iter()
                .find(|l| !l.trim().is_empty())
                .filter(|l| !l.starts_with("## "))
                .map(|l| ("block", "`## ` section", l)),
        };
        if let Some((what, wanted, line)) = odd {
            return Err(format!(
                "an added {what} that is no {wanted}: {}",
                line.trim_end()
            ));
        }
    }
    let held = blocks(ours, kind);
    let mut out: String = ours.concat();
    for block in blocks(theirs, kind) {
        let same_line = held.iter().any(|h| head(h) == head(&block));
        // ours has it whole, or has the list line theirs adds bare
        if held.contains(&block) || (kind == Kind::Tasks && same_line && block == head(&block)) {
            continue;
        }
        // one list line with different lines under it on each side, or one heading over different words, is a choice between them
        if same_line && !head(&block).trim().is_empty() {
            return Err(match kind {
                Kind::Tasks => format!(
                    "both sides added one list line with different lines under it: {}",
                    head(&block).trim_end()
                ),
                Kind::Request => format!(
                    "both sides added one section, differently: {}",
                    head(&block).trim_end()
                ),
            });
        }
        if kind == Kind::Request && !block.trim().is_empty() && !out.ends_with("\n\n") {
            out.push('\n');
        }
        out += &block;
    }
    Ok(out)
}

// Why a hunk both sides changed is left to a hand.
const CHANGED: &str = "a hunk both sides changed, not only added to";

// A diff3 merge (`git merge-file -p --diff3`) with every conflict resolved by keeping both sides ([`both`]), or why not: a hunk with
// base lines between its sides, which both changed, that the tick's rule ([`settled`], for a tasks.md alone) does not settle, or a side
// that added what `kind` does not keep.
fn keep_both(merged: &str, kind: Kind) -> Result<String, String> {
    let mut out = String::new();
    // 0 outside a conflict, 1 in ours, 2 in the base, 3 in theirs
    let mut part = 0;
    let (mut ours, mut base, mut theirs): (Vec<&str>, Vec<&str>, Vec<&str>) =
        (Vec::new(), Vec::new(), Vec::new());
    for line in merged.split_inclusive('\n') {
        match (part, line.get(..7)) {
            (0, Some("<<<<<<<")) => part = 1,
            (1, Some("|||||||")) => part = 2,
            (2, Some("=======")) => part = 3,
            (3, Some(">>>>>>>")) => {
                part = 0;
                // a hunk with base lines reaches here in a tasks.md alone, and only the tick's rule may settle it
                out += &if base.is_empty() {
                    both(&ours, &theirs, kind)?
                } else {
                    settled::merged(&ours, &base, &theirs)?
                };
                ours.clear();
                base.clear();
                theirs.clear();
            }
            (0, _) => out += line,
            (1, _) => ours.push(line),
            (2, _) if kind == Kind::Tasks => base.push(line),
            (2, _) => return Err(CHANGED.to_owned()),
            (_, _) => theirs.push(line),
        }
    }
    Ok(out)
}

// `git merge-file -p --diff3` of three files, ours first: the merge with its conflicts marked.
fn merge_file(root: &Path, files: &[String]) -> Result<String, String> {
    let args = [
        "merge-file",
        "-p",
        "--diff3",
        &files[1],
        &files[0],
        &files[2],
    ];
    Ok(git(root, &args)?.1)
}

// The name of a plan's rule, as the carry's last line gives it.
const BY_SECTION: &str = "by section";

// The page `make docs` generates from the Makefile: regenerated after a conflict, never merged.
const PAGE: &str = "docs/generated/make-targets.html";

// The ident whose generated `docs/process/<IDENT>/refs.json` `path` is, where it is one. After a conflict it is regenerated from the
// merged tree and never merged: `main` and `staging` each commit their own, so taking main conflicts in it.
fn refs_ident(path: &str) -> Option<&str> {
    use l7r_gate_process_checks::checks::process_idents::DIR;
    path.strip_prefix(DIR)?
        .strip_prefix('/')?
        .strip_suffix("/refs.json")
        .filter(|name| !name.contains('/'))
}
// The ident whose `docs/process/<IDENT>/ident.json` `path` is, where it is one: its list of untested tests is merged by whole entry,
// the rest as text, and its `refs.json`, which lists the paths it names, regenerated after.
fn ident_json(path: &str) -> Option<&str> {
    use l7r_gate_process_checks::checks::process_idents::DIR;
    path.strip_prefix(DIR)?
        .strip_prefix('/')?
        .strip_suffix("/ident.json")
        .filter(|name| !name.contains('/'))
}
// A feature's plan review record, merged beside its plan.
pub(super) const RECORD: &str = "plan-review.json";
// The setting that makes git's driver for the record fail in a pick: a record both sides changed then stops unmerged and is merged in
// process, beside the merged plan.md. Git's driver cannot be given that text, since mid-merge the work tree holds ours' plan.
const NO_DRIVER: &str = "merge.plan-review.driver=false";

// The merged plan beside the record at `path`, whole: plan.md and each rolled-over part it lists, each file as this pass resolved it
// where it was unmerged, else as the pick wrote it; then the section of each open task that is a file of its own, which is all the
// standalone tasks' home has. None where a feature has no plan.md to read, or this pass could not resolve one of these files.
fn merged_plan(
    root: &Path,
    path: &str,
    merged: &[&String],
    texts: &[Option<Result<(String, &'static str), String>>],
) -> Option<String> {
    let dir = path.strip_suffix(RECORD)?;
    // a file's text as this pass resolved it, none where it could not; None for a file that was not unmerged
    let given = |file: &str| {
        let i = merged.iter().position(|p| *p == file)?;
        let text = texts[i].as_ref().and_then(|t| t.as_ref().ok());
        Some(text.map(|(t, _)| t.clone()))
    };
    let read = |rel: &str| {
        let file = format!("{dir}{rel}");
        given(&file).unwrap_or_else(|| std::fs::read_to_string(root.join(&file)).ok())
    };
    let home = root.join(dir);
    if !lookup::is_home_dir(&home) {
        read(plan_parts::PLAN)?;
    }
    let mut files = task_view::of_dir(&home);
    for file in &mut files {
        if let Some(text) = given(&file.path) {
            let name = file.path.rsplit('/').next().unwrap_or_default();
            file.task = task_file::read(name, &text?);
        }
    }
    let plan = plan_parts::full_with(&read);
    Some(task_view::with_sections(plan, &files, true))
}

// The refs a hand-in keeps the full sha `sha` under in `root`, done refs and task branches, one entry for each name a ref stands for
// ([`l7r_lane::task_refs::read`]).
pub(super) fn kept_at(root: &Path, sha: &str) -> Result<Vec<l7r_lane::task_refs::TaskRef>, String> {
    Ok(l7r_lane::task_refs::read(root)?
        .into_iter()
        .filter(|r| r.commit == sha)
        .collect())
}

// The base, ours and theirs of the unmerged `path` from its three stages, none where one its rule needs is missing. A review record both
// sides added has an empty base: a new feature's first reviews each open the file, in trees neither of which holds the other's.
// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped
pub(super) fn whole(path: &str, stages: &[Option<String>]) -> Option<Vec<String>> {
    if let [None, Some(ours), Some(theirs)] = stages {
        return record_file(path).then(|| vec![String::new(), ours.clone(), theirs.clone()]);
    }
    stages.iter().cloned().collect()
}

// What the rules of a pick's unmerged paths read of its index, read once for them all.
struct Unmerged {
    // Each path's base, ours and theirs, for a path all three stages stand of, and for a review record both sides added.
    sides: HashMap<String, Vec<String>>,
    // The paths of git's union merge.
    union: HashSet<String>,
}

impl Unmerged {
    fn read(root: &Path, paths: &[&String]) -> Result<Self, String> {
        let stages = |p: &&String| [1, 2, 3].map(|n| format!(":{n}:{p}"));
        let names: Vec<String> = paths.iter().flat_map(stages).collect();
        let texts = l7r_gate_plan::plan::blobs(root, &names);
        let sides = paths.iter().zip(texts.chunks_exact(3));
        Ok(Self {
            sides: sides
                .filter_map(|(p, of)| Some(((*p).clone(), whole(p, of)?)))
                .collect(),
            union: ledger::unions(root, paths)?,
        })
    }
}

// One unmerged path resolved by its file's rule: its merged text and the rule's name, or why it is left to a hand. `plan` is the merged
// plan where `path` is its review record, and `sha` the commit picked.
fn resolved(
    root: &Path,
    scratch: &Path,
    (path, read): (&str, &Unmerged),
    plan: Option<&str>,
    sha: &str,
) -> Result<(String, &'static str), String> {
    let named = spec_file(path, "request.md")
        || record_file(path)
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
    let sides = match read.sides.get(path) {
        Some(sides) if !(none && sides.iter().any(|t| t.contains('\0'))) => sides.clone(),
        _ => return Err(if none { NO_RULE } else { ONE_SIDE }.to_owned()),
    };
    // two hand-ins' first ticks each add the pointer line to tasks.md: laid on all three sides, they differ in their boxes alone
    let sides = if tasks_md(path) {
        union::pointed_sides(sides)
    } else {
        sides
    };
    let rule = |sides: Vec<String>| ruled(root, scratch, path, plan, (sha, union), &sides);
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
    plan: Option<&str>,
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
            .filter(|p| l7r_records::ledger::folder::is_ledger(p))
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
        let text = l7r_gate_process_checks::checks::process_idents::merge_ident_json(sides, &rest)?;
        return Ok((text, "the list of untested tests by entry"));
    }
    if let Some(kind) = prose {
        return added::merged(&merge_file(root, &files)?, kind);
    }
    if !record_file(path) {
        return added::held_only(&merge_file(root, &files)?);
    }
    let text = reviewed::merged(root, (path, sha), plan, &files, &sides[1])?;
    Ok((text, "the record's merge"))
}

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.carry_verified
// The carried commit's files outside `specs/`: how many there are, and those the tree does not hold. A file is held where it has changed
// since `before`, stands at the commit's content, or holds the commit's change among others ([`change_held`]); and also where:
//
// - a rule resolved it, whatever its text: the rule's result can be the clone's own (a page regenerated to what the clone had, records
//   the clone already held), which the pick's commit then does not touch;
// - the base deleted it where the commit changed it, or moved it and changed its paths alone, and the resolution kept it deleted
//   ([`deleted::kept`]);
// - it is an ident's generated `refs.json` that the pick did not lose ([`generated::kept`]).
//
// The tree asked is HEAD, or in the no-commit form, where HEAD never moves, the working tree: there `before` is HEAD, and a file the
// commit deletes is held where the working tree lacks it too.
pub fn missing(
    root: &Path,
    sha: &str,
    before: &str,
    kept: &[String],
    form: Form,
) -> Result<(usize, Vec<String>), String> {
    // a commit cut before the features moved is asked as it was picked
    let sha = &*relaid::onto(root, sha, before)?;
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
    let moved = if own.is_empty() {
        Vec::new()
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
    };
    let mut lacks = Vec::new();
    for path in &own {
        let blob = |rev: &str| {
            git(
                root,
                &["rev-parse", "-q", "--verify", &format!("{rev}:{path}")],
            )
        };
        // the working tree's blob, as `rev-parse` answers a commit's: absent is `(1, "")`
        let held = match form {
            Form::Commit => blob("HEAD")?,
            Form::NoCommit if root.join(path).exists() => git(root, &["hash-object", "--", path])?,
            Form::NoCommit => (1, String::new()),
        };
        let ruled = kept.iter().any(|k| k.starts_with(&format!("{path} (")));
        let stands = ruled
            || moved.contains(path)
            || held == blob(sha)?
            || change_held(root, sha, path, form)?
            || (held.0 != 0 && deleted::kept(root, before, sha, path)?)
            || generated::kept(root, before, sha, path, &standing(root, path, form)?)?;
        if !stands {
            lacks.push(path.clone());
        }
    }
    Ok((own.len(), lacks))
}

// `path` as `rev` holds it, absent read as empty.
fn text_at(root: &Path, rev: &str, path: &str) -> Result<String, String> {
    let (rc, out) = git(root, &["show", &format!("{rev}:{path}")])?;
    Ok(if rc == 0 { out } else { String::new() })
}

// `path` as the end reads it: HEAD's text, or the working tree's in the no-commit form; absent read as empty.
fn standing(root: &Path, path: &str, form: Form) -> Result<String, String> {
    match form {
        Form::Commit => text_at(root, "HEAD", path),
        Form::NoCommit => {
            let bytes = std::fs::read(root.join(path)).unwrap_or_default();
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        }
    }
}

// Whether HEAD (the working tree in the no-commit form) already holds the commit's change to `path` among other changes:
// [`holds_change`] over the commit's parent, the commit and the text that stands.
fn change_held(root: &Path, sha: &str, path: &str, form: Form) -> Result<bool, String> {
    let held = standing(root, path, form)?;
    let parent = text_at(root, &format!("{sha}^"), path)?;
    let text = text_at(root, sha, path)?;
    if holds_change(&parent, &text, &held) {
        return Ok(true);
    }
    // A state of `path` that HEAD's own history passed through and the commit's parent lacks is the base's, not the commit's: a builder
    // may have picked another task's commit by hand, which the base holds too and has since rewritten. So the change is also held where
    // the commit leaves the file as such a state left it, or where HEAD holds the change past that state. Asked only of a file otherwise
    // lacking; where the commit has no parent, nothing is asked.
    let (rc, states) = git(root, &["rev-list", &format!("{sha}^..HEAD"), "--", path])?;
    if rc != 0 {
        return Ok(false);
    }
    for state in lines(&states) {
        let was = text_at(root, &state, path)?;
        if was == text || holds_change(&was, &text, &held) {
            return Ok(true);
        }
    }
    Ok(false)
}

// Whether `held` holds the commit's change already, by counting lines: every line the commit made more frequent than its parent had it
// is in `held` at least as often as in the commit, every line it made less frequent at most as often, and at least one line's count
// changed (so a commit that only reorders lines is never held).
//
// Counts, and not the patch applied in reverse: a ledger whose added rows the base holds with another row after them no longer matches
// the patch's context. Counts, and not mere presence: a commit that adds a common line (`}`, a blank) is held only where HEAD has as
// many of it as the commit's file.
fn holds_change(parent: &str, commit: &str, held: &str) -> bool {
    fn counts(text: &str) -> HashMap<&str, usize> {
        let mut m = HashMap::new();
        for l in text.lines() {
            *m.entry(l).or_default() += 1;
        }
        m
    }
    let (was, is, has) = (counts(parent), counts(commit), counts(held));
    let n = |m: &HashMap<&str, usize>, l: &str| m.get(l).copied().unwrap_or(0);
    let mut changed = false;
    for l in is.keys().chain(was.keys()) {
        let (before, after, now) = (n(&was, l), n(&is, l), n(&has, l));
        changed |= before != after;
        if (after > before && now < after) || (after < before && now > after) {
            return false;
        }
    }
    changed
}

// Whether the pick standing came out empty, and is now skipped (`git cherry-pick --skip`) so that nothing is left in progress. An empty
// pick is `CHERRY_PICK_HEAD` standing with nothing unmerged and nothing staged: HEAD already holds every change of the commit. Carrying
// a commit a second time comes here, since its first copy has another sha and so the commit is not in HEAD's history. A pick that
// refused to start leaves no marker and is no empty pick.
fn skipped_empty(root: &Path) -> Result<bool, String> {
    let empty = git_dir(root)?.join("CHERRY_PICK_HEAD").exists()
        && git(root, &["diff", "--cached", "--quiet"])?.0 == 0;
    Ok(empty && git(root, &["cherry-pick", "--skip"])?.0 == 0)
}

// Deletes the refs `make builder-done` kept `sha` under (`refs/l7r/done/<feature>-<task>`, or its handout's task branch), and returns
// the words that say so; empty where it is under none. Such a ref says that the commit waits on its carry, and this is the carry's
// verified end. `make builder-trees` and `make builder-tree` otherwise know a carried commit by its author's time and subject in HEAD,
// which an empty pick never leaves there: the task would be refused its next tree though its work is in HEAD.
//
// Only a carry in the coordinator's tree (the layout's `carry_tree`) deletes them. Every worktree of the repository shares the refs, so a
// carry run in another tree would delete the ref of a commit the coordinator's HEAD still lacks, and `make builder-trees` would list it
// no more; such a carry keeps the ref and says so. The tree is asked, and not whether the coordinator's HEAD holds such a commit,
// because after an empty pick it does not.
//
// A fix-up whose batch the lane has ended waits on no carry into the coordinator's tree: a carry of it from any tree parks its refs at
// `refs/l7r/fixup-ended/<batch>` ([`super::folded::park`]).
fn spent(root: &Path, sha: &str) -> Result<String, String> {
    let mut refs: Vec<String> = kept_at(root, sha)?.into_iter().map(|r| r.refname).collect();
    refs.dedup();
    if refs.is_empty() {
        return Ok(String::new());
    }
    let clone = l7r_base::layout::Layout::of(root).map(|l| l.carry_tree());
    // no carry into the coordinator's tree will come for a fix-up whose batch has ended, so this one closes it
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?
    .1;
    if let Some((id, batch)) = super::ended_fixup::of_commit(Path::new(common.trim()), sha) {
        let parked = super::folded::park(root, sha, &batch);
        if !parked.is_empty() {
            return Ok(format!(
                "; fix-up {id}'s batch {batch} has ended, so this carry closes it: {} parked at {}{batch}",
                parked.join(", "),
                super::folded::KEPT
            ));
        }
    }
    if let Some(clone) = clone.filter(|c| !marks::same_tree(c, root)) {
        return Ok(format!(
            "; still waiting on its carry into {}, which this tree is not: {} kept",
            clone.display(),
            refs.join(", ")
        ));
    }
    for name in &refs {
        // deleted only where it still stands at this commit, and never while a tree stands on it or holds its tasks
        l7r_lane::task_refs::delete(root, name, sha)?;
    }
    Ok(format!(
        "; no longer waiting on its carry: {}",
        refs.join(", ")
    ))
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
            let code = stopped(
                said,
                &format!(
                    "a conflict this command does not resolve, in {} - nothing was resolved",
                    stops.join(", ")
                ),
            )?;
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
            "carry: NOT VERIFIED - {short} into {tree}:\n  {}\n",
            every.join("\n  ")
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

// `l7r-gate land --carry [--no-commit [--stacked]] <tree> [<commit>]`, run in `root`.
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
