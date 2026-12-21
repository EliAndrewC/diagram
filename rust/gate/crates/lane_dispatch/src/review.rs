// THE TIER REVIEW OF A BATCH (feature 464 T06; FR-012 as amended 2026-11-28, late evening): at the tier `review-tier` names
// (develop-to-main to start) ONE plan-review dispatch reads the `Decisions:` lists and the code of every change the tier lands,
// beside lint, coverage and the other standards checks. This module is the command the batch calls (`l7r-gate lane review`,
// `make tier-review`); its findings log, the classes and the figures are the reviews crate's `tier_review`.
//
// - `bundle <batch> [<commit>...]` writes `l7r-lane/reviews/<batch>.md`: the rubric and the reply's form, then a section a change -
//   its feature and tasks (the pool log's `done` line), its subject, its Decisions list and its diff against its first parent, cut at
//   [`DIFF_CAP`] - and prints the dispatch (`spec-fidelity`, MODE 4's plan review, one agent over the whole batch). The commits are
//   the batch's `changes` (the lane's log) where none are named, then its `review_only` commits (464 T28: an integrate repair's
//   commit, shown with the repair it answers and never ticked). A change whose every task runs a procedure replacing the plan review
//   is left out, named in one line at the end (490 T28, `review/procedure.rs`). A change another batch's review already read (the latest `reviewed`
//   line naming it, `tier_review::earlier`, 464 T50; or a fix-up's checked `fixed` line, its check read as its review, 464 T53; a log name matched by its git patch-id where the change was carried onto a new base as a
//   new commit or is named short, 464 T73) is CARRIED as one line naming that review where its findings there are all
//   answered, and shown whole with them listed where any is open. WHY: a batch formed after an ended one re-bundled the ended
//   batch's changes - lane-14 to lane-17 each re-read lane-13's 14 (lane-16: 29 changes, 26 reviewed before, 766 KB).
// - `record <batch> <reply> [<commit>...]` records the reviewer's reply: each finding with its class, dependent and occurred
//   answers, refused whole where any finding is unclassified. A finding of a class `tier_review::CARRIED` names (`edge`; `prose` held
//   back by its guard, review f239; 468 T165, a trial, the GM 2026-12-05: fix-in-place applied past its use) is CARRIED there and then, as the fix-up check's
//   `stops: no` findings are ([`file_each`]): filed as a task tied to its commit under its change's feature, or folded where
//   trivial, deferred to it - so it holds nothing and the batch's fix-up is never asked for it. A filing that fails leaves the
//   finding red, the fix-in-place route, its `make task-add` named.
// - `fixed <batch> <commit>` writes the FIX-UP CHECK's bundle (464 T28, the tier review's 5bd10f8d1c),
//   `l7r-lane/reviews/<batch>-fixup.md`: the open findings, then the fix-up's commit as a change is shown - and prints its ONE
//   dispatch, exit 3 (owed); `fixed <batch> <commit> <reply>` records that reply (`tier_review::fixed`): the findings it answered,
//   those it left open (still red) and any it filed on the fix-up's own commit. No `fixed` line comes of the commit's arrival alone.
//   A finding on the fix-up's own commit marked `stops: no` (464 T64, the round arbiter's ask:lane-24-fixup) is CARRIED: the batch
//   stays green for it, so the runner lands it, and each is filed as a task line (`make task-add`'s own code, [`file_task`]) under
//   the feature the answered findings share (each read through `follow_ups::filed_into` first, 477 T06), else [`HOME`] - in
//   place of the hand-written `fixed` line of 2026-11-29 (lane-24). The filing is `carry.rs`'s (split out by 477 T06).
//   An open finding the check leaves `OPEN ... | stops: no` (464 T124: a stale task line, a scope point; lane-34's f56) is carried
//   the same way, filed under its own change's feature. A finding a task line already carries - its deferral, or an open line of
//   the tree or of `staging` naming the batch and the finding - is named, never filed again (468 T117,
//   `l7r_gate_task_add::task_add::carried`), and what the carry wrote is committed alone on the tree's HEAD ([`own`]), for the
//   `tier-cycle`'s `make file-staged COMMITTED=1` to file onto `staging`, so no filing is left to the session's hand.
// - `reply <output-file> <reply-file>` waits, at most [`wait_reply::WAIT`] a call, for the reviewer's final reply in its transcript
//   and saves it whole (468 T26): the `tier-cycle` agent's wait in its own turn, exit 3 while it is owed. It IS the general
//   `make wait-reply FORM=verdict` ([`wait_reply::await_reply`] in [`Form::Verdict`], 468 T33), its saved line pointing on to the
//   record (468 T35: T26's own reading of the transcript, a copy of T33's, went).
// - `state <batch>`: `owed`, `red` with its units (`review <id> <class>`, each one a fix-up pass fixes, FR-004) or `green`, exit
//   0 only on green - what the batch asks before it moves `main` ("`main` moves only on a green batch, the review included").
//
// WHY a bundle and a recorded reply, not an agent the binary runs: the gate starts no agent (a review is the session's dispatch,
// `docs/process/reviews.md`), and a recorded, parsed reply is what keeps every finding classified ("never a bare count").

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_gate_core::Reply;
use l7r_gate_process_checks::checks::process_idents::criteria;
use l7r_gate_reviews::reviews::tier_review::{
    self, Change, Class, Earlier, State, FINDING, VERDICT,
};
use l7r_gate_reviews::reviews::wait_reply::{self, Form};

