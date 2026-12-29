// `karo-gate land --hand-in <tasks> <feature>`: a builder's end, which puts its work on the base where work lands and not on the one
// its tree was handed out at. So a conflict with work landed since, and whatever the first pass asks, is answered by the builder in
// its own tree; left to the landing, each would cost the coordinating session a turn.
//
// In the builder's pool tree, as `make builder-done` finds it (`karo_gate_task_brief::builder_done::found`), `MSG` and `GUARD` from
// the environment:
//
// 1. The refusals of a tree not ready are asked (`Found::unready`: an unfinished operation, an unmerged path, a conflict's markers,
//    nothing to commit, a guard file with no `GUARD=`, an earlier done commit of the task neither carried nor built on by the
//    tree's handout), and nothing is done on any. And no green `make builder-checks` stands for what the tree
//    holds (`confirmed.rs`). The hand-in confirms that green and tests, builds and checks nothing itself.
// 2. The base is found: `staging`'s tip ([`staged`]), before the scratch commit is made, so a refusal here leaves none to undo.
// 3. The scratch commit is the one the run began by keeping the work in (`hand_in/kept_work.rs`), or, where commits were folded back
//    or a path still stood unmerged, one made of the tree on its HEAD. It is kept at `refs/karo/hand-in/<feature>-<task>`, one ref a task, and
//    the base's sha is written to `<the tree's git dir>/karo-hand-in/<feature>-<first task>.base`.
// 4. The tree is detached at the base and the scratch commit applied by the carry's rules, uncommitted (`carry::apply`). Its
//    outcomes:
//    - Verified: the list of files a rule resolved is written beside the base file (`.resolved`, one `path (rule)` line each), and
//      step 6 follows.
//    - A conflict no rule resolves: it is left in the tree with every path named, those a rule resolves marked so. The builder
//      resolves the others, `git add`s them and runs `make builder-done` again.
//    - Refused before anything was applied, or a git step past the scratch commit failing: the tree is put back, with HEAD at its
//      old base and the work uncommitted, and the scratch ref is deleted.
//    - Applied and not verified: said, and left in the tree for the next run to resume. The resolved list is written here too,
//      since only it tells a file a rule resolved back to the base's text from one that is missing.
// 5. The resume, where the scratch ref stands. A path still unmerged goes through the carry's rules (`resolve_all`, which resolves
//    all or none), so a path a rule resolves is never resolved by hand. What they resolve is added to the `.resolved` list, and the
//    apply's end (`verified`) is asked again with that list. A scratch ref with no base file in this tree, or a tree no longer at
//    that base, is another tree's or a stale one: it is refused with the `git update-ref -d` that clears it. `MOVED=`, `RULED=` and
//    `REVERTED=` account for files whose change the end would otherwise read as dropped ([`Named`]).
//
//    Then the base is read again ([`base_now`]). Where other work landed while the builder resolved, a commit on the old base would
//    leave its conflicts to the lane, so the work as resolved becomes a new scratch commit on the old base and step 4 runs again
//    onto the new one: the builder resolves only what is new.
// 6. Everything is staged, a conflict's markers in a staged file are refused, and the first pass is asked ([`first_pass`]) with
//    HEAD at the base and the work applied. A refusal prints each reason with its fixing command and commits nothing, and the next
//    run resumes at step 5. A hand-in given `ARBITER_FIX=` first writes that fix's done row into the tree ([`pass_with`]). The
//    landing's first pass is not asked, only what the work itself must answer ([`pass`]).
// 7. Everything is staged again, since the end of step 4 reads the working tree and not the index, and since the records a clear
//    first pass writes go into the commit with the work. Each task the hand-in completes is ticked in the tree (`own_tick.rs`), a
//    refused tick refusing the hand-in. All of it is committed on the base with the scratch commit's author and time. A base that
//    already holds every change hands nothing in: that is said, with the release to run. The commit then moves
//    `staging` by the swap, a lost swap carried onto the new tip ([`staged`]).
// 8. The commit is kept (`Found::kept`: the done ref, the `done` line, the tree released, the next dispatch printed), and the
//    scratch refs and this tree's hand-in files are deleted.
//
// Two kinds of repair are handed in by steps of their own: a batch's fix-up, one commit on the batch as carried
// (`hand_in/fixup.rs`), and a repair of a merge or a revert on `staging`, committed onto the tip its tree was handed out at
// (`hand_in/integrate.rs`).
//
// Two things guard the work around these steps: a builder's scratch files are set aside for the whole run and put back at its end
// (`hand_in/scratch.rs`), and the work is made a commit before anything is done with it (`hand_in/kept_work.rs`). Hand-ins wait for no
// other: with nothing checked or built between the reading of `staging`'s tip and the swap, one that loses the swap carries again.
//
// No history is rewritten: the scratch commit is never moved or amended, only left unreferenced once its work is committed again on
// the base.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use karo_gate_core::Reply;
use karo_gate_task_brief::builder_done::{self, Found, Words};
use karo_gate_task_tree::builder_tree::built_times;
use karo_lane::lane_log::ref_name;
use karo_queue::builder_queue::repairs;
use karo_text::builder_pool;

use super::carry::apply::{apply_onto, ended, verified, Applied};
use super::carry::{relaid, resolve_all, Form};
use super::unfinished::{git, git_dir, lines};
use super::Land;
use crate::{must, REFS};

// The scratch ref of one `task` of `feature`'s hand-in, under the task's own feature ([`ref_name`]).
fn scratch_ref(feature: &str, task: &str) -> String {
    format!("{REFS}{}", ref_name(feature, task))
}

// The directory of the tree's own git directory holding a standing hand-in's base and its rules' resolved list.
const FILES: &str = "karo-hand-in";

