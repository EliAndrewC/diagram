// PROCESS: `POOL_TREES_KEPT_BUSY.run_list`
// PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
// The pool's run list: an allow-list beside the hold's two deny-lists (the pause, the hold), so a chosen set of tasks can be worked
// without pausing the pool and briefing each by hand. It is kept in the hold's own file as `"run": {"tasks": [...], "reason",
// "utc", ...}`. While it stands the scheduling policy offers only the tasks it names, in the order given
// (`builder_queue::policy::run`): every owed lane repair stays offered, every other piece of work is passed over, said as off the
// list, and a task filed meanwhile is held as it is filed, as under the pause ([`super::hold_filed`]) - but the session's own
// tooling or bug filing, which joins its end ([`session`]), and a detection task, which joins near its head ([`super::detection`]).
// When every listed task is ticked or handed in the run is done: no other task is offered, and `make builder-next` says so, until a
// new list (`make pool-run TASKS=`), `make pool-run CLEAR=1` or `make pool-resume` ends it.
//
// Follow-ups (`make pool-run FOLLOW=1`): with it on, a task filed during the run by a listed task's builder (its tree held for that
// task) joins the list in place of being held ([`joined`]). Each listed task carries a depth - its own suffix in the list,
// `TASKS="477 T343:3 477 T151:0"`, else its kind's or the [`crate::tiers::RUN_FOLLOW_DEPTH`] knob's - and a follow-up joins only
// where its parent's depth is above zero, inheriting that depth less one, so `:0` takes none and 2 takes two levels. Past
// [`crate::tiers::RUN_FOLLOW_CAP`] follow-ups joined, the next one is held as any filing is, said as past the cap, and the run goes
// on with its list: the cap limits which follow-ups are worked, never the list itself. With FOLLOW off a follow-up is held as any
// filing is.
//
// Each task's kind sets its limits ([`karo_os::change_kind::follow`]): a listed task with a kind tag takes its kind's depth (the
// gate's `make pool-run` reads its line, [`kinds`] records the kind), and the follow-ups joined are counted under the kind of the
// task that shook them out, against that kind's [`karo_os::change_kind::Kind::follow_cap`] ([`joined`]); a follow-up's own kind,
// given as it is filed, counts its own follow-ups in turn. The system-wide pair (the knobs above) is for a task with no kind alone,
// the follow-ups of every such task counted together against its cap.
//
// A file that does not parse stands no run ([`read`]), as it holds no task and no pause: the pool falls back to the policy.
//
// Where a runner starts the builders ([`crate::tiers::run_dispatches`]) and no list stands, it works the policy's ranking itself
// under a stand-in for one ([`dispatching`]), which names no task and takes every pick. So no list has to be
// kept filled for the pool to be worked. The stand-in is never written, and only what starts a builder reads it; what says of a list
// that it is set, done or running dry reads the list alone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{json, Value};

pub mod was;

// GUARD_EDIT_OK: feature 511 T23 - adding an operation, the ranking worked with no run list standing
// The stand-in's `utc`, which names no time: the runner's moves carry it as they carry a list's, so that a refused task is held back
// and a stopped one briefed again under the stand-in as under a list.
pub const STAND_IN: &str = "the policy's ranking";

// The run's key in the hold's file.
pub(super) const KEY: &str = "run";

// The reason a task filed under the run is held for, the run's reason after it.
pub const FILED: &str = "filed under make pool-run";