use crate::git::git;
use crate::lines::{self, REVIEW_ONLY};
use crate::log;

pub use carry::record;
use carry::{file_task, fixed};
#[cfg(test)]
use carry::{filed_id, filing_of, home};
pub use carry::{FileTask, Filed, Refused};

// The bundles' directory, in the lane's directory of the git common directory.
pub const DIR: &str = "reviews";
// A change's diff is cut at this many bytes, the rest named by its `git show` (GUESS knob: a reading aid for one agent's context
// over a whole batch; the median hand-in's diff is well under it).
pub const DIFF_CAP: usize = 40_000;
// The agent the review runs on: the plan review's.
pub const AGENT: &str = "spec-fidelity";
// The agent the ONE dispatch names (464 T84; the GM 2026-11-30: "I'm still seeing a LOT of chatter in this session"): it
// dispatches [`AGENT`] on the bundle, saves its reply, records it with `make tier-review` and writes its ledger row, and returns
// one line - so the coordinating session spends one dispatch and one wake on a review, not the loop's six turns
// (`.claude/agents/tier-cycle.md`).
pub const CYCLE: &str = "tier-cycle";
// The feature a carried finding is filed under where the findings its fix-up answered name no one feature (464 T64): the tier's
// own, whose tooling the batch's landing runs.
pub const HOME: &str = "464";

const USAGE: &str = "usage: l7r-gate lane review bundle|state <batch> [<commit>...] | record <batch> <reply-file> [<commit>...] | fixed <batch> <commit> [<reply-file>] | reply <output-file> <reply-file> (make tier-review DO=bundle|record|fixed|state BATCH= [REPLY=] [COMMIT=] [COMMITS=], DO=reply OUTPUT= REPLY=)\n";

// A change as the bundle shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub change: Change,
    pub subject: String,
    // The `Decisions:` list as the message writes it, from its line to the message's end or its next blank line after an item.
    pub decisions: Option<String>,
    pub diff: String,
    // The repair an integrate hand-in's commit answers: a review-only change (464 T28).
    pub repair_of: Option<String>,
    // Its review in an earlier batch (464 T50; set by [`write_bundle`] alone): its findings there answered, it is carried as one
    // line naming that review; some open, it is shown whole with them listed.
    pub earlier: Option<Earlier>,
    // The process decisions its diff cites, its `PROCESS:` lines (479 T11; `checks`' `process_idents::criteria::cited`), read
    // from the whole diff before its cut.
    pub cites: BTreeSet<String>,
}