// What the first pass is asked over: the tree as applied, the base it stands detached at, the feature and every task of the
// hand-in, and the note its tick check is asked with. The note is the commit's subject, since a hand-in takes no `NOTE=` and the
// tick check refuses an empty one.
pub struct Asked<'a> {
    pub tree: &'a Path,
    pub base: &'a str,
    pub feature: &'a str,
    pub tasks: &'a [String],
    pub note: &'a str,
    // The commit's whole message, whose `Decisions:` list a review tier past the builder's reads.
    pub message: &'a str,
    // The kind the tree's builder was briefed as (`Found::kind`), "" where no brief names one.
    pub kind: &'a str,
}

// What asks the first pass, a test's own in its place: each reason the applied tree is refused, with its fixing command.
pub(super) type FirstPass<'a> = &'a dyn Fn(&Asked) -> Vec<String>;

// `karo-gate land --hand-in <tasks> <feature>`: its variables from the environment. `hold` is the lane's door, through which an already-built repair is answered moot.
pub fn cli(args: &[String], cwd: &Path, hold: &dyn super::HandHold) -> Reply {
    cli_held(
        args,
        cwd,
        &|n: &str| std::env::var(n).unwrap_or_default(),
        hold,
    )
}

// [`cli`] reading its variables from `var` (a test's own, never the process's), a repair's moot answered through `hold`.
pub fn cli_held(
    args: &[String],
    cwd: &Path,
    var: &dyn Fn(&str) -> String,
    hold: &dyn super::HandHold,
) -> Reply {
    let home = var("HOME");
    let close = Close {
        moot: &|r: &str, why: &str| hold.moot(r, why),
        report: &|t: &Path, f: &str| super::closing_report::write(t, f, &home),
    };
    cli_with(args, cwd, var, &close)
}

// [`cli`] reading its variables from `var` (a test's own, never the process's), `close` what closes an already-built task.
pub(super) fn cli_with(
    args: &[String],
    cwd: &Path,
    var: &dyn Fn(&str) -> String,
    close: &Close,
) -> Reply {
    let (msg, guard) = (var("MSG"), var("GUARD"));
    let model = builder_done::session_model(var);
    // a task its builder found already built is closed from its own tree, with nothing of it to hand in (`already_built.rs`)
    if !var("ALREADY_BUILT").trim().is_empty() {
        let evidence = var("ALREADY_BUILT");
        return built(args, cwd, (&evidence, &model), close);
    }
    // a task its builder found must wait on another frees its tree, the wait written in its own file (`waiting.rs`)
    if !var(waiting::VAR).trim().is_empty() {
        let waits = var(waiting::VAR);
        return waiting::run(args, cwd, (&waits, &model));
    }
    // each task `ALSO=` names, built in full by this hand-in, is written into the message as its `Built here:` line
    let msg = match builder_done::also(&msg, &var("ALSO")) {
        Ok(msg) => msg,
        Err(why) => return said(why, 2),
    };
    let (moved, ruled) = (var(relocated::VAR), var(waived::VAR));
    let (reverted, home) = (var(reverted::VAR), var("HOME"));
    let named = Named {
        moved: &moved,
        ruled: &ruled,
        reverted: &reverted,
        bring: false,
        home: &home,
        model: &model,
    };
    // the work is brought onto `staging`'s tip and left there uncommitted
    if onto_staging::given(var) {
        return onto_staging::run(args, cwd, named);
    }
    // a hand-in that rests on the round arbiter's ruling, or on a revert its resolver names, says so in its message
    let msg = reverted::into_msg(&waived::into_msg(&msg, &ruled), &reverted);
    let first = asking(fix_of(var), var(GATE_TREE), &home);
    run_named(args, cwd, (&msg, &guard), named, &first)
}

// The tree of the hand-in's tools, which `karo-gate.sh` sets; read through `var`, so a test's hand-in runs its own.
const GATE_TREE: &str = "KARO_GATE_TREE";

// The first pass as the process asks it, the fix it was given, its tools' tree and its `HOME` kept beside it.
pub(super) fn asking(
    fix: Option<Fix>,
    tools: String,
    home: &str,
) -> impl Fn(&Asked) -> Vec<String> + '_ {
    move |asked| first_pass(fix.as_ref(), (&tools, home), asked)
}

// The round arbiter's tooling fix that a hand-in carries, given as `make arbiter-fix-done` takes it, `ARBITER_FIX=` standing for
// its `ID=`: `make builder-done ... ARBITER_FIX="<trigger(s)>" NOTE="<what was built>" TEST=<its test>`.
pub struct Fix {
    pub triggers: String,
    pub note: String,
    pub test: String,
}

// The fix `ARBITER_FIX` names, or none; `NOTE` and `TEST` are read only beside it (a landing's `NOTE` left in the environment is
// nothing to a hand-in without one).
pub(super) fn fix_of(var: &dyn Fn(&str) -> String) -> Option<Fix> {
    let triggers = var("ARBITER_FIX");
    (!triggers.trim().is_empty()).then(|| Fix {
        triggers,
        note: var("NOTE"),
        test: var("TEST"),
    })
}

// Each trigger of `fix` done on the hand-in's first task, through the arbiter's own `fix done ... LANDING=` path
// (`karo_gate_arbiter::arbiter::pend_at_hand_in`): its done row written into the tree's log, its files the hand-in's delta against
// the base - all of it staged by now.
fn pended(land: &Land, fix: &Fix, asked: &Asked) -> Result<(), String> {
    let diff = ["diff", "--cached", "--name-only", asked.base, "--"];
    let files = lines(&must(asked.tree, &diff)?);
    let at = (asked.feature, asked.tasks[0].as_str());
    fix.triggers.split_whitespace().try_for_each(|trigger| {
        let said = (fix.note.as_str(), fix.test.as_str());
        karo_gate_arbiter::arbiter::pend_at_hand_in(&land.root, trigger, said, at, &files)
    })
}

