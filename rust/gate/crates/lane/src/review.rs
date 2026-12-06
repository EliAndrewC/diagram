//! THE TIER REVIEW OF A BATCH (feature 464 T06; FR-012 as amended 2026-11-28, late evening): at the tier `review-tier` names
//! (develop-to-main to start) ONE plan-review dispatch reads the `Decisions:` lists and the code of every change the tier lands,
//! beside lint, coverage and the other standards checks. This module is the command the batch calls (`l7r-gate lane review`,
//! `make tier-review`); its findings log, the classes and the figures are the reviews crate's `tier_review`.
//!
//! - `bundle <batch> [<commit>...]` writes `l7r-lane/reviews/<batch>.md`: the rubric and the reply's form, then a section a change -
//!   its feature and tasks (the pool log's `done` line), its subject, its Decisions list and its diff against its first parent, cut at
//!   [`DIFF_CAP`] - and prints the dispatch (`spec-fidelity`, MODE 4's plan review, one agent over the whole batch). The commits are
//!   the batch's `changes` (the lane's log) where none are named, then its `review_only` commits (464 T28: an integrate repair's
//!   commit, shown with the repair it answers and never ticked). A change another batch's review already read (the latest `reviewed`
//!   line naming it, `tier_review::earlier`, 464 T50; or a fix-up's checked `fixed` line, its check read as its review, 464 T53; a log name matched by its git patch-id where the change was carried onto a new base as a
//!   new commit or is named short, 464 T73) is CARRIED as one line naming that review where its findings there are all
//!   answered, and shown whole with them listed where any is open. WHY: a batch formed after an ended one re-bundled the ended
//!   batch's changes - lane-14 to lane-17 each re-read lane-13's 14 (lane-16: 29 changes, 26 reviewed before, 766 KB).
//! - `record <batch> <reply> [<commit>...]` records the reviewer's reply: each finding with its class, dependent and occurred
//!   answers, refused whole where any finding is unclassified. A finding of a class `tier_review::CARRIED` names (`edge`; `prose` held
//!   back by its guard, review f239; 468 T165, a trial, the GM 2026-12-05: fix-in-place applied past its use) is CARRIED there and then, as the fix-up check's
//!   `stops: no` findings are ([`file_each`]): filed as a task tied to its commit under its change's feature, or folded where
//!   trivial, deferred to it - so it holds nothing and the batch's fix-up is never asked for it. A filing that fails leaves the
//!   finding red, the fix-in-place route, its `make task-add` named.
//! - `fixed <batch> <commit>` writes the FIX-UP CHECK's bundle (464 T28, the tier review's 5bd10f8d1c),
//!   `l7r-lane/reviews/<batch>-fixup.md`: the open findings, then the fix-up's commit as a change is shown - and prints its ONE
//!   dispatch, exit 3 (owed); `fixed <batch> <commit> <reply>` records that reply (`tier_review::fixed`): the findings it answered,
//!   those it left open (still red) and any it filed on the fix-up's own commit. No `fixed` line comes of the commit's arrival alone.
//!   A finding on the fix-up's own commit marked `stops: no` (464 T64, the round arbiter's ask:lane-24-fixup) is CARRIED: the batch
//!   stays green for it, so the runner lands it, and each is filed as a task line (`make task-add`'s own code, [`file_task`]) under
//!   the feature the answered findings share, else [`HOME`] - in place of the hand-written `fixed` line of 2026-11-29 (lane-24).
//!   An open finding the check leaves `OPEN ... | stops: no` (464 T124: a stale task line, a scope point; lane-34's f56) is carried
//!   the same way, filed under its own change's feature. A finding a task line already carries - its deferral, or an open line of
//!   the tree or of `staging` naming the batch and the finding - is named, never filed again (468 T117,
//!   `l7r_gate_task::task_add::carried`), and what the carry wrote is committed alone on the tree's HEAD ([`own`]), for the
//!   `tier-cycle`'s `make file-staged COMMITTED=1` to file onto `staging`, so no filing is left to the session's hand.
//! - `reply <output-file> <reply-file>` waits, at most [`wait_reply::WAIT`] a call, for the reviewer's final reply in its transcript
//!   and saves it whole (468 T26): the `tier-cycle` agent's wait in its own turn, exit 3 while it is owed. It IS the general
//!   `make wait-reply FORM=verdict` ([`wait_reply::await_reply`] in [`Form::Verdict`], 468 T33), its saved line pointing on to the
//!   record (468 T35: T26's own reading of the transcript, a copy of T33's, went).
//! - `state <batch>`: `owed`, `red` with its units (`review <id> <class>`, each one a fix-up pass fixes, FR-004) or `green`, exit
//!   0 only on green - what the batch asks before it moves `main` ("`main` moves only on a green batch, the review included").
//!
//! WHY a bundle and a recorded reply, not an agent the binary runs: the gate starts no agent (a review is the session's dispatch,
//! `docs/reviews.md`), and a recorded, parsed reply is what keeps every finding classified ("never a bare count").

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_gate_core::Reply;
use l7r_gate_reviews::reviews::tier_review::{
    self, Change, Class, Earlier, State, FINDING, VERDICT,
};
use l7r_gate_reviews::reviews::wait_reply::{self, Form};

use crate::lane::git;
use crate::log;
use crate::runner::run::snapshot::{review, REVIEW_ONLY};

