// A DEVELOP AHEAD OF MAIN WITH NO HAND-IN LANDS ALONE (464 T163): a snapshot holding no change, whose span holds an integrate
// repair's commit ([`super::review_only`]) or engine code (`l7r_gate_tree::delta::is_engine`), was HELD before - said hourly while
// it waited for the next hand-in's batch to review and gate it (464 T162), a hand-in that may not come. It is a batch of its own:
//
// 1. FORM. The `batch` line carries `"mode": "snapshot"`, `snapshot` D, `changes` none, [`ALONE`] true, `engine` the engine paths
//    `git diff origin/main D` names, and `review_only` DEVELOP'S OWN COMMITS the tier review reads: the integrate repairs' and each
//    other commit of the span (merges left out) that touches an engine path, in chain order. WHY those and not every commit: the
//    rest are filings, which a filings batch carries to main with no review (464 T159); a merge's diff is main's.
// 2. THE TIER REVIEW, at `review-tier` `develop-to-main` (FR-012: "`main` moves only on a green batch, the review included"): the
//    bundle of those commits (`crate::review::write_bundle` reads them off the `batch` line) and ONE `owed` line - the snapshot
//    batch's own ([`super::review::owed`]) - the batch held open; the next step takes it once the reply is recorded
//    ([`super::review::poll`], which routes here through [`super::again`]). No gate is run beside the owed review, and no fix-up
//    is asked: a red review ends the batch (step 4).
// 3. THE GATE: `make done` over the candidate (the lane's tree at D, `origin/main` merged in where D does not hold it - a resume's,
//    main moved while the review was owed; a merge that does not end clean is step 4's, `why` `main`), its output the attempt's file and one `run` line (`gate` `done`); green, the candidate
//    is pushed to main (`crate::snapshot::direct::push`, never forced), the mirror refreshed, main taken into `staging`
//    ([`super::after_push`]), the `landed` line (nothing landed: no hand-in, so no tick) and ONE `owed` line. WHY `make done` and
//    not `make land`: a landing names the tasks it ticks, and nothing here is a task's; `make done` is the gate a landing runs.
// 4. A RED - the review's findings, the gate's red, a push refused or failed - files ONE `integrate` repair entry (`why`
//    `review`, `red` or `push`; `units` the findings or the red units) and ends the batch, nothing landed, its `owed` line
//    [`super::filings::HELD`]'s keyed by D, so the tip is held - no batch formed again over it, said again once
//    [`super::HOLD_WAIT_S`] has passed - until the repair reaches develop (465 T03, lane-48's f84: [`unfixed`]): a move of develop
//    that does not carry its answer - a filing, a take-main merge - is held too, its new tip said once, never a second batch over
//    the same code. The entry is the builders' queue's (`l7r_shared::builder_queue::repairs::alone`, f83: held under `main`, its
//    id its task), its hand-in ONE commit on `staging` that the correctness tier carries onto develop; a red review's `attempt` is
//    the tier review's findings log, where its units are read.
//
// The gate and the repair entry are filed under the feature of the first integrate repair's `done` line (its `detail`'s first
// word), else [`crate::review::HOME`]: engine code with no hand-in names no feature.

use std::path::Path;
use std::time::SystemTime;

use l7r_gate_land::land::branches::short;
use l7r_gate_reviews::reviews::tier_review::{self, State};
use l7r_shared::guards::event_log_hooks::now_stamp;
use l7r_shared::layout::log_path_in;
use serde_json::{json, Value};

use super::super::{
    attempt_file, disk_floor, fixup, gate_lock, git, in_tree, landed_line, spec_of, stopped, Lane,
};
use super::{bring, filings, rev_list, ALONE, MODE, REVIEW_ONLY};
use crate::place::Place;
use crate::{attribute, batch, log};

