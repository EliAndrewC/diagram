// The coordinator's filing onto `staging`: `make file-staged MSG="<subject>" [FILES="<new paths>"]` (`l7r-gate land --file-staged`),
// run in the clone while `hand-in-base` is `staged`. The coordinating session never pushes to main then. Its commits - `make task-add`,
// `make task-withdraw`, ledger rows, request.md, arbiter rulings - go onto `staging`, the correctness tier promotes them to `develop`
// with the hand-ins, and the lane lands `develop`'s snapshot on main.
//
// The steps:
// 1. The filing is refused, nothing done: where `hand-in-base` is not `staged` (a filing then goes to main by
//    `scripts/sync-with-main.sh done`); outside the clone's own tree (a pool tree hands in by `make builder-done`, but a paperwork
//    dispatch's tree, `make paperwork-tree`, files as the clone does); on unfinished work; where `staging` does not exist; or while a
//    check pass of the session's own, older than a day, has no ledger row ([`own_passes`]). The
//    tick's staged archive writes (`specs/open/features/*/archive/**`, `plan-done.md`, `tasks-done.md`) and a staged roll-over that leaves the file
//    reading the same (`rolled::only`) are not unfinished work; any other staged path is.
// 2. The clone's own changes are committed on its HEAD as `MSG`, refused with none given. They are:
//    - changes to the files the coordinator keeps by hand (`l7r_paths::coordinator` lists them: a feature's `tasks.md`, `request.md` and
//      a standalone task's file, the reviewer notes, the review ledger and a few more), and a new one of them under `docs/` (`new_kept`);
//    - a feature's `report.md` and the `report/` parts it links, new or tracked (`report_path`);
//    - a file of rulings whose only change is done rows appended (`done_rows`);
//    - the tick's staged archive writes;
//    - the paths `FILES` names, new or tracked.
//    Any other changed path, such as a dispatched agent's draft in the same clone, is left as it stands and named in one notice line.
// 3. That HEAD, merged first with the clone's place beside its last held filing where one is kept ([`kept_ref`]), is brought under
//    `staging` in a scratch tree of the clone ([`filed_aside`]), by the swap (`branches::advance`, the one function that moves
//    `staging`). [`brought`] says how: a fast-forward, a merge that keeps the tip first, or a replay of HEAD's own commits.
//    - A feature directory the landing's first pass would refuse on `staging` is held back ([`held`]): a spec.md with no FAITHFUL, a
//      directory with no spec.md, a spec the Affects check names, or a closing that owes what closing owes. `staging` then takes a
//      commit of its own with each such directory as its tip had it. The clone's own commit merged with that new tip
//      ([`held::kept`]) keeps the drafts, as a ref ([`kept_ref`]), until what each owes is paid and a later filing files them. The
//      filing from a held tree ([`file_from`]) does the same ([`kept_ref::beside`]). While a directory is held, `staging..HEAD` keeps
//      every commit since the hold, so the reply counts the commits whose change `staging` lacks by content
//      ([`l7r_gate_task_base::lacked`]).
//    - Where `start-base` is `develop`, a filing of files under `specs/` alone is laid onto `develop` at once, `staging` taking that
//      commit by a merge ([`super::fast_track`]), so that its tasks are offered while `staging` stands ahead of `develop`.
// 4. A lost swap (a hand-in moved `staging` first) is done again on the tip that stands, at most [`take_main::TAKE_TRIES`] times.
// 5. Where nothing was held, the clone is moved onto the tip it filed ([`replay::moved_plain`]) by one plain checkout of its detached
//    HEAD. It then stands on `staging`'s line, and its next hand merge of `staging` has one merge base. It is moved only where its HEAD
//    still stands where the filing read it, so an agent that committed there meanwhile is never moved off its commit, and where the
//    checkout carries its uncommitted work. Otherwise it is left as it stands, with no merge or reset in it. The reply then names the
//    checkout to run where uncommitted work stopped it, or says that the next filing files the commit made meanwhile; and the next
//    filing moves it or says why not ([`replay::nothing_own`]). The pages tree alone, where no session runs, is moved with its edits
//    laid onto the tip's text ([`pages`], [`carried`]).
//
// A fix made by hand among the clone's own commits stops the filing until its answers to the hand-edit checklist are kept ([`hand_answers`]).
//
// Before the swap, the commit `staging` would move to is asked for a task id on a second task line that `staging`'s tip did not have
// (`taken_ids`), for a source file it leaves past the 1,000-line bar ([`scale`]) and for the audit register's delta check against that
// tip ([`register`]). Each stops the filing, `staging` unmoved and the clone untouched. So do the md-size bar, asked first ([`md_size`]),
// and the reviewer notes' coverage check, asked after the hold-back ([`coverage`]), and the checks of the whole tree the filing can trip
// ([`whole`]). Each stop's words are [`stopped`]'s.
//
// A replay the rules cannot finish is aborted in the scratch tree, `staging` unmoved, and the stop names the hand merge of `staging` in
// the clone, or `make archive-split` for an archive path ([`archive_stop`]). The next run files a hand merge with `staging`'s tip as its
// first parent, and the clone is then moved onto it.
//
// The clone's commits are replayed and not merged because a merge would keep the clone's own commit in `staging`'s ancestry while the
// clone stood off it, and each hand merge there would then make another merge base. The replay keeps every commit's change and message
// on `staging`, and the moved clone converges with it at once.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::spec_dir;
use l7r_gate_core::Reply;
use l7r_gate_plan::plan::hand_fix;
use l7r_paths::coordinator;
use l7r_records::features::archive;
use l7r_text::builder_pool::Base;

