// PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
// PROCESS: `POOL_TREES_KEPT_BUSY.pause_silences`
// The pool's hold for the GM's go: picks the session holds, recorded once, which the scheduling policy passes over until the GM's
// go. Without a record `make builder-next` and the watchdog's wake would name the same held pick again and again, each wake costing
// the coordinator a whole turn.
//
// The hold is a file, `pool-hold.json` of the git common directory beside the pool's registry: `{"tasks": [{"name": "468 T108",
// "reason": ..., "utc": ...}]}`, one entry a task, each with the reason it was held for. `make pool-hold TASKS="<F> T<n> [T<n> ...]
// [<F> T<n> ...]" REASON="<why>"` adds to it ([`set`]); `make pool-hold CLEAR=1 [TASKS=...]` lifts the named tasks, or every one
// ([`clear`]); a builder's tree taken for a held task (`make builder-brief`, the GM's go acted on) lifts that task too, and a
// task's tick ends its hold (the policy's `passed::held_over`). The policy's gather (`builder_queue::policy::gather_passed`) passes
// a held task over, said as `passed` with its reason; a lane repair is held by its id alone,
// `TASKS=r224`, and the repairs' offer passes it over (`builder_queue::repairs::set_aside`) - so the memory line's yield and the
// count hold no room for a repair the session cannot work. A task's name holds no repair of it.
//
// A `SCHED_OK` is no hold: a hold is only `make pool-hold`'s. The passes such lines left are kept apart in `karo_queue::sched_pass`
// (`sched-pass.json`) and never said as held: here they would hold a task for the GM's go that no one meant to hold. An entry of
// this file that carries a `"state"` is such a pass, which nothing writes here now: it holds nothing ([`read`]), and the next write
// drops it.
//
// A hold until a time lifts itself: `make pool-hold TASKS= UNTIL=<UTC time> REASON=` records the time as the entry's `"until"`; past it
// the entry holds nothing ([`read`]) and the ranking's next look drops it, no command asked. Without it a task that can start only after a date
// is handed out before then, and its builder takes a tree and stops.
//
// A HOLD ON A CONDITION ends when it is met: `ON="GM:Q<n> lane:<id> tools:<commit> F<n>"` is recorded as the entry's `"on"` ([`on`]), and the
// ranking lifts the hold once each is met. A feature held whole is an entry named by its number alone, `384`, and holds each of its
// tasks. What is on hold is written here and never in a tracked file, so holding a task or letting it go commits nothing.
//
// EVERY HOLD NAMES ITS END: a filing held under a run list, a pause or `FILINGS=on` is held on that (`run`, `pause`, `filings`), and
// `make pool-hold` takes none with neither `ON=` nor `UNTIL=`. A hold with no end stands on after its run list is gone, its task
// offered to no builder. One past its end holds nothing at once and is taken out of the file by the ranking ([`ended`]), which
// `make builder-next` says.
//
// A WHOLE CATEGORY, every task of research or of the map, of a type, a domain or a feature, is held by one line ([`category`]): a task
// filed later is held too, with nothing written for it.
//
// A file that does not parse holds nothing ([`read`]): a hold only silences a nudge, so failing open costs one more naming of the
// pick, never work kept back unseen - the opposite of the lane's hold, whose damaged file holds (a runner started under a hand
// landing).

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use karo_base::soft_cap;
use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;

// The hold's file, in the git common directory.
pub const FILE: &str = "pool-hold.json";

// A task held, as recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    // As a reader names it: `468 T108`, or a lane repair's id, `r224`.
    pub name: String,
    // Why, in the session's words.
    pub reason: String,
    // When it was held.
    pub utc: String,
    // When it lifts itself, epoch seconds; none for a hold that stands until it is lifted.
    pub until: Option<u64>,
    // What ends it, each an [`on`] word; it stands while any is unmet. Empty for a hold a command or the clock ends.
    pub on: Vec<String>,
    // The tasks it covers, where it is a whole category's ([`category`]); none for a hold of what it names.
    pub covers: Option<category::Covers>,
}

