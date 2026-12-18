// THE COORDINATOR'S FILING ONTO `staging` (feature 464 T61; the GM 2026-11-29, evening: "Why not file tasks in develop?"):
// `make file-staged MSG="<subject>" [FILES="<new paths>"]` (`l7r-gate land --file-staged`), run in the clone while `hand-in-base`
// is `staged`. Under the tiers the coordinating session never pushes to main: its commits - `make task-add`, `make task-withdraw`,
// ledger rows, request.md, arbiter rulings - go onto `staging`, the correctness tier promotes them to `develop` with the hand-ins,
// and the lane lands `develop`'s snapshot on main.
//
// The steps, in the clone:
// 1. refused, nothing done, unless `hand-in-base` is `staged` (at `origin` and `clone` a filing goes to main by
//    `scripts/sync-with-main.sh done`, as before), outside the clone's own tree (a pool tree hands in by `make builder-done`; a paperwork
//    dispatch's tree, `make paperwork-tree`, files as the clone does, 477 T656), on unfinished work (`unfinished::refusals_sparing`,
//    the tick's staged archive writes spared) or where `staging` does not exist;
// 2. the clone's tracked changes to the coordinator's own files (a feature's `tasks.md` and `request.md`, the reviewer notes, the
//    review ledger: `l7r_shared::coordinator`, 462 T626; a plan.md whose only change is the sections `make task-add` wrote beside
//    the boxes filed: `sections`, 462 T628; a feature's `report.md` and the `report/` parts it links, new or tracked: `report_path`,
//    462 T630; a feature's `arbiter.jsonl` whose only change is done rows appended, a held home's landing wrote: `done_rows`, 477 T262),
//    the tick's staged archive writes (`specs/*/archive/**`, `plan-done.md`,
//    `tasks-done.md`: 464 T81 stages them, 464 T95 lets them through step 1, where any other staged path still refuses), and the
//    paths `FILES` names, new or tracked, committed on its HEAD as `MSG` (refused with none given); any other changed path - a
//    dispatched agent's draft in the same clone - is left as it stands and named in one notice line;
// 3. that HEAD - merged first with the clone's place beside its last held filing, where one is kept ([`kept_ref`], 477 T355) -
//    brought under `staging` BY REF, in a scratch tree of the clone ([`filed_aside`], 477 T355: every filing, where before 462
//    T626's drafts alone sent it there), by the swap (`branches::advance`, the one function that moves it): a fast-forward where
//    `staging`'s tip is already on HEAD's first-parent line, a merge of its own keeping the tip first where HEAD holds it only off
//    that line (477 T433: a hand `git merge staging` in the clone, whose fast-forward made the clone's line `staging`'s), else HEAD's
//    own commits REPLAYED onto the tip, each a commit of its own, by the carry's pick and its rules, the end verified ([`replay`],
//    477 T591: never a merge of the clone's on `staging`, whose criss-crosses with the clone's hand merges stopped 7 filings on
//    2026-12-15); what is unfiled is what `staging` lacks of the clone's own by content (`l7r_gate_task::lacked`,
//    `builder_tree/settled.rs`'s 468 T16);
//    - but a feature directory the landing's first pass would refuse on `staging` - a spec.md with no FAITHFUL, a directory with
//      no spec.md, a spec the Affects check names, a closing that owes what closing owes (477 T34: the push's `closing` row,
//      which lane-254 met first) - is HELD BACK (468 T13, [`held`]): `staging` takes a commit of its own with each such directory
//      as its tip had it, and the clone's own commit merged with that new tip ([`held::kept`], 477 T41) is kept as its ref
//      ([`kept_ref`], 477 T355: the clone itself never moves), keeping the drafts, until what it owes is paid (the spec-cycle
//      records FAITHFUL, the closing's owes are met) and a later filing files them; the held-tree filing below ([`file_from`],
//      468 T10's door) holds the same back and keeps the clone's ref the same way ([`kept_ref::beside`], 477 T44); so while a directory is held,
//      `staging..HEAD` keeps every commit since the hold, and the reply's count is of the commits whose change `staging` lacks by
//      content ([`l7r_gate_task::lacked`], 477 T215);
//    - and at `start-base` `develop`, a filing whose every path is spec-only is laid onto `develop` at once, `staging` taking that
//      commit by a merge ([`super::fast_track`], 468 T192), so its tasks are offered while `staging` stands ahead of `develop`;
// 4. a lost swap (a hand-in moved `staging` first) is done again on the tip that stands, at most [`take_main::TAKE_TRIES`] times;
// 5. the clone MOVED ONTO THE TIP IT FILED where nothing was held (477 T591, [`replay::moved_plain`]): one plain checkout of its detached
//    HEAD, so it stands on `staging`'s line and its next hand merge of `staging` has one merge base - only where its HEAD still
//    stands where the filing read it (a spec-cycle or tier-cycle that committed there meanwhile is never moved off its commit, 477
//    T105/T355) and the checkout carries its uncommitted work; else left as it stands (477 T355; the GM 2026-12-12: "Should filing
//    just go into the same commit queue the builders use?"), no merge or reset in it, the reply naming the checkout to run, and its
//    next filing finds nothing of its own to file and moves it then, or says why not ([`replay::nothing_own`], 477 T619). A held filing leaves it as it stands, its place kept by ref.
//    The pages tree alone is moved with its edits laid onto the tip's text ([`pages`], [`carried`], 468 T139), where no session
//    runs.
//
// Before the swap (step 3) the commit `staging` would move to is asked for a task id on a second task line that `staging`'s tip
// did not have (`taken_ids`, 464 T131: spec-lint's check 7, which only the landing gate asked under the tiers); one stops the filing,
// `staging` unmoved and the clone untouched, naming each id.
//
// A replay the rules cannot finish is aborted in the scratch tree, `staging` unmoved, and the stop names the hand merge of
// `staging` in the clone that the next run files with `staging`'s tip as its first parent (477 T433), the clone then moved onto it.
// Why a replay and not a merge (477 T591, reversing 464 T61's merge): the merge kept the clone's own commit in `staging`'s ancestry
// while the clone stood off it, so each hand merge there made a second merge base; the replay keeps every commit's change and
// message on `staging` and the moved clone converges with it at once.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::Base;
use l7r_shared::coordinator;
use l7r_shared::speckit::archive;