use super::branches::{self, short, Swap, STAGING};
use super::common_dir;
use super::take_main::TAKE_TRIES;
use super::unfinished::{git, lines, refusals_sparing};
use new_files::{new_kept, report_path};

mod gathered;
mod moving;
use gathered::{already, committed, filed_aside};
pub use moving::onto;
use moving::{brought, moved, on_first_parent_line, under, UNDER};

// Why a filing stopped with `staging` unmoved.
enum Stop {
    // The replay onto `staging`'s tip: the files no rule finishes.
    Merge(Vec<String>),
    // What the filing would put on `staging`: a task id on a second task line, each said ([`super::taken_ids`]).
    Taken(Vec<String>),
    // The process reviewer notes or their ledger as the filing would put them on `staging`: each refusal of `check process-coverage`
    // ([`coverage`]).
    Coverage(Vec<String>),
    // The audit register's delta check over what the filing would put on `staging`: its lines ([`register`]).
    Register(Vec<String>),
    // Source files the filing would leave past the 1,000-line bar: what `check file-scale` says of them ([`scale`]).
    Scale(Vec<String>),
    // A row of the landing's first pass that reads the whole tree, which the filing would turn red: its lines ([`whole`]).
    Whole(Vec<String>),
}

impl Stop {
    // What stops the filing, a line each: a file no rule finishes, or a check's refusal.
    fn said(&self) -> &[String] {
        match self {
            Self::Merge(v)
            | Self::Taken(v)
            | Self::Coverage(v)
            | Self::Register(v)
            | Self::Scale(v)
            | Self::Whole(v) => v,
        }
    }
}

// A filing that moved `staging` or found nothing new: its tip before and after, how it got there, and what it held back ([`held`]).
// Where something was held, `staging` took a commit of its own, and `clone_at` is the clone's own commit merged with it.
struct Done {
    from: String,
    to: String,
    how: String,
    held: Vec<held::Held>,
    // The fast track onto `develop` ([`super::fast_track`]).
    track: super::fast_track::Track,
    // Where the clone's next filing starts: `to` where nothing was held, the clone's own commit merged with `to` where something was
    // ([`held::kept`]), none where `staging` did not move.
    clone_at: Option<String>,
    // What the one writer archived and rolled over on the commit `staging` took ([`settled`]), "" where nothing moved.
    settled: String,
    // What the audit register tells of older entries this filing leaves as they were ([`register`]), "" for nothing.
    told: String,
}

impl Done {
    // The held directories, for the filing's line - empty where nothing was held.
    fn held_said(&self) -> String {
        if self.held.is_empty() {
            return String::new();
        }
        format!(
            "file-staged: held back, not filed until what each owes is paid - its spec-cycle's FAITHFUL, or what closing owes (the landing's first pass would refuse it on {STAGING}; the clone keeps it at its HEAD, and the next make file-staged files it then): {}\n",
            held::Held::said_all(&self.held)
        )
    }
}

