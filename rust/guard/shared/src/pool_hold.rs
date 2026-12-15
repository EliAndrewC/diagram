// PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
// PROCESS: `POOL_TREES_KEPT_BUSY.pause_silences`
//! THE POOL'S HOLD FOR THE GM'S GO (468 T130; the GM 2026-12-03 on the pool-idle Stop: "block only when a decision is new"): picks the
//! session holds, recorded once, which the scheduling policy passes over until the GM's go. WHY: at ~11:10Z on 2026-12-03 a hand-in
//! freed a tree and the pool-idle Stop blocked again for 468 T108, a round-two pick held for the GM's go that the session had passed
//! minutes before - every freed tree asked the same `POOL_IDLE_OK` line again, a whole turn of the coordinator's context each.
//!
//! THE HOLD IS A FILE, `pool-hold.json` of the git common directory beside the pool's registry: `{"tasks": [{"name": "468 T108",
//! "reason": ..., "utc": ...}]}`, one entry a task, each with the reason it was held for. `make pool-hold TASKS="<F> T<n> [T<n> ...] [<F> T<n> ...]"
//! REASON="<why>"` adds to it ([`set`]); `make pool-hold CLEAR=1 [TASKS=...]` lifts the named tasks, or every one ([`clear`]); a
//! builder's tree taken for a held task (`make builder-brief`, the GM's go acted on) lifts that task too. The policy's gather
//! (`builder_queue::policy::gather_passed`) passes a held task's queue entry or unlisted task over, said as `passed` with its reason;
//! a lane repair is held by its id alone, `TASKS=r224` (468 T163; until then never held, the lane's critical path, 461 T234), and the
//! repairs' offer passes it over (`builder_queue::repairs::set_aside`) - so the memory line's yield and the count no longer hold room
//! for a repair the session cannot work. A task's name still holds no repair of it.
//!
//! A `SCHED_OK` WRITES NO HOLD (470 T151, retiring 468 T163's remembered `SCHED_OK`): a hold is only `make pool-hold`'s, and the line
//! passes over the picks it names at its own Stop alone (the pool-idle guard; 470 T140's standing refusal its one wider pass). WHY: at
//! 2026-12-05T23:33:41Z the Stop wrote 468 T228 and 470 T136 here with the line's text as the reason, and the policy passed them over
//! as held for the GM's go until the session lifted them by hand at ~00:30Z. An entry the retired rule wrote (it carries a `"state"`)
//! holds nothing ([`read`]) and the next write drops it; a task's hold ends with its tick (the policy's `passed::held_over`: 468 T149
//! and 470 T104 stood held from 2026-12-04 though done). The line's pass is kept apart, until its pick changes, in
//! `crate::sched_pass` (`sched-pass.json`, 470 T158: 468 T163's memory restored outside the hold), never said as held.
// GUARD_EDIT_OK: feature 470 T151 - the doc: a SCHED_OK writes no hold, a remembered one read as none, a ticked task's hold lifted
//!
//! A FILE THAT DOES NOT PARSE HOLDS NOTHING ([`read`]): a hold only silences a nudge, so failing open costs one block naming the pick,
//! never work kept back unseen - the opposite of the lane's hold, whose damaged file holds (a runner started under a hand landing).
// GUARD_EDIT_OK: feature 468 T130 - adding an operation, the pool's hold for the GM's go (make pool-hold, the policy's skip)

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The hold's file, in the git common directory.
pub const FILE: &str = "pool-hold.json";

// GUARD_EDIT_OK: feature 470 T151 - a hold carries no pick's state (468 T163's remembered SCHED_OK retired)
/// A task held, as recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// As a reader names it: `468 T108`, or a lane repair's id, `r224` (468 T163).
    pub name: String,
    /// Why, in the session's words.
    pub reason: String,
    /// When it was held.
    pub utc: String,
}

/// The hold's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