impl Held {
    // Why its work is passed over, opening with `go` where only a command lifts it and `held until <time>` where the clock does;
    // `named` the words that name it to `CLEAR=1`.
    #[must_use]
    pub fn said(&self, go: &str, named: &str) -> String {
        let why = &self.reason;
        if let Some(c) = &self.covers {
            return format!(
                "the category {} is on hold ({why}; {} lifts it)",
                self.name, c.lifts
            );
        }
        if !self.on.is_empty() {
            let on = self.on.join(", ");
            let end = if self.on.iter().any(|w| w == on::SESSION) {
                "the session's to lift, make pool-hold CLEAR=1"
            } else {
                "it lifts itself then, make pool-hold CLEAR=1"
            };
            return format!("held on {on}, make pool-hold ({why}; {end}{named})");
        }
        self.until.map_or_else(
            || format!("{go}, make pool-hold ({why}; make pool-hold CLEAR=1{named} lifts it)"),
            |t| {
                let at = karo_os::iso::utc(t);
                format!("held until {at}, make pool-hold ({why}; it lifts itself then, make pool-hold CLEAR=1{named} before)")
            },
        )
    }
}

// The hold's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

// The tasks held under `common`; none where no file stands or it does not parse. An entry carrying a `"state"` is an old `SCHED_OK`
// pass, no hold; one whose time has come, or that was held on a run list, a pause or the hold on filing now over, holds nothing. After
// them each category on hold ([`category::held`]).
#[must_use]
pub fn read(common: &Path) -> Vec<Held> {
    let now = karo_os::iso::now();
    let filing = on::Filing::of(common);
    let mut held = recorded(common);
    #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
    held.retain(|h| {
        let over = |w: &String| on::read(w).and_then(|c| filing.holds(&c)) == Some(false);
        h.until.is_none_or(|t| now < t as f64) && (h.on.is_empty() || !h.on.iter().all(over))
    });
    held.extend(category::held(common));
    held
}

// [`read`] as it stands over a tree already held: a category whose hold says that its work goes on holds nothing there, nor does a
// feature's stop past its price ([`on::PRICE`]).
// PROCESS: BUILDER_SCHEDULING_POLICY.category_held
// PROCESS: WORK_PRICED_BEFORE_START.stop_past_price
#[must_use]
pub fn read_at_work(common: &Path) -> Vec<Held> {
    let mut held = read(common);
    held.retain(|h| {
        !h.covers.as_ref().is_some_and(|c| c.goes_on) && !h.on.iter().any(|w| w == on::PRICE)
    });
    held
}

// The tasks the hold's file records, one past its end among them ([`read`]). Every write keeps those, so that the ranking, which drops
// them, can say so ([`ended`]).
#[must_use]
pub fn recorded(common: &Path) -> Vec<Held> {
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
                        until: t["until"]
                            .as_str()
                            .and_then(karo_records::features::waits::time),
                        on: words_of(&t["on"]),
                        covers: None,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

// The strings of a JSON array; none where it is no array.
fn words_of(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| Some(w.as_str()?.to_owned()))
        .collect()
}

// The hold over the task named `name` (`468 T108`), if any: its own, else its whole feature's (`468`), else its category's.
#[must_use]
pub fn holding<'a>(held: &'a [Held], name: &str) -> Option<&'a Held> {
    let whole = name.split_once(' ').map(|(f, _)| f);
    held.iter()
        .find(|h| h.name == name)
        .or_else(|| held.iter().find(|h| Some(h.name.as_str()) == whole))
        .or_else(|| {
            let takes = |h: &&Held| h.covers.as_ref().is_some_and(|c| c.tasks.contains(name));
            held.iter().find(takes)
        })
}