// The first pass of a hand-in that carries the round arbiter's tooling fix. The fix's done row, naming the hand-in's task, is
// written beside its ruling in the tree before the pass is asked: the tick check holds while a fix is open, and
// the hand-in's commit then carries the row with the work. A fix that cannot be written is the pass's one reason. A decision: a
// bundle's fix is done on its first task, the hand-in's own key. The row stays in the tree where the pass then refuses, so the
// rerun needs no `ARBITER_FIX=`, and one that gives it finds the row standing.
pub(super) fn pass_with(land: &Land, fix: Option<&Fix>, asked: &Asked) -> Vec<String> {
    // a batch's fix-up builds no task's work, and a fix's done row belongs to its own task's hand-in
    if let Some(f) = fix.filter(|_| asked.kind == repairs::FIXUP) {
        return vec![format!("ARBITER_FIX={}: a batch's fix-up carries no round arbiter's fix - it fixes the batch's coverage, lint and format and nothing else, and a fix's done row rides in its own task's hand-in; run make builder-done again without ARBITER_FIX=, and hand the arbiter's fix in from a task's own tree", f.triggers.trim())];
    }
    // nothing its batch's landing asks is asked here, only which rule its message answers for (`fixup.rs`, step 4)
    if asked.kind == repairs::FIXUP {
        return process_exits::refusals(asked);
    }
    if let Some(why) = fix.and_then(|f| pended(land, f, asked).err()) {
        return vec![format!("ARBITER_FIX={}: {why} - mend it, then run make builder-done again with ARBITER_FIX=, NOTE= and TEST=", fix.map_or("", |f| f.triggers.trim()))];
    }
    pass(land, asked)
}

// The first pass at hand-in as the process asks it: a landing rooted at the builder's tree - never at `cwd`, since the registry
// finds the tree and `make builder-done` may be run from the clone - its tools where a landing's are.
pub(super) fn first_pass(fix: Option<&Fix>, from: (&str, &str), asked: &Asked) -> Vec<String> {
    pass_with(&land_for(asked, from), fix, asked)
}

// The landing [`first_pass`] asks, judged by the tools of the tree `tools` names, the hand-in tree's own where that is empty; the
// ledger it asks is priced from `home`.
fn land_for(asked: &Asked, (tools, home): (&str, &str)) -> Land {
    let of = if tools.is_empty() {
        asked.tree
    } else {
        Path::new(tools)
    };
    Land::new(asked.tree, &of.join("scripts")).priced_from(home)
}

// What is asked of the applied tree before its commit, each reason with its fixing command. A pass that cannot be asked - no spec
// directory for the feature in the tree, or an error - is a reason too, never a clear.
pub fn pass(land: &Land, asked: &Asked) -> Vec<String> {
    let found = karo_gate_task_base::place::spec_dir(asked.tree, asked.feature)
        .filter(|d| karo_records::features::spec_dir::has_tasks(d));
    let Some(d) = found else {
        return vec![format!("no single feature {} with a task in {} - the first pass cannot be asked; name the feature as F= names it (make builder-done T={} F=<feature>)", asked.feature, asked.tree.display(), asked.tasks.join(","))];
    };
    // the pass's own Phase lines name the hand-in's tasks and feature (`Land::pass_step`)
    land.landing_tasks.replace(asked.tasks.to_vec());
    land.landing_feature.replace(super::name_of(&d));
    // the review gate reads the `Occasion:` lines of the message the commit will carry as it reads the commit's
    land.pending_message.replace(asked.message.to_owned());
    // the lane's own fix-up ([`lane_pass`]) is asked the part over its whole delta alone, no task's rows; a builder's never comes
    // here ([`pass_with`])
    if asked.kind == repairs::FIXUP {
        return land
            .fixup_refusals(&d, asked.base)
            .unwrap_or_else(|why| vec![format!("the first pass could not be asked: {why}")]);
    }
    // PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.staged_hand_in_told
    // The landing's own first pass is not asked: the push table, the claims gate, the record step and the review and
    // entry gates are asked once, for main, by the promotion of develop to main, and a task's own tick checks by the hand-in's tick
    // (`own_tick.rs`). What stays here is what the commit itself must answer and `make builder-checks` cannot know: its message, its
    // tasks and its plan section.
    // A section that claims a change of wording alone is asked by that tick too, over the tree's changed paths.
    // nothing asked here writes in the tree, so git lists what changed once for them all
    karo_base::untracked::held(|| {
        karo_os::held::held(|| {
            own_held(asked, &d);
            reasons_of(asked)
        })
    })
}

// Where every task handed in is a standalone one, `d` their home: the first pass's readers, which each ask for every task there, are
// given these and those they name, as `make builder-checks` asks the same of them (`process_idents/foretold.rs`).
fn own_held(asked: &Asked, d: &Path) {
    if asked.feature == karo_text::names::STANDALONE {
        let ids: Vec<&str> = asked.tasks.iter().map(String::as_str).collect();
        if ids.iter().all(|id| id.starts_with('S')) {
            karo_records::features::task_view::hold_named(d, &ids);
        }
    }
}

// The reasons of [`pass`] about the hand-in's own tasks and what their files name, the feature's directory found. Each ask
// here holds up every builder, so it has its row in `checks/builder-steps.json`.
fn reasons_of(asked: &Asked) -> Vec<String> {
    let mut reasons = Vec::new();
    // the questions of a procedure task, whose box waits for its close-out: no other tick would ask its builder
    reasons.extend(procedure::unanswered(
        asked.tree,
        asked.feature,
        asked.tasks,
    ));
    // which rule of its process decision a changed refusal or setting adds or changes
    reasons.extend(process_exits::refusals(asked));
    reasons.extend(record_refusal(asked));
    reasons
}

