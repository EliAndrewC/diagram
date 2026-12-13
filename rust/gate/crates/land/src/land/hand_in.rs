//! `l7r-gate land --hand-in <tasks> <feature>` (feature 461 T07, plan D3): a builder's end that lands its work on WHERE WORK LANDS,
//! not on the base its tree was handed out at - so the conflicts with work landed since, and the bookkeeping the landing's first pass
//! asks (T08), are the builder's to answer in its own tree, where they cost the coordinating session a turn each before (the night of
//! 2026-11-26/27: 19 of 50 landings refused before a gate, 15 carry conflicts, spec "Why").
//!
//! In the builder's pool tree, as `make builder-done` finds it (`l7r_gate_task::builder_done::found`; `MSG` and `GUARD` from the
//! environment):
//!
//! 1. today's refusals are asked (`Found::unready`: an unfinished operation, an unmerged path, a conflict's markers, nothing to
//!    commit, a guard file with no `GUARD=`, the task's earlier done commit not yet carried
//!    and not built on by the tree's handout, 461 T09), nothing done on any;
//! 2. the base is found FIRST - the knob `hand-in-base` (a GUESS knob, `docs/process/audits/hand-in-base.md`, read by [`base`] from the
//!    clone's switch record, `l7r_shared::tiers::hand_in_base`, 461 T22 and T130): `origin` (the default since T22, phase 2) `origin/main` after `git fetch
//!    origin`, `clone` (phase 1) the clone's HEAD, `staged` `staging`'s tip (461 T133, plan D17: [`staged`], where a build half's
//!    base is its own tree's HEAD, kept off `staging`) - but a tree the registry records started at `develop` goes onto `staging`
//!    whatever the knob says ([`followed`], plan D18 and D24's way-back row) - so a fetch that fails refuses with nothing done (the
//!    plan's step 3 fetches after the scratch commit; fetching first changes nothing else and leaves no scratch commit to undo). The
//!    fetch is asked only for `origin`: in phase 1 nothing reads `origin/main`, and the clone's HEAD is in the shared object store;
//! 3. the work is committed as a SCRATCH commit on the tree's HEAD, kept at `refs/l7r/hand-in/<feature>-<task>` (one ref a task, as
//!    the done refs), the base's sha written to `<the tree's git dir>/l7r-hand-in/<feature>-<first task>.base`;
//! 4. the tree is detached at the base and the scratch commit applied with T05's no-commit carry (`carry::apply`, the carry's rules
//!    whole). Each outcome:
//!    - verified: the rules' resolved list written beside the base file (`.resolved`, one `path (rule)` line each) and on to step 5;
//!    - a conflict no rule resolves: the tree LEFT with it, every path named, those a rule resolves marked so; the builder resolves
//!      the others, `git add`s them and runs `make builder-done` again;
//!    - refused before anything was applied, or a git step past the scratch commit failing (a scratch ref refused): the tree put
//!      back - at the scratch commit's content, HEAD at its old base, the work uncommitted - and the scratch ref deleted, so
//!      nothing is done;
//!    - applied and not verified: said, the rules' resolved list written as a verified apply's is (461 T39: the resume asks the
//!      end again, and only the list tells a file a rule resolved back to the base's text from one missing), the tree left so, the
//!      next run resuming;
//! 5. (the RESUME, where the scratch ref stands) the paths still unmerged go through the carry's rules (`resolve_all`: after a
//!    conflict nothing was resolved, all or none, so a path its rule resolves is resolved here, never by hand), what they resolve is
//!    added to the `.resolved` list, and the no-commit form's end (`verified`) is asked again with that list as `kept` - the list is
//!    what tells a file a rule resolved back to the base's own text from one missing (T05). The tree's HEAD is the base it stopped
//!    on, and the stop is finished there. A scratch ref with no base file in this tree, or a tree no longer at that base, is
//!    another tree's or a stale one, refused with its `git update-ref -d`, never resumed.
//!    A file whose change its resolver MOVED into another (the base's side taken whole, the base having moved that code) is named
//!    `MOVED="<file>=<to>"` on the resume and held as a ruled one (477 T90, `relocated.rs`).
//!    THEN THE BASE IS READ AGAIN (461 T146; [`base_now`], step 2's own reading, so whatever the knob `hand-in-base` names): a resume that
//!    ends verified on a base that is no longer the hand-in base - other work landed while the builder resolved - is not committed
//!    there. The work as it stands resolved is committed as a NEW scratch commit on the old base (the first left unreferenced, as
//!    step 8 leaves one), the refs and the base file moved to it, and step 4 run again onto the base as it is now: the builder
//!    resolves only what is new, the reply's first line saying the base moved. A run that still stops (a conflict, an end not
//!    verified) asks no fetch; a fetch that fails refuses with the stop standing. WHY: before T146 a resume never read the base
//!    again, so 461 T101 (2026-11-28), resolved on 3a02076f82 while T77/T79, T124 and T107 landed, was handed in on that base
//!    with `origin/main` at 5fc9ae9bc6, and the lane's carry met three of its files again and a test of T77's;
//! 6. everything staged, a conflict's markers in a staged file refused; the first pass - T06's hand-in mode ([`Pass::HandIn`], D4),
//!    wired in at [`FirstPass`] by 461 T08 ([`first_pass`]): a landing rooted at the tree, asked with the tree detached at the base,
//!    HEAD the base, the work applied, the commit's subject its note - asked, a refusal printing every reason with its fixing command
//!    and committing nothing - the next run resumes at step 5. The tree's builder's kind, from its brief's line of the pool's log
//!    (`Found::kind`, 461 T44), says what the plan section owes: a build half's asks of it are put off ([`section_of`]), its
//!    feature-close check with them (461 T60); a measurement owes its section as a fix does, and its record under
//!    `docs/records/measurements/` beside it (461 T75). A hand-in given `ARBITER_FIX=` (with `NOTE=` and `TEST=`) first keeps that
//!    round-arbiter tooling fix pending on its task ([`pass_with`], 461 T144), so the pass does not hold on it. AT `staged` NO
//!    FIRST PASS IS ASKED (462 T592, the GM 2026-11-29): only the Decisions list, a measurement's record, the spec files' lint and
//!    the audit register's delta check (474 T40, `audit_register.rs`) ([`pass`]); its
//!    checks are the develop-to-main promotion's, the landing's own first pass;
//! 7. EVERYTHING staged again (`git add -A`: the verified end reads the working tree, not the index, T05; and the records a clear
//!    first pass writes into the tree go into the commit with the work, D4) and committed with the scratch
//!    commit's message (`git commit -C`), its parent the base; a base already holding every change hands nothing in, said with the
//!    release to run, the scratch ref deleted;
//!    AT `staged` the commit then moves `staging` by the swap, a lost swap carried onto the new tip ([`staged`], D17 step 4);
//! 8. the commit kept as `make builder-done` keeps one (`Found::kept`: the done ref, the `done` line with `"handed_in": true` and
//!    its `base` (461 T133), the
//!    tree released, the next dispatch printed and `handed in to the lane (make lane for its place)` where `make land`'s line stood,
//!    461 T08), then the scratch refs and this tree's hand-in files deleted.
//!
//! A BATCH'S FIX-UP IS ONE STEP OF THIS (461 T155, `hand_in/fixup.rs`): the tree of a builder briefed as `fixup` hands in ONE commit
//! on the batch as carried, moved onto `refs/l7r/batch/<id>` - no base read, no apply, no done ref; the first pass is asked of it
//! as of every hand-in (FR-002), in its delta-wide form over the fix-up's own delta ([`pass`], `Land::fixup_refusals`).
//!
//! A STAGED SETTING'S INTEGRATE REPAIR IS ITS OWN STEP TOO (464 T03, `hand_in/integrate.rs`): a builder briefed for a `why` `main`
//! or `why` `revert` entry commits onto its tree's HEAD, `staging`'s tip as handed out - a taking's conflict as a MERGE commit whose
//! second parent is the entry's tip of main - and moves `staging` by the swap; its base is read from the repair, never from the
//! registry's start or the knob, and no done ref is kept.
//!
//! No history is rewritten: the scratch commit is never moved or amended, only left unreferenced once its work is committed again
//! on the base.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_gate_task::builder_done::{self, Found};
use l7r_gate_task::builder_tree;
use l7r_gate_task::tick::Section;
use l7r_shared::builder_pool::{self, Base};
use l7r_shared::builder_queue::{repairs, task_refs};
use l7r_shared::guards::conflict_marker_hooks::has_conflict;
use l7r_shared::tiers;