// `TASKS="468 T108 T109 451 T3"` as names, `468 T108`: a feature's number (or its directory's name) and the tasks after it,
// or a pair joined by a colon, `468:T108`, a form sessions try first; a feature with no task after it whole, `384`; or a lane repair by its id, `r224`.
//
// # Errors
// The word for a task before any feature, or a word that is neither a feature nor a task.
pub fn parse(words: &str) -> Result<Vec<String>, String> {
    let mut feature: Option<String> = None;
    // whether the feature last named has a task after it; one with none is held whole
    let mut bare = false;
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
            let key = karo_text::names::key_of(w);
            let rest = &w[key.len()..];
            if !key.is_empty() && (rest.is_empty() || rest.starts_with('-')) {
                out.extend(feature.take().filter(|_| bare));
                // standalone tasks have no whole to hold
                bare = key != STANDALONE;
                feature = Some(key);
            } else if is_standalone(w) {
                out.push(format!("{STANDALONE} {w}"));
            } else if is_repair(w) {
                // a lane repair by its id, which names its feature itself
                out.push(w.to_owned());
            } else if is_task(w) {
                let f = feature.as_ref().ok_or_else(|| {
                    format!("{w} names no feature: give the feature's number before it, as TASKS=\"468 {w}\"")
                })?;
                out.push(format!("{f} {w}"));
                bare = false;
            } else {
                return Err(format!(
                    "{w} is neither a feature's number nor a task id (T<n>): {FORMS}"
                ));
            }
        }
    }
    out.extend(feature.filter(|_| bare));
    if out.is_empty() {
        return Err(
            "no task named: TASKS=\"<feature> T<n> [T<n> ...]\", or <feature>:T<n>".to_owned(),
        );
    }
    Ok(out)
}

// The forms [`parse`] reads, said in its refusals.
const FORMS: &str =
    "give each feature's number before its tasks, TASKS=\"468 T108 T109 451 T3\", or each pair as 468:T108, or a lane repair by its id, r224";

// A lane repair's id, `r224`.
fn is_repair(w: &str) -> bool {
    w.strip_prefix('r')
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

// `T108`, `T12a`.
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

// The hold's file written whole: the pause and the hold on filing (each if any) and the tasks; the run list kept as it stands;
// removed where none stands.
fn write_all(
    common: &Path,
    pause: Option<&Pause>,
    on_file: Option<&Pause>,
    held: &[Held],
) -> Result<(), String> {
    write_full(common, pause, on_file, held, run::list(common).as_ref())
}

// The run list set to `r`, or ended where none, the rest of the hold's file kept; its own priority before a change of it goes to the
// pool's log first ([`run::was`]).
fn write_run(common: &Path, r: Option<&run::Run>) -> Result<(), String> {
    let was = run::list(common).unwrap_or_default();
    let now = r.map(|r| r.priority.as_slice()).unwrap_or_default();
    let utc = karo_os::iso::utc(karo_os::iso::now() as u64);
    run::was::kept(common, "run", (&was.priority, &was.joined), now, &utc)?;
    write_full(
        common,
        stored(common).as_ref(),
        filings(common).as_ref(),
        &recorded(common),
        r,
    )
}

// The hold's file as a value, `Null` where it is absent or does not parse.
fn raw(common: &Path) -> Value {
    let text = std::fs::read_to_string(path(common)).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

// [`write_all`] with the run list given.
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
        .map(|h| {
            let mut v = json!({"name": h.name, "reason": h.reason, "utc": h.utc});
            if let Some(t) = h.until {
                v["until"] = json!(karo_os::iso::utc(t));
            }
            if !h.on.is_empty() {
                v["on"] = json!(h.on);
            }
            v
        })
        .collect();
    let mut v = json!({ "tasks": tasks });
    if let Some(z) = pause {
        v["paused"] = pause_value(z);
    }
    if let Some(f) = on_file {
        v[ON_FILE] = json!({"reason": f.reason, "utc": f.utc});
    }
    if let Some(r) = run {
        v[run::KEY] = run::value(r);
    }
    // through a scratch file and a rename: a Stop hook reading it never meets a torn file
    let scratch = scratch(common);
    std::fs::write(&scratch, v.to_string() + "\n")
        .and_then(|()| std::fs::rename(&scratch, &p))
        .map_err(|e| format!("{}: {e}", p.display()))
}

// The scratch file a write goes through, this process's own.
fn scratch(common: &Path) -> PathBuf {
    common.join(format!("{FILE}.{}.tmp", std::process::id()))
}

// `names` held for `reason` at `utc`, beside the tasks already held; a task held again takes the new reason.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn set(common: &Path, names: &[String], reason: &str, utc: &str) -> Result<(), String> {
    set_until(common, names, (reason, utc), None)
}

