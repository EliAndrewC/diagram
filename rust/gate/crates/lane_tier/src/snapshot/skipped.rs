// The check a fix went onto `develop` without. `make develop-fix SKIP_CHECK=<check>` puts a fix on `develop` past the one check that is
// itself broken, and that check is owed from then on: promotion's runner runs it, nobody has to remember it.
//
// 1. The debt is written before `develop` is moved ([`owe`]), so a command killed between the two leaves none unsaid. One whose commit
//    `develop` never took is no debt.
// 2. The check works again once the runner's tools are built from a `develop` that holds the fix: promotion's checks run those tools and
//    compile none (`tools_left`, `scripts/hooks/lib/tool-source.sh`). The runner says each such build on a `rebuilt` line, whose `built`
//    is its commit. The first pass after that line runs the check, before it takes main or a snapshot ([`ask`]), and promotion is not held
//    meanwhile: a build that failed is mended by a later change.
// 3. It runs on the fix's own commit, over what `develop` held before it, so that no later change is judged with it. A check that could
//    not start, or that was left to validation, judged nothing and is still owed.
// 4. Green ends it. Red takes the fix back out: off `staging` by the ejection every red change gets, which files its repair and starts a
//    builder, and off `develop` by a revert there. A revert that later changes stop is said, and that repair is then what mends `develop`.
//
// Each end writes one line of [`EVENT`] and one `owed` line; a red one the session passes on to the GM.

use std::path::Path;

use karo_event_log::guards::event_log_hooks::now_stamp;
use karo_gate_land_base::branches::{self, short, Swap, DEVELOP, STAGING};
use karo_gate_land_carry::eject_revert::alone::alone;
use karo_gate_land_filing::fast_track;
use serde_json::{json, Value};

use super::{at, line, lines, red, untested, waited, Tier};
use crate::git::git;
use crate::log;

// The lane log's event of a skipped check: its `state` is `owed`, then `green`, `out` (the fix taken off `develop`) or `stands` (red, and
// the fix could not be taken off).
pub const EVENT: &str = "skipped-check";
const OWED: &str = "owed";

// How often the revert is made again where another writer moved `develop` first.
// PROCESS: GUESS
const TRIES: usize = 3;

// The debt of `check`, written before `develop` moves from `from` to `to`, the fix `change` of `staging` picked onto it.
//
// # Errors
//
// The line that could not be written.
// PROCESS: EXPEDITE_BYPASSES_FULL_GATE.broken_check_alone_skipped
pub fn owe(
    common: &Path,
    check: &str,
    change: &str,
    (from, to): (&str, &str),
) -> Result<(), String> {
    let said = json!({"state": OWED, "check": check, "change": change, "from": from, "to": to});
    line(common, EVENT, &said)
}

// Each debt among the tier's lines `own` that no later line ends, with its place there.
fn owed(own: &[Value]) -> Vec<(usize, Value)> {
    let of = |l: &&Value| l["event"] == EVENT;
    let ended = |o: &Value| {
        own.iter()
            .filter(of)
            .any(|l| l["state"] != OWED && l["to"] == o["to"])
    };
    let all = own.iter().enumerate().filter(|(_, l)| of(l));
    all.filter(|(_, l)| l["state"] == OWED && !ended(l))
        .map(|(i, l)| (i, l.clone()))
        .collect()
}

// Whether `a` is in the history of `b`.
fn holds(t: &Tier, a: &str, b: &str) -> bool {
    git(t.common, &["merge-base", "--is-ancestor", a, b]).is_some()
}

// Runs each owed check that works again (the module's doc).
//
// # Errors
//
// The tree that could not be brought, the ejection's own error, or a line that could not be written.
// PROCESS: EXPEDITE_BYPASSES_FULL_GATE.skipped_check_run_after
pub(super) fn ask(t: &Tier) -> Result<(), String> {
    let own = lines(t.common);
    for (i, debt) in owed(&own) {
        let word = |k: &str| debt[k].as_str().unwrap_or_default();
        let to = word("to");
        let built = |l: &Value| {
            l["event"] == "rebuilt"
                && l["ok"] == true
                && l["built"]
                    .as_str()
                    .is_some_and(|b| !b.is_empty() && holds(t, to, b))
        };
        if holds(t, to, DEVELOP) && own[i..].iter().any(built) {
            run(
                t,
                &Fix {
                    check: word("check"),
                    change: word("change"),
                    from: word("from"),
                    to,
                },
            )?;
        }
    }
    Ok(())
}

// A fix on `develop`, and the check it went there without.
struct Fix<'a> {
    check: &'a str,
    change: &'a str,
    from: &'a str,
    to: &'a str,
}