// The `Decisions:` list of a commit's `message` (the hand-in's form, `land`'s `hand_in::decisions`): its opening line and the
// items under it.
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

// The batch's changes: `named`, else the `changes` of the lane log's `batch` line for `batch` - or, for a correctness tier's
// snapshot (483 T55, `lane_tier/src/snapshot/review.rs`), of the `owed` line that asked its review.
fn commits(common: &Path, batch: &str, named: &[String]) -> Result<Vec<String>, String> {
    if !named.is_empty() {
        return Ok(named.to_vec());
    }
    let lane = log::read(common);
    let asked = lane.iter().rev().find(|l| {
        l["event"] == "owed"
            && l["tier"] == crate::tier::TIER
            && l["batch"] == batch
            && l[l7r_lane::lane_log::REVIEW_FIELD].is_string()
    });
    if let Some(l) = asked {
        let listed = l["changes"].as_array().into_iter().flatten();
        return Ok(listed
            .filter_map(|c| c.as_str().map(str::to_owned))
            .collect());
    }
    log::batches(&lane)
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

// Each commit as the review reads it, its feature and tasks from the pool log's hand-ins (none where no `done` line names it).
//
// # Errors
//
// A commit `tree`'s objects do not hold.
pub fn shown(common: &Path, tree: &Path, commits: &[String]) -> Result<Vec<Shown>, String> {
    let pool = crate::log::pool(common);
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
            let cites = criteria::cited(&diff);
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
                cites,
            })
        })
        .collect()
}