/// The tasks held under `common`; none where no file stands or it does not parse. An entry carrying a `"state"`, a `SCHED_OK` the
/// retired rule remembered (468 T163), holds nothing (470 T151).
#[must_use]
pub fn read(common: &Path) -> Vec<Held> {
    let text = std::fs::read_to_string(path(common)).unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    v["tasks"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|t| t.get("state").is_none())
                .filter_map(|t| {
                    Some(Held {
                        name: t["name"].as_str()?.to_owned(),
                        reason: t["reason"].as_str().unwrap_or_default().to_owned(),
                        utc: t["utc"].as_str().unwrap_or_default().to_owned(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The hold over the task named `name` (`468 T108`), if any.
#[must_use]
pub fn holding<'a>(held: &'a [Held], name: &str) -> Option<&'a Held> {
    held.iter().find(|h| h.name == name)
}

/// `TASKS="468 T108 T109 451 T3"` as names, `468 T108`: a feature's number (or its directory's name) and the tasks after it,
/// or a pair joined by a colon, `468:T108` (468 T135: a session's first two tries were `463:T032` and the pairs form);
/// an error naming the word for a task before any feature, or a word that is neither, with the forms read.
///
/// # Errors
/// The word for a task before any feature, or a word that is neither a feature nor a task.
pub fn parse(words: &str) -> Result<Vec<String>, String> {
    let mut feature: Option<String> = None;
    let mut out = Vec::new();
    for word in words
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
    {
        let parts: Vec<&str> = word.split(':').collect();
        if parts.iter().any(|p| p.is_empty()) {
            return Err(format!("{word} {FORMS}"));
        }
        for w in parts {
            let digits: String = w.chars().take_while(char::is_ascii_digit).collect();
            let rest = &w[digits.len()..];
            if !digits.is_empty() && (rest.is_empty() || rest.starts_with('-')) {
                feature = Some(digits);
            } else if is_repair(w) {
                // a lane repair by its id, which names its feature itself (468 T163)
                out.push(w.to_owned());
            } else if is_task(w) {
                let f = feature.as_ref().ok_or_else(|| {
                    format!("{w} names no feature: give the feature's number before it, as TASKS=\"468 {w}\"")
                })?;
                out.push(format!("{f} {w}"));
            } else {
                return Err(format!(
                    "{w} is neither a feature's number nor a task id (T<n>): {FORMS}"
                ));
            }
        }
    }
    if out.is_empty() {
        return Err(
            "no task named: TASKS=\"<feature> T<n> [T<n> ...]\", or <feature>:T<n>".to_owned(),
        );
    }
    Ok(out)
}

/// The forms [`parse`] reads, said in its refusals.
const FORMS: &str =
    "give each feature's number before its tasks, TASKS=\"468 T108 T109 451 T3\", or each pair as 468:T108, or a lane repair by its id, r224";

/// A lane repair's id, `r224` (468 T163).
fn is_repair(w: &str) -> bool {
    w.strip_prefix('r')
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// `T108`, `T12a`.
fn is_task(w: &str) -> bool {
    let Some(n) = w.strip_prefix('T') else {
        return false;
    };
    let digits = n.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && n[digits..].chars().all(|c| c.is_ascii_lowercase()) && n.len() - digits <= 1
}

fn write(common: &Path, held: &[Held]) -> Result<(), String> {
    write_all(
        common,
        stored(common).as_ref(),
        filings(common).as_ref(),
        held,
    )
}

/// The hold's file written whole: the pause and the hold on filing (each if any) and the tasks; the run list (477 T344) kept as it
/// stands; removed where none stands.
fn write_all(
    common: &Path,
    pause: Option<&Pause>,
    on_file: Option<&Pause>,
    held: &[Held],
) -> Result<(), String> {
    write_full(common, pause, on_file, held, run::read(common).as_ref())
}

// GUARD_EDIT_OK: feature 477 T344 - the run list written beside the pause, the hold on filing and the tasks held
/// The run list set to `r`, or ended where none, the rest of the hold's file kept.
fn write_run(common: &Path, r: Option<&run::Run>) -> Result<(), String> {
    write_full(
        common,
        stored(common).as_ref(),
        filings(common).as_ref(),
        &read(common),
        r,
    )
}

/// The hold's file as a value, `Null` where it is absent or does not parse.
fn raw(common: &Path) -> Value {
    let text = std::fs::read_to_string(path(common)).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

/// [`write_all`] with the run list given.
fn write_full(
    common: &Path,
    pause: Option<&Pause>,
    on_file: Option<&Pause>,
    held: &[Held],
    run: Option<&run::Run>,
) -> Result<(), String> {
    let p = path(common);
    if held.is_empty() && pause.is_none() && on_file.is_none() && run.is_none() {
        return match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("{}: {e}", p.display()))
            }
            _ => Ok(()),
        };
    }
    let tasks: Vec<Value> = held
        .iter()
        .map(|h| json!({"name": h.name, "reason": h.reason, "utc": h.utc}))
        .collect();
    let mut v = json!({ "tasks": tasks });
    if let Some(z) = pause {
        v["paused"] = pause_value(z);
    }
    if let Some(f) = on_file {
        v[ON_FILE] = json!({"reason": f.reason, "utc": f.utc});
    }
    // GUARD_EDIT_OK: feature 477 T344 - the run list written with the rest of the hold's file
    if let Some(r) = run {
        v[run::KEY] = run::value(r);
    }
    // through a scratch file and a rename (468 T140): a Stop hook reading it never meets a torn file
    let scratch = scratch(common);
    std::fs::write(&scratch, v.to_string() + "\n")
        .and_then(|()| std::fs::rename(&scratch, &p))
        .map_err(|e| format!("{}: {e}", p.display()))
}

/// The scratch file a write goes through, this process's own.
fn scratch(common: &Path) -> PathBuf {
    common.join(format!("{FILE}.{}.tmp", std::process::id()))
}

/// `names` held for `reason` at `utc`, beside the tasks already held; a task held again takes the new reason.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn set(common: &Path, names: &[String], reason: &str, utc: &str) -> Result<(), String> {
    let mut held = read(common);
    held.retain(|h| !names.contains(&h.name));
    held.extend(names.iter().map(|n| Held {
        name: n.clone(),
        reason: reason.to_owned(),
        utc: utc.to_owned(),
    }));
    write(common, &held)
}

/// `names` lifted from the hold, every task where `names` is empty; the tasks lifted, in the hold's order. A write that fails lifts
/// none (an error is the caller's to say, read back as nothing lifted).
#[must_use]
pub fn clear(common: &Path, names: &[String]) -> Vec<String> {
    let held = read(common);
    let (gone, kept): (Vec<Held>, Vec<Held>) = held
        .into_iter()
        .partition(|h| names.is_empty() || names.contains(&h.name));
    if gone.is_empty() || write(common, &kept).is_err() {
        return Vec::new();
    }
    gone.into_iter().map(|h| h.name).collect()
}

// GUARD_EDIT_OK: feature 468 T140 - adding an operation, the pool's pause (make pool-pause / pool-resume) beside the hold
/// THE POOL'S PAUSE (468 T140; the GM 2026-12-03: "Why am I still seeing so many stop hook messages?! ... Most of that looks wasteful
/// and/or unnecessary"): while the GM has stopped the run, `make pool-pause REASON=` records it here, in the hold's own file as
/// `"paused": {"reason", "utc"}`; the pool-idle Stop names no handout while it stands (its wake rules still hold, 477 T400), and
/// each task `make task-add` files meanwhile is held as it is filed ([`hold_filed`]), so `make pool-resume` brings back no burst of new picks - the filings stay held for the GM's
/// go, listed by the resume with the command that lifts them. WHY: from 15:40Z on 2026-12-03, the run stopped, every newly filed task
/// (470 T86-T89, T91; 472 T37-T39; 468 T138, T139) blocked the coordinator's Stop once each, ~10 forced turns spent on
/// `make pool-hold` alone. A damaged file is no pause (as it holds no task: [`read`]).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pause {
    /// Why, in the session's words.
    pub reason: String,
    /// When it was paused.
    pub utc: String,
    // GUARD_EDIT_OK: feature 477 T401 - a pause for the weekly soft cap records the cap and figure it was made at
    /// What the weekly soft cap stood at, for a pause `make pool-pause SOFT_CAP=1` made (477 T401, [`soft_cap`]); none for the GM's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soft_cap: Option<soft_cap::SoftCap>,
}

/// A pause as the hold's file stores it.
fn pause_value(z: &Pause) -> Value {
    let mut v = json!({"reason": z.reason, "utc": z.utc});
    if let Some(s) = &z.soft_cap {
        v["soft_cap"] = soft_cap::value(s);
    }
    v
}

/// The pause a stored value holds, none where it holds no reason.
pub(crate) fn pause_of(z: &Value) -> Option<Pause> {
    Some(Pause {
        reason: z["reason"].as_str()?.to_owned(),
        utc: z["utc"].as_str().unwrap_or_default().to_owned(),
        soft_cap: soft_cap::of(&z["soft_cap"]),
    })
}

/// The reason a task filed under the pause is held for, its pause's reason after it.
pub const FILED: &str = "filed under the pool's pause";

// GUARD_EDIT_OK: feature 477 T401 - a soft cap's pause whose cap has passed its usage stands no more for any reader
/// The pause standing under `common`, if any: a soft cap's whose cap in force has passed the figure it was made at stands no more
/// (477 T401, [`soft_cap`]; the cap's directory from the environment, `USAGE_CAP_DIR` or the home's).
#[must_use]
pub fn paused(common: &Path) -> Option<Pause> {
    paused_in(common, soft_cap::cap_dir(&crate::env::opt).as_deref())
}

/// [`paused`] with the cap's directory given (none: no soft cap's pause lifts).
#[must_use]
pub fn paused_in(common: &Path, caps: Option<&Path>) -> Option<Pause> {
    stored(common).filter(|z| raised(z, caps).is_none())
}

/// The cap in force where the pause `z` is a soft cap's and that cap has passed the figure it was made at.
fn raised(z: &Pause, caps: Option<&Path>) -> Option<f64> {
    soft_cap::raised(z.soft_cap.as_ref()?, caps?)
}

/// The pause as the hold's file stores it, lifted or not: what a write of the file keeps.
fn stored(common: &Path) -> Option<Pause> {
    setting(common, "paused")
}

/// The setting `key` of the hold's file under `common` (the pause, the hold on filing), if it stands with a reason.
fn setting(common: &Path, key: &str) -> Option<Pause> {
    let text = std::fs::read_to_string(path(common)).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    pause_of(&v[key])
}

/// A soft cap's pause whose cap in force under `caps` has passed the figure it was made at, taken out of the file (the tasks held
/// kept): the line saying so, once - none where no such pause stands (477 T401).
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn lift_raised(common: &Path, caps: Option<&Path>) -> Result<Option<String>, String> {
    let Some(z) = stored(common) else {
        return Ok(None);
    };
    let Some(now) = raised(&z, caps) else {
        return Ok(None);
    };
    write_all(common, None, filings(common).as_ref(), &read(common))?;
    Ok(Some(format!(
        "pool-idle: the weekly soft cap's pause lifted (the cap now {}%); handouts resume",
        soft_cap::pct(now)
    )))
}

/// The pool paused for `reason` at `utc`, the tasks held kept; a pause again takes the new reason.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn pause(common: &Path, reason: &str, utc: &str) -> Result<(), String> {
    let z = Pause {
        reason: reason.to_owned(),
        utc: utc.to_owned(),
        soft_cap: None,
    };
    pause_as(common, &z)
}