// No first pass: nothing refused, for a tree only brought onto `staging` and for the tests.
#[must_use]
pub fn none(_: &Asked) -> Vec<String> {
    Vec::new()
}

// A file step's error in the hand-in's words, mapped in one place.
pub fn io<T>(r: std::io::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.to_string())
}

fn said(stderr: String, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

// The git common directory of the tree holding `cwd`, read from the files so that no git process is started.
fn common_of(cwd: &Path) -> Result<PathBuf, String> {
    karo_text::layout::common_dir(cwd).ok_or_else(|| {
        format!(
            "{} is in no git repository: the hand-in's base cannot be read",
            cwd.display()
        )
    })
}

// The feature a hand-in's Phase lines are filed under: its spec directory's name where the tree holds one, else its key as given.
fn log_feature(tree: &Path, feature: &str) -> String {
    karo_gate_task_base::place::spec_dir(tree, feature)
        .map_or_else(|| feature.to_owned(), |d| super::name_of(&d))
}

// One step of a hand-in, written as its Phase line at its end (the steps and why: `phase.rs`, [`super::phase::HAND_IN`]). The parts
// the step timed of itself (`Found::part`) go first, each its own `<step>:<part>` line.
fn stepped(f: &Found, step: &str, began: SystemTime, code: i32) {
    let root = karo_text::env::Rooted::process(f.tree());
    let feature = log_feature(f.tree(), f.feature());
    for part in f.parts() {
        let name = format!("{step}:{}", part.name);
        let span = (part.began, part.ended);
        super::phase::hand_in_span(&root, (&feature, f.tasks()), &name, span, part.cpu, 0);
    }
    super::phase::hand_in_line(&root, (&feature, f.tasks()), step, began, code);
}

// One step timed whose end may be a refusal to say: its line's code is 0, the refusal's own, or 1 where the step failed with an
// error.
fn lined<T>(
    f: &Found,
    step: &str,
    go: impl FnOnce() -> Result<Result<T, Reply>, String>,
) -> Result<Result<T, Reply>, String> {
    let began = karo_os::cpu::began();
    let done = go();
    let code = done
        .as_ref()
        .map_or(1, |d| d.as_ref().map_or_else(|r| r.code, |_| 0));
    stepped(f, step, began, code);
    done
}

// The `lane-start` line, written by the binary once the lane's runner start returned: `args` are the hand-in's (`--hand-in <tasks>
// <feature>`), and `started` says whether a hand-in ended with its commit where the lane serves hand-ins. Nothing is written
// otherwise, nor for a landing's arguments.
pub fn lane_started(args: &[String], cwd: &Path, began: SystemTime, started: bool) {
    if let (true, [flag, tasks, feature, ..]) = (started, args) {
        if flag == "--hand-in" {
            after_end((tasks, feature), cwd, "lane-start", began);
        }
    }
}

// The line of a step past the hand-in's `end`: `step` of the hand-in of `tasks` of `feature`, as its arguments name them, `began` its start.
fn after_end((tasks, feature): (&str, &str), cwd: &Path, step: &str, began: SystemTime) {
    let tasks = karo_gate_task_tree::builder_tree::task_list(tasks);
    let root = karo_text::env::Rooted::process(cwd);
    let feature = log_feature(cwd, feature);
    super::phase::hand_in_line(&root, (&feature, &tasks), step, began, 0);
}

// A hand-in under way: the tree found, its scratch commit and its base, and where its files are.
struct Hand<'a> {
    f: &'a Found,
    tree: PathBuf,
    files: PathBuf,
    key: String,
    sha: String,
    // The first scratch commit: the tree as its builder held it, before any base was laid under it. `late::seen` reads its
    // tasks.md, since a resume whose base moved, or a lost swap's carry, commits the work again on a base the builder never saw.
    held: String,
    base: String,
    // The base this run last wrote the generated records on, "" until written (`generated.rs`).
    listed: String,
    // What the run's last `claims rekey` said of a failure, "" where it went through or none was asked (`generated.rs`): a lost swap's
    // carry may ask none, and the failure still stands.
    unmoved: String,
    // What the write of the ledger rows said, once this run has written them (`rows.rs`).
    rows: Option<String>,
    // How many times a lost swap of `staging` was carried onto its new tip in this run.
    tries: usize,
    // Whether the work standing applied is a carried commit's, its first pass already answered.
    carried: bool,
    // What the resolver named on the resume.
    named: Named<'a>,
}