// A filing's end - or why it stopped.
type Filed = Result<Done, Stop>;

// What a filing came to: the reply's line, or why it stopped.
fn said(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

fn refused(why: &str) -> Reply {
    said(
        String::new(),
        format!("file-staged: refused - nothing done: {why}\n"),
        2,
    )
}

// A git call that must succeed, its output where it does.
fn must(tree: &Path, args: &[&str]) -> Result<String, String> {
    must_raw(tree, args).map(|out| out.trim().to_owned())
}

// A git call that must succeed, its output untrimmed.
fn must_raw(tree: &Path, args: &[&str]) -> Result<String, String> {
    let (rc, out) = git(tree, args)?;
    if rc != 0 {
        return Err(format!("git {} failed: {}", args.join(" "), out.trim()));
    }
    Ok(out)
}

// Whether a staged `path` is the tick's own archive write: a feature directory's `plan-done.md`, `tasks-done.md` or anything under its
// `archive/` ([`l7r_records::features::archive::WRITTEN`]). The tick stages these, so step 2 commits them with `MSG` as it does tracked
// changes.
fn the_tick_s(path: &str) -> bool {
    // the feature's own file, in either layout of `specs/`
    let Some((feature, rest)) = spec_dir::feature_of(path).filter(|(_, r)| !r.is_empty()) else {
        return false;
    };
    let under = |dir: &str| rest.strip_prefix(dir).is_some_and(|r| r.starts_with('/'));
    !feature.is_empty()
        && archive::WRITTEN.iter().any(|w| {
            if *w == archive::DIR {
                under(w)
            } else {
                rest == *w
            }
        })
}

// Which door a filing came in by: `make file-staged` (the clone, or the coordinator's tree the registry names) or the page-session
// queue's end (the pages role's trees alone, [`pages`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Door {
    Clone,
    Pages,
}

// Why the clone at `tree` files nothing yet (step 1), none where it may. By `door`: a pages tree files only by the pages door, and that
// door takes no other tree.
fn ground(tree: &Path, door: Door) -> Result<Option<String>, String> {
    let common = common_dir(tree)?;
    match l7r_lane_facts::knobs::hand_in_base(&common) {
        Ok(Base::Staged) => {}
        Ok(_) => return Ok(Some("hand-in-base is not staged, so a filing goes to main as before: scripts/sync-with-main.sh done (make tiers says the setting)".to_owned())),
        Err(why) => return Ok(Some(format!("the knob hand-in-base cannot be read ({why}) - make tiers"))),
    }
    let is_pages = pages::is_pages_tree(tree, &common)?;
    // PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.own_door
    if door == Door::Pages && !is_pages {
        return Ok(Some(format!("{} is not the pages tree - its queue's end files that tree alone; file the clone by make file-staged", tree.display())));
    }
    // PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.own_door
    if door == Door::Clone && is_pages {
        return Ok(Some(format!("{} is the pages tree: its page-session queue's end files its commits onto staging (477 T88), never a hand filing that would move its checkout under a running session; once its queue has ended (ALL DONE in its run log), make file-pages runs that door again", tree.display())));
    }
    let own = must(tree, &["rev-parse", "--path-format=absolute", "--git-dir"])?;
    // a paperwork dispatch's own tree (`make paperwork-tree`, its mark the task crate's word) files as the coordinator's does
    if door == Door::Clone
        && Path::new(&own) != common
        && !registry_coordinator(tree, &common)?
        && l7r_gate_task_base::paperwork_tree::of(Path::new(&must(
            tree,
            &["rev-parse", "--show-toplevel"],
        )?))
        .is_none()
    {
        return Ok(Some(format!("{} is a linked tree, not the clone - a builder's tree hands in by make builder-done; file from the clone, or from a paperwork dispatch's tree (make paperwork-tree FOR=<dispatch>)", tree.display())));
    }
    // PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick
    // a roll-over make task-add staged, the plan read whole unchanged, is no commit somebody began
    let open = refusals_sparing(tree, &|p| the_tick_s(p) || rolled::only(tree, p))?;
    if !open.is_empty() {
        return Ok(Some(format!(
            "unfinished work in the clone: {}",
            open.join("; ")
        )));
    }
    if branches::tip(tree, STAGING)?.is_none() {
        return Ok(Some(format!(
            "{STAGING} does not exist - make tiers-init makes it"
        )));
    }
    Ok(None)
}