/// The pool paused as `z` says, its soft cap's record with it (477 T401), the tasks held kept.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn pause_as(common: &Path, z: &Pause) -> Result<(), String> {
    write_all(common, Some(z), filings(common).as_ref(), &read(common))
}

/// The pause lifted, the tasks held kept: the pause that stood, none where none did.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn resume(common: &Path) -> Result<Option<Pause>, String> {
    let Some(z) = stored(common) else {
        return Ok(None);
    };
    write_all(common, None, filings(common).as_ref(), &read(common))?;
    Ok(Some(z))
}

// GUARD_EDIT_OK: feature 468 T146 - adding an operation, the hold on filing (make pool-hold FILINGS=on|off) beside the pause
/// THE HOLD ON FILING (468 T146): `make pool-hold FILINGS=on REASON=` records, in the hold's own file as `"hold_filings": {"reason",
/// "utc"}`, that each task `make task-add` files is held as it is filed ([`hold_filed`]) while handouts RUN - the pause's filing rule
/// without the pause; `FILINGS=off` lifts it, the tasks held kept. WHY: in the run of 2026-12-03 13:12Z-15:40Z 4 of the coordinator's
/// 11 pool-idle Stop blocks were tasks filed mid-run (470 T86-T89), each answered by `make pool-hold` alone, 1.6 forced turns an hour
/// (`docs/records/measurements/2026-12-04/468-t134-pool-idle-after-t130/results.md`); the pause holds filings only while it also stops handouts.
/// A damaged file is no hold on filing (as it holds no task: [`read`]).
const ON_FILE: &str = "hold_filings";