/// The bundles' directory, in the lane's directory of the git common directory.
pub const DIR: &str = "reviews";
/// A change's diff is cut at this many bytes, the rest named by its `git show` (GUESS knob: a reading aid for one agent's context
/// over a whole batch; the median hand-in's diff is well under it).
pub const DIFF_CAP: usize = 40_000;
/// The agent the review runs on: the plan review's.
pub const AGENT: &str = "spec-fidelity";
/// The agent the ONE dispatch names (464 T84; the GM 2026-11-30: "I'm still seeing a LOT of chatter in this session"): it
/// dispatches [`AGENT`] on the bundle, saves its reply, records it with `make tier-review` and writes its ledger row, and returns
/// one line - so the coordinating session spends one dispatch and one wake on a review, not the loop's six turns
/// (`.claude/agents/tier-cycle.md`).
pub const CYCLE: &str = "tier-cycle";
/// The feature a carried finding is filed under where the findings its fix-up answered name no one feature (464 T64): the tier's
/// own, whose tooling the batch's landing runs.
pub const HOME: &str = "464";

const USAGE: &str = "usage: l7r-gate lane review bundle|state <batch> [<commit>...] | record <batch> <reply-file> [<commit>...] | fixed <batch> <commit> [<reply-file>] | reply <output-file> <reply-file> (make tier-review DO=bundle|record|fixed|state BATCH= [REPLY=] [COMMIT=] [COMMITS=], DO=reply OUTPUT= REPLY=)\n";

/// A change as the bundle shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub change: Change,
    pub subject: String,
    /// The `Decisions:` list as the message writes it, from its line to the message's end or its next blank line after an item.
    pub decisions: Option<String>,
    pub diff: String,
    /// The repair an integrate hand-in's commit answers: a review-only change (464 T28).
    pub repair_of: Option<String>,
    /// Its review in an earlier batch (464 T50; set by [`write_bundle`] alone): its findings there answered, it is carried as one
    /// line naming that review; some open, it is shown whole with them listed.
    pub earlier: Option<Earlier>,
}

/// The `Decisions:` list of a commit's `message` (the hand-in's form, `land`'s `hand_in::decisions`): its opening line and the
/// items under it.
#[must_use]
pub fn decisions(message: &str) -> Option<String> {
    let mut lines = message.lines();
    let first = lines
        .by_ref()
        .find(|l| l.trim_start().starts_with("Decisions:"))?;
    let mut out = vec![first.trim().to_owned()];
    // `Decisions: none` (or any words on its line) is the whole list
    if !first
        .trim()
        .trim_start_matches("Decisions:")
        .trim()
        .is_empty()
    {
        return Some(first.trim().to_owned());
    }
    let mut items = false;
    for l in lines {
        let t = l.trim();
        if t.is_empty() {
            if items {
                break;
            }
            continue;
        }
        let item = t.starts_with("- ") || t.starts_with("* ");
        // an item, or a line indented under one, carries the list on
        if !(item || items && l.starts_with(char::is_whitespace)) {
            break;
        }
        items = true;
        out.push(l.trim_end().to_owned());
    }
    Some(out.join("\n"))
}

/// The batch's changes: `named`, else the `changes` of the lane log's `batch` line for `batch`.
fn commits(common: &Path, batch: &str, named: &[String]) -> Result<Vec<String>, String> {
    if !named.is_empty() {
        return Ok(named.to_vec());
    }
    log::batches(&log::read(common))
        .into_iter()
        .find(|b| b.id == batch)
        .map(|b| {
            let review = b.lines.first().and_then(|x| x[REVIEW_ONLY].as_array().cloned());
            let mut all = b.changes;
            all.extend(review.into_iter().flatten().filter_map(|c| c.as_str().map(str::to_owned)));
            all
        })
        .filter(|c| !c.is_empty())
        .ok_or_else(|| format!("tier review: the lane's log holds no batch {batch} with changes - name its commits\n"))
}

/// Each commit as the review reads it, its feature and tasks from the pool log's hand-ins (none where no `done` line names it).
///
/// # Errors
///
/// A commit `tree`'s objects do not hold.
pub fn shown(common: &Path, tree: &Path, commits: &[String]) -> Result<Vec<Shown>, String> {
    let pool = log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
    let hand_ins = log::hand_ins(&pool);
    // an integrate repair's `done` line: no hand-in, the repair it answers (464 T28)
    let repair_of = |full: &str| -> Option<String> {
        let line = pool.iter().rev().find(|l| {
            l["event"] == "done"
                && l["handed_in"] != true
                && l["commit"].as_str().is_some_and(|c| log::names(full, c))
        })?;
        line["repair_of"].as_str().map(str::to_owned)
    };
    commits
        .iter()
        .map(|c| {
            let full = git(tree, &["rev-parse", "--verify", &format!("{c}^{{commit}}")])
                .map(|s| s.trim().to_owned())
                .ok_or_else(|| format!("tier review: {c} is no commit here\n"))?;
            let message = git(tree, &["log", "-1", "--format=%B", &full]).unwrap_or_default();
            let h = hand_ins.iter().rev().find(|h| log::names(&full, &h.commit));
            let mut diff = git(tree, &["show", "--format=", "--first-parent", "-p", &full])
                .unwrap_or_default();
            if diff.len() > DIFF_CAP {
                let cut = (0..=DIFF_CAP)
                    .rev()
                    .find(|&i| diff.is_char_boundary(i))
                    .unwrap_or(0);
                diff.truncate(cut);
                let _ = write!(
                    diff,
                    "\n[cut at {DIFF_CAP} bytes: the rest is `git show {full}`]\n"
                );
            }
            Ok(Shown {
                change: Change {
                    commit: full.clone(),
                    feature: h.map(|h| h.feature.clone()).unwrap_or_default(),
                    tasks: h.map(|h| h.tasks.clone()).unwrap_or_default(),
                },
                subject: message.lines().next().unwrap_or_default().to_owned(),
                decisions: decisions(&message),
                repair_of: if h.is_none() { repair_of(&full) } else { None },
                diff,
                earlier: None,
            })
        })
        .collect()
}