// [`set`], the hold lifting itself at `until` (epoch seconds), or standing until it is lifted where none; a task held again
// takes the new time, or none.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn set_until(
    common: &Path,
    names: &[String],
    (reason, utc): (&str, &str),
    until: Option<u64>,
) -> Result<(), String> {
    set_as(common, names, (reason, utc), (until, &[]))
}

// [`set_until`] with the conditions `on` that end the hold ([`on`]); a task held again takes the new ones.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn set_as(
    common: &Path,
    names: &[String],
    (reason, utc): (&str, &str),
    (until, on): (Option<u64>, &[String]),
) -> Result<(), String> {
    let _lists = lock::taken(common)?;
    let mut held = recorded(common);
    held.retain(|h| !names.contains(&h.name));
    held.extend(names.iter().map(|n| Held {
        name: n.clone(),
        reason: reason.to_owned(),
        utc: utc.to_owned(),
        until,
        on: on.to_vec(),
        covers: None,
    }));
    write(common, &held)
}

// `names` lifted from the hold, every task where `names` is empty; the tasks lifted, in the hold's order. A write that fails lifts
// none (an error is the caller's to say, read back as nothing lifted).
#[must_use]
pub fn clear(common: &Path, names: &[String]) -> Vec<String> {
    let Ok(_lists) = lock::taken(common) else {
        return Vec::new();
    };
    let held = recorded(common);
    let (gone, kept): (Vec<Held>, Vec<Held>) = held
        .into_iter()
        .partition(|h| names.is_empty() || names.contains(&h.name));
    if gone.is_empty() || write(common, &kept).is_err() {
        return Vec::new();
    }
    gone.into_iter().map(|h| h.name).collect()
}

// The pool's pause: while the run is stopped, `make pool-pause REASON=` records it here, in the hold's own file as `"paused":
// {"reason", "utc"}`. Each task `make task-add` files meanwhile is held as it is filed ([`hold_filed`]), so `make pool-resume`
// brings them back to the ranking, named by the resume.
// A damaged file is no pause (as it holds no task: [`read`]).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pause {
    // Why, in the session's words.
    pub reason: String,
    // When it was paused.
    pub utc: String,
    // What the weekly soft cap stood at, for a pause `make pool-pause SOFT_CAP=1` made ([`soft_cap`]); none for one made with a
    // reason alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soft_cap: Option<soft_cap::SoftCap>,
}

// A pause as the hold's file stores it.
fn pause_value(z: &Pause) -> Value {
    let mut v = json!({"reason": z.reason, "utc": z.utc});
    if let Some(s) = &z.soft_cap {
        v["soft_cap"] = soft_cap::value(s);
    }
    v
}

// The pause a stored value holds, none where it holds no reason.
pub(crate) fn pause_of(z: &Value) -> Option<Pause> {
    Some(Pause {
        reason: z["reason"].as_str()?.to_owned(),
        utc: z["utc"].as_str().unwrap_or_default().to_owned(),
        soft_cap: soft_cap::of(&z["soft_cap"]),
    })
}

// The reason a task filed under the pause is held for, its pause's reason after it.
pub const FILED: &str = "filed under the pool's pause";

// The pause standing under `common`, if any: a soft cap's whose cap in force has passed the figure it was made at, or whose week
// has reset, stands no more ([`soft_cap`]; the cap's directory from the environment, `USAGE_CAP_DIR` or the home's).
#[must_use]
pub fn paused(common: &Path) -> Option<Pause> {
    paused_in(common, soft_cap::cap_dir(&karo_text::env::opt).as_deref())
}

// [`paused`] with the cap's directory given (none: only a week's reset lifts a soft cap's pause).
#[must_use]
pub fn paused_in(common: &Path, caps: Option<&Path>) -> Option<Pause> {
    paused_at(common, caps, karo_os::iso::now())
}

// [`paused_in`] at the time `now` (epoch seconds).
#[must_use]
pub fn paused_at(common: &Path, caps: Option<&Path>, now: f64) -> Option<Pause> {
    stored(common).filter(|z| lifted(z, caps, now).is_none())
}

// Why the pause `z` stands no more at `now`, where it is a soft cap's and has lifted ([`soft_cap::lifted`]).
fn lifted(z: &Pause, caps: Option<&Path>, now: f64) -> Option<String> {
    soft_cap::lifted(z.soft_cap.as_ref()?, caps, now)
}