/// The reason a task filed under the hold on filing is held for, its setting's reason after it.
pub const FILED_ON: &str = "filed under make pool-hold FILINGS=on";

/// The hold on filing standing under `common`, if any.
#[must_use]
pub fn filings(common: &Path) -> Option<Pause> {
    setting(common, ON_FILE)
}

/// The hold on filing set for `reason` at `utc`, the pause and the tasks held kept; set again, it takes the new reason.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn filings_on(common: &Path, reason: &str, utc: &str) -> Result<(), String> {
    let f = Pause {
        reason: reason.to_owned(),
        utc: utc.to_owned(),
        soft_cap: None,
    };
    write_all(common, stored(common).as_ref(), Some(&f), &read(common))
}

/// The hold on filing lifted, the pause and the tasks held kept: the one that stood, none where none did.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn filings_off(common: &Path) -> Result<Option<Pause>, String> {
    let Some(f) = filings(common) else {
        return Ok(None);
    };
    write_all(common, stored(common).as_ref(), None, &read(common))?;
    Ok(Some(f))
}

// GUARD_EDIT_OK: feature 468 T146 - a filing held under the hold on filing as under the pause
/// A task named `name` (`468 T140`), filed at `utc`, held as it is filed where the pool is paused, or the hold on filing stands
/// (468 T146; the pause's reason first): its line, none where neither stands.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn hold_filed(common: &Path, name: &str, utc: &str) -> Result<Option<String>, String> {
    hold_filed_by(common, name, utc, (&[], None))
}