use super::branches::{self, short, Swap, STAGING};
use super::take_main::{common_dir, TAKE_TRIES};
use super::unfinished::{git, lines, refusals_sparing};

// Why a filing stopped with `staging` unmoved.
enum Stop {
    // The merge onto `staging`'s tip: the files no rule finishes.
    Merge(Vec<String>),
    // What the filing would put on `staging`: a task id on a second task line, each said ([`super::taken_ids`], 464 T131).
    Taken(Vec<String>),
    // The process reviewer notes or their ledger as the filing would put them on `staging`: each refusal of `check process-coverage`
    // (479 T03, [`coverage`]).
    Coverage(Vec<String>),
}

impl Stop {
    // What stops, each line: a file the merge cannot finish, or a task id on a second line.
    fn said(&self) -> &[String] {
        match self {
            Self::Merge(v) | Self::Taken(v) | Self::Coverage(v) => v,
        }
    }
}

// A filing that moved `staging` or found nothing new: its tip before and after, how it got there, and what it held back
// ([`held`], 468 T13) - where that is not empty `staging` took a commit of its own, and the clone its own commit merged with it.
struct Done {
    from: String,
    to: String,
    how: String,
    held: Vec<held::Held>,
    // The fast track onto `develop` (468 T192, [`super::fast_track`]).
    track: super::fast_track::Track,
    // Where the clone moves: `to` where nothing was held, the clone's own commit merged with `to` where something was
    // ([`held::kept`], 477 T41), none where `staging` did not move.
    clone_at: Option<String>,
    // What the one writer archived and rolled over on the commit `staging` took (477 T588, [`settled`]), "" where nothing moved.
    settled: String,
}