// The run list as recorded.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Run {
    // The tasks in the order given, the follow-ups that joined among or after them, as [`super::parse`] names them: `477 T344`, or
    // a lane repair's id, `r224`.
    pub tasks: Vec<String>,
    // Why, in the session's words.
    pub reason: String,
    // When it was set.
    pub utc: String,
    // Whether a listed task's follow-ups join the list (`FOLLOW=1`).
    pub follow: bool,
    // Each task's depth left for its follow-ups to join, by name.
    pub depth: BTreeMap<String, u64>,
    // The follow-ups that joined, in their order.
    pub joined: Vec<String>,
    // How many follow-ups of tasks with no kind may join; past it the next is held as any filing and the run goes on, never
    // stopped.
    pub cap: u64,
    // The pause setting the run lifted, put back when `make pool-run CLEAR=1` ends it: a run set over a pause and cleared would
    // else leave the pool handing out every open task. None where no pause stood.
    #[serde(default)]
    pub lifted: Option<super::Pause>,
    // Each task's kind of change, its tag's word (`structural`), by name; a task with no kind is not named.
    #[serde(default)]
    pub kind: BTreeMap<String, String>,
    // Each follow-up joined, by name: the kind it is counted under - its parent's, empty for a parent with no kind.
    #[serde(default)]
    pub counted: BTreeMap<String, String>,
    // The names prioritized (`make prioritize`), in the list's order: each put at the head with what it waits on, its follow-ups
    // joining beside it ([`joined`]), and a re-set keeping those it lists at its head (the gate's `make pool-run`).
    #[serde(default)]
    pub priority: Vec<String>,
    // The designated work, where this is `make designate`'s and no list: `tasks` is then empty, which says nothing of what is left.
    #[serde(default)]
    pub designated: Option<super::designated::Designated>,
}

impl Run {
    // Where `name` (`477 T344`, `r224`) stands in the list, from 0; none where it is not listed.
    #[must_use]
    pub fn place(&self, name: &str) -> Option<usize> {
        self.tasks.iter().position(|t| t == name)
    }

    // GUARD_EDIT_OK: feature 511 T23 - adding an operation, the ranking worked with no run list standing
    // Whether this is the stand-in for a list, never a list set.
    #[must_use]
    pub fn stands_in(&self) -> bool {
        self.utc == STAND_IN
    }

    // Whether the runner briefs the ranking's pick `name` under this run: a list's own tasks, or under the stand-in any.
    #[must_use]
    pub fn takes(&self, name: &str) -> bool {
        self.stands_in() || self.place(name).is_some()
    }

    // The kind `name`'s follow-ups are counted under and that kind's cap: its own kind's [`karo_os::change_kind::Kind::follow_cap`],
    // else none and the run's system-wide cap (a task with no kind, or a word no kind is).
    #[must_use]
    pub fn cap_of(&self, name: &str) -> (Option<&'static str>, u64) {
        self.kind
            .get(name)
            .and_then(|w| karo_os::change_kind::KINDS.iter().find(|k| k.word == w))
            .map_or((None, self.cap), |k| (Some(k.word), k.follow_cap))
    }
}