impl Hand<'_> {
    // The tree's build cache, under the hand-in's `HOME`; none where it was given no home.
    fn cache(&self) -> Option<PathBuf> {
        let home = Path::new(self.named.home);
        (!self.named.home.is_empty())
            .then(|| builder_pool::cache(&home.join(".cache/l7r-cargo-target"), &self.tree))
    }

    // Each source that a checkout wrote again as its last build read it given the time it had then.
    fn times_back(&self) {
        if let Some(cache) = self.cache() {
            built_times::put_back(&self.tree, &cache);
        }
    }

    fn file(&self, ext: &str) -> PathBuf {
        self.files.join(format!("{}.{ext}", self.key))
    }

    fn short(sha: &str) -> &str {
        sha.get(..10).unwrap_or(sha)
    }

    // The rules' resolved list written beside the base file, one `path (rule)` line each, for a resume's end to read.
    fn ruled(&self, resolved: &[String]) -> Result<(), String> {
        let list = resolved.join("\n") + "\n";
        io(std::fs::write(self.file("resolved"), list))
    }

    // `these` added to the resolved list, each once: the refs.json files the hand-in itself regenerated.
    fn noted(&self, these: &[String]) -> Result<(), String> {
        let mut list = lines(&std::fs::read_to_string(self.file("resolved")).unwrap_or_default());
        let before = list.len();
        for line in these {
            if !list.contains(line) {
                list.push(line.clone());
            }
        }
        if list.len() == before {
            return Ok(());
        }
        self.ruled(&list)
    }

    // The hand-in undone where nothing of it is to resume: the tree back at the scratch commit's content, HEAD at its old base,
    // the work uncommitted, the scratch refs and files deleted.
    fn undo(&self) -> Result<(), String> {
        must(&self.tree, &["checkout", "-q", "-f", "--detach", &self.sha])?;
        must(&self.tree, &["reset", "-q", &format!("{}^", self.sha)])?;
        self.times_back();
        self.spent()
    }

    // The scratch refs and this tree's hand-in files deleted (step 8, and wherever the hand-in ends with nothing to resume).
    fn spent(&self) -> Result<(), String> {
        for task in self.f.tasks() {
            git(
                &self.tree,
                &["update-ref", "-d", &scratch_ref(self.f.feature(), task)],
            )?;
        }
        let _ = std::fs::remove_dir_all(&self.files);
        Ok(())
    }
}

// What the resolver names on the resume for the verified end to hold: `MOVED=`, each file whose change it moved into another, as
// `<file>=<to>` (`relocated.rs`); `RULED=`, the round arbiter's trigger whose ruling names the files dropped because the base holds
// their change already (`waived.rs`); `REVERTED=`, the base's reverts that took out the code a change edits (`reverted.rs`).
// `bring` asks for the work to be left on `staging`'s tip with no hand-in (`onto_staging.rs`). `home` is the
// hand-in's `HOME`, whose transcripts its ledger rows and its feature report are priced from. `model` is what its commit's co-author
// trailer names (`builder_done::session_model`), empty for the plain `Claude`.
#[derive(Clone, Copy, Default)]
pub struct Named<'a> {
    pub moved: &'a str,
    pub ruled: &'a str,
    pub reverted: &'a str,
    pub bring: bool,
    pub home: &'a str,
    pub model: &'a str,
}

// [`run_named`] with no ruling named: the tests' door.
#[cfg(test)]
pub fn run(
    args: &[String],
    cwd: &Path,
    (msg, guard, moved): (&str, &str, &str),
    first: FirstPass,
) -> Reply {
    let named = Named {
        moved,
        ..Named::default()
    };
    run_named(args, cwd, (msg, guard), named, first)
}

// The hand-in, `named` what its resolver named on the resume.
pub(super) fn run_named(
    args: &[String],
    cwd: &Path,
    (msg, guard): (&str, &str),
    named: Named,
    first: FirstPass,
) -> Reply {
    let began = karo_os::cpu::began();
    let words = Words {
        msg,
        guard,
        model: named.model,
    };
    let mut f = match builder_done::found(args, cwd, words) {
        Ok(f) => f,
        Err(refusal) => return refusal,
    };
    // what its tasks' CLEAR plan sections name as built here is ticked with them, as `ALSO=`'s tasks are
    section_built::named(&mut f);
    // a task of another feature that no tick here could close is refused before anything is done
    if let Some(refusal) = also_elsewhere::refused(&f) {
        return refusal;
    }
    closing::named(&mut f);
    stepped(&f, "found", began, 0);
    // a make task-add still writing in the tree is waited for, and none begins to until this run ends, so none is taken half checked
    let filings = match karo_gate_task_add::task_add::in_flight::hold(f.tree()) {
        Ok(held) => held,
        Err(why) => return said(format!("hand-in: refused - nothing done: {why}\n"), 2),
    };
    // a builder's scratch files are set aside for the whole run, said, and put back at its end
    // PROCESS: BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside
    let scratch = match scratch::set_aside(f.tree()) {
        Ok(scratch) => scratch,
        Err(why) => return said(format!("hand-in: refused - nothing done: {why}\n"), 2),
    };
    // the work is a commit before anything is done with it, so it survives whatever stops this run
    let work = match kept_work::keep(&f) {
        Ok(work) => work,
        Err(why) => {
            return said(
                format!(
                    "hand-in: refused - nothing done, the work not yet kept as a commit: {why}\n"
                ),
                2,
            )
        }
    };
    // a batch's fix-up is no hand-in of the queue: one commit moved onto the batch's ref (`fixup.rs`)
    let stays = named.bring.then(|| onto_staging::refused(&f)).flatten();
    let done = if let Some(refusal) = stays {
        Ok(refusal)
    } else if let Some(judged) = light::judged(&f, named.bring).transpose() {
        judged
    } else if fixup::is(&f) {
        fixup::handed(&f, first)
    } else if integrate::is(&f) {
        // a repair of a merge or a revert on `staging`: its own commit there, its base the repair's (`integrate.rs`)
        integrate::handed(&f)
    } else {
        handed(&f, first, (named, work.as_deref()))
    };
    let mut done = done.unwrap_or_else(|why| said(format!("hand-in: {why}\n"), 2));
    let told = scratch.said();
    drop(filings);
    drop(scratch);
    if done.code == 0 {
        done.stdout.insert_str(0, &told);
        if !named.bring {
            kept_work::spent(&f);
        }
    } else {
        done.stderr.insert_str(0, &told);
        done.stderr += &kept_work::said(&f, work.as_deref());
    }
    stepped(&f, "end", began, done.code);
    done
}