use super::carry::apply::{apply, ended, verified, Applied};
use super::carry::{resolve_all, Form};
use super::unfinished::{git, git_dir, lines};
use super::{Land, Pass};

/// Where a hand-in's scratch commit is kept while it stands (data-model.md, "Refs").
pub(super) const REFS: &str = "refs/l7r/hand-in/";
/// The directory of the tree's own git directory holding a standing hand-in's base and its rules' resolved list.
const FILES: &str = "l7r-hand-in";

/// What the first pass is asked over (D3 step 4): the tree as applied, the base it stands detached at, the feature and every task of
/// the hand-in, and the note its tick check is asked with - the commit's subject, since a hand-in takes no `NOTE=` (the tick check reads
/// a note only to refuse an empty one and, at `landed=true`, never asked here, a "landed" one).
pub(super) struct Asked<'a> {
    pub tree: &'a Path,
    pub base: &'a str,
    pub feature: &'a str,
    pub tasks: &'a [String],
    pub note: &'a str,
    /// The commit's whole message, whose `Decisions:` list a review tier past the builder's asks for ([`decisions`], 461 T171).
    pub message: &'a str,
    /// The kind the tree's builder was briefed as (`Found::kind`, 461 T44), "" where no brief names one.
    pub kind: &'a str,
    /// Whether the hand-in runs at `hand-in-base` `staged`, where it asks no first pass ([`pass`], 462 T592).
    pub staged: bool,
}

/// WHAT A BUILDER'S KIND OWES OF ITS PLAN SECTION AT HAND-IN (461 T44): a build half's section is its closing half's to write, so
/// it hands in with the section's asks and the feature-close check put off, its closing half's to answer ([`Section::Closing`], 461
/// T60); every other kind owes it, as a landing does. A MEASUREMENT OWES IT TOO (461 T75): it was put off here while the landing's
/// tick still asked it, so 462 T278's batch stopped at the tick on its stub (2026-11-28) and a closing half was sent to write it;
/// the measurement now writes it and has it reviewed before it hands in, and a stub is refused here, where its builder answers it.
/// The kind is read from the pool's log, written by `make builder-brief`, never named by the builder.
pub(super) fn section_of(kind: &str) -> Section {
    if kind == "build-half" {
        Section::Closing
    } else {
        Section::Owed
    }
}

/// The first pass's seam (D3 step 4): each reason it refuses the applied tree, with its fixing command.
pub(super) type FirstPass<'a> = &'a dyn Fn(&Asked) -> Vec<String>;

/// `l7r-gate land --hand-in <tasks> <feature>`, `MSG`, `GUARD` and the arbiter's fix (`ARBITER_FIX`, `NOTE`, `TEST`) from the
/// environment, the base from the clone's switch record ([`base`], 461 T130); the first pass T06's hand-in mode (461 T08).
/// `hold` the lane's seam, through which an already-built repair is answered moot (468 T143).
pub(super) fn cli(args: &[String], cwd: &Path, hold: &dyn super::HandHold) -> Reply {
    cli_held(
        args,
        cwd,
        &|n: &str| std::env::var(n).unwrap_or_default(),
        hold,
    )
}

/// [`cli`] reading its variables from `var` (a test's own, never the process's), a repair's moot answered through `hold`.
pub(super) fn cli_held(
    args: &[String],
    cwd: &Path,
    var: &dyn Fn(&str) -> String,
    hold: &dyn super::HandHold,
) -> Reply {
    let close = Close {
        moot: &|r: &str, why: &str| hold.moot(r, why),
        report: &already_built::report,
    };
    cli_with(args, cwd, var, &close)
}