// Whether the linked tree at `tree` is the coordinator's tree the layout registry names. In that layout the coordinator's own tree is
// itself a linked tree of the main checkout, so refusing every linked tree would refuse its filings too. Any other linked tree, a
// builder's, is still refused.
fn registry_coordinator(tree: &Path, common: &Path) -> Result<bool, String> {
    let layout = l7r_text::layout::Layout::from_common(common);
    if layout.shape() != l7r_text::layout::Shape::Layout {
        return Ok(false);
    }
    let top = must(tree, &["rev-parse", "--show-toplevel"])?;
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    Ok(real(&layout.coordinator()).is_some_and(|c| real(Path::new(&top)) == Some(c)))
}

// Whether `path` is one `files` names, itself or under a directory it names.
fn named(path: &str, files: &[String]) -> bool {
    files.iter().any(|f| {
        let f = f.trim_start_matches("./").trim_end_matches('/');
        path == f || path.strip_prefix(f).is_some_and(|r| r.starts_with('/'))
    })
}

// [`filed`]'s coverage judgment of the commit `kept` that `staging` takes, after the hold-back. `[tip, merged, head]` is the tip it files
// onto, the merged commit and the clone's. Where the refusals come only of the hold-back, a note pointing into a held directory, the
// changed notes and ledger files are added to `held_back` and `kept` is made again without them. Any other refusal, or one left once
// judged again, is returned, the tree put back onto `head` first.
fn covered(
    tree: &Path,
    [tip, merged, head]: [&str; 3],
    held_back: &mut Vec<held::Held>,
    kept: &mut Option<String>,
    subject: &str,
) -> Result<Option<Vec<String>>, String> {
    let refused = match kept.as_ref() {
        Some(k) => coverage::refusals(tree, tip, k)?,
        None => Vec::new(),
    };
    if refused.is_empty() {
        return Ok(None);
    }
    if held_back.is_empty() || !coverage::refusals(tree, tip, merged)?.is_empty() {
        onto(tree, merged, head)?;
        return Ok(Some(refused));
    }
    let pointing = coverage::pointing(tree, tip, merged, held_back, &refused)?;
    held_back.extend(pointing);
    *kept = held::without(tree, tip, merged, held_back, subject)?;
    // that commit judged again: the tip's own notes there may point at a file the filing removes
    let again = match kept.as_ref() {
        Some(k) => coverage::judged(tree, tip, k)?,
        None => Vec::new(),
    };
    if again.is_empty() {
        return Ok(None);
    }
    onto(tree, merged, head)?;
    Ok(Some(again))
}

// What stops the filing before its swap, `to` the commit `staging` would move to from `tip`: a task id on a second task line, a source
// file past the line bar, or what the audit register refuses of it, each of which the landing would refuse too. Where none stands, what
// the register tells of older entries.
fn stopping(tree: &Path, tip: &str, to: &str) -> Result<Result<String, Stop>, String> {
    let taken = super::taken_ids::introduced(tree, tip, to)?;
    if !taken.is_empty() {
        return Ok(Err(Stop::Taken(taken)));
    }
    let over = scale::over_bar(tree, tip, to)?;
    if !over.is_empty() {
        return Ok(Err(Stop::Scale(over)));
    }
    let said = register::asked(tree, tip, to)?;
    if !said.refused.is_empty() {
        return Ok(Err(Stop::Register(said.refused)));
    }
    Ok(Ok(said.told.iter().map(|l| format!("{l}\n")).collect()))
}

// What the landing's first pass would refuse of a move of `develop`.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Refused {
    // the reasons that name no one feature
    pub(super) of_all: Vec<String>,
    // each feature directory it would refuse
    pub(super) of_each: Vec<Held>,
}

impl Refused {
    // All of it as the filing says it, "" for nothing.
    pub(super) fn said(&self) -> String {
        let mut why = self.of_all.clone();
        if !self.of_each.is_empty() {
            why.push(Held::said_all(&self.of_each));
        }
        why.join("; ")
    }
}