// The hand-in of a task's work, `kept` its commit where this run made one ([`kept_work::keep`]).
fn handed(
    f: &Found,
    first: FirstPass,
    (named, kept): (Named, Option<&str>),
) -> Result<Reply, String> {
    let began = karo_os::cpu::began();
    let tree = f.tree().to_path_buf();
    let key = ref_name(f.feature(), &f.tasks()[0]);
    let files = git_dir(&tree)?.join(FILES);
    let scratch = format!("{REFS}{key}");
    let (rc, standing) = git(&tree, &["rev-parse", "-q", "--verify", &scratch])?;
    let mut hand = Hand {
        f,
        tree,
        files,
        key,
        sha: standing.trim().to_owned(),
        held: String::new(),
        base: String::new(),
        listed: String::new(),
        unmoved: String::new(),
        rows: None,
        tries: 0,
        carried: false,
        named,
    };
    if rc == 0 {
        stepped(f, "ready", began, 0);
        return resume(&mut hand, &scratch, first, kept);
    }
    // the commits since the tree's base (a carry by hand) are the hand-in's too, put back on a refusal
    let folded = since_base::fold(f, &hand.tree)?;
    hand.held = onto_staging::remembered(&hand);
    let clean = named.bring && must(&hand.tree, &["status", "--porcelain"])?.is_empty();
    let unready = if clean {
        None
    } else if named.bring {
        f.unfit()
    } else {
        unready(f, (&hand.tree, kept))?
    };
    stepped(f, "ready", began, if unready.is_some() { 2 } else { 0 });
    if let Some(why) = unready {
        since_base::unfold(&hand.tree, folded.as_deref())?;
        return Ok(said(why, 2));
    }
    let now = base_now(f, &hand.tree);
    if !matches!(now, Ok(Ok(_))) {
        since_base::unfold(&hand.tree, folded.as_deref())?;
    }
    hand.base = match now? {
        Ok(now) => now,
        Err(refusal) => return Ok(refusal),
    };
    if clean {
        return onto_staging::moved_clean(&hand);
    }
    // commits folded into the work are not in the commit it was kept in
    scratched(&mut hand, first, kept.filter(|_| folded.is_none()))
}

// Why the tree's work may not be handed in as it stands, its scratch commit not yet made.
fn unready(f: &Found, (tree, kept): (&Path, Option<&str>)) -> Result<Option<String>, String> {
    // the work was read whole as it was kept, and the tree is not looked at again to judge it
    let read = kept.map(|sha| kept_work::tree_of(tree, Some(sha)));
    by_reading(tree, read.transpose()?.as_deref(), || {
        let why = f.unready().or_else(|| procedure::refused(f, tree, kept));
        why.map_or_else(|| confirmed::refused(tree, kept), |why| Ok(Some(why)))
    })
}

// `f` run with `read`, git's tree of all that `tree` holds, in place of each look at its files: a `git status` or a `git diff` against the
// work tree looks at some 47,000 of them, and a hand-in asked one or the other 18 times. For a step that writes nothing in the tree
// before it reads; none read leaves each look as it was.
fn by_reading<T>(tree: &Path, read: Option<&str>, f: impl FnOnce() -> T) -> T {
    match read {
        Some(read) => karo_base::untracked::given(&format!("{read} {}", tree.display()), f),
        None => f(),
    }
}

// Steps 3 and 4: the tree's work, uncommitted on its HEAD, committed as the scratch commit and placed on `hand.base`. A resume
// whose base moved comes through here again, its HEAD the base it stopped on and its work as the builder resolved it. `work` is the commit the
// run began by keeping the work in, none where that is not all of it.
fn scratched(hand: &mut Hand, first: FirstPass, work: Option<&str>) -> Result<Reply, String> {
    let f = hand.f;
    let began = karo_os::cpu::began();
    io(std::fs::create_dir_all(&hand.files))?;
    let message = hand.file("message");
    io(std::fs::write(&message, f.message()))?;
    let made = match kept_scratch(&hand.tree, work) {
        Ok(Some(sha)) => Ok(sha),
        Err(why) => Err(why),
        Ok(None) => {
            staging::all(&hand.tree)?;
            scratch_commit(&hand.tree, &message.to_string_lossy())
        }
    };
    hand.sha = match made {
        Ok(sha) => sha,
        Err(why) => {
            must(&hand.tree, &["reset", "-q"])?;
            let _ = std::fs::remove_dir_all(&hand.files);
            return Ok(said(format!("hand-in: git commit failed in {} - nothing committed, nothing left staged, the tree still held:\n{why}\n", hand.tree.display()), 1));
        }
    };
    if hand.held.is_empty() {
        hand.held.clone_from(&hand.sha);
    }
    f.part("scratch", began);
    // the tree still holds what its builder last built: the times its sources have are kept across the checkouts from here on
    if let Some(cache) = hand.cache() {
        built_times::note(&hand.tree, &cache, &hand.sha);
    }
    // a step that fails past the scratch commit undoes it: left on HEAD with no ref (a hook of the repository can veto the ref),
    // the next run could find nothing to commit, since not every tree's commits are folded back into the work (`since_base.rs`)
    let applied = placed(hand);
    staged::stopped(f, &applied);
    let unverified = !matches!(applied, Ok(Applied::Verified { .. }));
    stepped(f, "apply", began, i32::from(unverified));
    match applied {
        Ok(applied) => outcome(hand, applied, first),
        Err(why) => {
            let late = late_edit(hand);
            hand.undo()?;
            Err(format!(
                "{why} - the work is back in the tree uncommitted, on its old base{late}"
            ))
        }
    }
}

// An edit made since the work was kept is what a checkout refuses to write over, and the way back would drop it: it is kept as a commit,
// and this says where. Once HEAD has moved to the base, what differs is the half-made apply and no edit, and the kept work stands as it is.
fn late_edit(hand: &Hand) -> String {
    let at_work = must(&hand.tree, &["rev-parse", "HEAD"]).is_ok_and(|head| head == hand.sha);
    if at_work && matches!(kept_work::keep(hand.f), Ok(Some(_))) {
        let at = format!("{}{}", kept_work::WORK, hand.key);
        return format!(", and an edit made while this ran stands in {at}");
    }
    String::new()
}