/// The bundle's text (the module's doc).
#[must_use]
pub fn text(batch: &str, shown: &[Shown]) -> String {
    let (carried, whole): (Vec<&Shown>, Vec<&Shown>) = shown.iter().partition(|s| is_carried(s));
    let mut out = format!("# The tier review of batch {batch}\n\n");
    let _ = writeln!(out, "MODE 4 (plan review), batched (feature 464 T06; FR-012 as amended 2026-11-28): no builder of these {} change(s) wrote a plan section; each commit's `Decisions:` list stands in its place. Judge each list and the code against the task line it names (read the task's line in its feature's tasks.md, and the spec it cites). Find what is WRONG - a defect, a decision the task line or the GM's words do not allow - never a difference of taste.\n", shown.len());
    if !carried.is_empty() {
        let _ = writeln!(out, "{} of them, listed last under \"Changes already reviewed\", were read by the earlier batch review each names, and its findings on them are answered (464 T50): pass each on that review - file a finding on one only where a change shown here breaks it. A change shown whole with an earlier review's findings still open: carry each still true as a finding line of this reply.\n", carried.len());
    }
    out.push_str("Classify every finding, one line each, exactly so:\n\n");
    let _ = writeln!(out, "    {FINDING}<commit, 7 or more hex> | <class> | dependent: yes|no | occurred: yes|no | <what is wrong and the fix>\n");
    out.push_str("The class, one of:\n");
    for c in Class::ALL {
        let _ = writeln!(out, "- `{}`: {}", c.word(), c.means());
    }
    let _ = writeln!(out, "\nAn `{}` finding is carried as a task tied to its commit and holds nothing (468 T165); the other classes hold the batch for its one fix-up.\n", tier_review::CARRIED.map(Class::word).join("` or `"));
    out.push_str("`dependent`: yes where a change built on this one (here or since) had to change with the fix. `occurred`: yes where the wrong case has already happened in the record, not only could. End the reply with ONE line ");
    let _ = writeln!(
        out,
        "`{VERDICT} CLEAR` (no finding line) or `{VERDICT} FINDINGS`.\n"
    );
    for s in whole {
        section(&mut out, s);
    }
    if !carried.is_empty() {
        out.push_str("## Changes already reviewed\n\n");
    }
    for s in carried {
        let c = &s.change;
        let at = s.earlier.as_ref().map_or("", |e| e.batch.as_str());
        let _ = writeln!(
            out,
            "- {} - {} (feature {}, tasks {}): reviewed in batch {at}, its findings on it answered",
            &c.commit[..c.commit.len().min(10)],
            s.subject,
            or_dash(&c.feature),
            tasks(c)
        );
    }
    out
}

/// Whether `s` was reviewed in an earlier batch with nothing of it open: one line, not its diff (464 T50).
fn is_carried(s: &Shown) -> bool {
    s.earlier.as_ref().is_some_and(|e| e.open.is_empty())
}

fn tasks(c: &Change) -> String {
    if c.tasks.is_empty() {
        "(no hand-in names it)".to_owned()
    } else {
        c.tasks.join(", ")
    }
}

fn or_dash(s: &str) -> &str {
    if s.is_empty() {
        "-"
    } else {
        s
    }
}

/// One change's section of a bundle: its heading, feature and tasks, Decisions list and diff.
fn section(out: &mut String, s: &Shown) {
    let c = &s.change;
    let _ = writeln!(
        out,
        "## {} - {}\n",
        &c.commit[..c.commit.len().min(10)],
        s.subject
    );
    if let Some(r) = &s.repair_of {
        let _ = writeln!(out, "Review only: an integrate repair's commit, answering repair {r} - it asked no first pass, so this review is its one read; it is never ticked.\n");
    }
    let _ = writeln!(
        out,
        "Feature {}, tasks {}.\n",
        or_dash(&c.feature),
        tasks(c)
    );
    if let Some(e) = &s.earlier {
        let _ = writeln!(
            out,
            "Reviewed before in batch {}, its findings on it still open there:\n",
            e.batch
        );
        for (id, text) in &e.open {
            let _ = writeln!(out, "- {id}: {text}");
        }
        out.push('\n');
    }
    match &s.decisions {
        Some(d) => {
            let _ = writeln!(out, "{d}\n");
        }
        None => out.push_str("(no Decisions: list in the message)\n\n"),
    }
    let _ = writeln!(out, "```diff\n{}\n```\n", s.diff.trim_end());
}

/// The bundle's file for `batch` under `common`.
#[must_use]
pub fn bundle_path(common: &Path, batch: &str) -> PathBuf {
    common.join(log::DIR).join(DIR).join(format!("{batch}.md"))
}

/// `l7r-gate lane review <args>` (the module's doc) in the clone `common`, the commits read in `tree`.
#[must_use]
pub fn cli(args: &[&str], common: &Path, tree: &Path, now: &str) -> Reply {
    let rest = |n: usize| {
        args.get(n..)
            .unwrap_or_default()
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>()
    };
    let said = match args {
        ["bundle", batch, ..] => bundle(common, tree, batch, &rest(2)),
        ["record", batch, reply, ..] => record(
            common,
            tree,
            now,
            batch,
            Path::new(reply),
            &rest(3),
            &file_task,
        ),
        ["fixed", batch, commit] => check_bundle(common, tree, batch, commit),
        ["fixed", batch, commit, reply] => fixup_commit(common, tree, batch, commit)
            .and_then(|c| fixed((common, tree), now, batch, &c, Path::new(reply), &file_task)),
        ["state", batch] => Ok(state(common, batch)),
        ["reply", transcript, file] => await_verdict(Path::new(transcript), Path::new(file)),
        _ => return out(String::new(), USAGE.to_owned(), 2),
    };
    match said {
        Ok((text, code)) => out(text, String::new(), code),
        Err(e) => out(String::new(), e, 1),
    }
}