/// [`cli`] reading its variables from `var` (a test's own, never the process's), `close` what closes an already-built task.
pub(super) fn cli_with(
    args: &[String],
    cwd: &Path,
    var: &dyn Fn(&str) -> String,
    close: &Close,
) -> Reply {
    let (msg, guard) = (var("MSG"), var("GUARD"));
    // 468 T104: a task its builder found already built, withdrawn onto `staging` from its own tree (`already_built.rs`); 468 T143:
    // the feature's last box ticked, a repair answered moot
    if !var("ALREADY_BUILT").trim().is_empty() {
        return built(args, cwd, &var("ALREADY_BUILT"), &base(cwd), close);
    }
    // 468 T161: each task ALSO names, built in full by this hand-in, written into the message as its `Built here:` line
    let msg = match builder_done::also(&msg, &var("ALSO")) {
        Ok(msg) => msg,
        Err(why) => return said(why, 2),
    };
    let moved = var(relocated::VAR);
    run(
        args,
        cwd,
        (&msg, &guard, &moved),
        &base(cwd),
        &asking(fix_of(var)),
    )
}

/// The first pass as the process asks it, the fix it was given kept beside it.
pub(super) fn asking(fix: Option<Fix>) -> impl Fn(&Asked) -> Vec<String> {
    move |asked| first_pass(fix.as_ref(), asked)
}

/// THE ROUND ARBITER'S TOOLING FIX A HAND-IN CARRIES (461 T144): `make builder-done ... ARBITER_FIX="<trigger(s)>" NOTE="<what was
/// built>" TEST=<its test>` - `make arbiter-fix-done`'s own three words.
pub(super) struct Fix {
    pub triggers: String,
    pub note: String,
    pub test: String,
}

/// The fix `ARBITER_FIX` names, or none; `NOTE` and `TEST` are read only beside it (a landing's `NOTE` left in the environment is
/// nothing to a hand-in without one).
pub(super) fn fix_of(var: &dyn Fn(&str) -> String) -> Option<Fix> {
    let triggers = var("ARBITER_FIX");
    (!triggers.trim().is_empty()).then(|| Fix {
        triggers,
        note: var("NOTE"),
        test: var("TEST"),
    })
}

/// Each trigger of `fix` kept pending on the hand-in's first task, through the arbiter's own `fix done ... LANDING=` path
/// (`l7r_gate_arbiter::arbiter::pend_at_hand_in`), its files the hand-in's delta against the base - all of it staged by now.
fn pended(land: &Land, fix: &Fix, asked: &Asked) -> Result<(), String> {
    let diff = ["diff", "--cached", "--name-only", asked.base, "--"];
    let files = lines(&must(asked.tree, &diff)?);
    let at = (asked.feature, asked.tasks[0].as_str());
    fix.triggers.split_whitespace().try_for_each(|trigger| {
        let said = (fix.note.as_str(), fix.test.as_str());
        l7r_gate_arbiter::arbiter::pend_at_hand_in(&land.root, trigger, said, at, &files)
    })
}

/// THE FIRST PASS OF A HAND-IN THAT CARRIES THE ROUND ARBITER'S TOOLING FIX (461 T144): the fix is kept pending on the hand-in's
/// task BEFORE the pass is asked, so the tick check's hold of an open fix (feature 379) leaves it out as it does for a landing
/// (`fix_hold_landing`, 451 T182), and the lane's landing of the task settles it in its tick commit - the entry is the clone's, in
/// the git directory every tree of it shares. A fix that cannot be kept is the pass's one reason, nothing committed. A decision: a
/// bundle's fix is pending on its FIRST task (the hand-in's own key), and an entry stays where the pass then refuses - the rerun
/// needs no `ARBITER_FIX=` again, and it is this tree's hand-in's alone (461 T151: read here until the hand-in ends, then by the
/// landing that holds its commit; dropped where the tree is released with none).
pub(super) fn pass_with(land: &Land, fix: Option<&Fix>, asked: &Asked) -> Vec<String> {
    // a batch's fix-up keeps no done ref a landing reads a pending fix from, and its tasks are the batch's (461 T155)
    if let Some(f) = fix.filter(|_| asked.kind == repairs::FIXUP) {
        return vec![format!("ARBITER_FIX={}: a batch's fix-up carries no round arbiter's fix - it fixes the batch's coverage, lint and format and nothing else, and no landing of a task would settle the entry; run make builder-done again without ARBITER_FIX=, and hand the arbiter's fix in from a task's own tree", f.triggers.trim())];
    }
    if let Some(why) = fix.and_then(|f| pended(land, f, asked).err()) {
        return vec![format!("ARBITER_FIX={}: {why} - mend it, then run make builder-done again with ARBITER_FIX=, NOTE= and TEST=", fix.map_or("", |f| f.triggers.trim()))];
    }
    pass(land, asked)
}

/// THE BASE A HAND-IN LANDS ON (the knob `hand-in-base`; 461 T22, T130, plan D19): the land crate's one public reading, which the
/// binary's runner start asks through [`followed_base`] (464 T40). It is the CLONE'S switch record's value (`l7r_shared::tiers::hand_in_base`,
/// found from the git common directory of `cwd`, so a builder's tree at an older commit reads what the coordinator set), an unset
/// knob `origin`; a `HAND_IN_BASE=` in the environment, the knob until T130, is refused naming `make tiers`.
///
/// # Errors
/// The variable given; `cwd` in no repository; a record or a value the reader refuses, in words that name the knob's values.
pub fn base(cwd: &Path) -> Result<Base, String> {
    base_of(
        cwd,
        std::env::var(builder_pool::HAND_IN_BASE).ok().as_deref(),
    )
}

/// [`base`] with the variable's value given.
pub(super) fn base_of(cwd: &Path, var: Option<&str>) -> Result<Base, String> {
    if let Some(why) = tiers::env_refusal(var) {
        return Err(why);
    }
    tiers::hand_in_base(&common_of(cwd)?)
}

/// The first pass at hand-in as the process asks it: a landing rooted at the builder's tree - never at `cwd`, since the registry
/// finds the tree and `make builder-done` may be run from the clone - its tools where a landing's are.
pub(super) fn first_pass(fix: Option<&Fix>, asked: &Asked) -> Vec<String> {
    pass_with(&land_for(asked), fix, asked)
}

/// The landing [`first_pass`] asks: a batch's fix-up by the batch tree's own tools ([`Land::own_tools`], 477 T85) - the lane's
/// gate judges that tree by them, and the hand-in process's tools (`L7R_GATE_TREE`, the coordinator's) carry checks the batch was
/// cut without; any other hand-in by the hand-in's.
fn land_for(asked: &Asked) -> Land {
    if asked.kind == repairs::FIXUP {
        return Land::own_tools(asked.tree);
    }
    Land::new(asked.tree, &super::scripts_of(asked.tree))
}