// What that pass would refuse of a move from `from` to `to`: the hold-back's own reading ([`held::newly`]), the reviewer notes' check
// ([`coverage`]) and the checks of the whole tree ([`whole`]).
pub(super) fn refused_on_develop(tree: &Path, from: &str, to: &str) -> Result<Refused, String> {
    let mut of_all = coverage::refusals(tree, from, to)?;
    of_all.extend(whole::brought_to_develop(tree, from, to)?);
    let of_each = held::newly(tree, from, to)?;
    Ok(Refused { of_all, of_each })
}

// Steps 3 and 4: `head` brought under `staging`, a lost swap done again on the tip that stands; `between` the test seam between the
// commit and the swap. The tip `staging` now holds and how it got there, or what stops.
fn filed(tree: &Path, head: &str, between: Option<&dyn Fn()>) -> Result<Filed, String> {
    let mut tip = branches::tip(tree, STAGING)?.unwrap_or_default();
    let first = tip.clone();
    for _ in 0..=TAKE_TRIES {
        steps::step("laying the clone's commits on staging's tip");
        let (to, how) = match brought(tree, head, &tip)? {
            Ok(it) => it,
            Err(stop) => return Ok(Err(stop)),
        };
        // the one writer's archive and roll-over, on the merged commit
        steps::step("archiving finished tasks and moving closed features");
        let (to, settled) = settled::after(tree, &tip, &to)?;
        let told = match stopping(tree, &tip, &to)? {
            Ok(told) => told,
            Err(stop) => {
                onto(tree, &to, head)?;
                return Ok(Err(stop));
            }
        };
        // what the landing's first pass would refuse once on `staging`, held back
        steps::step("asking what the landing would refuse of each feature it changes");
        let mut held_back = held::held(tree, &tip, &to)?;
        let merged = to;
        let subject = format!(
            "file-staged: the clone's {} filed onto staging {}, {} feature director{} held back",
            short(head),
            short(&tip),
            held_back.len(),
            if held_back.len() == 1 { "y" } else { "ies" }
        );
        let mut kept = if held_back.is_empty() {
            Some(merged.clone())
        } else {
            held::without(tree, &tip, &merged, &held_back, &subject)?
        };
        // The process reviewer notes or their ledger not whole, or coverage lost with no reason, judged on the commit `staging` takes,
        // after the hold-back: a note pointing into a held directory waits with it, any other refusal stops the filing before the swap.
        steps::step("checking the reviewer notes' coverage");
        if let Some(refused) = covered(
            tree,
            [&tip, &merged, head],
            &mut held_back,
            &mut kept,
            &subject,
        )? {
            return Ok(Err(Stop::Coverage(refused)));
        }
        let to = if held_back.is_empty() {
            merged.clone()
        } else if let Some(f) = kept {
            f
        } else {
            onto(tree, &merged, head)?;
            return Ok(Ok(Done {
                from: first,
                to: tip,
                how: "nothing new: every change it holds is held back".to_owned(),
                held: held_back,
                track: super::fast_track::Track::Silent,
                clone_at: None,
                settled: String::new(),
                told,
            }));
        };
        // asked of the commit `staging` takes, the held directories out of it
        steps::step("running the checks of the whole tree its paths can trip");
        let refused = whole::brought(tree, &tip, &to)?;
        if !refused.is_empty() {
            onto(tree, &merged, head)?;
            return Ok(Err(Stop::Whole(refused)));
        }
        if let Some(seam) = between {
            seam();
        }
        match branches::advance(tree, STAGING, &to, &tip)? {
            Swap::Moved => {
                // a filing of files under specs/ alone is put onto develop at once, staging taking it
                steps::step("laying it onto develop too");
                let track = super::fast_track::filed(tree, &tip, &to)?;
                let own = to.clone();
                let to = match &track {
                    super::fast_track::Track::Moved { staging, .. } => staging.clone(),
                    _ => to,
                };
                // where something was held, the clone's own commit merged with the tip it filed, a hand-in since then kept
                let clone_at = if held_back.is_empty() {
                    to.clone()
                } else {
                    held::kept(tree, head, &merged, &to, &own)?
                };
                // left where a commit made under the filing stands, which [`filing`] says
                let at = if held_back.is_empty() { &to } else { head };
                onto(tree, &merged, at)?;
                return Ok(Ok(Done {
                    from: first,
                    to,
                    how,
                    held: held_back,
                    track,
                    clone_at: Some(clone_at),
                    settled,
                    told,
                }));
            }
            Swap::Lost(stands) => {
                // a commit made under the filing is never merged over by the next try
                if let Some(note) = onto(tree, &merged, head)? {
                    return Err(format!(
                        "the swap of {STAGING} was lost and {}",
                        note.trim_start_matches("file-staged: ").trim_end()
                    ));
                }
                tip = stands;
            }
        }
    }
    Err(format!(
        "the swap of {STAGING} was lost {} times running (it stands at {}) - the clone's commit {} stands at its HEAD, unfiled; run make file-staged again",
        TAKE_TRIES + 1,
        short(&tip),
        short(head)
    ))
}