/// The reviewer's reply awaited (the module's doc): the general wait in the verdict form, its saved line naming the record next.
fn await_verdict(transcript: &Path, file: &Path) -> Result<(String, i32), String> {
    let (said, code) = wait_reply::await_reply(
        transcript,
        file,
        Form::Verdict,
        wait_reply::WAIT,
        wait_reply::STEP,
    )?;
    // the record's line follows a saved reply only (a wait that ended without one says so alone)
    let next = (code == 0).then(|| format!(
        "tier review: record it: make tier-review DO=record (a review) or DO=fixed COMMIT= (a fix-up check) with REPLY={}\n",
        file.display()
    ));
    Ok((said + &next.unwrap_or_default(), code))
}

/// The bundle of `batch` written (the module's doc): its file, its changes, those with a Decisions list and those carried by reference
/// from an earlier review (464 T50, [`tier_review::earlier`]) - what the command and the snapshot batch's ask (464 T09,
/// `runner::run::snapshot::review`) both say.
///
/// # Errors
///
/// No commits to read, a commit the tree does not hold, or the file that cannot be written.
pub fn write_bundle(
    common: &Path,
    tree: &Path,
    batch: &str,
    named: &[String],
) -> Result<(PathBuf, usize, usize, usize), String> {
    let log = tier_review::read(common);
    let mut shown = shown(common, tree, &commits(common, batch, named)?)?;
    let mut commits_named: BTreeSet<String> = log_names(&log, batch);
    commits_named.extend(shown.iter().map(|s| s.change.commit.clone()));
    let ids = patch_ids(tree, &commits_named);
    for s in &mut shown {
        let full = s.change.commit.as_str();
        let own = ids.get(full);
        let same = |c: &str| {
            (c.len() >= 7 && full.starts_with(c)) || own.is_some_and(|p| ids.get(c) == Some(p))
        };
        s.earlier = tier_review::earlier_by(&log, batch, &same);
    }
    let file = bundle_path(common, batch);
    std::fs::create_dir_all(file.parent().unwrap_or(common))
        .and_then(|()| std::fs::write(&file, text(batch, &shown)))
        .map_err(|e| format!("tier review: {}: {e}\n", file.display()))?;
    let listed = shown.iter().filter(|s| s.decisions.is_some()).count();
    let carried = shown.iter().filter(|s| is_carried(s)).count();
    Ok((file, shown.len(), listed, carried))
}

/// Every commit name the findings log holds outside `batch`'s own lines: the `changes` of a `reviewed` line, the `commit` of a
/// `finding` or `fixed` line - the names a change of the batch is matched against (464 T73).
fn log_names(log: &[serde_json::Value], batch: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for l in log.iter().filter(|l| l["batch"] != batch) {
        let changes = l["changes"].as_array().into_iter().flatten();
        out.extend(
            changes
                .chain(std::iter::once(&l["commit"]))
                .filter_map(serde_json::Value::as_str)
                .map(str::to_owned),
        );
    }
    out
}

/// Each of `names` that is a commit of `tree` with its `git patch-id --stable` (464 T73), in two programs' runs and one pipe
/// whatever the count: `git cat-file --batch-check` resolves the names (a short one too; one that is no commit is left out), and
/// one `git show` of them all is piped into `git patch-id`. A commit with an empty diff has no patch-id and matches only by name.
/// WHY a patch-id: a re-formed batch carries each change onto a new base as a new commit, so its name is not the one the earlier
/// review recorded, while its diff - which is what the review read - is; lane-24's bundle re-judged lane-23's changes so.
fn patch_ids(tree: &Path, names: &BTreeSet<String>) -> BTreeMap<String, String> {
    let list: Vec<&String> = names.iter().collect();
    let input = list.iter().fold(String::new(), |mut t, n| {
        let _ = writeln!(t, "{n}^{{commit}}");
        t
    });
    let resolved =
        piped(tree, &["cat-file", "--batch-check=%(objectname)"], &input).unwrap_or_default();
    // a name that is no commit prints `<name> missing` on its line, never a bare id
    let full: Vec<(&String, &str)> = list
        .into_iter()
        .zip(resolved.lines())
        .filter(|(_, r)| !r.contains(' '))
        .collect();
    let mut args = vec!["show", "--first-parent", "-p", "--format=commit %H"];
    let commits: BTreeSet<&str> = full.iter().map(|(_, f)| *f).collect();
    args.extend(commits.iter().copied());
    let by_commit: BTreeMap<String, String> = shown_ids(tree, &args)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(p, c)| (c.to_owned(), p.to_owned()))
        .collect();
    full.into_iter()
        .filter_map(|(n, f)| Some((n.clone(), by_commit.get(f)?.clone())))
        .collect()
}

/// `git -C tree args` with `input` on its standard input: its stdout where it succeeded.
fn piped(tree: &Path, args: &[&str], input: &str) -> Option<String> {
    let mut child = l7r_gate_core::spawn::spawn(
        Command::new("git")
            .arg("-C")
            .arg(tree)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()),
    )
    .ok()?;
    let mut stdin = child.stdin.take()?;
    let text = input.to_owned();
    // written from a thread of its own, so a large list never fills the pipe while its output waits to be read
    let writer = std::thread::spawn(move || stdin.write_all(text.as_bytes()));
    let done = child.wait_with_output().ok()?;
    let _ = writer.join();
    done.status
        .success()
        .then(|| String::from_utf8_lossy(&done.stdout).into_owned())
}