// The bundle's text (the module's doc), `criteria` the process decisions' reviewer criteria its changes cite ([`criteria_text`]).
#[must_use]
pub fn text(batch: &str, shown: &[Shown], criteria: &str) -> String {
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
    out.push_str(criteria);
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

// Whether `s` was reviewed in an earlier batch with nothing of it open: one line, not its diff (464 T50).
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

// One change's section of a bundle: its heading, feature and tasks, Decisions list and diff.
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

// THE PROCESS DECISIONS' REVIEWER CRITERIA the changes `shown` cite (479 T11; spec FR-020, SC-013; plan D17): for each ident a
// change's diff cites whose `enforcement` names [`AGENT`] in a `reviewer` entry, its criteria from its own `criteria.md`, under a
// heading of their own - read at the last change citing it (`git show <commit>:<path>` in `tree`), so a change that writes or
// moves a criterion is judged by it as it stands there. Empty where no change cites such an ident. WHY in the bundle: the shared
// reviewer has one structural brief and is fed each decision's criteria with the change it judges (the GM's question of
// 2026-12-07 and the session's answer he approved, `specs/479-process-idents/spec.md` FR-020).
#[must_use]
pub fn criteria_text(tree: &Path, shown: &[&Shown]) -> String {
    let mut by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for s in shown {
        for ident in &s.cites {
            by.entry(ident).or_default().push(&s.change.commit);
        }
    }
    let mut out = String::new();
    for (ident, commits) in by {
        let Some(at) = commits.last() else { continue };
        let read = |path: &str| git(tree, &["show", &format!("{at}:{path}")]);
        let fed = criteria::for_agent(&read, ident, AGENT);
        if fed.is_empty() {
            continue;
        }
        let named: Vec<&str> = commits.iter().map(|c| &c[..c.len().min(10)]).collect();
        let _ = writeln!(
            out,
            "### {ident} (cited by {})\n\n{}",
            named.join(", "),
            // each criterion's own `##` heading set under its decision's
            fed.iter()
                .map(|c| format!("##{}", c.text))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    if out.is_empty() {
        return out;
    }
    format!("## The process decisions' reviewer criteria\n\nThe change(s) named under each decision below cite it (a `PROCESS:` line), and its `ident.json` names this review to apply the criteria that follow, kept in `docs/process/<IDENT>/criteria.md` (479 T11; FR-020). Judge each such change against each criterion of the decisions it cites: one it breaks is a finding, classified as any other.\n\n{out}")
}

// The bundle's file for `batch` under `common`.
#[must_use]
pub fn bundle_path(common: &Path, batch: &str) -> PathBuf {
    common.join(log::DIR).join(DIR).join(format!("{batch}.md"))
}

// `l7r-gate lane review <args>` (the module's doc) in the clone `common`, the commits read in `tree`.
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

// The reviewer's reply awaited (the module's doc): the general wait in the verdict form, its saved line naming the record next.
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

// The bundle of `batch` written (the module's doc): its file, its changes, those with a Decisions list and those carried by reference
// from an earlier review (464 T50, [`tier_review::earlier`]) - what the command and the snapshot batch's ask (464 T09,
// `lane_snapshot::run::snapshot::review`) both say.
//
// # Errors
//
// No commits to read, a commit the tree does not hold, or the file that cannot be written.
pub fn write_bundle(
    common: &Path,
    tree: &Path,
    batch: &str,
    named: &[String],
) -> Result<(PathBuf, usize, usize, usize), String> {
    let log = tier_review::read(common);
    let (mut shown, left) =
        procedure::left_out(tree, shown(common, tree, &commits(common, batch, named)?)?);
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
    let whole: Vec<&Shown> = shown.iter().filter(|s| !is_carried(s)).collect();
    let criteria = criteria_text(tree, &whole);
    let file = bundle_path(common, batch);
    std::fs::create_dir_all(file.parent().unwrap_or(common))
        .and_then(|()| {
            std::fs::write(
                &file,
                text(batch, &shown, &criteria) + &procedure::text(&left),
            )
        })
        .map_err(|e| format!("tier review: {}: {e}\n", file.display()))?;
    let listed = shown.iter().filter(|s| s.decisions.is_some()).count();
    let carried = shown.iter().filter(|s| is_carried(s)).count();
    Ok((file, shown.len(), listed, carried))
}

// Every commit name the findings log holds outside `batch`'s own lines: the `changes` of a `reviewed` line, the `commit` of a
// `finding` or `fixed` line - the names a change of the batch is matched against (464 T73).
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

// Each of `names` that is a commit of `tree` with its `git patch-id --stable` (464 T73), in two programs' runs and one pipe
// whatever the count: `git cat-file --batch-check` resolves the names (a short one too; one that is no commit is left out), and
// one `git show` of them all is piped into `git patch-id`. A commit with an empty diff has no patch-id and matches only by name.
// WHY a patch-id: a re-formed batch carries each change onto a new base as a new commit, so its name is not the one the earlier
// review recorded, while its diff - which is what the review read - is; lane-24's bundle re-judged lane-23's changes so.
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

// `git -C tree args` with `input` on its standard input: its stdout where it succeeded.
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

// `git show <args>` piped into `git patch-id --stable` in `tree`: its `<patch-id> <commit>` lines.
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

// The tree `make tier-review` runs in for the git common directory `common`: the coordinator's, the layout resolver's word (463
// T049) - with no registry entry the common directory's parent; in the develop branch layout the registry's entry, never the
// main checkout holding `common`. The prompts name it `TREE=` (463 T182; `CLONE=` before).
fn tree_of(common: &Path) -> PathBuf {
    l7r_base::layout::Layout::from_common(common).coordinator()
}

// The batch review's ONE dispatch, as the command and the snapshot batch's ask both say it: the [`CYCLE`] agent on the bundle `file`.
#[must_use]
pub fn review_dispatch(common: &Path, file: &Path, batch: &str) -> String {
    format!(
        "dispatch ONE `{CYCLE}` agent (run_in_background), its prompt `{}` - it runs the `{AGENT}` MODE 4 review on the bundle, saves its reply, records it (make tier-review DO=record BATCH={batch} REPLY=<the reply's file>), writes its ledger row and returns one line",
        review_prompt(common, file, batch)
    )
}

// The batch review's [`CYCLE`] prompt on the bundle `file`, whole: what [`review_dispatch`] names and the lane's runner gives the
// agent it starts itself (468 T78, `crate::dispatch`).
#[must_use]
pub fn review_prompt(common: &Path, file: &Path, batch: &str) -> String {
    format!(
        "MODE review: TREE={} BATCH={batch} BUNDLE={}",
        tree_of(common).display(),
        file.display()
    )
}

// The fix-up check's bundle file of `batch`.
#[must_use]
pub fn check_path(common: &Path, batch: &str) -> PathBuf {
    common
        .join(log::DIR)
        .join(DIR)
        .join(format!("{batch}-fixup.md"))
}

// THE FIX-UP CHECK'S BUNDLE written (the module's doc): batch `batch`'s open findings, the folds handed to its fix-up
// (`tier_review::fold::handed`, review f221 of lane-164) and its fix-up's `commit`, read in `tree`; its file.
//
// # Errors
//
// No finding open, a commit the tree does not hold, or the file that cannot be written.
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
    let fixup = shown(common, tree, &[commit.to_owned()])?;
    for s in &fixup {
        section(&mut shown_text, s);
    }
    shown_text.push_str(&criteria_text(tree, &fixup.iter().collect::<Vec<_>>()));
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

// The fix-up check's ONE dispatch, as the command and the snapshot batch's ask both say it: the [`CYCLE`] agent on the bundle
// `file`, the fix-up's `commit` as given (the owed line's is the full one, which `make tier-review DO=fixed` matches).
#[must_use]
pub fn check_dispatch(common: &Path, file: &Path, batch: &str, commit: &str) -> String {
    format!(
        "dispatch ONE `{CYCLE}` agent (run_in_background), its prompt `{}` - it runs the `{AGENT}` MODE 4 fix-up check on the bundle, saves its reply, records it (make tier-review DO=fixed BATCH={batch} COMMIT={commit} REPLY=<the reply's file>), writes its ledger row and returns one line",
        check_prompt(common, file, batch, commit)
    )
}

// The fix-up check's [`CYCLE`] prompt on the bundle `file`, whole (468 T78, as [`review_prompt`]).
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

// THE FIX-UP'S COMMIT AS THE RUNNER NAMES IT (464 T57): `commit` resolved in `tree` to its full name - the runner's `owed` line names
// the forty characters and asks the check recorded under them, so a `fixed` line under a short name (batch lane-23 on 2026-11-29,
// `COMMIT=5efd9245cc`) left the batch awaiting its check and every resume passing it by, writing nothing - refused where it names
// no commit, or another than the fix-up the batch's last `owed` line waits on.
fn fixup_commit(common: &Path, tree: &Path, batch: &str, commit: &str) -> Result<String, String> {
    let at = git(tree, &["rev-parse", "-q", "--verify", &format!("{commit}^{{commit}}")])
        .map(|s| s.trim().to_owned())
        .ok_or_else(|| format!("tier review: {commit} names no commit in {} - give the fix-up's commit as the batch's owed line names it (make lane)\n", tree.display()))?;
    let lines = log::read(common);
    let owed = lines
        .iter()
        .rev()
        .find(|x| x["event"] == "owed" && x["batch"] == batch && x[lines::FIELD].is_string());
    match owed.and_then(|x| x[lines::FIXUP].as_str()) {
        Some(waits) if waits != at => Err(format!("tier review: {batch} waits on the check of its fix-up {waits}, not {at} - record the reply under COMMIT={waits}\n")),
        _ => Ok(at),
    }
}

// `state`'s line and exit: 0 green, 1 red, 3 owed.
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

pub mod at_once;
mod carry;
mod follow_ups;
mod own;
mod procedure;

#[cfg(test)]
mod tests;