// THE HOLD AFTER A RED (465 T03, lane-48's f84): the last batch formed alone, where it ended with nothing landed and its repair
// has not reached `d` - its id and why. Keyed to the exact tip before, so any move of develop - a plain filing, a take-main merge -
// formed a new batch over the same unfixed code, owing another review and gate and filing a second entry for one red. Held now:
// - while its repair entry is OPEN as the queue reads it (`l7r_shared::builder_queue::repairs::open`, the one rule: unanswered, and
//   `origin/main` lacking the snapshot);
// - while it is ANSWERED by a hand-in whose commit `d` does not hold yet (the correctness tier has not promoted it);
// - and, an entry no file holds, while `d` is the snapshot itself (the rule before).
//
// Released by a `moot` line, an answer `d` holds, or `origin/main` holding the snapshot (another batch landed it).
fn unfixed(l: &Lane, lane: &[Value], d: &str) -> Option<(String, String)> {
    let b = log::batches(lane)
        .into_iter()
        .rev()
        .find(|b| b.lines.first().is_some_and(|x| x[ALONE] == true))
        .filter(|b| !b.open())?;
    let red = b
        .lines
        .iter()
        .any(|x| x["event"] == "landed" && x["landed"].as_array().is_some_and(Vec::is_empty));
    let snapshot = b.lines[0]["snapshot"].as_str().unwrap_or_default();
    let coordinator = l.coordinator_tree();
    if !red || super::holds(&coordinator, "origin/main", snapshot) {
        return None;
    }
    let entry = crate::repairs::read(l.common)
        .into_iter()
        .rev()
        .find(|e| e["batch"] == b.id.as_str())
        .and_then(|e| e["repair"].as_str().map(str::to_owned));
    let Some(r) = entry else {
        let why = format!("its batch {}, formed from develop's own commits, ended red - its integrate repair moves develop", b.id);
        return (snapshot == d).then_some((b.id, why));
    };
    if l7r_shared::builder_queue::repairs::open(l.common)
        .iter()
        .any(|x| x.id == r)
    {
        let why = format!("its batch {}, formed from develop's own commits, ended red - its integrate repair {r} is unanswered, and no move of develop forms a batch over the same code until it is", b.id);
        return Some((b.id, why));
    }
    let pool = log::lines_of(&l.common.join(l7r_shared::names::POOL_LOG));
    let answers: Vec<&Value> = pool
        .iter()
        .filter(|x| x["repair_of"] == r.as_str())
        .collect();
    let reached = answers.is_empty()
        || answers.iter().any(|x| {
            x["event"] == l7r_shared::lane_log::MOOT
                || x["commit"]
                    .as_str()
                    .is_some_and(|c| super::holds(&coordinator, d, c))
        });
    if reached {
        return None;
    }
    let why = format!("its batch {}, formed from develop's own commits, ended red - its integrate repair {r} is handed in, its commit not on develop yet", b.id);
    Some((b.id, why))
}

// Develop's own commits the review reads (the module's doc, step 1): `review`'s and each non-merge commit of `origin/main..d`
// touching an engine path, in chain order.
fn own_commits(dir: &Path, d: &str, review: &[String]) -> Vec<String> {
    let span = format!("origin/main..{d}");
    let merges = rev_list(dir, &["--merges", &span]);
    rev_list(dir, &["--topo-order", "--reverse", &span])
        .into_iter()
        .filter(|c| {
            review.contains(c)
                || (!merges.contains(c)
                    && git(
                        dir,
                        &["diff-tree", "--no-commit-id", "--name-only", "-r", c],
                    )
                    .1
                    .lines()
                    .any(l7r_gate_tree::delta::is_engine))
        })
        .collect()
}

// THE STEP over `develop`'s tip `d` holding no change, but the integrate repairs' commits `review` or the engine paths `code`
// (the module's doc): held where its batch ended red, else its batch formed and run. True: a batch ran, or `d` stands held.
//
// # Errors
//
// A line that could not be written, or the run's own.
pub(in crate::run) fn step(
    l: &Lane,
    d: &str,
    lane: &[Value],
    (review, code): (&[String], &[String]),
    current: bool,
) -> Result<bool, String> {
    if let Some((id, why)) = unfixed(l, lane, d) {
        return filings::hold(l, d, Some(&id), &why).map(|()| true);
    }
    let id = batch::next_id(lane);
    if super::outrun(l, &id, current)? {
        return Ok(false);
    }
    let commits = own_commits(&l.coordinator_tree(), d, review);
    l.append(
        "batch",
        &json!({"batch": id, "mode": MODE, "snapshot": d, "changes": [], ALONE: true, "engine": code, REVIEW_ONLY: commits}),
    )?;
    run(l, &id, d).map(|()| true)
}