/// T06's hand-in mode ([`Pass::HandIn`], D4) asked of `land` over the applied tree: each reason with its fixing command. A pass that
/// cannot be asked - no spec directory for the feature in the tree, or a raise - is a reason too, never a clear. No `deferred` list: an
/// owed claim with a round in flight is quiet, the landing's to wait on (phase 1 has no lane to hand it to).
pub(super) fn pass(land: &Land, asked: &Asked) -> Vec<String> {
    let found = l7r_gate_task::tick::spec_dir(asked.tree, asked.feature)
        .filter(|d| d.join("tasks.md").is_file());
    let Some(d) = found else {
        return vec![format!("no single specs/{}* directory with a tasks.md in {} - the first pass cannot be asked; name the feature as F= names it (make builder-done T={} F=<feature>)", asked.feature, asked.tree.display(), asked.tasks.join(","))];
    };
    // the pass's own Phase lines name the hand-in's first task and feature (462 T586, `Land::pass_step`)
    land.landing_tasks.replace(asked.tasks.to_vec());
    land.landing_feature.replace(super::name_of(&d));
    // the message the commit will carry, its `Occasion:` lines read by the review gate as the commit's (461 T194)
    land.pending_message.replace(asked.message.to_owned());
    // a batch's fix-up: the delta-wide part alone, no task's rows (461 T155)
    if asked.kind == repairs::FIXUP {
        return land
            .fixup_refusals(&d, asked.base)
            .unwrap_or_else(|why| vec![format!("the first pass could not be asked: {why}")]);
    }
    // AT `staged` NO FIRST PASS (462 T592, the GM 2026-11-29: "the claims gate should most certainly not be run at this builder
    // stage"): the push table, the claims gate, the record step, the task rows and the review, plan and entry gates move to the
    // develop-to-main promotion, the landing's own first pass (`make land`), which asks them all for main. What stays is the
    // commit's own: its message's Decisions list, which that promotion's review reads, and a measurement's record beside it.
    let mut reasons = if asked.staged {
        Vec::new()
    } else {
        let at = Pass::HandIn {
            base: asked.base.to_owned(),
            section: procedure::section_for(asked.kind, &d, asked.tasks),
        };
        land.cheap_refusals(&d, asked.tasks, asked.note, &at, None)
            .unwrap_or_else(|why| vec![format!("the first pass could not be asked: {why}")])
    };
    // ...but the spec files' own lint over the work's delta, seconds, which the lane's push-checks would refuse it on (462 T629)
    if asked.staged {
        reasons.extend(spec_lint::refusal(land, asked));
        // ...and the audit register's delta check, seconds, which no tier ran on the staged route (474 T40)
        reasons.extend(audit_register::refusal(land, asked));
        // ...and a wording-only section the tick would refuse, over the tree's changed paths (483 T49)
        reasons.extend(wording::refusals(asked, &d));
        // ...and the md-size bar over the .md it touches, its rolling files rolled over first, refused here and not at the lane (477 T411)
        reasons.extend(md_size::refusal(asked));
    }
    reasons.extend(record_refusal(asked));
    // ...and its message accounts for each task it names, completed or left open to a filed task (464 T69 (3))
    reasons.extend(completes::refusal(asked));
    // a repair's hand-in owes its review again where its section is the ejected change's (461 T136, D21 step 3's rule (iv))
    // ...at the tier its brief carried, as the Decisions list is asked (477 T313)
    let at_builder = decisions::tier(asked).at_builder();
    reasons.extend(review_again::refusal(asked, &d, at_builder));
    // past the builder's review tier the commit's Decisions list stands where the plan section and its review stood (461 T171)
    reasons.extend(decisions::refusal(asked));
    reasons
}

/// No first pass: nothing refused (the tests' clear pass).
#[cfg(test)]
pub(super) fn none(_: &Asked) -> Vec<String> {
    Vec::new()
}

/// A file step's error as the hand-in says it, mapped here once.
pub(super) fn io<T>(r: std::io::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.to_string())
}