// GUARD_EDIT_OK: feature 477 T344 - a filing by a listed task's builder joins the run list under FOLLOW=1
/// [`hold_filed`] for a task filed by the builder of `parents` (the tasks its tree holds, `477 T343`): under a run list with
/// `FOLLOW=1` such a follow-up joins the list where a parent has depth left (477 T344, [`run::joined`]), its line saying so, in
/// place of its hold; past the cap of its parent's kind it is held, the run going on. `kind` is the filed task's own kind of change
/// (`make task-add KIND=`'s word, none for no tag), recorded so its own follow-ups are counted under it (477 T360). The pause comes
/// first: under it every filing is held.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
// GUARD_EDIT_OK: feature 477 T360 - the filed task's kind passed to the run list's follow limits
pub fn hold_filed_by(
    common: &Path,
    name: &str,
    utc: &str,
    (parents, kind): (&[String], Option<&str>),
) -> Result<Option<String>, String> {
    hold_filed_as(common, name, utc, (parents, kind, None))
}

// GUARD_EDIT_OK: feature 477 T464 - adding an operation, the session's own tooling or bug filing joins the run list in place of its hold
/// [`hold_filed_by`] with the filed task's domain too (`make task-add KIND=`'s `tooling` or `map`, none for no tag): under a run
/// list a filing by the session - no parents - that is a tooling filing or a bug joins the list's end ([`run::session`], 477
/// T464) in place of its hold, its line saying so; a filing the run holds is said held with why and how it joins.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn hold_filed_as(
    common: &Path,
    name: &str,
    utc: &str,
    (parents, kind, domain): (&[String], Option<&str>, Option<&str>),
) -> Result<Option<String>, String> {
    if paused(common).is_none() {
        if let Some(mut r) = run::read(common) {
            let follow = run::joined(&mut r, name, parents, kind);
            if matches!(follow, run::Follow::Joined { .. }) {
                write_run(common, Some(&r))?;
            }
            match follow {
                run::Follow::Joined {
                    parent,
                    depth,
                    beside: false,
                } => {
                    return Ok(Some(format!(
                        "pool-run: {name} joins the end of the run list, a follow-up of {parent} (depth left {depth}) - make pool-run lists it\n"
                    )));
                }
                // GUARD_EDIT_OK: feature 477 T436 - a prioritized parent's follow-up joins beside it, said so
                run::Follow::Joined {
                    parent,
                    depth,
                    beside: true,
                } => {
                    return Ok(Some(format!(
                        "pool-run: {name} joins the run list beside {parent}, prioritized (make prioritize), a follow-up of it (depth left {depth}) - make pool-run lists it\n"
                    )));
                }
                run::Follow::Capped(line) => {
                    set(
                        common,
                        &[name.to_owned()],
                        &format!("{} - {}", run::FILED, r.reason),
                        utc,
                    )?;
                    return Ok(Some(format!(
                        "pool-run: {line} - make pool-hold CLEAR=1 TASKS=\"{name}\" lifts it\n"
                    )));
                }
                run::Follow::Held => {}
            }
        }
    }
    let (why, stands) = if let Some(z) = paused(common) {
        (
            format!("{FILED} - {}", z.reason),
            format!(
                "the pool is paused ({}); make pool-resume keeps it held",
                z.reason
            ),
        )
    } else if let Some(f) = filings(common) {
        (
            format!("{FILED_ON} - {}", f.reason),
            format!(
                "make pool-hold FILINGS=on stands ({}); FILINGS=off holds no later filing",
                f.reason
            ),
        )
    // GUARD_EDIT_OK: feature 477 T344 - a filing held as it is filed while the run list stands, as under the pause
    } else if let Some(mut r) = run::read(common) {
        // GUARD_EDIT_OK: feature 477 T464 - the session's own tooling or bug filing joins the run's end, a hold said with its why
        let joined = if parents.is_empty() {
            run::session(&mut r, name, (kind, domain))
        } else {
            None
        };
        if let Some(tag) = joined {
            write_run(common, Some(&r))?;
            return Ok(Some(format!(
                "pool-run: {name} joins the end of the run list, the session's own {tag} filing, worked at once (477 T464) - make prioritize T=<n> F=<feature> puts it first, make pool-run lists it\n"
            )));
        }
        (
            format!("{} - {}", run::FILED, r.reason),
            format!(
                "make pool-run's list stands ({}); its end keeps it held - no tooling or bug filing of the session (make task-add KIND=<kind>/tooling, or KIND=local/<domain> for a bug) nor a listed task's follow-up; make prioritize T=<n> F=<feature> works it",
                r.reason
            ),
        )
    } else {
        // GUARD_EDIT_OK: feature 477 T436 - with no run standing, a prioritized task's follow-up joins the priority beside it
        return Ok(run::beside(common, name, parents, utc)?.map(|parent| {
            format!("prioritize: {name} joins the priority beside {parent}, a follow-up of it (make prioritize) - the scheduling policy ranks it with them, first after an owed repair\n")
        }));
    };
    set(common, &[name.to_owned()], &why, utc)?;
    Ok(Some(format!(
        "pool-hold: {name} held as it is filed - {stands}, make pool-hold CLEAR=1 TASKS=\"{name}\" lifts it\n"
    )))
}

// GUARD_EDIT_OK: feature 477 T283 - adding an operation, the process reviewer's notes' held tasks read as a pool hold
pub mod reviewer;
// GUARD_EDIT_OK: feature 477 T344 - adding an operation, the pool's run list (make pool-run), an allow-list beside the hold
pub mod run;
// GUARD_EDIT_OK: feature 477 T401 - adding an operation, the soft cap's pause lifting itself once the cap in force passes its usage
pub mod soft_cap;

#[cfg(test)]
mod tests;