// `check` as it is run over `from`: a check that reads what changed since `develop` finds nothing there now, `develop` holding the fix.
pub(super) fn words(check: &str, from: &str) -> String {
    match check {
        "hooks-changed" => format!("{check} HOOKS_OWN={from}"),
        _ => untested::words(check, Some(from)),
    }
}

// Steps 3 and 4 for one fix.
fn run(t: &Tier, fix: &Fix) -> Result<(), String> {
    let tree = (t.tree)(fix.to)?;
    let id = format!("check-fix-{}", short(fix.to));
    let dir = t.common.join(log::DIR).join(crate::ask::ATTEMPTS);
    let attempt = dir.join(format!("{id}.log"));
    let made = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&attempt, ""));
    at(&attempt, made)?;
    let t0 = now_stamp(std::time::SystemTime::now());
    let exit = waited(t, &tree, &words(fix.check, fix.from), &attempt);
    if exit == -1 || untested::output(&attempt, 0).contains(untested::LEFT) {
        return Ok(());
    }
    let whose = format!("{} (develop's {})", short(fix.change), short(fix.to));
    if exit == 0 {
        let said = format!("lane: {}, the check that {whose} went onto develop without, was run on it and is green - nothing owed", fix.check);
        return end(
            t,
            fix,
            "green",
            &json!({"id": id, "why": EVENT, "line": said, "info": true}),
        );
    }
    let reds = [fix.check.to_owned()];
    let snap = red::Snap {
        id: &id,
        s: fix.to,
        d: fix.from,
        tree: &tree,
        attempt: &attempt,
        span: (&t0, &now_stamp(std::time::SystemTime::now())),
        red: &reds,
        unrun: &[],
        chain: &[],
        since: None,
        part: None,
        nth: 0,
        from: 0,
        asked: &[],
    };
    let hand_ins = log::hand_ins(&log::pool(t.common));
    red::one(t, &snap, &hand_ins, fix.change, &reds, fix.from)?;
    let (state, came) = match off_develop(t, fix.to)? {
        None => ("out", "taken back out of develop".to_owned()),
        Some(why) => (
            "stands",
            format!(
                "still on develop, since {why} - its repair, a line of its own, mends it there"
            ),
        ),
    };
    let said = format!(
        "lane: TELL THE GM: the fix {whose} went onto develop ahead of its turn without {}, which was broken; that check has now run on it and is red, and the fix is {came}. Its output: {}",
        fix.check,
        attempt.display()
    );
    end(
        t,
        fix,
        state,
        &json!({"id": id, "why": EVENT, "line": said}),
    )
}

// The debt's end: its line, and the `owed` line `said`.
fn end(t: &Tier, fix: &Fix, state: &str, said: &Value) -> Result<(), String> {
    line(t.common, "owed", said)?;
    line(
        t.common,
        EVENT,
        &json!({"state": state, "check": fix.check, "change": fix.change, "to": fix.to}),
    )
}

// The commit `to` reverted by a commit on `tree`'s HEAD: false, with none made, where it is out already.
//
// # Errors
//
// Why it is not: a later change it stops on, or a git call that fails.
fn reverted(tree: &Path, to: &str) -> Result<bool, String> {
    if !alone(tree, to, false)? {
        return Err("a later change there builds on it".to_owned());
    }
    if git(tree, &["diff", "--cached", "--quiet", "HEAD"]).is_some() {
        return Ok(false);
    }
    let subject = git(tree, &["log", "-1", "--format=%s", to]).unwrap_or_default();
    let message = format!(
        "Revert \"{}\"\n\nThis reverts commit {to}.\n",
        subject.trim()
    );
    git(tree, &["commit", "-q", "-m", &message]).ok_or("its revert could not be committed")?;
    Ok(true)
}

// The commit `to` reverted on `develop`, `staging` holding that revert first with its own files kept, since the ejection has settled those.
// Why it stands, or None where it is out, an earlier pass's revert included.
fn off_develop(t: &Tier, to: &str) -> Result<Option<String>, String> {
    for _ in 0..TRIES {
        let d = super::tip_of(t.common, DEVELOP)?;
        let tree = (t.tree)(&d)?;
        match reverted(&tree, to) {
            Ok(true) => {}
            Ok(false) => return Ok(None),
            Err(why) => return Ok(Some(why)),
        }
        let back = super::tip_of(&tree, "HEAD")?;
        let staging = super::tip_of(&tree, STAGING)?;
        match fast_track::put(&tree, &d, &staging, &back) {
            Ok((Swap::Moved, _)) => {
                (t.refresh)(t.common);
                return Ok(None);
            }
            Ok(_) => {}
            // an error here would end promotion's runner at each pass, over the fix it is taking out
            Err(why) => return Ok(Some(why)),
        }
    }
    Ok(Some(format!(
        "the swap of develop was lost {TRIES} times running"
    )))
}