fn said(stderr: String, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

/// The git common directory of the tree holding `cwd`, by the layout resolver from the files (463 T048) - no git asked.
fn common_of(cwd: &Path) -> Result<PathBuf, String> {
    l7r_shared::layout::common_dir(cwd).ok_or_else(|| {
        format!(
            "{} is in no git repository: the hand-in's base cannot be read",
            cwd.display()
        )
    })
}

/// `git -C tree args`, a step that fails only where something is badly wrong: its stdout trimmed, or what it said.
pub(super) fn must(tree: &Path, args: &[&str]) -> Result<String, String> {
    let (rc, out) = git(tree, args)?;
    if rc != 0 {
        return Err(format!(
            "git {} failed in {}: {}",
            args.join(" "),
            tree.display(),
            out.trim()
        ));
    }
    Ok(out.trim().to_owned())
}

/// The feature a hand-in's Phase lines are filed under: its spec directory's name where the tree holds one, else its key as given.
fn log_feature(tree: &Path, feature: &str) -> String {
    l7r_gate_task::tick::spec_dir(tree, feature)
        .map_or_else(|| feature.to_owned(), |d| super::name_of(&d))
}

/// One step of a hand-in's, written as its Phase line at its end (feature 462 T586; the steps and the why: `phase.rs`,
/// [`super::phase::HAND_IN`]).
/// The parts the step timed of itself (`Found::part`, 462 T604) go first, each its `<step>:<part>` line.
fn stepped(f: &Found, step: &str, began: SystemTime, code: i32) {
    let root = l7r_shared::env::Rooted::process(f.tree());
    let feature = log_feature(f.tree(), f.feature());
    for part in f.parts() {
        let name = format!("{step}:{}", part.name);
        let span = (part.began, part.ended);
        super::phase::hand_in_span(&root, (&feature, f.tasks()), &name, span, 0);
    }
    super::phase::hand_in_line(&root, (&feature, f.tasks()), step, began, code);
}

/// One step timed whose end may be a refusal to say (462 T610): its line's code 0, the refusal's own, or 1 where it raised.
fn lined<T>(
    f: &Found,
    step: &str,
    go: impl FnOnce() -> Result<Result<T, Reply>, String>,
) -> Result<Result<T, Reply>, String> {
    let began = SystemTime::now();
    let done = go();
    let code = done
        .as_ref()
        .map_or(1, |d| d.as_ref().map_or_else(|r| r.code, |_| 0));
    stepped(f, step, began, code);
    done
}

/// The `lane-start` line (feature 462 T586), written by the binary once the lane's runner start returned: `args` the hand-in's
/// (`--hand-in <tasks> <feature>`), `started` whether a hand-in ended with its commit where the lane serves hand-ins - nothing
/// written otherwise, nor for a landing's arguments.
pub fn lane_started(args: &[String], cwd: &Path, began: SystemTime, started: bool) {
    if let (true, [flag, tasks, feature, ..]) = (started, args) {
        if flag == "--hand-in" {
            let tasks: Vec<String> = tasks
                .split([',', ' '])
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
                .collect();
            let root = l7r_shared::env::Rooted::process(cwd);
            let feature = log_feature(cwd, feature);
            super::phase::hand_in_line(&root, (&feature, &tasks), "lane-start", began, 0);
        }
    }
}

/// A hand-in under way: the tree found, its scratch commit and its base, and where its files are.
struct Hand<'a> {
    f: &'a Found,
    tree: PathBuf,
    files: PathBuf,
    key: String,
    sha: String,
    /// The first scratch commit: the tree as its builder held it, before any base was laid under it - the tasks.md `late::seen`
    /// reads (477 T49: a resume whose base moved, or a lost swap's carry, commits the work again on a base the builder never saw).
    held: String,
    base: String,
    /// The knob's value this hand-in runs under.
    knob: Base,
    /// How many times a lost swap of `staging` was carried onto its new tip in this run (461 T133).
    tries: usize,
    /// Whether the work standing applied is a carried commit's, its first pass already answered (D17 step 4).
    carried: bool,
    /// `MOVED=`: each file whose change its resolver moved into another, as `<file>=<to>` (477 T90, `relocated.rs`).
    moved: &'a str,
}

impl Hand<'_> {
    fn file(&self, ext: &str) -> PathBuf {
        self.files.join(format!("{}.{ext}", self.key))
    }

    fn short(sha: &str) -> &str {
        sha.get(..10).unwrap_or(sha)
    }

    /// The rules' resolved list written beside the base file, one `path (rule)` line each, for a resume's end to read.
    fn ruled(&self, resolved: &[String]) -> Result<(), String> {
        let list = resolved.join("\n") + "\n";
        io(std::fs::write(self.file("resolved"), list))
    }

    /// The hand-in undone where nothing of it is to resume: the tree back at the scratch commit's content, HEAD at its old base,
    /// the work uncommitted, the scratch refs and files deleted.
    fn undo(&self) -> Result<(), String> {
        must(&self.tree, &["checkout", "-q", "-f", "--detach", &self.sha])?;
        must(&self.tree, &["reset", "-q", &format!("{}^", self.sha)])?;
        self.spent()
    }

    /// The scratch refs and this tree's hand-in files deleted (step 8, and wherever the hand-in ends with nothing to resume).
    fn spent(&self) -> Result<(), String> {
        for task in self.f.tasks() {
            git(
                &self.tree,
                &[
                    "update-ref",
                    "-d",
                    &format!("{REFS}{}-{task}", self.f.feature()),
                ],
            )?;
        }
        let _ = std::fs::remove_dir_all(&self.files);
        Ok(())
    }
}

pub(super) fn run(
    args: &[String],
    cwd: &Path,
    (msg, guard, moved): (&str, &str, &str),
    base: &Result<Base, String>,
    first: FirstPass,
) -> Reply {
    let base = match base {
        Ok(b) => *b,
        Err(why) => return said(format!("hand-in: refused - nothing done: {why}\n"), 2),
    };
    let began = SystemTime::now();
    let f = match builder_done::found(args, cwd, msg, guard) {
        Ok(f) => f,
        Err(refusal) => return refusal,
    };
    stepped(&f, "found", began, 0);
    // a make task-add still running in the tree: its text set aside for the whole run, named, and put back at its end (468 T36)
    let aside = match l7r_gate_task::task_add::in_flight::left_out(f.tree()) {
        Ok(aside) => aside,
        Err(why) => return said(format!("hand-in: refused - nothing done: {why}\n"), 2),
    };
    // a batch's fix-up is no hand-in of the queue: one commit moved onto the batch's ref, the first pass asked of it (461 T155, `fixup.rs`)
    let done = if fixup::is(&f) {
        fixup::handed(&f, first)
    } else if integrate::is(&f) {
        // a staged setting's `why` `main` or `revert` repair: its own commit onto `staging`, its base the repair's (464 T03, `integrate.rs`)
        integrate::handed(&f)
    } else {
        handed(&f, base, first, moved)
    };
    let mut done = done.unwrap_or_else(|why| said(format!("hand-in: {why}\n"), 2));
    let told = aside.said();
    drop(aside);
    if done.code == 0 {
        done.stdout.insert_str(0, &told);
    } else {
        done.stderr.insert_str(0, &told);
    }
    stepped(&f, "end", began, done.code);
    done
}

/// THE HAND-IN BASE AS IT IS NOW (step 2; 461 T146), the one reading a fresh hand-in and a resume share: `origin/main` after `git
/// fetch origin`, the clone's HEAD as the tree was just found, or (461 T133) `staging`'s tip - a build half's own HEAD
/// ([`staged::base`]). A fetch that fails is the refusal to say, nothing done; so is a `staging` that does not exist.
fn base_now(f: &Found, tree: &Path, base: Base) -> Result<Result<String, Reply>, String> {
    match base {
        Base::Clone => Ok(Ok(f.clone_head().to_owned())),
        Base::Origin => {
            let began = SystemTime::now();
            let (rc, out) = git(tree, &["fetch", "-q", "origin"])?;
            stepped(f, "fetch", began, rc);
            if rc != 0 {
                return Ok(Err(said(
                    format!(
                        "hand-in: refused - nothing done: git fetch origin failed in {}: {}\n",
                        tree.display(),
                        out.trim()
                    ),
                    2,
                )));
            }
            must(tree, &["rev-parse", "origin/main"]).map(Ok)
        }
        // 461 T133, plan D17 step 2: no fetch - `staging` is the clone's own ref, and nothing here reads `origin/main`
        Base::Staged => lined(f, "base", || staged::base(f, tree)),
    }
}