// A map of names to words as the hold's file `v` holds it under `k`.
fn words_by(v: &Value, k: &str) -> BTreeMap<String, String> {
    v[k].as_object()
        .map(|o| {
            o.iter()
                .filter_map(|(n, w)| Some((n.clone(), w.as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default()
}

// The run as the hold's file `v` holds it, none where it holds none or no task.
pub(super) fn of(v: &Value) -> Option<Run> {
    let r = &v[KEY];
    let words = |k: &str| -> Vec<String> {
        r[k].as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|t| t.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    let tasks = words("tasks");
    let text = |k: &str| r[k].as_str().unwrap_or_default().to_owned();
    (!tasks.is_empty()).then(|| Run {
        tasks,
        reason: text("reason"),
        utc: text("utc"),
        follow: r["follow"].as_bool().unwrap_or(false),
        depth: r["depth"]
            .as_object()
            .map(|o| {
                o.iter()
                    .filter_map(|(k, n)| Some((k.clone(), n.as_u64()?)))
                    .collect()
            })
            .unwrap_or_default(),
        joined: words("joined"),
        cap: r["cap"].as_u64().unwrap_or_default(),
        // the pause kept whole, a soft cap's record with it
        lifted: super::pause_of(&r["lifted"]),
        kind: words_by(r, "kind"),
        counted: words_by(r, "counted"),
        priority: words("priority"),
        designated: None,
    })
}

// The run as the hold's file stores it.
pub(super) fn value(r: &Run) -> Value {
    json!({"tasks": r.tasks, "reason": r.reason, "utc": r.utc, "follow": r.follow, "depth": r.depth, "joined": r.joined,
        "cap": r.cap, "kind": r.kind, "counted": r.counted, "priority": r.priority,
        "lifted": r.lifted.as_ref().map(super::pause_value)})
}

// The run standing under `common`, if any: the designated work first ([`super::designated`]), else the list. The designated work is
// ranked as with no list, so it is the stand-in with the standing priority: a builder started before it was set is briefed again
// under it, and one started under it after it ends.
#[must_use]
pub fn read(common: &Path) -> Option<Run> {
    let of = |d| Run {
        reason: "make designate".to_owned(),
        utc: STAND_IN.to_owned(),
        priority: standing_priority(common),
        designated: Some(d),
        ..Run::default()
    };
    super::designated::read(common)
        .map(of)
        .or_else(|| list(common))
}

// The run list alone as `make pool-run` recorded it, whether or not designated work stands over it.
#[must_use]
pub fn list(common: &Path) -> Option<Run> {
    of(&super::raw(common))
}

// The run list that is worked: none where designated work stands.
#[must_use]
pub fn worked(common: &Path) -> Option<Run> {
    read(common).filter(|r| r.designated.is_none())
}

// GUARD_EDIT_OK: feature 511 T23 - adding an operation, the ranking worked with no run list standing
// The run the runner starts builders from under `common`: the list, else its stand-in where the `run-dispatch` knob is `runner`;
// none where neither is.
#[must_use]
pub fn dispatching(common: &Path) -> Option<Run> {
    read(common).or_else(|| {
        crate::tiers::run_dispatches(common).then(|| Run {
            utc: STAND_IN.to_owned(),
            ..Run::default()
        })
    })
}

// `TASKS="477 T343:3, 477 T151:0 451 T3"` as names, each with the depth its own suffix gives (none where it gives none): the
// words [`super::parse`] reads, a task's word ending `:<n>`.
//
// # Errors
// [`super::parse`]'s, and a depth that is no whole number.
pub fn parse(words: &str) -> Result<Vec<(String, Option<u64>)>, String> {
    let (mut plain, mut depths) = (Vec::new(), Vec::new());
    for word in words
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
    {
        let (head, depth) = match word.rsplit_once(':') {
            Some((head, n))
                if head
                    .rsplit(':')
                    .next()
                    .is_some_and(|t| t.starts_with(['T', 'S', 'r'])) =>
            {
                let n = n.parse::<u64>().map_err(|_| {
                    format!("{word}: a task's depth is a whole number after it, as 477 T343:3")
                })?;
                (head, Some(n))
            }
            _ => (word, None),
        };
        // a word that names a task (its last part a task or a repair) takes one depth, a feature's none
        if head
            .rsplit(':')
            .next()
            .is_some_and(|t| t.starts_with(['T', 'S', 'r']))
        {
            depths.push(depth);
        }
        plain.push(head);
    }
    let names = super::parse(&plain.join(" "))?;
    Ok(names.into_iter().zip(depths).collect())
}

// The run list set to `names` for `reason` at `utc`, in place of any that stood, each name's depth its own or `depth`, `follow`
// and `cap` as given; the pause, the hold on filing and the tasks held kept, and of the run that stood, each follow-up joined that
// `names` lists again kept joined and counted where it was, so naming the run's own follow-ups does not reset their count. The
// caller lifts what the list overrides (the gate's `make pool-run`: the pause, the listed tasks' holds).
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn set(
    common: &Path,
    names: &[(String, Option<u64>)],
    (reason, utc): (&str, &str),
    (follow, depth, cap): (bool, u64, u64),
) -> Result<(), String> {
    let _lists = super::lock::taken(common)?;
    let was = list(common).unwrap_or_default();
    let listed = |n: &&String| names.iter().any(|(m, _)| m == *n);
    let r = Run {
        tasks: names.iter().map(|(n, _)| n.clone()).collect(),
        reason: reason.to_owned(),
        utc: utc.to_owned(),
        follow,
        depth: names
            .iter()
            .map(|(n, d)| (n.clone(), d.unwrap_or(depth)))
            .collect(),
        joined: was.joined.iter().filter(listed).cloned().collect(),
        cap,
        // a run set over a run keeps the pause the first one lifted, put back when the list is cleared
        lifted: was.lifted,
        // the kinds the caller records after ([`kinds`])
        kind: BTreeMap::new(),
        counted: was
            .counted
            .into_iter()
            .filter(|(n, _)| listed(&n))
            .collect(),
        // a re-set keeps the prioritized names it lists prioritized; a first set takes the priority set with no run standing
        priority: if list(common).is_some() {
            was.priority
        } else {
            standing_priority(common)
        }
        .iter()
        .filter(listed)
        .cloned()
        .collect(),
        designated: None,
    };
    super::write_run(common, Some(&r))
}

// The priority: `block` - a task with what it waits on ahead of it and its follow-ups behind, as the gate's `make prioritize` reads
// them, each with its depth - moved to the head of `r` in its order, the rest of the list kept in theirs; a name new to the list
// takes its depth and its kind from `kinds`, a listed one keeps its own; the block's names prioritized, ahead of any prioritized
// before.
pub fn first(r: &mut Run, block: &[(String, u64)], kinds: &BTreeMap<String, String>) {
    let ahead: Vec<String> = block.iter().map(|(n, _)| n.clone()).collect();
    for (n, d) in block {
        if r.place(n).is_none() {
            r.depth.insert(n.clone(), *d);
            if let Some(k) = kinds.get(n) {
                r.kind.insert(n.clone(), k.clone());
            }
        }
    }
    let rest: Vec<String> = r
        .tasks
        .iter()
        .filter(|t| !ahead.contains(t))
        .cloned()
        .collect();
    r.tasks = ahead.iter().cloned().chain(rest).collect();
    let was = std::mem::take(&mut r.priority);
    r.priority = r
        .tasks
        .iter()
        .filter(|t| ahead.contains(t) || was.contains(t))
        .cloned()
        .collect();
}

// The file a priority set with no run list standing is kept in, in the git common directory beside the hold's: the scheduling
// policy ranks its names first after an owed repair and blocking work (`builder_queue::policy::run::prioritized`).
pub const PRIORITY_FILE: &str = "pool-priority.json";

// The names prioritized with no run list standing (`make prioritize`), the first first; none where none is, or the file does not
// parse.
#[must_use]
pub fn standing_priority(common: &Path) -> Vec<String> {
    priority_file(common).0
}

// The priority file's names and the follow-ups that joined it ([`beside`]), each in order; none where it is absent or does not
// parse.
fn priority_file(common: &Path) -> (Vec<String>, Vec<String>) {
    let text = std::fs::read_to_string(common.join(PRIORITY_FILE)).unwrap_or_default();
    let v = serde_json::from_str::<Value>(&text).unwrap_or(Value::Null);
    let words = |k: &str| -> Vec<String> {
        v[k].as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|t| t.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    (words("tasks"), words("joined"))
}

// The priority with no run standing written as `names`, at `utc`, the follow-ups that joined it kept where `names` holds them;
// none given removes it.
//
// # Errors
// The file's path and the write's error, where it cannot be written or removed.
pub fn write_priority(common: &Path, names: &[String], utc: &str) -> Result<(), String> {
    let _lists = super::lock::taken(common)?;
    let joined: Vec<String> = priority_file(common)
        .1
        .into_iter()
        .filter(|j| names.contains(j))
        .collect();
    write_file(common, names, &joined, utc)
}

// Each name of the priority turned by `turn` at `utc` - to another where its task moved, or to none, which takes it off - on the standing
// list and on the run list's own; a name turned to one already listed is not listed twice. The run list itself takes a new name in the old
// one's place and loses none: what it names is `make pool-run`'s. Whether anything changed.
//
// # Errors
// The file's path and the write's error, where one cannot be written.
pub fn turned(
    common: &Path,
    turn: &dyn Fn(&str) -> Option<String>,
    utc: &str,
) -> Result<bool, String> {
    let _lists = super::lock::taken(common)?;
    let each = |names: &[String]| {
        let mut out: Vec<String> = Vec::new();
        for n in names.iter().filter_map(|n| turn(n)) {
            if !out.contains(&n) {
                out.push(n);
            }
        }
        out
    };
    super::designated::turned(common, turn)?;
    let (names, joined) = priority_file(common);
    let new = each(&names);
    let mut changed = new != names;
    if changed {
        write_file(common, &new, &each(&joined), utc)?;
    }
    let Some(mut r) = worked(common) else {
        return Ok(changed);
    };
    let new = each(&r.priority);
    if new != r.priority {
        for old in &r.priority {
            let Some(now) = turn(old).filter(|n| n != old) else {
                continue;
            };
            r.tasks.retain(|t| *t != now);
            for t in r.tasks.iter_mut().chain(&mut r.joined) {
                if t == old {
                    t.clone_from(&now);
                }
            }
            if let Some(d) = r.depth.remove(old) {
                r.depth.insert(now.clone(), d);
            }
            for words in [&mut r.kind, &mut r.counted] {
                if let Some(w) = words.remove(old) {
                    words.insert(now.clone(), w);
                }
            }
        }
        r.priority = new;
        super::write_run(common, Some(&r))?;
        changed = true;
    }
    Ok(changed)
}

// The priority file written whole, through a scratch file and a rename; removed where `names` is empty. The list before it goes to
// the pool's log first ([`was`]).
fn write_file(common: &Path, names: &[String], joined: &[String], utc: &str) -> Result<(), String> {
    let (was, were) = priority_file(common);
    was::kept(common, "standing", (&was, &were), names, utc)?;
    let p = common.join(PRIORITY_FILE);
    let done = if names.is_empty() {
        match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        let scratch = common.join(format!("{PRIORITY_FILE}.{}.tmp", std::process::id()));
        std::fs::write(
            &scratch,
            json!({"tasks": names, "joined": joined, "utc": utc}).to_string() + "\n",
        )
        .and_then(|()| std::fs::rename(&scratch, &p))
    };
    done.map_err(|e| format!("{}: {e}", p.display()))
}

// A follow-up of a prioritized task with no run standing: `name`, filed by the builder of `parents` (the tasks its tree holds),
// joins the priority set with no run beside the first parent it holds - after that parent's follow-ups already beside it - so it is
// prioritized in turn and its own follow-ups join beside it; the parent, none where no parent is prioritized (nothing written). The
// run list's own case is [`joined`].
//
// # Errors
// The file's path and the write's error, where it cannot be written.
pub fn beside(
    common: &Path,
    name: &str,
    parents: &[String],
    utc: &str,
) -> Result<Option<String>, String> {
    let _lists = super::lock::taken(common)?;
    let (mut names, mut joined) = priority_file(common);
    let Some((mut at, parent)) = names
        .iter()
        .enumerate()
        .find(|(_, n)| parents.contains(n))
        .map(|(i, n)| (i + 1, n.clone()))
    else {
        return Ok(None);
    };
    if names.iter().any(|n| n == name) {
        return Ok(Some(parent));
    }
    while names.get(at).is_some_and(|n| joined.contains(n)) {
        at += 1;
    }
    names.insert(at, name.to_owned());
    joined.push(name.to_owned());
    write_file(common, &names, &joined, utc)?;
    Ok(Some(parent))
}

// `block` put at the head of the standing priority at `utc`, ahead of the names on it now but those `ticked`: the list as it now stands. The
// list is read again here, so a name another put on it while the caller looked its block up is kept.
//
// # Errors
// The file's path and the write's error, where it cannot be written.
pub fn put_first(
    common: &Path,
    block: &[String],
    ticked: &BTreeSet<String>,
    utc: &str,
) -> Result<Vec<String>, String> {
    let _lists = super::lock::taken(common)?;
    let rest = standing_priority(common)
        .into_iter()
        .filter(|n| !block.contains(n) && !ticked.contains(n));
    let list: Vec<String> = block.iter().cloned().chain(rest).collect();
    write_priority(common, &list, utc).map(|()| list)
}

// Whether `name` is on the priority as the files hold it now, the run list's own where one is worked, else the standing one; asked after a
// write, since a tool built before the lists' lock ([`super::lock`]) may write over it.
//
// # Errors
// That it is not.
pub fn stands(common: &Path, name: &str) -> Result<(), String> {
    let list = worked(common).map_or_else(|| standing_priority(common), |r| r.priority);
    if list.iter().any(|n| n == name) {
        return Ok(());
    }
    Err(format!(
        "{name} is not on the priority's list read back after the write: another change took it off; run it again"
    ))
}

// [`first`] on the run standing under `common`, written back: the run as it now stands, none where no run stands (nothing written).
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn prioritize(
    common: &Path,
    block: &[(String, u64)],
    kinds: &BTreeMap<String, String>,
) -> Result<Option<Run>, String> {
    let _lists = super::lock::taken(common)?;
    let Some(mut r) = worked(common) else {
        return Ok(None);
    };
    first(&mut r, block, kinds);
    super::write_run(common, Some(&r))?;
    Ok(Some(r))
}

// `name` put at the end of the priority at `utc`: the run list's own where one stands, behind the last prioritized task on it, else the
// standing one. A name that is prioritized already is not moved. Its place, from 1.
//
// # Errors
// The file's path and the write's error, where it cannot be written.
pub fn last(common: &Path, name: &str, utc: &str) -> Result<usize, String> {
    let _lists = super::lock::taken(common)?;
    let run = worked(common);
    let mut names = run
        .as_ref()
        .map_or_else(|| standing_priority(common), |r| r.priority.clone());
    if let Some(at) = names.iter().position(|n| n == name) {
        return Ok(at + 1);
    }
    names.push(name.to_owned());
    let place = names.len();
    let Some(mut r) = run else {
        return write_priority(common, &names, utc).map(|()| place);
    };
    r.tasks.retain(|t| t != name);
    let at = r
        .tasks
        .iter()
        .rposition(|t| r.priority.contains(t))
        .map_or(0, |i| i + 1);
    r.tasks.insert(at, name.to_owned());
    r.priority = names;
    super::write_run(common, Some(&r)).map(|()| place)
}

// The pause `z` recorded as the one the standing run lifted, put back when `make pool-run CLEAR=1` ends it; nothing where no run
// stands.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn lifted(common: &Path, z: &super::Pause) -> Result<(), String> {
    let _lists = super::lock::taken(common)?;
    let Some(mut r) = worked(common) else {
        return Ok(());
    };
    r.lifted = Some(z.clone());
    super::write_run(common, Some(&r))
}

// Each listed task's kind of change recorded on the standing run, by name (the gate's `make pool-run` reads each task's line);
// nothing where no run stands.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn kinds(common: &Path, kinds: &BTreeMap<String, String>) -> Result<(), String> {
    let _lists = super::lock::taken(common)?;
    let Some(mut r) = worked(common) else {
        return Ok(());
    };
    r.kind.clone_from(kinds);
    super::write_run(common, Some(&r))
}

// The run ended, the pause, the hold on filing and the tasks held kept: the run that stood, none where none did.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub fn clear(common: &Path) -> Result<Option<Run>, String> {
    let _lists = super::lock::taken(common)?;
    let Some(r) = list(common) else {
        return Ok(None);
    };
    super::write_run(common, None)?;
    Ok(Some(r))
}

// What became of a task filed under a run with `FOLLOW=1` ([`joined`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Follow {
    // It joined the list, a follow-up of the parent named, its own depth left.
    Joined {
        parent: String,
        depth: u64,
        // Beside its prioritized parent, not at the list's end.
        beside: bool,
    },
    // It would have joined, but the cap is reached: held as any filing is, the run going on; its line.
    Capped(String),
    // It is no follow-up the run takes: held as any filing is.
    Held,
}

// A task `name` of the kind `kind` (its tag's word, none for no tag) filed under the run `r` by the builder of `parents` (the
// tasks its tree holds, `477 T343`): joined to the list where `FOLLOW=1` stands and a parent on the list has depth left - beside a
// prioritized parent, after its follow-ups already there, else at the end - and held where the cap of the parent's kind is reached,
// the follow-ups counted under that kind, or under no kind against the run's cap; `r` written back by the caller.
pub(super) fn joined(r: &mut Run, name: &str, parents: &[String], kind: Option<&str>) -> Follow {
    if !r.follow {
        return Follow::Held;
    }
    let Some((parent, left)) = parents
        .iter()
        .filter(|p| r.place(p).is_some())
        .filter_map(|p| Some((p.clone(), *r.depth.get(p)?)))
        .find(|(_, d)| *d > 0)
    else {
        return Follow::Held;
    };
    let (under, cap) = r.cap_of(&parent);
    let under = under.unwrap_or_default();
    let counted = r
        .joined
        .iter()
        .filter(|j| r.counted.get(*j).map_or("", String::as_str) == under)
        .count();
    if counted as u64 >= cap {
        let whose = if under.is_empty() {
            format!("the run's cap of {cap} follow-ups joined under no kind (make tiers: run-follow-cap)")
        } else {
            format!("{under}'s cap of {cap} follow-ups joined under it")
        };
        return Follow::Capped(format!(
            "{name}, a follow-up of {parent}, is past {whose} - held as it is filed, the run goes on with its list"
        ));
    }
    let beside = r.priority.contains(&parent);
    if beside {
        let mut at = r.place(&parent).map_or(r.tasks.len(), |p| p + 1);
        while r
            .tasks
            .get(at)
            .is_some_and(|t| r.joined.contains(t) && r.priority.contains(t))
        {
            at += 1;
        }
        r.tasks.insert(at, name.to_owned());
        r.priority.push(name.to_owned());
        let order = r.tasks.clone();
        r.priority
            .sort_by_key(|t| order.iter().position(|o| o == t));
    } else {
        r.tasks.push(name.to_owned());
    }
    r.joined.push(name.to_owned());
    r.counted.insert(name.to_owned(), under.to_owned());
    if let Some(k) = kind.filter(|k| !k.is_empty()) {
        r.kind.insert(name.to_owned(), k.to_owned());
    }
    r.depth.insert(name.to_owned(), left - 1);
    Follow::Joined {
        parent,
        depth: left - 1,
        beside,
    }
}

// The session's own filing, worked at once: a task `name` of the kind `kind` and the domain `domain` (its tag's words), filed by
// the session - from no held pool tree, no parents named - joins the end of the run `r` where it is a tooling filing or a bug (the
// kind `local`, a local fix, whose words take `bugfix`), as a listed task: its kind and that kind's follow depth recorded, never
// counted as a follow-up; `make prioritize` puts it first. Its tag's written form, none where it does not join (held as any filing
// is).
pub(super) fn session(
    r: &mut Run,
    name: &str,
    (kind, domain): (Option<&str>, Option<&str>),
) -> Option<String> {
    let k = kind.and_then(|w| karo_os::change_kind::KINDS.iter().find(|k| k.word == w))?;
    let domain = domain?;
    if k.word != "local" && domain != "tooling" {
        return None;
    }
    if r.place(name).is_none() {
        r.tasks.push(name.to_owned());
        r.depth.insert(name.to_owned(), k.follow_depth);
        r.kind.insert(name.to_owned(), k.word.to_owned());
    }
    Some(format!("{}/{domain}", k.word))
}

#[cfg(test)]
mod tests;