// The pause as the hold's file stores it, lifted or not: what a write of the file keeps.
fn stored(common: &Path) -> Option<Pause> {
    setting(common, "paused")
}

// The setting `key` of the hold's file under `common` (the pause, the hold on filing), if it stands with a reason.
fn setting(common: &Path, key: &str) -> Option<Pause> {
    let text = std::fs::read_to_string(path(common)).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    pause_of(&v[key])
}

// A soft cap's pause whose cap in force under `caps` has passed the figure it was made at, or whose week has reset, taken out of the file (the tasks held
// kept): the line saying so, once - none where no such pause stands.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn lift_raised(common: &Path, caps: Option<&Path>) -> Result<Option<String>, String> {
    let _lists = lock::taken(common)?;
    let Some(z) = stored(common) else {
        return Ok(None);
    };
    let Some(why) = lifted(&z, caps, karo_os::iso::now()) else {
        return Ok(None);
    };
    write_all(common, None, filings(common).as_ref(), &recorded(common))?;
    Ok(Some(format!(
        "pool-idle: the weekly soft cap's pause lifted ({why}); handouts resume"
    )))
}

// The pool paused for `reason` at `utc`, the tasks held kept; a pause again takes the new reason.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn pause(common: &Path, reason: &str, utc: &str) -> Result<(), String> {
    let z = Pause {
        reason: reason.to_owned(),
        utc: utc.to_owned(),
        soft_cap: None,
    };
    pause_as(common, &z)
}

// The pool paused as `z` says, its soft cap's record with it, the tasks held kept.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn pause_as(common: &Path, z: &Pause) -> Result<(), String> {
    let _lists = lock::taken(common)?;
    write_all(common, Some(z), filings(common).as_ref(), &recorded(common))
}

// The pause lifted, the tasks held kept: the pause that stood, none where none did.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn resume(common: &Path) -> Result<Option<Pause>, String> {
    let _lists = lock::taken(common)?;
    let Some(z) = stored(common) else {
        return Ok(None);
    };
    write_all(common, None, filings(common).as_ref(), &recorded(common))?;
    Ok(Some(z))
}

// The hold on filing: `make pool-hold FILINGS=on REASON=` records, in the hold's own file as `"hold_filings": {"reason", "utc"}`,
// that each task `make task-add` files is held as it is filed ([`hold_filed`]) while handouts run - the pause's filing rule without
// the pause, which would stop handouts too; `FILINGS=off` lifts it, the tasks held kept. It keeps the tasks filed mid-run from
// being offered before the GM's go. A damaged file is no hold on filing (as it holds no task: [`read`]).
const ON_FILE: &str = "hold_filings";

// The reason a task filed under the hold on filing is held for, its setting's reason after it.
pub const FILED_ON: &str = "filed under make pool-hold FILINGS=on";

// The hold on filing standing under `common`, if any.
#[must_use]
pub fn filings(common: &Path) -> Option<Pause> {
    setting(common, ON_FILE)
}

// The hold on filing set for `reason` at `utc`, the pause and the tasks held kept; set again, it takes the new reason.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn filings_on(common: &Path, reason: &str, utc: &str) -> Result<(), String> {
    let _lists = lock::taken(common)?;
    let f = Pause {
        reason: reason.to_owned(),
        utc: utc.to_owned(),
        soft_cap: None,
    };
    write_all(common, stored(common).as_ref(), Some(&f), &recorded(common))
}

// The hold on filing lifted, the pause and the tasks held kept: the one that stood, none where none did.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn filings_off(common: &Path) -> Result<Option<Pause>, String> {
    let _lists = lock::taken(common)?;
    let Some(f) = filings(common) else {
        return Ok(None);
    };
    write_all(common, stored(common).as_ref(), None, &recorded(common))?;
    Ok(Some(f))
}

// A task named `name` (`468 T140`), filed at `utc`, held as it is filed where the pool is paused, the hold on filing stands or a
// run list does, the first of these giving the reason: its line, none where none stands.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn hold_filed(common: &Path, name: &str, utc: &str) -> Result<Option<String>, String> {
    hold_filed_by(common, name, utc, (&[], None))
}