// The filing, from the clone at `tree`: `msg` the commit's subject, `files` the new paths to add, `between` the test seam (none
// outside the tests). `home` is its `HOME`, whose transcripts the ledger prices its passes from.
#[must_use]
pub fn file_from_home(
    tree: &Path,
    home: &str,
    msg: &str,
    files: &[String],
    between: Option<&dyn Fn()>,
) -> Reply {
    match run(tree, home, (msg, files), between) {
        Ok(reply) => reply,
        Err(why) => said(String::new(), format!("file-staged: {why}\n"), 1),
    }
}

// [`file_from_home`] with no home, so no transcript is read: the tests' door.
#[cfg(test)]
pub fn file(tree: &Path, msg: &str, files: &[String], between: Option<&dyn Fn()>) -> Reply {
    file_from_home(tree, "", msg, files, between)
}

fn run(
    tree: &Path,
    home: &str,
    (msg, files): (&str, &[String]),
    between: Option<&dyn Fn()>,
) -> Result<Reply, String> {
    if let Some(why) = ground(tree, Door::Clone)? {
        return Ok(refused(&why));
    }
    // a settings file as git knows it here, since the commands that name one say its old path (`l7r_text::settings_dir`)
    let files: &[String] = &files
        .iter()
        .map(|f| l7r_text::settings_dir::tracked(tree, f))
        .collect::<Vec<_>>();
    // the tree's commit lock, held to the reply: no tier-cycle commit lands in the clone while the filing runs
    // PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time
    let _lock = l7r_gate_reviews::reviews::clone_lock::held(
        tree,
        "make file-staged",
        l7r_gate_reviews::reviews::clone_lock::WAIT,
    )?;
    // the session's plan reviews' ledger rows, written into the clone for step 2 to commit with the rest (`plan_rows.rs`)
    let rows = plan_rows::written(tree, home);
    let escape = std::env::var("LEDGER_ROWS_OK").unwrap_or_default();
    if let Some(why) = own_passes::refusal(tree, home, &escape, &l7r_os::log::dir()) {
        return Ok(refused(&why));
    }
    let (made, left, done, mut split) = match committed(tree, msg, files)? {
        Ok(done) => done,
        Err(why) => return Ok(refused(&why)),
    };
    // a rolling file the clone's own commits carried past the bar, rolled over in a commit of its own
    match rolled::carried(tree)? {
        Ok(lines) => split.extend(lines),
        Err(why) => return Ok(said(String::new(), format!("file-staged: {why}\n"), 2)),
    }
    let mut reply = super::process_refs::filed(tree, || kept_commits::filing(tree, made, between))?;
    for line in split {
        let _ = writeln!(reply.stdout, "{line}");
    }
    if !done.is_empty() {
        reply.stdout.insert_str(
            0,
            &format!(
                "file-staged: FILES= names only paths already committed, so nothing was committed: {}\n",
                done.join("; ")
            ),
        );
    }
    if !left.is_empty() {
        let _ = writeln!(
            reply.stdout,
            "file-staged: left uncommitted, not the coordinator's (name it in FILES= to file it): {}",
            left.join("; ")
        );
    }
    reply.stdout.push_str(&rows);
    Ok(reply)
}

