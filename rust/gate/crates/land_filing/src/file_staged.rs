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
//      `queue.txt`, the reviewer notes, the review ledger and a few more), and a new one of them under `docs/` (`new_kept`);
//    - a plan.md whose only change is the sections `make task-add` wrote beside the boxes filed (`sections`);
//    - a feature's `report.md` and the `report/` parts it links, new or tracked (`report_path`);
//    - a feature's `arbiter.jsonl` whose only change is done rows appended (`done_rows`);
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
// Before the swap, the commit `staging` would move to is asked for a task id on a second task line that `staging`'s tip did not have
// (`taken_ids`) and for the audit register's delta check against that tip ([`register`]), as a hand-in is. Either stops the filing,
// `staging` unmoved and the clone untouched. So do the md-size bar, asked first ([`md_size`]), and the reviewer notes' coverage check,
// asked after the hold-back ([`coverage`]), and the checks of the whole tree the filing can trip ([`whole`]). Each stop's words are [`stopped`]'s.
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

use l7r_base::builder_pool::Base;
use l7r_gate_core::spec_dir;
use l7r_gate_core::Reply;
use l7r_paths::coordinator;
use l7r_records::features::archive;

use super::branches::{self, short, Swap, STAGING};
use super::common_dir;
use super::take_main::TAKE_TRIES;
use super::unfinished::{git, lines, refusals_sparing};
use new_files::{new_kept, report_path};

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
    let layout = l7r_base::layout::Layout::from_common(common);
    if layout.shape() != l7r_base::layout::Shape::Layout {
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

// What step 2 came to: whether a commit was made; the uncommitted paths it left, neither the coordinator's nor named; the paths
// `FILES=` named that were already committed, where nothing was committed now; and a line for each file split or rolled over on its way
// ([`requests_split`], [`rolled`]).
type Committed = (bool, Vec<String>, Vec<String>, Vec<String>);

// Of the paths `files` names, those committed already: tracked with nothing to add, or, where the deletion was committed by hand, in
// neither the index nor the tree but named by HEAD's history. A path untracked, ignored or never committed is not one, and its
// `git add` says why.
fn already(tree: &Path, files: &[String]) -> Result<Vec<String>, String> {
    let mut done = Vec::new();
    for f in files {
        let tracked = !git(tree, &["ls-files", "--", f])?.1.trim().is_empty();
        let changed = !git(tree, &["status", "--porcelain", "--", f])?
            .1
            .trim()
            .is_empty();
        let deleted = !tracked
            && std::fs::symlink_metadata(tree.join(f)).is_err()
            && !git(tree, &["log", "-1", "--format=%H", "--", f])?
                .1
                .trim()
                .is_empty();
        if (tracked && !changed) || deleted {
            done.push(f.clone());
        }
    }
    Ok(done)
}

// Step 2: the clone's own changes (the file's opening comment lists them) committed on HEAD as `msg`, any other changed path left as it
// stands and named. A `git add -u` in its place would sweep another agent's half-written draft into the session's commit.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.filings_own_files`
fn committed(
    tree: &Path,
    msg: &str,
    files: &[String],
) -> Result<Result<Committed, String>, String> {
    let changed = git(tree, &["diff", "--no-renames", "--name-only", "-z"])?.1;
    let mut split = requests_split(tree, &changed)?;
    let (mut mine, mut left) = (Vec::new(), Vec::new());
    for p in changed.split('\0').map(str::trim).filter(|p| !p.is_empty()) {
        // a plan.md is the coordinator's where its only change is the sections task-add wrote beside the boxes filed, and so are a
        // feature's report.md and its report/ parts, which make feature-report WRITE=1 writes
        if coordinator::kept_path(p)
            // a rolled-over tasks.md's part, the coordinator's as tasks.md is
            || super::carry::tasks_md(p)
            || report_path(p)
            || named(p, files)
            || sections::task_add_s(tree, p)?
            // a feature's arbiter.jsonl whose only change is done rows appended
            || done_rows::settled_s(tree, p)?
        {
            mine.push(p.to_owned());
        } else {
            left.push(p.to_owned());
        }
    }
    // a report's new files - report.md the first time, its report/ parts - are untracked, so the list above never names them
    let new = l7r_base::untracked::files(tree).ok_or("git could not list the untracked files")?;
    // and so are a review ledger month file a write started and a kept file opened under docs/ (`new_kept`)
    mine.extend(
        new.into_iter()
            .filter(|p| report_path(p) || l7r_records::ledger::folder::is_ledger(p) || new_kept(p)),
    );
    mine.sort();
    // a money backfill or a crate's row index past the md-size bar is rolled over into its parts, which go into the commit; plan.md
    // and tasks.md are rolled over later, on the commit `staging` takes ([`settled`])
    split.extend(rolled::rolled(tree, &mine)?);
    let staged = git(tree, &["diff", "--cached", "--quiet"])?.0 != 0;
    // a named path committed already has nothing to add, and `git commit` would refuse with a message that does not say so
    let done = already(tree, files)?;
    let files: Vec<String> = files
        .iter()
        .filter(|f| !done.contains(f))
        .cloned()
        .collect();
    if mine.is_empty() && files.is_empty() && !staged {
        return Ok(Ok((false, left, done, split)));
    }
    if msg.trim().is_empty() {
        return Ok(Err("the clone holds changes to file and no MSG= names the commit: make file-staged MSG=\"<subject>\"".to_owned()));
    }
    for paths in [&mine, &files] {
        if !paths.is_empty() {
            let mut args = vec!["add", "--"];
            args.extend(paths.iter().map(String::as_str));
            must(tree, &args)?;
        }
    }
    must(tree, &["commit", "-q", "-m", msg])?;
    Ok(Ok((true, left, Vec::new(), split)))
}

// Each feature's request.md among the clone's changed paths `changed` (NUL-separated) that is past the md-size bar
// ([`archive::MD_BOUND`]), cut into its `request/` parts by `make request-split`'s own step ([`archive::request::write`]). That step
// stages the index and the parts, so step 2's commit takes them. A line is returned for each. The session appends to request.md often,
// and every request reaches `staging` through this filing: without the split here, one past the bar would turn the lane's next gate red
// on md-size.
fn requests_split(tree: &Path, changed: &str) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    for p in changed.split('\0').map(str::trim) {
        // a feature's own request, in either layout of `specs/`
        let Some(feature) = spec_dir::feature_of(p)
            .filter(|(_, file)| *file == archive::request::REQUEST)
            .map(|(f, _)| f)
        else {
            continue;
        };
        let parts = archive::request::write(&spec_dir::dir(tree, feature))?;
        let at = spec_dir::rel(tree, feature);
        if !parts.is_empty() {
            said.push(format!(
                "file-staged: {p} was past the {}-byte md-size bar, so it was split (make request-split, 477 T294) and filed with its parts: {}",
                archive::MD_BOUND,
                parts.iter().map(|part| format!("{at}/{part}")).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    Ok(said)
}

// Steps 3 and 4, run in a standing scratch tree ([`super::scratch_tree::standing`]) at `head`, so that a replay's checkout and a stopped replay's `reset --hard`
// ([`replay`]) never reach `tree`. A checkout made in the coordinator's tree while an agent commits there can leave that agent's commit
// on no branch, so at the clone's door the tree is never merged or reset; only [`filing`]'s one plain checkout onto the tip moves it
// afterward. It takes `develop`'s tip by its own sync (`scripts/sync-with-main.sh`'s `take_develop`).
//
// At the pages door no session runs, so step 5 is done here: the tree is moved to the tip by a plain checkout, which carries its
// uncommitted work. Where that checkout would overwrite an edit, the edits are laid onto the tip's text ([`carried`]); where they do
// not lay, the tree is left at `head` and the second value says so.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout
fn filed_aside(
    tree: &Path,
    head: &str,
    between: Option<&dyn Fn()>,
    door: Door,
) -> Result<(Filed, Option<String>), String> {
    let aside = super::scratch_tree::standing(tree, head)?;
    let done = match md_size::md_sized(aside.at(), head) {
        Ok(None) => filed(aside.at(), head, between),
        Ok(Some(why)) | Err(why) => Err(why),
    };
    drop(aside);
    let done = done?;
    if door == Door::Clone {
        return Ok((done, None));
    }
    // where staging moved, the pages tree goes to its tip - or, where something was held, to its own commit merged with it
    let note = match done
        .as_ref()
        .ok()
        .and_then(|d| d.clone_at.as_ref().map(|at| (at, !d.held.is_empty())))
    {
        Some((to, kept_back)) => moved(tree, head, to, kept_back)?,
        None => None,
    };
    Ok((done, note))
}

// What [`under`]'s note says, which the filing's reply reads to name where the clone stands.
const UNDER: &str = "moved under the filing";

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.hand_commit_unheld
// Where the tree's HEAD no longer stands at `from`, the commit the filing read, because another writer committed there while the filing
// ran, the note that it is left there; else none. Without this the filing's checkout would move the clone off that writer's commit,
// leaving the commit on no ref.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout
fn under(tree: &Path, from: &str, to: &str) -> Result<Option<String>, String> {
    let now = must(tree, &["rev-parse", "HEAD"])?;
    Ok((now != from).then(|| {
        format!(
            "file-staged: the clone's HEAD {UNDER}, {} -> {} (a commit made in it while the filing ran), so it was left there, not moved to {} - the next make file-staged files it\n",
            short(from),
            short(&now),
            short(to)
        )
    }))
}

// The tree moved from `from` to `to` where [`under`] finds its HEAD still at `from`; else left, the note said.
pub fn onto(tree: &Path, from: &str, to: &str) -> Result<Option<String>, String> {
    let note = under(tree, from, to)?;
    if note.is_none() {
        over_its_own(tree, to)?;
    }
    Ok(note)
}

// `tree` checked out at `to`. Where the checkout stops only on untracked files that hold `to`'s own text byte for byte, those are
// removed first and the checkout is run again. A stopped filing can leave such files behind, and without this the tree could not go
// back to its own commit, whose work would then stand on no ref. A file in the way that differs is another writer's: it is kept, and
// the checkout's refusal is returned.
fn over_its_own(tree: &Path, to: &str) -> Result<(), String> {
    let args = ["checkout", "-q", "--detach", to];
    let (rc, out) = git(tree, &args)?;
    if rc == 0 {
        return Ok(());
    }
    let others = must_raw(tree, &["ls-files", "--others", "-z"])?;
    let mut cleared = false;
    for p in others.split('\0').filter(|p| !p.is_empty()) {
        let (rc, theirs) = git(tree, &["rev-parse", "-q", "--verify", &format!("{to}:{p}")])?;
        if rc == 0 && must(tree, &["hash-object", "--", p])? == theirs.trim() {
            std::fs::remove_file(tree.join(p)).map_err(|e| format!("{p}: {e}"))?;
            cleared = true;
        }
    }
    if cleared && git(tree, &args)?.0 == 0 {
        return Ok(());
    }
    Err(format!("git {} failed: {}", args.join(" "), out.trim()))
}

// The pages tree `tree` moved from `head` to `to` by a plain checkout, which carries its uncommitted work, its edits of a file `to`
// changed too laid onto that text ([`carried`]). Where they do not lay, the tree is left at `head` and the note returned names the
// checkout to run once that work is committed. `kept_back` is whether the filing held something back: `staging` then lacks `head`, and
// the tree's place is `to`, its own merge. (The clone is moved by [`replay::moved_plain`], which lays no edits.)
fn moved(tree: &Path, head: &str, to: &str, kept_back: bool) -> Result<Option<String>, String> {
    if let Some(note) = under(tree, head, to)? {
        return Ok(Some(note));
    }
    let (rc, out) = git(tree, &["checkout", "-q", "--detach", to])?;
    if rc == 0 || carried::carried(tree, head, to)? {
        return Ok(None);
    }
    let (holds, then) = if kept_back {
        (String::new(), short(to))
    } else {
        (format!(", which {STAGING} holds"), STAGING.to_owned())
    };
    Ok(Some(format!(
        "file-staged: the clone left at its commit {}{holds}: its checkout of {} stops on another agent's uncommitted work ({}) - once that is committed: git -C {} checkout --detach {then}\n",
        short(head),
        short(to),
        lines(&out).join(" | "),
        tree.display(),
    )))
}

// Whether `tip`, an ancestor of `head`, stands on `head`'s first-parent line: `head`'s first parents are walked until they enter `tip`'s
// ancestry, and the last one's first parent is `tip` itself, or `head` is `tip`.
fn on_first_parent_line(tree: &Path, head: &str, tip: &str) -> Result<bool, String> {
    let walk = must(
        tree,
        &[
            "rev-list",
            "--first-parent",
            "--parents",
            head,
            &format!("^{tip}"),
        ],
    )?;
    Ok(walk
        .lines()
        .last()
        .is_none_or(|l| l.split_whitespace().nth(1) == Some(tip)))
}

// `head` brought onto `tip`, and how: itself where `tip` is on its first-parent line (a fast-forward), a merge that keeps the tip as its
// first parent where `head` holds `tip` off that line, else `head`'s own commits replayed onto `tip`. Where the replay stops, a clean
// merge of a tree that merged `staging` in itself ([`own_merge::merged`]), else the files that stop it, the tree put back at `head`.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.own_commits_replayed
// PROCESS: FILING_REPLAYED_NEVER_MERGED.own_merge_taken
fn brought(tree: &Path, head: &str, tip: &str) -> Result<Result<(String, String), Stop>, String> {
    let subject = format!(
        "file-staged: the clone's {} filed onto staging {}",
        short(head),
        short(tip)
    );
    if git(tree, &["merge-base", "--is-ancestor", tip, head])?.0 == 0 {
        if on_first_parent_line(tree, head, tip)? {
            return Ok(Ok((head.to_owned(), "a fast-forward".to_owned())));
        }
        // HEAD holds the tip only off its first-parent line, as a hand `git merge staging` in the clone makes it. A fast-forward would
        // make the clone's line `staging`'s first-parent line, and the correctness tier would then walk `develop..S` over commits that
        // lack `develop`'s own.
        let of = format!("{head}^{{tree}}");
        let m = must(
            tree,
            &["commit-tree", &of, "-p", tip, "-p", head, "-m", &subject],
        )?;
        return Ok(Ok((m, "merged, staging's tip kept first".to_owned())));
    }
    // a clone off the tip's line is replayed onto it, commit by commit, never merged
    match replay::replayed(tree, head, tip)? {
        Ok((to, n, kept)) if kept.is_empty() => Ok(Ok((to, format!("replayed, {n} commit(s)")))),
        Ok((to, n, kept)) => Ok(Ok((
            to,
            format!("replayed, {n} commit(s), resolved: {}", kept.join(", ")),
        ))),
        Err(stop) => {
            onto(tree, tip, head)?;
            Ok(own_merge::merged(tree, head, tip, &subject)?.map_or(Err(stop), Ok))
        }
    }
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

// What stops the filing before its swap, `to` the commit `staging` would move to from `tip`: a task id on a second task line, or a
// measurement or mechanism no audit entry names, which the landing would refuse; none where neither stands.
fn stopping(tree: &Path, tip: &str, to: &str) -> Result<Option<Stop>, String> {
    let taken = super::taken_ids::introduced(tree, tip, to)?;
    if !taken.is_empty() {
        return Ok(Some(Stop::Taken(taken)));
    }
    let unnamed = register::refusals(tree, tip, to)?;
    Ok((!unnamed.is_empty()).then_some(Stop::Register(unnamed)))
}

// What the landing's first pass would refuse of a move of `develop` from `from` to `to`, "" for nothing: the hold-back's own
// reading ([`held::newly`]), the reviewer notes' check ([`coverage`]) and the checks of the whole tree ([`whole`]).
pub(super) fn refused_on_develop(tree: &Path, from: &str, to: &str) -> Result<String, String> {
    let mut why = coverage::refusals(tree, from, to)?;
    why.extend(whole::brought_to_develop(tree, from, to)?);
    let newly = held::newly(tree, from, to)?;
    if !newly.is_empty() {
        why.push(held::Held::said_all(&newly));
    }
    Ok(why.join("; "))
}

// Steps 3 and 4: `head` brought under `staging`, a lost swap done again on the tip that stands; `between` the test seam between the
// commit and the swap. The tip `staging` now holds and how it got there, or what stops.
fn filed(tree: &Path, head: &str, between: Option<&dyn Fn()>) -> Result<Filed, String> {
    let mut tip = branches::tip(tree, STAGING)?.unwrap_or_default();
    let first = tip.clone();
    for _ in 0..=TAKE_TRIES {
        let (to, how) = match brought(tree, head, &tip)? {
            Ok(it) => it,
            Err(stop) => return Ok(Err(stop)),
        };
        // the one writer's archive and roll-over, on the merged commit
        let (to, settled) = settled::after(tree, &tip, &to)?;
        if let Some(stop) = stopping(tree, &tip, &to)? {
            onto(tree, &to, head)?;
            return Ok(Err(stop));
        }
        // what the landing's first pass would refuse once on `staging`, held back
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
            }));
        };
        // asked of the commit `staging` takes, the held directories out of it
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
    if let Some(why) = own_passes::refusal(tree, home, &escape, &l7r_base::log::dir()) {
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
    let (done, mut note) = filed_aside(tree, &from, between, door)?;
    if door == Door::Clone {
        clone_moved(tree, &head, &done, &mut note)?;
    }
    match done {
        Ok(d) => Ok(said(
            format!(
                "file-staged: {} commit(s) of the clone{} filed onto {STAGING}, {} -> {} ({}); {} - the correctness tier promotes it to develop (its runner started by this filing, 468 T184)\n{}{}{}{}",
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

pub use from_held::file_from;

mod archive_stop;
mod carried;
mod coverage;
mod done_rows;
mod from_held;
mod held;
pub use held::{turned, Turned};
mod kept_commits;
mod kept_ref;
mod md_size;
mod new_files;
mod own_merge;
mod own_passes;
mod pages;
mod plan_rows;
pub use plan_rows::file_rows;
pub mod register;
mod replay;
mod rolled;
mod sections;
mod settled;
mod stopped;
pub mod tick;
mod whole;

#[cfg(test)]
mod tests;