/// `git show <args>` piped into `git patch-id --stable` in `tree`: its `<patch-id> <commit>` lines.
fn shown_ids(tree: &Path, args: &[&str]) -> Option<String> {
    let git = || {
        let mut c = Command::new("git");
        c.arg("-C").arg(tree).stderr(Stdio::null());
        c
    };
    let mut show = l7r_gate_core::spawn::spawn(git().args(args).stdout(Stdio::piped())).ok()?;
    let out = show.stdout.take()?;
    let ids = l7r_gate_core::spawn::spawn(
        git()
            .args(["patch-id", "--stable"])
            .stdin(out)
            .stdout(Stdio::piped()),
    )
    .and_then(std::process::Child::wait_with_output);
    let _ = show.wait();
    Some(String::from_utf8_lossy(&ids.ok()?.stdout).into_owned())
}

fn bundle(
    common: &Path,
    tree: &Path,
    batch: &str,
    named: &[String],
) -> Result<(String, i32), String> {
    let (file, count, listed, carried) = write_bundle(common, tree, batch, named)?;
    Ok((format!(
        "tier review: {count} change(s), {listed} with a Decisions list, {carried} carried by reference from an earlier review, bundled at {}\n  {}\n",
        file.display(),
        review_dispatch(common, &file, batch)
    ), 0))
}

/// The tree `make tier-review` runs in for the git common directory `common`: the coordinator's, the layout resolver's word (463
/// T049) - with no registry entry the common directory's parent; in the develop branch layout the registry's entry, never the
/// main checkout holding `common`. The prompts name it `TREE=` (463 T182; `CLONE=` before).
fn tree_of(common: &Path) -> PathBuf {
    l7r_shared::layout::Layout::from_common(common).coordinator()
}

/// The batch review's ONE dispatch, as the command and the snapshot batch's ask both say it: the [`CYCLE`] agent on the bundle `file`.
#[must_use]
pub fn review_dispatch(common: &Path, file: &Path, batch: &str) -> String {
    format!(
        "dispatch ONE `{CYCLE}` agent (run_in_background), its prompt `{}` - it runs the `{AGENT}` MODE 4 review on the bundle, saves its reply, records it (make tier-review DO=record BATCH={batch} REPLY=<the reply's file>), writes its ledger row and returns one line",
        review_prompt(common, file, batch)
    )
}

/// The batch review's [`CYCLE`] prompt on the bundle `file`, whole: what [`review_dispatch`] names and the lane's runner gives the
/// agent it starts itself (468 T78, `crate::dispatch`).
#[must_use]
pub fn review_prompt(common: &Path, file: &Path, batch: &str) -> String {
    format!(
        "MODE review: TREE={} BATCH={batch} BUNDLE={}",
        tree_of(common).display(),
        file.display()
    )
}

/// The fix-up check's bundle file of `batch`.
#[must_use]
pub fn check_path(common: &Path, batch: &str) -> PathBuf {
    common
        .join(log::DIR)
        .join(DIR)
        .join(format!("{batch}-fixup.md"))
}

/// THE FIX-UP CHECK'S BUNDLE written (the module's doc): batch `batch`'s open findings, the folds handed to its fix-up
/// (`tier_review::fold::handed`, review f221 of lane-164) and its fix-up's `commit`, read in `tree`; its file.
///
/// # Errors
///
/// No finding open, a commit the tree does not hold, or the file that cannot be written.
pub fn write_check(
    common: &Path,
    tree: &Path,
    batch: &str,
    commit: &str,
) -> Result<PathBuf, String> {
    let log = tier_review::read(common);
    let open = tier_review::open_findings(&log, batch);
    if open.is_empty() {
        return Err(format!("tier review: batch {batch} has no finding open\n"));
    }
    let folds = tier_review::fold::handed(&log, batch);
    let mut shown_text = String::new();
    for s in shown(common, tree, &[commit.to_owned()])? {
        section(&mut shown_text, &s);
    }
    let file = check_path(common, batch);
    std::fs::create_dir_all(file.parent().unwrap_or(common))
        .and_then(|()| {
            std::fs::write(
                &file,
                tier_review::check_text(batch, commit, &open, &folds, &shown_text),
            )
        })
        .map_err(|e| format!("tier review: {}: {e}\n", file.display()))?;
    Ok(file)
}

/// The fix-up check's ONE dispatch, as the command and the snapshot batch's ask both say it: the [`CYCLE`] agent on the bundle
/// `file`, the fix-up's `commit` as given (the owed line's is the full one, which `make tier-review DO=fixed` matches).
#[must_use]
pub fn check_dispatch(common: &Path, file: &Path, batch: &str, commit: &str) -> String {
    format!(
        "dispatch ONE `{CYCLE}` agent (run_in_background), its prompt `{}` - it runs the `{AGENT}` MODE 4 fix-up check on the bundle, saves its reply, records it (make tier-review DO=fixed BATCH={batch} COMMIT={commit} REPLY=<the reply's file>), writes its ledger row and returns one line",
        check_prompt(common, file, batch, commit)
    )
}

/// The fix-up check's [`CYCLE`] prompt on the bundle `file`, whole (468 T78, as [`review_prompt`]).
#[must_use]
pub fn check_prompt(common: &Path, file: &Path, batch: &str, commit: &str) -> String {
    format!(
        "MODE check: TREE={} BATCH={batch} COMMIT={commit} BUNDLE={}",
        tree_of(common).display(),
        file.display()
    )
}