/// THE BASE THE TREE'S START NAMES (461 plan D18, D24's way-back row; 464's tier review f5): a tree the registry records started at
/// `develop` rests on work develop holds and `origin/main` may lack, so it hands in onto `staging` whatever the knob `hand-in-base`
/// says - and one started at `staging`'s tip (468 T49) rests on `staging` itself, so it does too; any other tree, or one the
/// registry records no start for, hands in where the knob names.
fn followed(f: &Found, knob: Base) -> Base {
    from_start(builder_pool::started(f.common(), f.tree()), knob)
}

/// [`followed`]'s rule over the start the registry records.
fn from_start(started: Option<builder_pool::Started>, knob: Base) -> Base {
    match started {
        Some(at) if at.start == "develop" || at.start == "staging" => Base::Staged,
        _ => knob,
    }
}

/// THE BASE A HAND-IN GOES TO, READ BEFORE IT RUNS (464 T40): the binary's runner start (`land_or_hand_in`) asks this, not
/// [`base`] alone, so a tree started at `develop` - handed in onto `staging` whatever the knob says ([`followed`]) - starts the
/// correctness tier's runner as the knob `staged` would. `args` the landing's (`--hand-in <tasks> <feature>`): the tree held by
/// those tasks in the clone's registry, read before the hand-in releases it; a landing's arguments, or tasks that hold no tree,
/// read the knob.
///
/// # Errors
/// [`base`]'s.
pub fn followed_base(args: &[String], cwd: &Path) -> Result<Base, String> {
    followed_base_of(
        args,
        cwd,
        std::env::var(builder_pool::HAND_IN_BASE).ok().as_deref(),
    )
}

/// [`followed_base`] with the variable's value given.
pub(super) fn followed_base_of(
    args: &[String],
    cwd: &Path,
    var: Option<&str>,
) -> Result<Base, String> {
    let knob = base_of(cwd, var)?;
    let [flag, tasks, feature, ..] = args else {
        return Ok(knob);
    };
    if flag != "--hand-in" {
        return Ok(knob);
    }
    let common = common_of(cwd)?;
    let common = common.as_path();
    let (tasks, feature) = (
        builder_tree::task_list(tasks),
        builder_tree::feature_key(feature),
    );
    let held = builder_pool::read(common)
        .into_iter()
        .find(|t| builder_tree::holds(t, &tasks, &feature));
    Ok(held.map_or(knob, |t| {
        from_start(builder_pool::started(common, &t.tree), knob)
    }))
}

fn handed(f: &Found, base: Base, first: FirstPass, moved: &str) -> Result<Reply, String> {
    let began = SystemTime::now();
    let base = followed(f, base);
    let tree = f.tree().to_path_buf();
    let key = format!("{}-{}", f.feature(), f.tasks()[0]);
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
        knob: base,
        tries: 0,
        carried: false,
        moved,
    };
    if rc == 0 {
        stepped(f, "ready", began, 0);
        return resume(&mut hand, &scratch, first);
    }
    // 468 T83: the commits since the tree's base (a carry by hand) are the hand-in's too, put back on a refusal
    let folded = since_base::fold(f, &hand.tree, base)?;
    let unready = f.unready();
    stepped(f, "ready", began, if unready.is_some() { 2 } else { 0 });
    if let Some(why) = unready {
        since_base::unfold(&hand.tree, folded.as_deref())?;
        return Ok(said(why, 2));
    }
    let now = base_now(f, &hand.tree, base);
    if !matches!(now, Ok(Ok(_))) {
        since_base::unfold(&hand.tree, folded.as_deref())?;
    }
    hand.base = match now? {
        Ok(now) => now,
        Err(refusal) => return Ok(refusal),
    };
    scratched(&mut hand, first)
}

/// Steps 3 and 4: the tree's work, uncommitted on its HEAD, committed as the scratch commit and placed on `hand.base`. A resume
/// whose base moved comes through here again (461 T146), its HEAD the base it stopped on and its work as the builder resolved it.
fn scratched(hand: &mut Hand, first: FirstPass) -> Result<Reply, String> {
    let f = hand.f;
    let began = SystemTime::now();
    f.sweep();
    f.part("sweep", began);
    let scratch = SystemTime::now();
    io(std::fs::create_dir_all(&hand.files))?;
    let message = hand.file("message");
    io(std::fs::write(&message, f.message()))?;
    // 463 T158: a tree on its task branch detached first, its work kept, so the branch moves only by its hand-in's own commit
    let (_, on) = git(&hand.tree, &["symbolic-ref", "-q", "HEAD"])?;
    if on.trim().starts_with(task_refs::TASK_BRANCHES) {
        must(&hand.tree, &["checkout", "-q", "--detach"])?;
    }
    must(&hand.tree, &["add", "-A"])?;
    let (rc, out) = git(
        &hand.tree,
        &["commit", "-q", "-F", &message.to_string_lossy()],
    )?;
    if rc != 0 {
        must(&hand.tree, &["reset", "-q"])?;
        let _ = std::fs::remove_dir_all(&hand.files);
        return Ok(said(format!("hand-in: git commit failed in {} - nothing committed, nothing left staged, the tree still held:\n{}\n", hand.tree.display(), out.trim()), 1));
    }
    hand.sha = must(&hand.tree, &["rev-parse", "HEAD"])?;
    if hand.held.is_empty() {
        hand.held.clone_from(&hand.sha);
    }
    f.part("scratch", scratch);
    // a step that fails past the scratch commit undoes it: left on HEAD with no ref, the next run found nothing to commit (a
    // reference-transaction hook vetoing the ref, probed 2026-11-27 on git 2.53.0)
    let applied = placed(hand);
    staged::stopped(f, &applied);
    let unverified = !matches!(applied, Ok(Applied::Verified { .. }));
    stepped(f, "apply", began, i32::from(unverified));
    match applied {
        Ok(applied) => outcome(hand, applied, first),
        Err(why) => {
            hand.undo()?;
            Err(format!(
                "{why} - the work is back in the tree uncommitted, on its old base"
            ))
        }
    }
}