// The feature batch `id`'s gate and repair are filed under (the module's doc), as its spec directory's name in `tree` where one
// is there.
fn feature(l: &Lane, tree: &Path, id: &str) -> String {
    let lane = log::read(l.common);
    let commits: Vec<String> = log::batches(&lane)
        .into_iter()
        .find(|b| b.id == id)
        .and_then(|b| b.lines.first()?[REVIEW_ONLY].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|c| c.as_str().map(str::to_owned))
        .collect();
    let pool = log::lines_of(&l.common.join(l7r_shared::names::POOL_LOG));
    let named = pool
        .iter()
        .filter(|x| x["event"] == "done" && x["repair_of"].is_string())
        .filter(|x| {
            x["commit"]
                .as_str()
                .is_some_and(|c| commits.iter().any(|m| m == c))
        })
        .find_map(|x| {
            x["detail"]
                .as_str()?
                .split_whitespace()
                .next()
                .map(str::to_owned)
        });
    let f = named.unwrap_or_else(|| crate::review::HOME.to_owned());
    spec_of(tree, id, &f).unwrap_or(f)
}

// The run of batch `id` over `d` (the module's doc, steps 2 to 4): a first step's, or a resume's once its review is recorded.
//
// # Errors
//
// A line that could not be written, a gate that could not start, or the lane's tree that could not be brought.
pub(in crate::run) fn run(l: &Lane, id: &str, d: &str) -> Result<(), String> {
    let mut n = log::batches(&log::read(l.common))
        .into_iter()
        .find(|b| b.id == id)
        .map_or(0, |b| {
            b.lines.iter().filter(|x| x["event"] == "run").count()
        });
    loop {
        let tree = bring(l, id)?;
        // THE CANDIDATE, D with main merged in where it does not hold it; a merge that does not end clean is step 4's (`why`
        // `main`) - the snapshot's own `candidate` files that entry under the first change's feature, and here there is none
        if !super::red::onto_main(&tree, d) {
            let _ = git(&tree, &["checkout", "-q", "--detach", "origin/main"]);
            let what = format!(
                "git merge of origin/main into develop {}, aborted",
                short(d)
            );
            let line = repair(l, &tree, id, "main", std::slice::from_ref(&what), &what)?;
            return end(l, id, d, n, &line);
        }
        let s = super::red::Snap { id, d, tree: &tree };
        if super::review::asked_here(l.common) {
            match tier_review::state(&tier_review::read(l.common), id) {
                // said before (a run taken again), it writes no second
                State::Owed => {
                    let fresh = !super::review::said(l.common, id);
                    return if fresh {
                        super::review::owed(l, &s)
                    } else {
                        Ok(())
                    };
                }
                red @ State::Red(_) => {
                    let line = repair(
                        l,
                        &tree,
                        id,
                        "review",
                        &red.units(),
                        &tier_review::path(l.common).to_string_lossy(),
                    )?;
                    return end(l, id, d, n, &line);
                }
                State::Green => {}
            }
        }
        n += 1;
        let spec = feature(l, &tree, id);
        let began = (l.now)();
        let (attempt, file, err) = attempt_file(l, id, n)?;
        let spec_dir = format!("specs/{spec}");
        let env = [
            ("SPECIFY_FEATURE", spec.as_str()),
            ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
            ("L7R_LANE_BATCH", id),
        ];
        let t0 = now_stamp(SystemTime::now());
        let code = in_tree(&tree, &["--no-print-directory", "done"], &env)
            .stdout(file)
            .stderr(err)
            .status()
            .map_or(-1, |x| x.code().unwrap_or(-1));
        let t1 = now_stamp(SystemTime::now());
        let at = attempt.to_string_lossy().into_owned();
        let output = std::fs::read_to_string(&attempt).unwrap_or_default();
        let units: Vec<String> = if code > 0 {
            let events = log::lines_of(&log_path_in(&tree, &spec, l.env));
            attribute::reds(&events, (&t0, &t1), &Place::read(&tree, &events), &output)
                .into_iter()
                .map(|r| r.unit)
                .collect()
        } else {
            Vec::new()
        };
        let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
        l.append(
            "run",
            &json!({"batch": id, "n": n, "set": [], "code": code, "minutes": minutes, "attempt": at, "red": units, "gate": "done"}),
        )?;
        if code == -1 {
            return stopped(
                l,
                id,
                format!("lane: batch {id}: make done ended with no exit code at attempt {n} (it could not start, or was killed) - the runner stopped, the batch open: {at}"),
            );
        }
        if let Some(line) = (code != 0).then(|| gate_lock::refusal(&output)).flatten() {
            gate_lock::wait(l, id, n, &tree, line, &at)?;
            continue;
        }
        // the disk floor's refusal is no red either (477 T755): no repair filed, the runner stopped with the batch open
        if let Some(line) = (code != 0).then(|| disk_floor::refusal(&output)).flatten() {
            return disk_floor::stop(l, id, n, line, &at);
        }
        if code != 0 {
            let units = if units.is_empty() {
                vec![format!("make done exit {code}")]
            } else {
                units
            };
            let line = repair(l, &tree, id, "red", &units, &at)?;
            return end(l, id, d, n, &line);
        }
        return pushed(l, id, d, &tree, n);
    }
}