fn check_bundle(
    common: &Path,
    tree: &Path,
    batch: &str,
    commit: &str,
) -> Result<(String, i32), String> {
    let file = write_check(common, tree, batch, commit)?;
    Ok((
        format!(
            "tier review: {batch}'s fix-up {commit} is owed its check before it answers any finding (464 T28), bundled at {}\n  {}\n",
            file.display(),
            check_dispatch(common, &file, batch, commit)
        ),
        3,
    ))
}

/// THE FIX-UP'S COMMIT AS THE RUNNER NAMES IT (464 T57): `commit` resolved in `tree` to its full name - the runner's `owed` line names
/// the forty characters and asks the check recorded under them, so a `fixed` line under a short name (batch lane-23 on 2026-11-29,
/// `COMMIT=5efd9245cc`) left the batch awaiting its check and every resume passing it by, writing nothing - refused where it names
/// no commit, or another than the fix-up the batch's last `owed` line waits on.
fn fixup_commit(common: &Path, tree: &Path, batch: &str, commit: &str) -> Result<String, String> {
    let at = git(tree, &["rev-parse", "-q", "--verify", &format!("{commit}^{{commit}}")])
        .map(|s| s.trim().to_owned())
        .ok_or_else(|| format!("tier review: {commit} names no commit in {} - give the fix-up's commit as the batch's owed line names it (make lane)\n", tree.display()))?;
    let lines = log::read(common);
    let owed = lines
        .iter()
        .rev()
        .find(|x| x["event"] == "owed" && x["batch"] == batch && x[review::FIELD].is_string());
    match owed.and_then(|x| x[review::FIXUP].as_str()) {
        Some(waits) if waits != at => Err(format!("tier review: {batch} waits on the check of its fix-up {waits}, not {at} - record the reply under COMMIT={waits}\n")),
        _ => Ok(at),
    }
}

/// A carried finding filed as a task (464 T64): the tree it is filed in, `feature` and the task's `title`; the id it was filed
/// under, or why not.
pub(crate) type FileTask<'a> = &'a dyn Fn(&Path, &str, &str) -> Result<String, String>;

/// `make task-add F=<feature> TITLE=<title>`'s own code run in `tree` (the session's clone, where `make tier-review` runs): the id
/// its reply names, or the reply's words where it filed nothing.
fn file_task(tree: &Path, feature: &str, title: &str) -> Result<String, String> {
    let said = l7r_gate_task::task_add::cli(&[feature.to_owned()], tree, title);
    filed_id(&said.stdout)
        .ok_or_else(|| format!("{}{}", said.stdout, said.stderr).trim().to_owned())
}

/// The id a `task-add` reply says it filed (`task-add: T<n> filed in ...`).
fn filed_id(stdout: &str) -> Option<String> {
    stdout.lines().find_map(|l| {
        let (id, _) = l.strip_prefix("task-add: ")?.split_once(" filed in ")?;
        Some(id.to_owned())
    })
}

/// The feature a carried finding of `batch` is filed under: the one feature the findings `answered` name in `log`, else [`HOME`].
fn home(log: &[serde_json::Value], batch: &str, answered: &[String]) -> String {
    let mut features: Vec<&str> = log
        .iter()
        .filter(|l| l["event"] == "finding" && l["batch"] == batch)
        .filter(|l| answered.iter().any(|a| l["id"] == a.as_str()))
        .filter_map(|l| l["feature"].as_str())
        .collect();
    features.sort_unstable();
    features.dedup();
    match features.as_slice() {
        [one] => (*one).to_owned(),
        _ => HOME.to_owned(),
    }
}

fn fixed(
    (common, tree): (&Path, &Path),
    now: &str,
    batch: &str,
    commit: &str,
    reply: &Path,
    file: FileTask,
) -> Result<(String, i32), String> {
    let text = std::fs::read_to_string(reply)
        .map_err(|e| format!("tier review: {}: {e}\n", reply.display()))?;
    let (c, ids) = tier_review::fixed(common, now, batch, commit, &text)?;
    let mut said = format!(
        "tier review: {batch}'s fix-up {commit} checked - answered: {}",
        list(&c.answered)
    );
    let stops: Vec<&String> = ids
        .iter()
        .zip(&c.found)
        .filter(|(_, f)| f.stops != Some(false))
        .map(|(id, _)| id)
        .collect();
    if c.open.is_empty() && stops.is_empty() {
        said.push_str(" - the review green\n");
        return Ok(carry(
            (&tier_review::read(common), common, now),
            batch,
            commit,
            &c,
            &ids,
            (tree, file),
            said,
        ));
    }
    let _ = writeln!(
        said,
        "; still open: {}; filed on the fix-up: {} - red, the fix-up spent: an open finding is the red its gate repeats, which ejects its change (FR-004)",
        list(&c.open),
        list(&ids)
    );
    // 464 T126: the `fixed` line carries its `stops: no` findings red or green, which answers them - filed here too, or lost.
    let (said, _) = carry(
        (&tier_review::read(common), common, now),
        batch,
        commit,
        &c,
        &ids,
        (tree, file),
        said,
    );
    Ok((said, 1))
}