/// The scratch refs written, the base file, the tree detached at the base and the scratch commit applied there.
fn placed(hand: &Hand) -> Result<Applied, String> {
    let began = SystemTime::now();
    for task in hand.f.tasks() {
        let name = format!("{REFS}{}-{task}", hand.f.feature());
        must(&hand.tree, &["update-ref", &name, &hand.sha])?;
    }
    io(std::fs::write(hand.file("held"), &hand.held))?;
    io(std::fs::write(hand.file("base"), &hand.base))?;
    must(&hand.tree, &["checkout", "-q", "--detach", &hand.base])?;
    hand.f.part("detach", began);
    let began = SystemTime::now();
    let applied = apply(&hand.tree, &hand.sha, false);
    hand.f.part("pick", began);
    applied
}

/// What a resume's reading of its stop came to: refused, or its work's apply as it stands now.
enum Resumed {
    Refused(Reply),
    Ended(Applied),
}

/// Step 5's reading of the stop (its own `resume` line, 462 T610): the base file and HEAD, the paths still unmerged resolved by their
/// rules, the work's end asked again.
fn resumed(hand: &mut Hand, scratch: &str) -> Result<Resumed, String> {
    let base = std::fs::read_to_string(hand.file("base")).unwrap_or_default();
    // a stop left before 477 T49 kept no held file: its scratch commit is the first one
    let held_text = std::fs::read_to_string(hand.file("held")).ok();
    hand.held = held_text
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| hand.sha.clone());
    let head = must(&hand.tree, &["rev-parse", "HEAD"])?;
    if base.is_empty() || head != base {
        return Ok(Resumed::Refused(said(format!("hand-in: refused - nothing done: {scratch} stands (a hand-in's scratch commit, {}), but this tree did not leave it or is no longer on its base - its work is kept there: take what you need of it (`git show {scratch}`), then `git update-ref -d {scratch}` and run this again\n", Hand::short(&hand.sha)), 2)));
    }
    hand.base = base;
    let unmerged = lines(&git(&hand.tree, &["diff", "--name-only", "--diff-filter=U"])?.1);
    let mut kept = lines(&std::fs::read_to_string(hand.file("resolved")).unwrap_or_default());
    if !unmerged.is_empty() {
        match resolve_all(&hand.tree, &unmerged, &hand.sha, Form::NoCommit)? {
            Err(stops) => return Ok(Resumed::Ended(Applied::Conflict(stops))),
            Ok(paths) => kept.extend(paths),
        }
    }
    // each file whose change its resolver moved into another and named (477 T90), held as a ruled one
    kept.extend(relocated::named(&hand.tree, &hand.sha, hand.moved)?);
    let end = ended(verified(&hand.tree, &hand.sha, &kept)?, kept);
    Ok(Resumed::Ended(end))
}