// The clone's HEAD filed, nothing committed (`make file-staged COMMITTED=1`): the commits a tool made on it alone - the fix-up check's
// carry (`make tier-review DO=fixed`, the lane crate's `review::own`) and the ledger's rows (`make ledger-owed COMMIT=`) - are brought
// under `staging` by steps 3 to 5, step 2 skipped. Every uncommitted change, the session's own tasks.md edit too, is left as it stands
// and named, since a plain filing would sweep the session's edits into the tool's filing.
#[must_use]
pub fn file_committed(tree: &Path, between: Option<&dyn Fn()>) -> Reply {
    match committed_only(tree, between) {
        Ok(reply) => reply,
        Err(why) => said(String::new(), format!("file-staged: {why}\n"), 1),
    }
}

fn committed_only(tree: &Path, between: Option<&dyn Fn()>) -> Result<Reply, String> {
    if let Some(why) = ground(tree, Door::Clone)? {
        return Ok(refused(&why));
    }
    // PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time
    let _lock = l7r_gate_reviews::reviews::clone_lock::held(
        tree,
        "make file-staged COMMITTED=1",
        l7r_gate_reviews::reviews::clone_lock::WAIT,
    )?;
    let left = lines(&git(tree, &["diff", "HEAD", "--no-renames", "--name-only"])?.1);
    // the roll-over of a rolling file its commits carried past the bar is a tool's own commit, as the refs' is
    let split = match rolled::carried(tree)? {
        Ok(lines) => lines,
        Err(why) => return Ok(said(String::new(), format!("file-staged: {why}\n"), 2)),
    };
    let mut reply =
        super::process_refs::filed(tree, || kept_commits::filing(tree, false, between))?;
    for line in split {
        let _ = writeln!(reply.stdout, "{line}");
    }
    if !left.is_empty() {
        let _ = writeln!(
            reply.stdout,
            "file-staged: COMMITTED=1 committed nothing - left uncommitted as it stands: {}",
            left.join("; ")
        );
    }
    Ok(reply)
}

// The clone's own door after a filing. Where nothing was held, the clone's detached HEAD is moved onto the tip it filed, so that it
// stands on `staging`'s line and no hand merge of `staging` there makes a second merge base. That is a plain checkout, never a reset,
// and the clone is left where it stands where a commit was made under the filing or the checkout stops on uncommitted work. Then its
// kept ref is set, or dropped where nothing was held.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout
// PROCESS: FILING_REPLAYED_NEVER_MERGED.held_place_by_ref
fn clone_moved(
    tree: &Path,
    head: &str,
    done: &Filed,
    note: &mut Option<String>,
) -> Result<(), String> {
    if let Ok(d) = done {
        if let Some(at) = &d.clone_at {
            if d.held.is_empty() {
                *note = replay::moved_plain(tree, head, at)?;
            }
            kept_ref::set(tree, (!d.held.is_empty()).then_some(at.as_str()))?;
        }
    }
    Ok(())
}