impl Done {
    // The held directories, for the filing's line - empty where nothing was held. (The pending `LANDING=` fixes it re-pointed to the
    // commit `staging` took, 477 T173, went with the git directory's entry: 486 T16 reads a fix's pending row in the tree.)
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

// Whether a staged `path` is the tick's own archive write (464 T81 stages them; 464 T95): a feature directory's `plan-done.md`,
// `tasks-done.md` or anything under its `archive/` ([`l7r_shared::speckit::archive::WRITTEN`]) - committed by step 2 with `MSG`, as
// tracked changes are, where any other staged path is a commit somebody began and refuses.
fn the_tick_s(path: &str) -> bool {
    let mut parts = path.splitn(3, '/');
    let (Some("specs"), Some(feature), Some(rest)) = (parts.next(), parts.next(), parts.next())
    else {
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
// queue's end (the pages role's tree alone, [`pages`], 477 T88).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Door {
    Clone,
    Pages,
}

// Why the clone at `tree` files nothing yet (step 1), none where it may - by `door`: the pages tree files only by its own, and its
// own takes no other tree.
fn ground(tree: &Path, door: Door) -> Result<Option<String>, String> {
    let common = common_dir(tree)?;
    match l7r_shared::tiers::hand_in_base(&common) {
        Ok(Base::Staged) => {}
        Ok(_) => return Ok(Some("hand-in-base is not staged, so a filing goes to main as before: scripts/sync-with-main.sh done (make tiers says the setting)".to_owned())),
        Err(why) => return Ok(Some(format!("the knob hand-in-base cannot be read ({why}) - make tiers"))),
    }
    let is_pages = pages::is_pages_tree(tree, &common)?;
    if door == Door::Pages && !is_pages {
        return Ok(Some(format!("{} is not the pages tree - its queue's end files that tree alone; file the clone by make file-staged", tree.display())));
    }
    if door == Door::Clone && is_pages {
        return Ok(Some(format!("{} is the pages tree: its page-session queue's end files its commits onto staging (477 T88), never a hand filing that would move its checkout under a running session; once its queue has ended (ALL DONE in its run log), make file-pages runs that door again", tree.display())));
    }
    let own = must(tree, &["rev-parse", "--path-format=absolute", "--git-dir"])?;
    // 477 T656: a paperwork dispatch's own tree (`make paperwork-tree`, its mark the task crate's word) files as the coordinator's does
    if door == Door::Clone
        && Path::new(&own) != common
        && !registry_coordinator(tree, &common)?
        && l7r_gate_task::paperwork_tree::of(Path::new(&must(
            tree,
            &["rev-parse", "--show-toplevel"],
        )?))
        .is_none()
    {
        return Ok(Some(format!("{} is a linked tree, not the clone - a builder's tree hands in by make builder-done; file from the clone, or from a paperwork dispatch's tree (make paperwork-tree FOR=<dispatch>)", tree.display())));
    }
    // a roll-over make task-add staged, the plan read whole unchanged, is no commit somebody began (477 T328)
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

// Whether the linked tree at `tree` is the coordinator's tree the layout registry names (463 T144, the round arbiter's
// `ask:463-coordinator-filing-deadlock`): the cutover's coordinator files from `/diagram/.worktrees/coordinator`, a linked tree of
// the main checkout, and before this every filing from it was refused. Any other linked tree - a builder's - is still refused.
fn registry_coordinator(tree: &Path, common: &Path) -> Result<bool, String> {
    let layout = l7r_shared::layout::Layout::from_common(common);
    if layout.shape() != l7r_shared::layout::Shape::Layout {
        return Ok(false);
    }
    let top = must(tree, &["rev-parse", "--show-toplevel"])?;
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    Ok(real(&layout.coordinator()).is_some_and(|c| real(Path::new(&top)) == Some(c)))
}

// Whether `rel` is a feature's report (462 T630): its `report.md` or a file under its `report/`, which `make feature-report
// WRITE=1` writes ([`archive::report`]) and report.md links - the session's own, filed with the report.
fn report_path(rel: &str) -> bool {
    match rel.split('/').collect::<Vec<_>>().as_slice() {
        ["specs", f, file] => !f.is_empty() && *file == archive::report::REPORT,
        ["specs", f, dir, rest @ ..] => {
            !f.is_empty() && *dir == archive::report::DIR && rest.iter().all(|p| !p.is_empty())
        }
        _ => false,
    }
}

// Whether `path` is one `files` names, itself or under a directory it names.
fn named(path: &str, files: &[String]) -> bool {
    files.iter().any(|f| {
        let f = f.trim_start_matches("./").trim_end_matches('/');
        path == f || path.strip_prefix(f).is_some_and(|r| r.starts_with('/'))
    })
}

// What step 2 came to: whether a commit was made, the uncommitted paths it left - not the coordinator's, not named - and the
// paths `FILES=` named that were already committed where nothing was (477 T143), and a line for each request.md split on its way
// ([`requests_split`], 477 T308).
type Committed = (bool, Vec<String>, Vec<String>, Vec<String>);

// Of the paths `files` names, those committed already (477 T143): tracked with nothing to add, or - its deletion committed by hand
// (477 T149, f367) - in neither the index nor the tree but named by HEAD's history; a path untracked, ignored or never committed
// is not one, and its `git add` says why as before.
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

// Step 2 (462 T626): of the clone's tracked changes, the coordinator's own ([`l7r_shared::coordinator::kept_path`]: a feature's
// `tasks.md` and `request.md`, the reviewer notes, the review ledger; and a plan.md whose only change is the sections `make task-add`
// wrote, [`sections`], 462 T628), the tick's staged archive writes and the paths `files`
// names, committed on HEAD as `msg`; any other changed path left as it stands, named. Before 462 T626 a `git add -u` took every
// tracked change, and swept a dispatched spec-amend's half-written 346 spec.md into the session's commit 875c1b0ab6
// (2026-12-01).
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
        // a plan.md whose only change is the sections task-add wrote beside the boxes filed (462 T628)
        // a feature's report.md and its report/ parts, which make feature-report WRITE=1 writes (462 T630)
        if coordinator::kept_path(p)
            // a rolled-over tasks.md's part, the coordinator's as tasks.md is (477 T330)
            || super::carry::tasks_md(p)
            || report_path(p)
            || named(p, files)
            || sections::task_add_s(tree, p)?
            // a feature's arbiter.jsonl whose only change is done rows appended - a held home's landing's (477 T262)
            || done_rows::settled_s(tree, p)?
        {
            mine.push(p.to_owned());
        } else {
            left.push(p.to_owned());
        }
    }
    // a report's new files - report.md the first time, its report/ parts - are untracked, so the list above never names them (462 T630)
    let new = git(
        tree,
        &[
            "ls-files",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            "specs",
            l7r_shared::ledger::folder::DIR,
        ],
    )?
    .1;
    // and a review ledger month file a write started (484 T04)
    mine.extend(
        new.split('\0')
            .filter(|p| report_path(p) || l7r_shared::ledger::folder::is_ledger(p))
            .map(str::to_owned),
    );
    mine.sort();
    // a plan.md it commits past the md-size bar rolled over into its parts, which go into the commit (477 T328)
    split.extend(rolled::rolled(tree, &mine)?);
    let staged = git(tree, &["diff", "--cached", "--quiet"])?.0 != 0;
    // a named path committed already has nothing to add: its commit was `git commit`'s "HEAD detached from <sha>" refusal (477 T143)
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

// THE REQUEST SPLIT AT ITS FILING (477 T308): of the clone's changed paths `changed` (NUL-separated), each feature's request.md
// past the md-size bar ([`archive::MD_BOUND`]) cut into its `request/` parts by `make request-split`'s own step
// ([`archive::request::write`], 477 T294, which stages the index and the parts, so step 2's commit takes them); a line each said.
// WHY: the session appends the GM's words to request.md most turns he speaks, and the split was run by hand, so a request.md past
// the bar reached `staging` whole and stood for the next lane gate's md-size red; every request the session writes reaches
// `staging` through this filing.
fn requests_split(tree: &Path, changed: &str) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    for p in changed.split('\0').map(str::trim) {
        let Some(feature) = p
            .strip_prefix("specs/")
            .and_then(|r| r.strip_suffix(&format!("/{}", archive::request::REQUEST)))
            .filter(|f| !f.is_empty() && !f.contains('/'))
        else {
            continue;
        };
        let parts = archive::request::write(&tree.join("specs").join(feature))?;
        if !parts.is_empty() {
            said.push(format!(
                "file-staged: {p} was past the {}-byte md-size bar, so it was split (make request-split, 477 T294) and filed with its parts: {}",
                archive::MD_BOUND,
                parts.iter().map(|part| format!("specs/{feature}/{part}")).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    Ok(said)
}

// Steps 3 and 4, BY REF (477 T355; the GM 2026-12-12: "Should filing just go into the same commit queue the builders use?"): the
// swap run in a scratch tree of `tree` at `head`, so a replay's checkout and a stopped replay's `reset --hard` ([`replay`])
// never reach `tree`, as `make builder-done` lays a hand-in on `staging` off the builder's own checkout. At the clone's door
// (`make file-staged`, `COMMITTED=1`) the coordinator's tree is never merged or reset - moved after only by [`filing`]'s one plain
// checkout onto the tip (477 T591) - so a spec-cycle or tier-cycle committing in it while the filing runs is never moved off its commit; it takes `develop`'s tip by its
// own sync (`scripts/sync-with-main.sh`'s `take_develop`). WHY: on 2026-12-10 a hand checkout of `staging` and a filing in that tree
// while 483's spec-cycle committed there left 54994cc07d and d910852e54 on no branch. At the pages door (477 T88), where no session
// runs at the queue's end, step 5 stands: the tree moved to the tip by a plain checkout, which carries its uncommitted work, the
// edits laid onto the tip's text where that checkout would overwrite one ([`carried`], 468 T139), and where they do not lay the tree
// left at `head` and the second value says so.
fn filed_aside(
    tree: &Path,
    head: &str,
    between: Option<&dyn Fn()>,
    door: Door,
) -> Result<(Filed, Option<String>), String> {
    let aside = common_dir(tree)?.join(format!("l7r-file-staged-{}", std::process::id()));
    let place = aside.to_string_lossy().into_owned();
    must(tree, &["worktree", "add", "-q", "--detach", &place, head])?;
    let done = match md_size::md_sized(&aside, head) {
        Ok(None) => filed(&aside, head, between),
        Ok(Some(why)) | Err(why) => Err(why),
    };
    let _ = git(tree, &["worktree", "remove", "--force", &place]);
    let done = done?;
    if door == Door::Clone {
        return Ok((done, None));
    }
    // where staging moved, the pages tree to its tip - or, where something was held, to its own commit merged with it (477 T41)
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

// HELD COMMITS NEVER CHECKED OUT OVER (477 T105): where the tree's HEAD no longer stands at `from`, the commit the filing left it at,
// because another writer committed there while the filing ran, the note that it is left there, else none. WHY: on 2026-12-07 at
// 09:52:02 the spec-cycle committed 481's FR-014 (2e9101c03d) on the clone's 9f4534b8a5 while a filing run aside of its draft read
// that HEAD, and at 09:52:23 the filing's checkout of its own commit moved the clone off 2e9101c03d; the agent made it again.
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
pub(super) fn onto(tree: &Path, from: &str, to: &str) -> Result<Option<String>, String> {
    let note = under(tree, from, to)?;
    if note.is_none() {
        over_its_own(tree, to)?;
    }
    Ok(note)
}

// THE WAY BACK OVER THE COMMIT'S OWN FILES (477 T211): `tree` checked out at `to`, where the checkout stops only on untracked files
// that hold `to`'s own text byte for byte, those removed first and the checkout run again. WHY: on 2026-12-08 at 13:19:41 a
// filing's merge stopped and left 482's held drafts on disk untracked, and its checkout of the clone's own commit 27c441fab1 refused
// on them, so the clone stood at `staging`'s tip with its commits on no ref. A file in the way that differs is another writer's:
// kept, and the checkout's refusal returned as before.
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

// The clone at `tree` moved from `head` to `to` by a plain checkout, which carries its uncommitted work; the session's own edits of
// a file `to` changed too laid onto its text ([`carried`], 468 T139). Where they do not lay, the clone is left at `head` and the
// note returned names the checkout to run once that work is committed - `kept_back` whether the filing held something back, so
// `staging` lacks `head` and the clone's place is `to`, its own merge (477 T41).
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

// Whether `tip`, an ancestor of `head`, stands on `head`'s first-parent line (477 T433): `head`'s first parents walked until they
// enter `tip`'s ancestry, the last one's first parent `tip` itself - or `head` is `tip`.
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

// `head` brought onto `tip`: itself where `tip` is on its first-parent line (a fast-forward), else their merge, and how; where the merge
// stops, its files, the tree put back at `head`.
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
        // 477 T433: a HEAD holding the tip only off its first-parent line (a hand `git merge staging` in the clone, its second
        // parent) is merged by a commit of its own, the tip its first parent - a fast-forward made the clone's line `staging`'s, and
        // the correctness tier's chain `develop..S` ran over commits lacking `develop`'s own (check-2432 to check-2436)
        let of = format!("{head}^{{tree}}");
        let m = must(
            tree,
            &["commit-tree", &of, "-p", tip, "-p", head, "-m", &subject],
        )?;
        return Ok(Ok((m, "merged, staging's tip kept first".to_owned())));
    }
    // 477 T591: a clone off the tip's line is replayed onto it, commit by commit, never merged
    match replay::replayed(tree, head, tip)? {
        Ok((to, n, kept)) if kept.is_empty() => Ok(Ok((to, format!("replayed, {n} commit(s)")))),
        Ok((to, n, kept)) => Ok(Ok((
            to,
            format!("replayed, {n} commit(s), resolved: {}", kept.join(", ")),
        ))),
        Err(stop) => {
            onto(tree, tip, head)?;
            Ok(Err(stop))
        }
    }
}

// [`filed`]'s coverage judgment of the commit `kept` that `staging` takes, after the hold-back (477 T415), `[tip, merged, head]`
// the tip it files onto, the merged commit and the clone's: a note pointing into a held directory adds that directory to
// `held_back` and `kept` is made again without it; any other refusal, or one left once judged again, is returned, the tree put
// back onto `head` first.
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

// Step 3 and 4: `head` brought under `staging`, a lost swap done again on the tip that stands; `between` the test seam between
// the commit and the swap. The tip `staging` now holds and how it got there, or the files that stop.
fn filed(tree: &Path, head: &str, between: Option<&dyn Fn()>) -> Result<Filed, String> {
    let mut tip = branches::tip(tree, STAGING)?.unwrap_or_default();
    let first = tip.clone();
    for _ in 0..=TAKE_TRIES {
        let (to, how) = match brought(tree, head, &tip)? {
            Ok(it) => it,
            Err(stop) => return Ok(Err(stop)),
        };
        // the one writer's archive and roll-over, on the merged commit (477 T588)
        let (to, settled) = settled::after(tree, &tip, &to)?;
        // a task id on a second task line, which the filing would put on `staging` (464 T131): stopped before the swap
        let taken = super::taken_ids::introduced(tree, &tip, &to)?;
        if !taken.is_empty() {
            onto(tree, &to, head)?;
            return Ok(Err(Stop::Taken(taken)));
        }
        // what the landing's first pass would refuse once on `staging`, held back (468 T13)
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
        // the process reviewer notes or their ledger not whole, or coverage lost with no reason (479 T03), judged on the commit
        // `staging` takes, after the hold-back (477 T415): a note pointing into a held directory waits with it, any other refusal
        // stops the filing before the swap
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
        if let Some(seam) = between {
            seam();
        }
        match branches::advance(tree, STAGING, &to, &tip)? {
            Swap::Moved => {
                // a spec-only filing put onto develop at once, staging taking it (468 T192)
                let track = super::fast_track::filed(tree, &tip, &to)?;
                let own = to.clone();
                let to = match &track {
                    super::fast_track::Track::Moved { staging, .. } => staging.clone(),
                    _ => to,
                };
                // where something was held, the clone's own commit merged with the tip it filed (477 T41), a hand-in since kept (477 T47)
                let clone_at = if held_back.is_empty() {
                    to.clone()
                } else {
                    held::kept(tree, head, &merged, &to, &own)?
                };
                // left where a commit made under the filing stands, which [`filing`] says (477 T105)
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
                // a commit made under the filing is never merged over by the next try (477 T105)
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
// outside the tests).
#[must_use]
pub fn file(tree: &Path, msg: &str, files: &[String], between: Option<&dyn Fn()>) -> Reply {
    match run(tree, msg, files, between) {
        Ok(reply) => reply,
        Err(why) => said(String::new(), format!("file-staged: {why}\n"), 1),
    }
}

fn run(
    tree: &Path,
    msg: &str,
    files: &[String],
    between: Option<&dyn Fn()>,
) -> Result<Reply, String> {
    if let Some(why) = ground(tree, Door::Clone)? {
        return Ok(refused(&why));
    }
    // no tier-cycle commit lands in the clone while the filing runs (477 T211): the tree's commit lock, held to the reply
    let _lock = l7r_gate_reviews::reviews::clone_lock::held(
        tree,
        "make file-staged",
        l7r_gate_reviews::reviews::clone_lock::WAIT,
    )?;
    // the session's plan reviews' ledger rows, written into the clone for step 2 to commit with the rest (486 T09, `plan_rows.rs`)
    let rows = plan_rows::written(tree);
    let (made, left, done, mut split) = match committed(tree, msg, files)? {
        Ok(done) => done,
        Err(why) => return Ok(refused(&why)),
    };
    // a rolling file the clone's own commits carried past the bar, rolled over in a commit of its own (477 T411)
    match rolled::carried(tree)? {
        Ok(lines) => split.extend(lines),
        Err(why) => return Ok(said(String::new(), format!("file-staged: {why}\n"), 2)),
    }
    let mut reply = super::process_refs::filed(tree, || filing(tree, made, between, Door::Clone))?;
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

// THE CLONE'S HEAD FILED, NOTHING COMMITTED (468 T117; `make file-staged COMMITTED=1`): the commits a tool made on the clone's HEAD
// alone - the fix-up check's carry (`make tier-review DO=fixed`, the lane crate's `review::own`) and the ledger's rows (`make
// ledger-owed COMMIT=`, 467 T42) - brought under `staging` by steps 3 to 5, step 2 skipped: every uncommitted change, the session's own
// tasks.md edit too, is left as it stands and named. WHY: the headless `tier-cycle` wrote lane-125's carried task lines and its ledger
// row in the coordinator's tree and left them, and the session filed them by hand twice in one night (2026-12-03 ~07:40Z, ~08:25Z);
// a plain filing would have swept the session's own uncommitted edits into the tier-cycle's commit.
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
    let _lock = l7r_gate_reviews::reviews::clone_lock::held(
        tree,
        "make file-staged COMMITTED=1",
        l7r_gate_reviews::reviews::clone_lock::WAIT,
    )?;
    let left = lines(&git(tree, &["diff", "HEAD", "--no-renames", "--name-only"])?.1);
    // the roll-over of a rolling file its commits carried past the bar is a tool's own commit, as the refs' is (477 T411)
    let split = match rolled::carried(tree)? {
        Ok(lines) => lines,
        Err(why) => return Ok(said(String::new(), format!("file-staged: {why}\n"), 2)),
    };
    let mut reply = super::process_refs::filed(tree, || filing(tree, false, between, Door::Clone))?;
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

// The clone's own door after a filing: 477 T591, where nothing was held, the clone's detached HEAD moved onto the tip it filed - by
// a plain checkout, left where it stands where a commit was made under the filing or the checkout stops on uncommitted work, never
// a reset - so the clone stands on `staging`'s line and no hand merge of `staging` there makes a second merge base; then its kept
// ref set beside what was held (477 T355).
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

// Steps 3 to 5 and their reply, `made` whether step 2 committed; `door` whether the tree
// moves after ([`filed_aside`]: the pages tree alone, 477 T355).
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
    // the clone beside its last held filing, by ref (477 T355)
    let from = if door == Door::Clone {
        kept_ref::from(tree, &head)?
    } else {
        head.clone()
    };
    // a clone left beside `staging` holding no change of its own `staging` lacks - its commits replayed there, its checkout stopped
    // (477 T591) - has nothing to file
    if let Some(said) = replay::nothing_own(tree, &from, door == Door::Clone && from == head)? {
        return Ok(said);
    }
    // said by content, not ancestry: a held filing leaves the clone's own commits beside staging's copy of them (477 T215)
    let unfiled = l7r_gate_task::lacked::lacked(tree, &from)?;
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
        Err(Stop::Taken(ids)) => Ok(said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved, the clone untouched at its commit {}: the filing would put a task id on a second task line (spec-lint's 'task id ... is taken', which the landing gate refuses): {} - fix the line in the clone (merge {STAGING} by hand first where the second line came with it: git -C {c} merge --no-edit {STAGING}), then make file-staged MSG=\"<subject>\" again\n",
                short(&head),
                ids.join("; "),
                c = tree.display()
            ),
            1,
        )),
        Err(Stop::Coverage(found)) => Ok(said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved, the clone untouched at its commit {}: the filing changes the process reviewer notes or their coverage ledger, and l7r-gate check process-coverage refuses what it would put on {STAGING} (479 T03):\n{}- fix each in the clone as its line says, then make file-staged MSG=\"<subject>\" again\n",
                short(&head),
                found.iter().fold(String::new(), |mut s, f| {
                    let _ = writeln!(s, "  {f}");
                    s
                })
            ),
            1,
        )),
        Err(Stop::Merge(stops)) => Ok(said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved, the clone untouched at its commit {}: the replay onto {STAGING} stops on {} - {}\n",
                short(&head),
                lines(&stops.join("\n")).join("; "),
                archive_stop::route(&stops, tree)
            ),
            1,
        )),
    }
}

// `l7r-gate land --file-staged` (`make file-staged`), from the clone: `MSG`, `FILES` and `COMMITTED` ([`file_committed`]) read from
// the environment, as
// `make builder-done` reads MSG; `verb` `--file-pages`, the pages tree's filing at its queue's end ([`pages`], 477 T88).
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
        &msg,
        &files,
        &std::env::var("COMMITTED").unwrap_or_default(),
    )
}

// The filing `COMMITTED` chooses: a set value files HEAD alone ([`file_committed`]), refused beside a `MSG` or `FILES`.
fn chosen(tree: &Path, msg: &str, files: &[String], committed: &str) -> Reply {
    match (!committed.trim().is_empty(), msg.trim().is_empty() && files.is_empty()) {
        (true, true) => file_committed(tree, None),
        (true, false) => refused("COMMITTED=1 files the clone's HEAD and commits nothing, so MSG= and FILES= name nothing to it - give one or the other"),
        (false, _) => file(tree, msg, files, None),
    }
}

pub use from_held::file_from;

mod archive_stop;
mod carried;
mod coverage;
mod done_rows;
mod from_held;
mod held;
mod kept_ref;
mod md_size;
mod pages;
mod plan_rows;
pub(super) use plan_rows::file_rows;
mod replay;
mod rolled;
mod sections;
mod settled;
pub mod tick;

#[cfg(test)]
mod tests;