// Step 3's push of the green candidate in `tree`, its mirror and the taking of main; a push refused or failed is step 4's.
fn pushed(l: &Lane, id: &str, d: &str, tree: &Path, n: usize) -> Result<(), String> {
    if let Err(e) = crate::snapshot::direct::push(tree, "HEAD") {
        l.append(
            "push",
            &json!({"batch": id, "set": [], "code": 1, "failed": true}),
        )?;
        let line = repair(
            l,
            tree,
            id,
            "push",
            std::slice::from_ref(&e),
            &format!("git push of the candidate: {e}"),
        )?;
        return end(l, id, d, n, &line);
    }
    l.append("push", &json!({"batch": id, "set": [], "code": 0}))?;
    let mirror = crate::snapshot::direct::mirror(&l.coordinator_tree());
    let _ = git(tree, &["reset", "-q", "--hard"]);
    super::after_push(l, id, tree)?;
    fixup::ended(l, id);
    let lines = batch_lines(l, id);
    let (mut fields, _, minutes, n) = landed_line(&lines, id, &[], n);
    fields[ALONE] = json!(true);
    fields["mirror"] = json!(mirror.is_ok());
    if let Err(e) = mirror {
        fields["mirror_why"] = json!(e);
    }
    l.append("landed", &fields)?;
    let line = format!(
        "lane: batch {id} moved main to develop {} - develop's own commits with no hand-in, reviewed and gated ({n} run(s), {minutes} minutes; no tick)",
        short(d)
    );
    // 468 T129: develop's own commits landed owe the session nothing
    let info = l7r_shared::lane_wake::INFO;
    l.append("owed", &json!({"batch": id, "line": line, info: true}))
}

// Batch `id`'s lines in the lane's log.
fn batch_lines(l: &Lane, id: &str) -> Vec<Value> {
    log::batches(&log::read(l.common))
        .into_iter()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines)
}

// Step 4's ONE `integrate` repair entry of batch `id`, `why` and `units`: its end line.
fn repair(
    l: &Lane,
    tree: &Path,
    id: &str,
    why: &str,
    units: &[String],
    attempt: &str,
) -> Result<String, String> {
    let said = units.join("; ");
    let entry = crate::repairs::Entry {
        feature: feature(l, tree, id),
        tasks: Vec::new(),
        kind: l7r_shared::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: id.to_owned(),
        why: why.to_owned(),
        units: units.to_vec(),
        attempt: attempt.to_owned(),
    };
    let r = crate::repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
    Ok(format!(
        "lane: batch {id} (develop's own commits, no hand-in) ended {why} ({said}) - filed as integrate repair {r}, nothing landed: main stays where it is until develop moves"
    ))
}

// The batch's end with nothing landed: its `landed` line and ONE `owed` line `line`, keyed [`filings::HELD`] by `d` so the tip is
// held (the module's doc, step 4).
fn end(l: &Lane, id: &str, d: &str, runs: usize, line: &str) -> Result<(), String> {
    fixup::ended(l, id);
    let lines = batch_lines(l, id);
    let (mut fields, _, _, _) = landed_line(&lines, id, &[], runs);
    fields[ALONE] = json!(true);
    l.append("landed", &fields)?;
    l.append(
        "owed",
        &json!({"batch": id, "line": line, "why": filings::HELD, "snapshot": d, "at": (l.now)()}),
    )
}