// Steps 3 to 5 and their reply; `made` whether step 2 committed, `door` which tree is moved afterward and how ([`clone_moved`] for the
// clone, [`filed_aside`] for the pages tree).
fn filing(
    tree: &Path,
    made: bool,
    between: Option<&dyn Fn()>,
    door: Door,
) -> Result<Reply, String> {
    let head = must(tree, &["rev-parse", "HEAD"])?;
    let unfiled = must(tree, &["rev-list", "--count", &format!("{STAGING}..HEAD")])?;
    if unfiled == "0" {
        if door == Door::Clone {
            kept_ref::set(tree, None)?;
        }
        return Ok(said(
            format!(
                "file-staged: nothing to file - {STAGING} already holds the clone's HEAD {}\n",
                short(&head)
            ),
            String::new(),
            0,
        ));
    }
    // the clone beside its last held filing, by ref
    let from = if door == Door::Clone {
        kept_ref::from(tree, &head)?
    } else {
        head.clone()
    };
    // a clone left beside `staging`, its commits replayed there and its own checkout stopped, holds no change `staging` lacks and has
    // nothing to file
    if let Some(said) = replay::nothing_own(tree, &from, door == Door::Clone && from == head)? {
        return Ok(said);
    }
    // counted by content, not ancestry: a held filing leaves the clone's own commits beside staging's copy of them
    let unfiled = l7r_gate_task_base::lacked::lacked(tree, &from)?;
    if door == Door::Clone {
        if let Some(refusal) = hand_answers::refusal(tree, &from)? {
            return Ok(refusal);
        }
    }
    let (done, mut note) = filed_aside(tree, &from, between, door)?;
    if let Ok(d) = &done {
        hand_fix::unanswered::follow(tree, &common_dir(tree)?, &d.from, &d.to);
    }
    if door == Door::Clone {
        clone_moved(tree, &head, &done, &mut note)?;
    }
    match done {
        Ok(d) => Ok(said(
            format!(
                "file-staged: {} commit(s) of the clone{} filed onto {STAGING}, {} -> {} ({}); {} - the correctness tier promotes it to develop (its runner started by this filing, 468 T184)\n{}{}{}{}{}",
                unfiled,
                if made { ", one just committed," } else { "" },
                short(&d.from),
                short(&d.to),
                d.how,
                match (door, d.held.is_empty(), note.as_deref().map(|n| n.contains(UNDER))) {
                    (Door::Clone, true, None) => "the clone moved onto it (477 T591)".to_owned(),
                    (Door::Clone, true, Some(_)) => "the clone not moved onto it, said below".to_owned(),
                    (Door::Clone, false, _) => format!("the clone untouched at its {}, which keeps what was held, its place beside that tip kept as {} - taken by ref, never checked out (477 T355)", short(&head), kept_ref::REF),
                    (_, _, Some(true)) => "the clone left where it stands, said below".to_owned(),
                    (_, false, None) => "the clone at its own commit merged with that tip, which keeps what was held".to_owned(),
                    (_, false, Some(false)) => "the clone at its own commit, which keeps what was held".to_owned(),
                    (_, true, Some(false)) => "the clone at its commit below it".to_owned(),
                    (_, true, None) => "the clone stands at it".to_owned(),
                },
                d.settled,
                d.told,
                d.held_said(),
                note.unwrap_or_default(),
                d.track.said()
            ),
            String::new(),
            0,
        )),
        Err(stop) => Ok(stopped::reply(&stop, tree, &head)),
    }
}

// `l7r-gate land --file-staged` (`make file-staged`), from the clone: `MSG`, `FILES` and `COMMITTED` ([`file_committed`]) and `HOME` are read
// from the environment, as `make builder-done` reads MSG. `verb` `--file-pages` is the pages tree's filing at its queue's end ([`pages`]).
#[must_use]
pub fn cli(verb: &str, tree: &Path) -> Reply {
    let _watch = steps::watch();
    if verb == "--file-pages" {
        return pages::file_pages(tree);
    }
    let msg = std::env::var("MSG").unwrap_or_default();
    let files: Vec<String> = std::env::var("FILES")
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    chosen(
        tree,
        &std::env::var("HOME").unwrap_or_default(),
        &msg,
        &files,
        &std::env::var("COMMITTED").unwrap_or_default(),
    )
}

// The filing `COMMITTED` chooses: a set value files HEAD alone ([`file_committed`]), refused beside a `MSG` or `FILES`.
fn chosen(tree: &Path, home: &str, msg: &str, files: &[String], committed: &str) -> Reply {
    match (!committed.trim().is_empty(), msg.trim().is_empty() && files.is_empty()) {
        (true, true) => file_committed(tree, None),
        (true, false) => refused("COMMITTED=1 files the clone's HEAD and commits nothing, so MSG= and FILES= name nothing to it - give one or the other"),
        (false, _) => file_from_home(tree, home, msg, files, None),
    }
}

pub use from_held::{file_beside, file_from};

mod archive_stop;
mod carried;
mod coverage;
mod done_rows;
mod from_held;
mod hand_answers;
mod held;
pub(super) use held::Held;
pub use held::{turned, Turned};
mod kept_commits;
mod kept_ref;
mod md_size;
mod new_files;
mod objects;
mod own_merge;
mod own_passes;
mod pages;
mod plan_rows;
pub use plan_rows::file_rows;
pub mod register;
mod replay;
mod rolled;
mod scale;
mod settled;
mod steps;
mod stopped;
pub mod tick;
mod whole;

#[cfg(test)]
mod tests;