/// A fix-up check's carried findings (`stops: no`, 464 T64) each filed as a task, `said` the check's line: each one's task named,
/// and where a filing failed, the `make task-add` to run by hand - exit 1, a green batch still green. The open findings it left
/// open stopping nothing (464 T124) are filed after its own, each under its change's feature (else [`HOME`]) with its first words.
/// Asked on a red check too (464 T126): its `fixed` line carries them as well, which answers them, so filed only on green they
/// vanished from the record; its own `stops: yes` findings stay the batch's red and are filed as nothing. Each one filed is
/// recorded DEFERRED to its task (`tier_review::defer`, 468 T106), the answer a later void of the fix-up leaves standing. One already
/// carried is named and deferred to its line, and the filings are committed alone on the tree's HEAD (468 T117, [`own`]). One whose
/// title `task_add::trivial::class` reads as trivial (a prose finding, a lint) is FOLDED, no task: `tier_review::fold`, the next
/// fix-up handed it to mend (468 T152).
fn carry(
    (log, common, now): (&[serde_json::Value], &Path, &str),
    batch: &str,
    commit: &str,
    c: &tier_review::Checked,
    ids: &[String],
    (tree, file): (&Path, FileTask),
    said: String,
) -> (String, i32) {
    let short = &commit[..commit.len().min(10)];
    let carried = ids
        .iter()
        .zip(&c.found)
        .filter(|(_, f)| f.stops == Some(false));
    let own = carried.map(|(id, f)| {
        let title = format!(
            "the tier review of batch {batch}: the fix-up {short}'s own finding {id} ({}, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - {}",
            f.class.word(),
            f.text
        );
        (id.clone(), home(log, batch, &c.answered), title)
    });
    let left = c.carried.iter().map(|(id, why)| {
        let line = log
            .iter()
            .find(|l| l["event"] == "finding" && l["batch"] == batch && l["id"] == id.as_str());
        let field = |k: &str| line.and_then(|l| l[k].as_str()).unwrap_or_default().to_owned();
        let feature = Some(field("feature")).filter(|f| !f.is_empty()).unwrap_or_else(|| HOME.to_owned());
        let title = format!(
            "the tier review of batch {batch}: finding {id} ({}, left open by the fix-up {short}, stops: no; carried, 464 T124) - {}; the check: {why}",
            field("class"),
            field("text")
        );
        (id.clone(), feature, title)
    });
    let message = |filed: &str| {
        format!("the tier review of {batch}: the fix-up {short}'s carried findings filed as {filed} (468 T117)")
    };
    file_each(
        (common, now),
        batch,
        own.chain(left).collect(),
        (tree, file),
        said,
        &message,
    )
}

/// Each carried finding of `batch` - its id, the feature it is filed under and its task's title - filed as a task and DEFERRED to
/// it (`tier_review::defer`, 468 T106), one already carried named and deferred to its line (468 T117), a trivial one FOLDED (468
/// T152); the filings committed alone on the tree's HEAD under `message` of the tasks filed (468 T117, [`own`]). `said` gets a line
/// each; exit 1 where a filing, a deferral, a fold or the commit failed - the finding then red, uncarried where its record marked
/// it carrying (468 T180, [`uncarry`]), else as the log read it.
fn file_each(
    (common, now): (&Path, &str),
    batch: &str,
    items: Vec<(String, String, String)>,
    (tree, file): (&Path, FileTask),
    mut said: String,
    message: &dyn Fn(&str) -> String,
) -> (String, i32) {
    let mut code = 0;
    let mut before = own::Before::default();
    let mut filed = Vec::new();
    for item in items {
        let (task, red) = file_one(
            (common, now),
            batch,
            item,
            (tree, file),
            &mut before,
            &mut said,
        );
        code |= red;
        filed.extend(task);
    }
    if filed.is_empty() {
        return (said, code);
    }
    // what the carry wrote committed alone on the tree's HEAD (468 T117), which the tier-cycle's make file-staged COMMITTED=1 files
    let message = message(&filed.join(", "));
    match own::commit(tree, &before, &message) {
        Ok(Some(sha)) => {
            let _ = writeln!(said, "  committed alone on the tree's HEAD as {sha}: make file-staged COMMITTED=1 files it onto staging");
        }
        Ok(None) => {}
        Err(why) => {
            code = 1;
            let _ = writeln!(said, "  NOT committed ({why}) - the lines stay written in {}: make file-staged MSG=\"{message}\"", tree.display());
        }
    }
    (said, code)
}

/// One carried finding of `batch` (an item of [`file_each`]): named where a task line already carries it, folded where trivial, else
/// filed - `before` taking its feature's files first - and deferred. The task filed, if any, and 1 where any step failed. Its own
/// function, the arms before the filing: a filing that never returns (a record killed mid-carry, 468 T182's unwinding test) leaves
/// those arms' counts whole under coverage, which counts no unwinding (repair r239: in the loop, that test read the named arm 0).
fn file_one(
    (common, now): (&Path, &str),
    batch: &str,
    (id, feature, title): (String, String, String),
    (tree, file): (&Path, FileTask),
    before: &mut own::Before,
    said: &mut String,
) -> (Option<String>, i32) {
    // a finding already carried as a task (468 T117: lane-125's f180, T114 beside repair r178's T116) is named, not filed again
    if let Some(task) = l7r_gate_task::task_add::carried::line(Some(common), tree, batch, &id) {
        let _ = writeln!(
            said,
            "  carried: {id} already carried as {task} - named, not filed again (468 T117)"
        );
        return (None, deferred((common, now), batch, &id, &task, said));
    }
    if let Some(word) = l7r_gate_task::task_add::trivial::class(&title) {
        // a trivial one (468 T152: a prose finding, a lint) is no task: folded into the next fix-up's list to mend
        let Err(why) = tier_review::fold::fold(common, now, batch, &id) else {
            let _ = writeln!(said, "  folded: {id} (trivial: `{word}`) into the next fix-up's list to mend - no task (468 T152)");
            return (None, 0);
        };
        let _ = writeln!(said, "  folded: {id} NOT recorded - {why}");
        uncarry((common, now), batch, &id, said);
        return (None, 1);
    }
    let feature = follow_ups::filed_into(&feature).to_owned(); // 477 T02: 468's and 470's findings filed into 477
    before.take(tree, &feature);
    match file(tree, &feature, &title) {
        Ok(task) => {
            let _ = writeln!(said, "  carried: {id} filed as {feature} {task}");
            let task = format!("{feature} {task}");
            let code = deferred((common, now), batch, &id, &task, said);
            (Some(task), code)
        }
        Err(why) => {
            let _ = writeln!(said, "  carried: {id} NOT filed ({why}) - file it by hand: make task-add F={feature} TITLE=\"{}\"", title.replace('"', "'"));
            uncarry((common, now), batch, &id, said);
            (None, 1)
        }
    }
}