// The commit `work` that the run began by keeping the work in made the scratch commit: HEAD moved to it, and the index it was written
// from made the tree's own. None where there is no such commit, it holds no change, or its index is gone; the tree is then staged and
// committed ([`scratch_commit`]). The tree is not looked at again. What is written in it after the work was kept is in neither: it stands
// uncommitted and is staged with the rest once the work is applied, as an edit made after the staging always was.
fn kept_scratch(tree: &Path, work: Option<&str>) -> Result<Option<String>, String> {
    let Some(sha) = work else {
        return Ok(None);
    };
    let of = |rev: &str| must(tree, &["rev-parse", &format!("{rev}^{{tree}}")]);
    if of(sha)? == of("HEAD")? || !kept_work::staged(tree) {
        return Ok(None);
    }
    must(tree, &["update-ref", "--no-deref", "HEAD", sha])?;
    Ok(Some(sha.to_owned()))
}

// What stands staged in `tree` committed on its HEAD with the message at `message`, and HEAD moved to it: the commit. `git commit` and a
// checkout that detaches would each look at every file of the tree again, which the staging has just done. HEAD is moved alone, off the
// task branch it may stand on, so that the branch moves only by the hand-in's own commit. No hook runs: the commit is thrown away, and its
// files are formatted once, at the commit that stays.
fn scratch_commit(tree: &Path, message: &str) -> Result<String, String> {
    let files = must(tree, &["write-tree"])?;
    if files == must(tree, &["rev-parse", "HEAD^{tree}"])? {
        return Err("nothing to commit, the tree holds no change".to_owned());
    }
    let sha = must(tree, &["commit-tree", &files, "-p", "HEAD", "-F", message])?;
    must(tree, &["update-ref", "--no-deref", "HEAD", &sha])?;
    Ok(sha)
}

// The scratch refs and the base file written, and the scratch commit, where the tree stands, applied onto the base.
fn placed(hand: &Hand) -> Result<Applied, String> {
    let began = karo_os::cpu::began();
    confirmed::applied(hand);
    for task in hand.f.tasks() {
        let name = scratch_ref(hand.f.feature(), task);
        must(&hand.tree, &["update-ref", &name, &hand.sha])?;
    }
    io(std::fs::write(hand.file("held"), &hand.held))?;
    io(std::fs::write(hand.file("base"), &hand.base))?;
    hand.f.part("detach", began);
    let began = karo_os::cpu::began();
    let applied = apply_onto(&hand.tree, &hand.sha, &hand.base, false);
    hand.times_back();
    hand.f.part("pick", began);
    applied
}

// What a resume's reading of its stop came to: refused, or its work's apply as it stands now.
enum Resumed {
    Refused(Reply),
    Ended(Applied),
}

// Step 5's reading of the stop: the base file and HEAD, the paths still unmerged resolved by their rules, the work's end asked
// again.
fn resumed(hand: &mut Hand, scratch: &str) -> Result<Resumed, String> {
    let base = std::fs::read_to_string(hand.file("base")).unwrap_or_default();
    // a stop may hold no held file: the scratch commit that stands is then taken for the first
    let held_text = std::fs::read_to_string(hand.file("held")).ok();
    hand.held = held_text
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| hand.sha.clone());
    let head = must(&hand.tree, &["rev-parse", "HEAD"])?;
    if base.is_empty() || head != base {
        return Ok(Resumed::Refused(said(format!("hand-in: refused - nothing done: {scratch} stands (a hand-in's scratch commit, {}), but this tree did not leave it or is no longer on its base - its work is kept there: take what you need of it (`git show {scratch}`), then `git update-ref -d {scratch}` and run this again\n", Hand::short(&hand.sha)), 2)));
    }
    hand.base = base;
    // the work as it was applied, in the features' new layout where the base has it; `hand.sha` stays the builder's
    let laid = relaid::onto(&hand.tree, &hand.sha, "HEAD")?;
    let unmerged = lines(&git(&hand.tree, &["diff", "--name-only", "--diff-filter=U"])?.1);
    let mut kept = lines(&std::fs::read_to_string(hand.file("resolved")).unwrap_or_default());
    if !unmerged.is_empty() {
        match resolve_all(&hand.tree, &unmerged, &laid, Form::NoCommit)? {
            Err(stops) => return Ok(Resumed::Ended(Applied::Conflict(stops))),
            Ok(paths) => kept.extend(paths),
        }
    }
    // each decision's list the work changed, written from the tree as resolved and not compared with the work's own
    kept.extend(super::carry::anew(&hand.tree, &laid)?);
    // each file whose change its resolver moved into another and named, held as a rule-resolved one
    kept.extend(relocated::named(&hand.tree, &laid, hand.named.moved)?);
    // each file of the work the round arbiter's ruling names as dropped, its change being the base's already
    let homes = waived::homes(hand.f);
    kept.extend(waived::named(&hand.tree, &laid, &homes, hand.named.ruled)?);
    kept.extend(reverted::named(&hand.tree, &laid, hand.named.reverted)?);
    let end = ended(verified(&hand.tree, &laid, &kept)?, kept);
    Ok(Resumed::Ended(end))
}