/// Step 5: a standing hand-in resumed in the tree that left it.
fn resume(hand: &mut Hand, scratch: &str, first: FirstPass) -> Result<Reply, String> {
    let began = SystemTime::now();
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
    // 461 T146: the work stands resolved and verified on the base this hand-in stopped on - and a commit there is stale on arrival
    // where the base moved while the builder resolved. Asked only here, so a run that still stops asks no fetch.
    let now = match base_now(hand.f, &hand.tree, hand.knob)? {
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
    let mut reply = scratched(hand, first)?;
    let told = if reply.code == 0 {
        &mut reply.stdout
    } else {
        &mut reply.stderr
    };
    told.insert_str(0, &moved);
    Ok(reply)
}

/// The re-run a stop prints (461 T164): `make builder-done`'s own form, but the gate script's wherever the tree's Makefile holds a
/// conflict's markers - make cannot parse it then (`missing separator`), so neither `make builder-done` nor `make guard-edit` runs
/// until it is resolved, and the Makefile is a guard file whose edit wants a permit: make guard-edit's own form is named beside it.
/// The script is the one the recipe picks: the clone's, stale allowed, at `staged` (462 T592), the tree's own elsewhere. WHY: 461
/// T130's builder (2026-11-28) was told to run `make builder-done` over a Makefile with markers and resumed by calling the script.
fn rerun(hand: &Hand) -> String {
    let makefile = hand.tree.join("Makefile");
    if !std::fs::read_to_string(&makefile).is_ok_and(|t| has_conflict(&t)) {
        return hand.f.command();
    }
    let staged = hand.knob == Base::Staged;
    // the coordinator's tree by the layout resolver (463 T048): the registry's entry in the develop branch layout - never the
    // common directory's parent, which there is the main checkout
    let top = if staged {
        l7r_shared::layout::Layout::from_common(hand.f.common()).coordinator()
    } else {
        hand.tree.clone()
    };
    format!(
        "{} (make cannot parse the Makefile while its conflict's markers stand: edit it after {} permit grant {} \"<why>\" (make guard-edit's own form))",
        hand.f.script_command(&top.join("scripts/gates/l7r-gate.sh"), staged),
        hand.tree.join("scripts/hooks/l7r-guard.sh").display(),
        makefile.display()
    )
}

/// What an apply (or a resume's end) came to, said; a verified one on to the commit.
fn outcome(hand: &mut Hand, applied: Applied, first: FirstPass) -> Result<Reply, String> {
    let began = SystemTime::now();
    let (tree, base) = (
        hand.tree.display().to_string(),
        Hand::short(&hand.base).to_owned(),
    );
    let again = rerun(hand);
    match applied {
        Applied::Verified { resolved, .. } => {
            hand.ruled(&resolved)?;
            committed(hand, first, began)
        }
        Applied::Conflict(stops) => Ok(settled(hand.f, began, said(format!("hand-in: STOPPED - nothing committed: the work is applied onto {tree}'s base {base} uncommitted, with a conflict no rule resolves: {} - resolve by hand each path not marked \"its rule would resolve it\" and `git -C {tree} add -- <path>` it (those marked are resolved by their rule when this runs again); the work is kept at {REFS}{}; then run it again: {again}\n", stops.join(", "), hand.key), 2))),
        Applied::Refused(why) => {
            hand.undo()?;
            Ok(settled(hand.f, began, said(format!("hand-in: refused - nothing applied: {why}; the work is back in the tree uncommitted, on its old base\n"), 2)))
        }
        Applied::NotVerified { fails, resolved } => {
            // kept for the resume as a verified apply's is (461 T39): its end is asked again with this list
            hand.ruled(&resolved)?;
            Ok(settled(hand.f, began, said(format!("hand-in: NOT VERIFIED - nothing committed: the work is applied onto {tree}'s base {base} uncommitted, but:\n  {}\nmend it in the tree, then run it again: {again}\n", relocated::told(&fails)), 1)))
        }
    }
}

/// The `settle` line (462 T610) of an apply's outcome said without a commit, its code the reply's.
fn settled(f: &Found, began: SystemTime, reply: Reply) -> Reply {
    stepped(f, "settle", began, reply.code);
    reply
}

/// Steps 6 to 8: the markers and the first pass asked, everything staged and committed on the base, the commit kept; `began` when
/// the apply's outcome began to be settled, the `settle` line's start (462 T610).
fn committed(hand: &mut Hand, first: FirstPass, began: SystemTime) -> Result<Reply, String> {
    let (tree, base) = (
        hand.tree.display().to_string(),
        Hand::short(&hand.base).to_owned(),
    );
    let again = rerun(hand);
    must(&hand.tree, &["add", "-A"])?;
    let staged = lines(&must(
        &hand.tree,
        &["diff", "--cached", "--name-only", "HEAD"],
    )?);
    let marked = |path: &&String| {
        std::fs::read_to_string(hand.tree.join(path)).is_ok_and(|t| has_conflict(&t))
    };
    if let Some(path) = staged.iter().find(marked) {
        return Ok(settled(hand.f, began, said(format!("hand-in: refused - nothing committed: a conflict's markers stand in {path} of {tree}; resolve them, then run it again: {again}\n"), 2)));
    }
    stepped(hand.f, "settle", began, 0);
    // 477 T42: a late note this tree held - beside its section, so built - handed in unmarked, archived with its task at the tick
    let unmarked = late::seen(hand)?;
    // 477 T328: the feature's plan.md past the md-size bar rolled over into its parts, which go into the commit
    let rolled = plan::rolled(hand)?;
    // 474 T39: a delta changing the Makefile carries its page, regenerated before the first pass reads it
    let page = page::regenerated(&hand.tree, &staged);
    let (message, kind) = (hand.f.message(), hand.f.kind().unwrap_or_default());
    let began = SystemTime::now();
    // a carried commit's first pass was answered before its swap was lost: its rows are the builder's own files (D17 step 4)
    let reasons = if hand.carried {
        Vec::new()
    } else {
        first(&Asked {
            tree: &hand.tree,
            base: &hand.base,
            feature: hand.f.feature(),
            tasks: hand.f.tasks(),
            note: message.lines().next().unwrap_or_default(),
            message: &message,
            kind: &kind,
            staged: hand.knob == Base::Staged,
        })
    };
    if !hand.carried {
        stepped(hand.f, "first-pass", began, i32::from(!reasons.is_empty()));
    }
    if !reasons.is_empty() {
        return Ok(said(format!("hand-in: refused by the first pass - nothing committed, the work applied onto {tree}'s base {base} uncommitted; answer each, then run it again ({again}):\n  {}\n", reasons.join("\n  ")), 2));
    }
    // the records a clear first pass wrote into the tree go into the commit with the work (D4)
    let began = SystemTime::now();
    must(&hand.tree, &["add", "-A"])?;
    let staged = lines(&must(
        &hand.tree,
        &["diff", "--cached", "--name-only", "HEAD"],
    )?);
    if staged.is_empty() {
        hand.spent()?;
        return Ok(said(format!("hand-in: nothing to hand in - the base {base} already holds every change of the work (its scratch commit {}); make builder-tree-release T={} F={} frees the tree\n", Hand::short(&hand.sha), hand.f.tasks().join(","), hand.f.feature()), 2));
    }
    let (rc, out) = decisions::commit(hand, &message)?;
    stepped(hand.f, "commit", began, rc);
    if rc != 0 {
        return Ok(said(format!("hand-in: git commit failed in {tree} - nothing committed; the work stands applied, uncommitted; run it again: {again}\n{}\n", out.trim()), 1));
    }
    let sha = must(&hand.tree, &["rev-parse", "HEAD"])?;
    let onto = staged::onto(hand.f, hand.knob);
    if onto {
        let began = SystemTime::now();
        let lost = staged::moved(hand, &sha)?;
        stepped(hand.f, "swap", began, i32::from(lost.is_some()));
        if let Some(tip) = lost {
            return staged::carried(hand, &sha, tip, first);
        }
    }
    let began = SystemTime::now();
    // a copied measurement script flagged, never refused (461 T211), read before the keep releases the tree
    let flagged = copied::notice(&hand.tree, &hand.base, &sha);
    let mut kept = hand.f.kept(&sha, Some(staged::word(hand.f, hand.knob)));
    hand.spent()?;
    stepped(hand.f, "keep", began, kept.code);
    // a [blocking] hand-in of tooling only, on `staging` now, landed on main at once by land-tooling's route (468 T46, `direct.rs`)
    let began = SystemTime::now();
    let direct = if onto && kept.code == 0 {
        direct::at_hand_in(hand.f, &hand.tree, &sha)?
    } else {
        None
    };
    if let Some(line) = &direct {
        stepped(
            hand.f,
            "direct",
            began,
            i32::from(!line.contains("landed on main at once")),
        );
    }
    let moved = staged::said_moved(onto, hand.tries);
    kept.stdout = format!(
        "hand-in: the work applied onto {tree}'s base {base}, verified, and committed there{moved}\n{unmarked}{rolled}{page}{flagged}{}{}",
        direct.unwrap_or_default(),
        kept.stdout
    );
    Ok(kept)
}

mod already_built;
use already_built::{built, Close};
mod audit_register;
mod completes;
pub use completes::ticked as completed;
mod copied;
mod decisions;
mod direct;
mod fixup;
pub use fixup::lane_pass;
mod integrate;
mod late;
mod page;
pub(super) mod plan;
mod procedure;
mod record;
use record::{record_refusal, RECORDS};
mod md_size;
mod relocated;
mod review_again;
mod since_base;
mod spec_lint;
mod staged;
mod wording;

#[cfg(test)]
pub(super) mod tests;