// [`hold_filed`] for a task filed by the builder of `parents` (the tasks its tree holds, `477 T343`): under a run list with
// `FOLLOW=1` such a follow-up joins the list where a parent has depth left ([`run::joined`]), its line saying so, in place of its
// hold; past the cap of its parent's kind it is held, the run going on. With no run list and no hold on filing, a prioritized
// task's follow-up joins the priority ([`run::beside`]). `kind` is the filed task's own kind of change (`make task-add KIND=`'s
// word, none for no tag), recorded so its own follow-ups are counted under it. The pause comes first: under it every filing is
// held.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn hold_filed_by(
    common: &Path,
    name: &str,
    utc: &str,
    (parents, kind): (&[String], Option<&str>),
) -> Result<Option<String>, String> {
    hold_filed_as(common, name, utc, (parents, kind, None))
}

// [`hold_filed_by`] with the filed task's domain too (`make task-add KIND=`'s `tooling` or `map`, none for no tag): under a run
// list, no hold on filing standing, a filing by the session - no parents - that is a tooling filing or a bug joins the list's end
// ([`run::session`]) in place of its hold, its line saying so; a filing the run holds is said held with why and how it joins.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn hold_filed_as(
    common: &Path,
    name: &str,
    utc: &str,
    (parents, kind, domain): (&[String], Option<&str>, Option<&str>),
) -> Result<Option<String>, String> {
    // under designated work what it came of is written down, a pause or none, and nothing is held for being outside it
    designated::filed(common, name, parents, None)?;
    let _lists = lock::taken(common)?;
    held_or_joined(common, name, utc, (parents, kind, domain))
}

// [`hold_filed_as`] past the designated work, the lists locked: the task held, or joined to the run list or the priority.
fn held_or_joined(
    common: &Path,
    name: &str,
    utc: &str,
    (parents, kind, domain): (&[String], Option<&str>, Option<&str>),
) -> Result<Option<String>, String> {
    if paused(common).is_none() {
        if let Some(mut r) = run::worked(common) {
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
                    let why = format!("{} - {}", run::FILED, r.reason);
                    let end = [on::RUN.to_owned()];
                    set_as(common, &[name.to_owned()], (&why, utc), (None, &end))?;
                    return Ok(Some(format!(
                        "pool-run: {line} - make pool-hold CLEAR=1 TASKS=\"{name}\" lifts it\n"
                    )));
                }
                run::Follow::Held => {}
            }
        }
    }
    let (why, stands, end) = if let Some(z) = paused(common) {
        (
            format!("{FILED} - {}", z.reason),
            format!(
                "the pool is paused ({}); make pool-resume puts it in the ranking",
                z.reason
            ),
            on::PAUSE,
        )
    } else if let Some(f) = filings(common) {
        (
            format!("{FILED_ON} - {}", f.reason),
            format!(
                "make pool-hold FILINGS=on stands ({}); FILINGS=off puts it in the ranking",
                f.reason
            ),
            on::FILINGS,
        )
    } else if let Some(mut r) = run::worked(common) {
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
                "make pool-run's list stands ({}); its end puts it in the ranking - no tooling or bug filing of the session (make task-add KIND=<kind>/tooling, or KIND=local/<domain> for a bug) nor a listed task's follow-up; make prioritize T=<n> F=<feature> works it",
                r.reason
            ),
            on::RUN,
        )
    } else {
        return Ok(run::beside(common, name, parents, utc)?.map(|parent| {
            format!("prioritize: {name} joins the priority beside {parent}, a follow-up of it (make prioritize) - the scheduling policy ranks it with them, first after an owed repair and [blocking] work\n")
        }));
    };
    let end = [end.to_owned()];
    set_as(common, &[name.to_owned()], (&why, utc), (None, &end))?;
    Ok(Some(format!(
        "pool-hold: {name} held as it is filed - {stands}, make pool-hold CLEAR=1 TASKS=\"{name}\" lifts it\n"
    )))
}

pub mod came_of;
pub mod category;
pub mod reviewer;

pub mod designated;
pub mod detection;
pub mod ended;
pub mod first;
pub mod lock;
pub mod named;
pub mod on;
pub mod run;

#[cfg(test)]
mod tests;