/// Finding `id` of `batch` DEFERRED to `task` (`tier_review::defer`, 468 T106): 0, or 1 where the deferral failed - the finding then
/// uncarried ([`uncarry`]) and `said` given its line.
fn deferred(
    (common, now): (&Path, &str),
    batch: &str,
    id: &str,
    task: &str,
    said: &mut String,
) -> i32 {
    let Err(why) = tier_review::defer(common, now, batch, id, task) else {
        return 0;
    };
    let _ = writeln!(said, "  deferred: {id} NOT recorded - {why}");
    uncarry((common, now), batch, id, said);
    1
}

/// A carry of finding `id` that failed: the finding red again (`tier_review::carrying::uncarry`, 468 T180), the fix-in-place route
/// - a finding the record marked carrying would otherwise read answered with no task. `said` gets a line where that write failed.
fn uncarry((common, now): (&Path, &str), batch: &str, id: &str, said: &mut String) {
    if let Err(why) = tier_review::carrying::uncarry(common, now, batch, id) {
        let _ = writeln!(said, "  uncarried: {id} NOT recorded - {why}");
    }
}

fn list(ids: &[String]) -> String {
    if ids.is_empty() {
        "none".to_owned()
    } else {
        ids.join(", ")
    }
}

pub(crate) fn record(
    common: &Path,
    tree: &Path,
    now: &str,
    batch: &str,
    reply: &Path,
    named: &[String],
    file: FileTask,
) -> Result<(String, i32), String> {
    let text = std::fs::read_to_string(reply)
        .map_err(|e| format!("tier review: {}: {e}\n", reply.display()))?;
    let changes: Vec<Change> = shown(common, tree, &commits(common, batch, named)?)?
        .into_iter()
        .map(|s| s.change)
        .collect();
    // 468 T182: the batch's lock held to the end of the carry, so its marks answer its findings only while this record lives
    let (ids, _hold) = tier_review::record_carrying(common, now, batch, &changes, &text)?;
    if ids.is_empty() {
        return Ok((format!("tier review: {batch} CLEAR - recorded\n"), 0));
    }
    let log = tier_review::read(common);
    let line = |id: &str| {
        log.iter()
            .find(|l| l["event"] == "finding" && l["batch"] == batch && l["id"] == id)
    };
    // 468 T165: a finding of a class `tier_review::CARRIED` names (`edge`) is carried as a task tied to its commit, holding nothing; the rest stay red
    let (carried, red): (Vec<&String>, Vec<&String>) = ids.iter().partition(|id| {
        line(id)
            .and_then(|l| Class::of(l["class"].as_str()?))
            .is_some_and(|c| tier_review::CARRIED.contains(&c))
    });
    let words = tier_review::CARRIED.map(Class::word).join(" or ");
    let mut said = format!(
        "tier review: {batch} has {} finding(s), {}",
        ids.len(),
        ids.join(", ")
    );
    if red.is_empty() {
        let _ = writeln!(said, " - each carried, the review green (468 T165: {words} is carried as a task, not fixed in place)");
    } else {
        let _ = writeln!(said, " - {} a red of the tier, the batch's fix-up builder's to fix (FR-004); its commit then: make tier-review DO=fixed BATCH={batch} COMMIT=<sha>, which bundles the fix-up's check (464 T28){}",
            red.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "),
            if carried.is_empty() { String::new() } else { format!("; carried ({words}, 468 T165): {}", carried.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")) });
    }
    let items = carried
        .iter()
        .filter_map(|id| {
            let l = line(id)?;
            let field = |k: &str| l[k].as_str().unwrap_or_default().to_owned();
            let on = field("commit");
            let tasks: Vec<&str> = l["tasks"].as_array().into_iter().flatten().filter_map(serde_json::Value::as_str).collect();
            let feature = Some(field("feature")).filter(|f| !f.is_empty()).unwrap_or_else(|| HOME.to_owned());
            let title = format!(
                "the tier review of batch {batch}: finding {id} ({}, on {}, {feature} {}; carried, not fixed in place, 468 T165) - {}",
                field("class"),
                &on[..on.len().min(10)],
                tasks.join(" "),
                field("text")
            );
            Some(((*id).clone(), feature, title))
        })
        .collect();
    let message = |filed: &str| {
        format!("the tier review of {batch}: its carried findings filed as {filed} (468 T165)")
    };
    Ok(file_each(
        (common, now),
        batch,
        items,
        (tree, file),
        said,
        &message,
    ))
}

/// `state`'s line and exit: 0 green, 1 red, 3 owed.
fn state(common: &Path, batch: &str) -> (String, i32) {
    match tier_review::standing(common, batch) {
        State::Owed => (
            format!("tier review: {batch} owed - make tier-review DO=bundle BATCH={batch}\n"),
            3,
        ),
        s @ State::Red(_) => (
            format!("tier review: {batch} red - {}\n", s.units().join("; ")),
            1,
        ),
        State::Green => (format!("tier review: {batch} green\n"), 0),
    }
}

fn out(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

mod follow_ups;
mod own;

#[cfg(test)]
mod tests;