// Step 5: a standing hand-in resumed in the tree that left it, `work` the commit this run began by keeping it in. There is none where a
// path stood unmerged ([`kept_work::keep`]), and only such paths are written by the rules here, so one that stands holds the work as resolved.
fn resume(
    hand: &mut Hand,
    scratch: &str,
    first: FirstPass,
    work: Option<&str>,
) -> Result<Reply, String> {
    let began = karo_os::cpu::began();
    // read before the rules resolve what they can: what they write is no edit of the builder's
    // work only brought onto `staging` is not handed in: it is compiled after, and the hand-in asks its green then
    let untested = if hand.named.bring {
        None
    } else {
        confirmed::edited(hand)?
    };
    let read = resumed(hand, scratch);
    let code = match &read {
        Ok(Resumed::Refused(r)) => r.code,
        Ok(Resumed::Ended(Applied::Verified { .. })) => 0,
        _ => 1,
    };
    stepped(hand.f, "resume", began, code);
    let end = match read? {
        Resumed::Refused(reply) => return Ok(reply),
        Resumed::Ended(end) => end,
    };
    if !matches!(end, Applied::Verified { .. }) {
        return outcome(hand, end, first);
    }
    if let Some(why) = untested.or_else(|| procedure::refused(hand.f, &hand.tree, None)) {
        return Ok(said(why, 2));
    }
    // the work stands resolved and verified on the base this hand-in stopped on, and a commit there is stale on arrival where the
    // base moved while the builder resolved.
    let now = match base_now(hand.f, &hand.tree)? {
        Ok(now) => now,
        Err(refusal) => return Ok(refusal),
    };
    // a work the old base already holds whole has nothing to move: `committed` says so
    if now == hand.base || must(&hand.tree, &["status", "--porcelain"])?.is_empty() {
        return outcome(hand, end, first);
    }
    let moved = format!("hand-in: the base moved since this hand-in stopped ({} -> {}): the work as it stands resolved is applied again onto the base as it is now, and only what is new there is left to resolve\n", Hand::short(&hand.base), Hand::short(&now));
    // the stop's refs and files go, and the tree is as a fresh hand-in finds one: its HEAD the old base, the resolved work uncommitted
    hand.spent()?;
    hand.base = now;
    let mut reply = scratched(hand, first, work)?;
    let told = if reply.code == 0 {
        &mut reply.stdout
    } else {
        &mut reply.stderr
    };
    told.insert_str(0, &moved);
    Ok(reply)
}

// What an apply (or a resume's end) came to ([`ended_at`]), what a stop leaves in the tree kept for its resume (`confirmed.rs`).
fn outcome(hand: &mut Hand, applied: Applied, first: FirstPass) -> Result<Reply, String> {
    let done = ended_at(hand, applied, first)?;
    if done.code != 0 {
        confirmed::leave(hand)?;
    }
    Ok(done)
}

// ... said; a verified one on to the commit.
fn ended_at(hand: &mut Hand, applied: Applied, first: FirstPass) -> Result<Reply, String> {
    let began = karo_os::cpu::began();
    let (tree, base) = (
        hand.tree.display().to_string(),
        Hand::short(&hand.base).to_owned(),
    );
    let again = rerun(hand);
    match applied {
        Applied::Verified { resolved, .. } => {
            hand.ruled(&resolved)?;
            if hand.named.bring {
                return Ok(settled(hand.f, began, onto_staging::left(hand)?));
            }
            committed(hand, first, began)
        }
        Applied::Conflict(stops) => Ok(settled(hand.f, began, said(format!("hand-in: STOPPED - nothing committed: the work is applied onto {tree}'s base {base} uncommitted, with a conflict no rule resolves: {} - resolve by hand each path not marked \"its rule would resolve it\" and `git -C {tree} add -- <path>` it (those marked are resolved by their rule when this runs again); the work is kept at {REFS}{}; then run it again: {again}\n", stops.join(", "), hand.key), 2))),
        Applied::Refused(why) => {
            hand.undo()?;
            Ok(settled(hand.f, began, said(format!("hand-in: refused - nothing applied: {why}; the work is back in the tree uncommitted, on its old base\n"), 2)))
        }
        Applied::NotVerified { fails, resolved } => {
            // kept for the resume, which asks the end again with this list
            hand.ruled(&resolved)?;
            Ok(settled(hand.f, began, said(format!("hand-in: NOT VERIFIED - nothing committed: the work is applied onto {tree}'s base {base} uncommitted, but:\n  {}\nmend it in the tree, then run it again: {again}\n", relocated::told(&fails) + &reverted::told(&hand.tree, &hand.sha, &fails)?), 1)))
        }
    }
}

// The `settle` line of an apply's outcome said without a commit, its code the reply's.
fn settled(f: &Found, began: SystemTime, reply: Reply) -> Reply {
    stepped(f, "settle", began, reply.code);
    reply
}

mod already_built;
mod also_elsewhere;
use already_built::{built, Close};
mod based;
mod changed;
mod claims_owed;
mod closing;
use based::base_now;
mod committed;
use committed::committed;
mod confirmed;
// the one reading of what a message completes, which `make builder-next`'s owed tick uses too, so that the two never disagree
pub use karo_queue::builder_queue::policy::completes::ticked as completed;
mod copied;
mod fixup;
mod formatted;
pub use fixup::lane_pass;
pub mod foreseen;
mod generated;
mod integrate;
mod kept_times;
mod kept_work;
mod late;
mod light;
mod page;
mod past_filing;
pub(super) mod plan;
mod procedure;
mod process_exits;
mod record;
use record::record_refusal;
mod onto_staging;
pub use onto_staging::{asked as onto_staging_asked, crates_of};
mod others;
mod own_check;
mod own_tick;
mod relocated;
mod rerun;
mod reverted;
use rerun::rerun;
mod rows;
mod scratch;
mod section_built;
mod since_base;
mod staged;
mod staging;
mod trial;
mod unclosed;
mod unreviewed;
mod waiting;
mod waived;

#[cfg(test)]
pub mod tests;
