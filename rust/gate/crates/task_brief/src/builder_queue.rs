// `l7r-gate queue`, `queue-add` and `builder-next`: the builders' queue listed, written and asked for its next task, so that no session
// has to remember by itself to keep tasks in flight. The format, each state, the overlap rule and the next entry are
// `l7r_queue::builder_queue`'s, which the Stop guard reads too (`rust/guard/builders/src/guards/pool_idle_hooks.rs`); this module is
// the three commands over it and `make builder-done`'s first line.
//
// - `make queue [F=<feature>]` lists `specs/open/features/<feature>/queue.txt` (every queue of this repository where no feature is named), each entry
//   with its state computed: landed, built, in flight, waiting on what, READY. A malformed line is an error naming the line, and
//   nothing is listed.
// - `make queue-add T= KIND= [JOBS= MEASURES= LOAD=1 CRATE= FILES= WAITS= NOTE=]` appends one entry, read back through the one parser
//   before it is written. It is refused for a task with no box in the feature's `tasks.md` ([`boxes`]), and outside the clone, since
//   the queue every command reads is the clone's file, whatever tree asks. On an entry already open it can also amend that line in
//   place (`open.rs`).
// - `make builder-next [F=<feature>]` prints the scheduling policy's pick, `F=` its preferred feature, ranked over every queue, lane
//   repair and unlisted task of the clone and split as the pool-idle Stop guard splits it. The pick is a READY entry, a repair, or an
//   open task no queue line names, with its exact `make builder-brief` command; an unlisted pick is followed by the other unlisted work
//   ranked above every entry. It says too what its queue passed over, each held tree whose task the queue does not list, and the pool's
//   count against the recorded one; with no work to hand out, why. `make queue` says the same pick after its listing. No command here
//   keeps a rule of its own, so none names a brief that `make builder-brief` would turn away as a departure from the policy.
// - [`dispatch`] is that pick as `make builder-done`'s step 1.
// - A fix entry `make builder-brief` would refuse, because one of its tasks' lines names a new mechanism
//   (`l7r_lane_facts::builder_brief::mechanism`), is flagged by each of the four and never skipped (`l7r_queue::builder_queue::flag`).
// - With no feature named, a `queue.txt` that does not parse is passed over, a line on stderr each, as the Stop guard's walk passes it:
//   another feature may hold a file of that name in another form.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_lane::pool_hold;
use l7r_lane_facts::builder_brief::targets;
use l7r_queue::builder_queue::{self as queue, flag, flagged, policy, Board, State};
use l7r_queue::handout;
use l7r_text::builder_pool;

use crate::builder_tree::{self, feature_key, refused, Pool};
use crate::overlap::under;
use crate::reply;

pub use in_flight::in_flight;

const ADD_USAGE: &str = "usage: make queue-add T=<task(s)> KIND=fix|measurement|build-half [F=<feature>] [JOBS=<1-3>] [MEASURES=<things measured>] [LOAD=1] [CRATE=\"<crate dirs>\"] [FILES=\"<paths or prefixes>\"] [WAITS=\"<T<n> <feature>:T<n> GM:<f>#<row> lane:<batch|repair> alone session>\"] [NOTE=\"<a note>\"] [PROCEDURE=<name>: the task line's own, which is copied with none given]; WAITS= on an entry already open (its tasks and kind) adds to its waits, and FILES=\"+<path> -<path>\" adds and drops paths of its files\n";
const HEADER: &str = "# The builders' queue of this feature: one entry a line; its place ranks nothing (make prioritize puts a task first). make queue lists it with each entry's state\n# computed (landed, built, in flight, waiting, READY); make builder-next names the next; make queue-add appends, and on an\n# entry already open WAITS=T<n> adds to its waits (a wait on the GM, the lane or the session is a hold, make pool-hold's, and no line's), and FILES=\"+<path> -<path>\" adds and drops its files. A line STAYS until its task is landed; a closing half needs no line. The format and the\n# rules: rust/guard/shared/queue/src/builder_queue.rs.\n# <task[,task]> <kind> [jobs=<1-3>] [measures=<n>] [load=1] crates=<dir,dir|-> files=<path,prefix|-> [procedure=<name>] [waits=<T<n>,<feature>:T<n>,alone>] [note=<the rest of the line>]\n";
const RULE: &str = "  (two entries overlap where a crate or path of one is the other's, or lies under it by whole path components)\n";

// The feature directories a command reads: the one `feature` names, else every one of the clone that holds a queue.
fn dirs(p: &Pool, feature: &str) -> Result<Vec<PathBuf>, String> {
    let key = feature_key(feature);
    let start = "make queue-add T=<task(s)> KIND=<kind> F=<feature> starts one";
    if key.is_empty() {
        let all = queue::queues(&p.clone);
        if all.is_empty() {
            return Err(format!(
                "no feature holds a {} in {} - {start}",
                l7r_text::names::QUEUE_FILE,
                p.clone.display()
            ));
        }
        return Ok(all);
    }
    dir_of(p, &key).map(|d| vec![d])
}

// Feature `key`'s directory as the queue's commands find it: the clone's, in either layout; else, at `hand-in-base` `staged`, the one
// `staging` holds, named under the clone though the clone lacks it (`make queue-add` makes it, its `queue.txt` the clone's). Read from
// the clone alone, a feature filed onto `staging` would be refused as having no directory until main held it.
fn dir_of(p: &Pool, key: &str) -> Result<PathBuf, String> {
    let here = l7r_gate_task_base::feature_at(&p.clone, key);
    if here.is_ok()
        || l7r_lane_facts::knobs::hand_in_base(&p.common) != Ok(builder_pool::Base::Staged)
    {
        return here.map_err(|why| format!("{why} ({})", p.clone.display()));
    }
    let at = l7r_records::features::lookup::At::Rev(&p.clone, crate::builder_brief::STAGING);
    match l7r_records::features::lookup::feature(at, key) {
        Ok(f) => Ok(p.clone.join(f.path)),
        Err(staged) => Err(format!(
            "{}; {staged} ({})",
            here.err().unwrap_or_default(),
            p.clone.display()
        )),
    }
}

// The boards of the queues `feature` names, each with its file's path under the clone, and a line for each file passed over. A queue
// named by `feature` that cannot be read or parsed is the error; with no feature named, such a file is passed over, and only where none
// parses is the first one's error the answer.
//
// A board the ranking `r` read is taken from it and not read again, which would start more git processes.
fn boards(
    p: &Pool,
    feature: &str,
    r: &policy::Ranking,
) -> Result<(Vec<(Board, String)>, String), String> {
    let trees = builder_pool::read(&p.common);
    let (mut out, mut passed, mut first) = (Vec::new(), String::new(), None);
    let named = !feature_key(feature).is_empty();
    for dir in dirs(p, feature)? {
        let key = feature_key(&dir.file_name().unwrap_or_default().to_string_lossy());
        let ranked = r.boards.iter().find(|b| b.key == key).cloned();
        match ranked.map_or_else(|| queue::board(&p.clone, &p.common, &dir, &trees), Ok) {
            Ok(b) => out.push((b, under(p, &dir))),
            Err(why) if named => return Err(why),
            Err(why) => {
                let _ = writeln!(passed, "passed over {}: it does not parse as a builders' queue ({} line(s) refused; make queue F={} names each)", under(p, &dir), why.lines().count(), feature_key(&dir.file_name().unwrap_or_default().to_string_lossy()));
                first.get_or_insert(why);
            }
        }
    }
    match first.filter(|_| out.is_empty()) {
        Some(why) => Err(why),
        None => Ok((out, passed)),
    }
}

// The make targets of the clone's Makefile, which the mechanism test reads a `make <target>` against.
fn known(p: &Pool) -> BTreeSet<String> {
    targets(&std::fs::read_to_string(p.clone.join("Makefile")).unwrap_or_default())
}

fn word(s: &State) -> String {
    match s {
        State::Landed => "landed".to_owned(),
        State::Built(owed) => format!("built ({owed})"),
        State::InFlight(tree) => format!("in flight ({})", tree.display()),
        State::Waiting(on) => format!("waiting on {on}"),
        State::Ready => "READY".to_owned(),
    }
}

// How long each line has stood, so that a wait nobody lifts is seen: each line's last change by `git blame` of the clone's file at
// `at`, a committed line its committer time, an uncommitted one none; empty where git cannot blame the file.
fn ages(p: &Pool, at: &str) -> Vec<Option<u64>> {
    let mut ask = crate::git_command();
    ask.arg("-C")
        .arg(&p.clone)
        .args(["blame", "--line-porcelain", "--", at]);
    let out = l7r_gate_core::spawn::output(&mut ask).map(|o| o.stdout);
    let (mut ages, mut time, mut ours) = (Vec::new(), None, false);
    for l in String::from_utf8_lossy(&out.unwrap_or_default()).lines() {
        if l.starts_with('\t') {
            ages.push(time.filter(|_| !ours));
        } else if let Some(t) = l.strip_prefix("committer-time ") {
            time = t.parse().ok();
        } else if l.len() > 40
            && l.as_bytes()[40] == b' '
            && l[..40].bytes().all(|c| c.is_ascii_hexdigit())
        {
            ours = l.starts_with("0000000000000000000000000000000000000000");
        }
    }
    ages
}

// ` (held <h>h<m>m)` for a waiting entry whose line names `waits=`, its line committed `since` (unix seconds); nothing otherwise.
fn held(e: &queue::Entry, s: &State, since: Option<u64>, now: u64) -> String {
    let waits = !e.waits.is_empty() || e.gm || !e.lane.is_empty() || e.alone || e.session;
    match (s, since) {
        (State::Waiting(_), Some(t)) if waits => {
            let m = now.saturating_sub(t) / 60;
            format!(
                " (held {}h{:02}m, by its line's last change)",
                m / 60,
                m % 60
            )
        }
        _ => String::new(),
    }
}
// PROCESS: `POOL_TREES_KEPT_BUSY.queue_file`
fn listing(
    b: &Board,
    at: &str,
    known: &BTreeSet<String>,
    (ages, holds): (&[Option<u64>], &[pool_hold::Held]),
) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // an entry free to hand out but for a hold beside the pool is said held, with why
    let hold = |e: &queue::Entry| {
        let name = |t: &String| format!("{} {t}", b.key);
        e.tasks
            .iter()
            .find_map(|t| pool_hold::holding(holds, &name(t)))
    };
    let said = |(e, s): (&queue::Entry, &State)| match (s, hold(e)) {
        (State::Ready, Some(h)) => format!("{} since {}", h.said("held", ""), h.utc),
        _ => word(s),
    };
    let words: Vec<String> = b.entries.iter().zip(&b.states).map(said).collect();
    let count = |opens: &str| words.iter().filter(|w| w.starts_with(opens)).count();
    let mut out = format!(
        "queue: {at} - {} entries: {} landed, {} built, {} in flight, {} waiting, {} READY{}\n",
        words.len(),
        count("landed"),
        count("built"),
        count("in flight"),
        count("waiting"),
        count("READY"),
        Some(count("held"))
            .filter(|n| *n > 0)
            .map_or_else(String::new, |n| format!(", {n} held"))
    );
    for (i, (e, w)) in b.entries.iter().zip(&words).enumerate() {
        let since = ages.get(e.line.wrapping_sub(1)).copied().flatten();
        let _ = writeln!(
            out,
            "  line {:>3}  {:<14} {:<13} {w}{}",
            e.line,
            e.name(),
            e.kind,
            held(e, &b.states[i], since, now)
        );
        out += &flagged(b, i, known, "              ");
    }
    out
}

// What was passed over and what was not checked, a line each, `pad` before each.
fn asides(b: &Board, pad: &str) -> String {
    let mut out = String::new();
    for (i, why) in &b.next.skipped {
        let e = &b.entries[*i];
        let _ = writeln!(
            out,
            "{pad}passed over: {} (line {}) - {why}",
            e.name(),
            e.line
        );
    }
    if !b.next.skipped.is_empty() {
        let _ = write!(out, "{pad}{}", RULE.trim_start());
    }
    for holder in &b.next.unchecked {
        let _ = writeln!(out, "{pad}not checked: {holder} holds a tree and the queue lists no entry in flight for it - its files are unknown");
    }
    out
}

// The policy's handout as the commands say it, every handout path reading the one policy and none keeping a rule of its own: of
// [`policy::ranked`]'s ranking, split as the pool-idle Stop guard splits it, the work to hand out (`pick`: a queue entry, a repair, or
// an unlisted task by its brief); where the pick is unlisted, the other unlisted work ranked above every entry, under one heading, each
// by its brief (`more`, said after the pick, empty where none); and the repairs passed over and a malformed record's errors (`rest`),
// `pad` before each line.
struct Said {
    more: String,
    pick: Option<Pick>,
    rest: String,
    // Every take refused for the clone's own commits (`l7r_lane::clone_refused`), said in place of any pick.
    refused: Option<String>,
    // The run list's tasks passed over above the pick, by place, each with why.
    over: Vec<(usize, policy::Passed)>,
}

// The work to hand out: its command, what it is (a queue entry by its line, the lane's repair said as a fresh builder's, or an unlisted
// task by its box), why the policy ranks it first, and its flag and what its queue passed over (`pad` before each line).
struct Pick {
    command: String,
    what: String,
    why: String,
    // What is known of its overlap with the tasks in flight, its punctuation first: `, overlapping no task in flight` for listed work,
    // the unchecked files for an unlisted task.
    clause: &'static str,
    tail: String,
}

const LISTED: &str = ", overlapping no task in flight";
const UNCHECKED: &str =
    "; no line names its files, so they are unchecked against the tasks in flight";

impl Pick {
    // As `make builder-done`'s step 1 says it: the command, then what and why on its line.
    fn line(&self) -> String {
        format!(
            "{}   ({}: the scheduling policy's pick - {})\n{}",
            self.command, self.what, self.why, self.tail
        )
    }

    // As `make builder-next` and `make queue` say it: what and why under `verb`, the command alone on the next line.
    fn block(&self, verb: &str) -> String {
        format!(
            "{verb}: {}, the scheduling policy's pick ({}){}:\n  {}\n{}",
            self.what, self.why, self.clause, self.command, self.tail
        )
    }
}

// A repair's pick, said as a fresh builder's with what the lane ejected and what to read.
fn repair_pick(w: &policy::Ranked, id: &str, ready: &[queue::repairs::Repair]) -> Pick {
    let told = ready.iter().find(|o| o.id == id).map_or_else(String::new, |o| {
        format!(
            ", the lane ejected {} from batch {} ({}); {} - a FRESH builder, never one kept past its report",
            o.changes.iter().map(|c| c.get(..10).unwrap_or(c)).collect::<Vec<_>>().join(" "),
            o.batch,
            o.why,
            o.read()
        )
    });
    Pick {
        command: w.work.command.clone(),
        what: format!("{} (repair {id}){told}", w.work.name()),
        why: w.why.clone(),
        clause: LISTED,
        tail: String::new(),
    }
}

// A queue entry's pick, with its flag and what its queue passed over.
fn entry_pick(p: &Pool, r: &policy::Ranking, w: &policy::Ranked, line: usize, pad: &str) -> Pick {
    let at = queue::queues(&p.clone)
        .into_iter()
        .find(|d| feature_key(&d.file_name().unwrap_or_default().to_string_lossy()) == w.work.key)
        .map_or_else(String::new, |d| under(p, &d));
    // an entry's work comes from its board, so both are found; a miss says nothing more
    let board = r.boards.iter().find(|b| b.key == w.work.key);
    let said = |b: &Board| {
        let at = b.entries.iter().position(|e| e.line == line);
        at.map(|i| flagged(b, i, &known(p), pad))
            .unwrap_or_default()
            + &asides(b, pad)
    };
    let tail = board.map(said).unwrap_or_default();
    Pick {
        command: w.work.command.clone(),
        what: format!("{}, line {line} of {at}", w.work.name()),
        why: w.why.clone(),
        clause: LISTED,
        tail,
    }
}

// An unlisted task's pick: offered by its `make builder-brief` as an entry is, with where its box stands and what its feature's queue
// passed over; no line names its files, so its overlap is unchecked.
fn unlisted_pick(p: &Pool, r: &policy::Ranking, w: &policy::Ranked, pad: &str) -> Pick {
    let at = dir_of(p, &w.work.key).ok().map_or_else(String::new, |d| {
        // the task's own file, or the list its line stands in; a standalone task has no list
        let task = w.work.tasks.first().map_or("", String::as_str);
        let own = l7r_records::features::task_view::file_of(&d, task).map(|(at, _)| at);
        let tasks = own.unwrap_or_else(|| {
            let alone = l7r_records::features::lookup::is_home_dir(&d);
            d.join(if alone {
                format!("{task}.md")
            } else {
                "tasks.md".to_owned()
            })
        });
        let under = tasks
            .strip_prefix(&p.clone)
            .unwrap_or(&tasks)
            .display()
            .to_string();
        format!(", open in {under}")
    });
    let tail = r
        .boards
        .iter()
        .find(|b| b.key == w.work.key)
        .map(|b| asides(b, pad));
    Pick {
        command: w.work.command.clone(),
        what: format!("{}{at} with no queue line", w.work.name()),
        why: w.why.clone(),
        clause: UNCHECKED,
        tail: tail.unwrap_or_default(),
    }
}

// The ranking walked as the pool-idle Stop walks it (`l7r_queue::builder_queue::served`): each pick is asked of the handout's own
// refusal (`l7r_queue::handout::refusal`) over the pool of `p` and `builders`, and the first it serves is the pick; where it refuses
// every one, the ranking's first. Named unasked, the ranking's first could be one the handout refuses while a lower pick it would serve
// goes unnamed.
fn walked<'a>(
    p: &Pool,
    work: &[&'a policy::Ranked],
    builders: usize,
) -> Option<queue::Served<'a, handout::Refusal>> {
    let trees = builder_pool::read(&p.common);
    let held: Vec<builder_pool::Tree> = trees.iter().filter(|t| !t.free()).cloned().collect();
    let read = queue::memo::reading(&p.common);
    let pool = handout::Pool {
        common: &p.common,
        counted: builder_tree::count::held(&p.common, Path::new("/proc"), &trees).len(),
        held: &held,
        builders,
        read: Some(&read),
        lights: &queue::light::Lights::new(&p.clone, &p.common),
    };
    let mut owed = None;
    queue::served(work, &mut |pick| {
        handout::refusal_in(&pool, pick, &mut owed)
    })
}

fn said(p: &Pool, r: &policy::Ranking, pad: &str, builders: usize) -> Said {
    let _memo = queue::memo::Scope::begin(); // the walk asks each pick the same of `staging` and `develop`
    let (all, taken) = crate::builder_brief::offered::of(p, r); // the runner's picks and the built ones passed over
    let walk = walked(p, &all, builders);
    // while every take is refused for the clone's own commits no pick is named, the refusal and its route said instead
    if let Some(queue::Served {
        refused: Some(handout::Refusal::Clone(why)),
        ..
    }) = &walk
    {
        return Said {
            more: String::new(),
            pick: None,
            rest: String::new(),
            refused: Some(why.take()),
            over: policy::run::passed_over(r, None),
        };
    }
    let (rest, pick, passed) = walk.map_or((Vec::new(), None, Vec::new()), |s| {
        (s.above, Some(s.pick), s.passed)
    });
    let mut more = String::new();
    if !rest.is_empty() {
        let _ = writeln!(more, "{pad}also ranked above every queue entry, no queue line naming them (docs/settings/builder-policy.txt) - each briefed the same way, or quieted by its line where it waits (make queue-add F= T= KIND= WAITS=):");
    }
    for u in &rest {
        let _ = writeln!(
            more,
            "{pad}{}   ({}: {})",
            u.work.command,
            u.work.name(),
            u.why
        );
    }
    // the ranking's own offer, never a second read of the lane's log and repairs
    let offered = &r.offered;
    let over = policy::run::passed_over(r, pick.map(|w| &w.work));
    // the pick is owned, a small unlisted one bundled with its small related neighbors
    let pick = pick.as_ref().map(|w| match &w.work.source {
        policy::Source::Repair(id) => repair_pick(w, id, &offered.ready),
        policy::Source::Entry(line) => entry_pick(p, r, w, *line, pad),
        policy::Source::Unlisted(_) => unlisted_pick(p, r, w, pad),
    });
    // a pick below work the handout refuses is briefed with its SCHED_OK (the brief's departure test ranks the refused work first), and
    // each piece passed is said with its refusal
    let names: Vec<&str> = passed.iter().map(|(n, _)| n.as_str()).collect();
    let pick = pick.map(|mut k| {
        k.command = handout::sched_ok(&k.command, &names);
        k
    });
    let mut rest = String::new();
    for (name, why) in &passed {
        let _ = writeln!(rest, "{pad}passed over, ranked above the pick - make builder-tree refuses it now: {name} ({})", why.passed());
    }
    for (o, why) in &offered.passed {
        let _ = writeln!(rest, "{pad}repair passed over: {} - {why}", o.name());
    }
    for l in r.read.why.lines().chain(taken.iter().map(String::as_str)) {
        let _ = writeln!(rest, "{pad}{l}");
    }
    // a READY entry whose own brief the sizing refuses is never the pick; it is named here so that its line is mended or split
    if !r.oversized.is_empty() {
        let _ = writeln!(
            rest,
            "{pad}set aside, its own brief refused by the sizing rule - mend its queue line (make queue-add) or split the task:"
        );
    }
    for u in &r.oversized {
        let _ = writeln!(rest, "{pad}  {}   ({}: {})", u.command, u.name, u.why);
    }
    // PROCESS: TASK_TICK_BRANCH.done_on_develop
    // a hand-in already on origin/main or develop owes its tick, never a builder; one on staging alone is listed below
    let (promotion, tick): (Vec<_>, Vec<_>) = r.owed.iter().partition(|o| o.promotion());
    if !tick.is_empty() {
        let _ = writeln!(
            rest,
            "{pad}owed its tick, passed over - its hand-in already on develop or origin/main, its box open:"
        );
    }
    for o in &tick {
        let _ = writeln!(
            rest,
            "{pad}  make tick F={} T={} NOTE=\"<what was verified>\"   ({}: {})",
            o.key,
            o.task,
            o.name(),
            o.why()
        );
    }
    // and the work handed in onto staging alone with its box still open: it is owed its promotion, and its tick once develop holds it
    if !promotion.is_empty() {
        let _ = writeln!(
            rest,
            "{pad}handed in, owed its promotion, passed over - its hand-in on staging alone, its box ticked when it reaches develop:"
        );
    }
    for o in &promotion {
        let _ = writeln!(rest, "{pad}  {}: {}", o.name(), o.why());
    }
    Said {
        more,
        pick,
        rest,
        refused: None,
        over,
    }
}

// The run list's tasks passed over above the pick of the pool `p`, as `make pool-run` lists them.
pub(crate) fn passed_over(p: &Pool) -> Vec<(usize, policy::Passed)> {
    let r = policy::ranked(&p.clone, "");
    said(p, &r, "", queue::builders(Some(&p.clone))).over
}

// PROCESS: `POOL_TREES_KEPT_BUSY.next_named`
// The next dispatch, as `make builder-done` prints it after `  1. `: the scheduling policy's handout over every queue, repair and
// unlisted task of the clone ([`said`]), the done task's own feature preferred, with what it passed over; or why there is none. A
// malformed queue or a missing directory of the feature is said above the pick, never a refusal, since the tree is committed. A feature
// with no queue.txt is no error: the pick is named alone, or with none a plain line.
pub(crate) fn dispatch(p: &Pool, feature: &str) -> String {
    let _memo = queue::memo::Scope::begin(); // as [`run`]'s
    let key = feature_key(feature);
    let r = policy::ranked(&p.clone, &key);
    let s = said(p, &r, "     ", queue::builders(Some(&p.clone)));
    // with no queue.txt the policy ranks the feature's open work unlisted, so step 1 is the pick as make builder-next names it, never
    // the missing file's OS error
    let own = match r.boards.iter().find(|b| b.key == key) {
        Some(b) => Own::Queue(&b.next.none),
        None if dir_of(p, &key).is_ok_and(|d| !d.join("queue.txt").exists()) => Own::Unqueued,
        None => Own::Unread(boards(p, feature, &r).err().unwrap_or_default()),
    };
    step(s, (feature, &key), &own)
}

// The done task's own feature's queue as the next dispatch reads it: read, with why it has no entry to hand out; none written; or
// why it could not be read.
enum Own<'a> {
    Queue(&'a str),
    Unqueued,
    Unread(String),
}

// [`dispatch`]'s words, from what the policy offers (`s`) and the queue of `feature` (its key `key`) as read; every line after the
// first under step 1's `  1. `, as `asides` pads its own.
fn step(s: Said, (feature, key): (&str, &str), own: &Own) -> String {
    if let Some(why) = s.refused {
        return format!("no next dispatch: {why}\n");
    }
    let picked = s.pick.map(|pick| pick.line() + &s.more);
    let said = match (own, &picked) {
        (Own::Queue(none), None) => {
            format!("no next dispatch: {none} (make queue F={key})\n")
        }
        (Own::Unqueued, None) => format!(
            "no next dispatch: the scheduling policy ranks no work free to hand out, and feature {key} has no queue.txt (make builder-next F={key} names what each feature waits on)\n"
        ),
        (Own::Unread(why), _) => format!(
            "no next dispatch named: {} - make queue-add T=<task(s)> KIND=<kind> F={feature} starts the queue\n",
            why.lines().next().unwrap_or_default()
        ),
        (Own::Queue(_) | Own::Unqueued, Some(_)) => String::new(),
    };
    let pad = if said.is_empty() { "" } else { "     " };
    let picked = picked.map_or_else(String::new, |line| format!("{pad}{line}"));
    said + &picked + &s.rest
}

// The boxes `make queue-add` reads for feature directory `dir`: its open tasks' text and its archived tasks', each the clone's own and,
// at `hand-in-base` `staged`, `staging`'s after it, where the ranking reads them and the coordinator files. The coordinator's tree
// syncs from main alone, so from the clone's files a task filed by a hand-in could not be queued until its batch reached main, though
// `make builder-next` offers it.
fn boxes(p: &Pool, dir: &Path) -> (String, String) {
    // the whole open tasks, a rolled-over part's too, here and on `staging`
    let mut open = l7r_records::features::tasks::open_text(dir).unwrap_or_default();
    let mut done = l7r_records::features::tasks::done_text(dir).unwrap_or_default();
    if l7r_lane_facts::knobs::hand_in_base(&p.common) == Ok(builder_pool::Base::Staged) {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        let spec =
            l7r_gate_task_base::feature_path_at(&p.clone, crate::builder_brief::STAGING, &name)
                .unwrap_or_else(|| l7r_records::features::lookup::place_of(dir).1);
        let show = |rel: &str| {
            let at = format!("{}:{spec}/{rel}", crate::builder_brief::STAGING);
            let shown = crate::git_out(&p.clone, &["show", &at]).ok()?;
            Some(String::from_utf8_lossy(&shown.stdout).into_owned())
        };
        let staged = l7r_records::features::task_view::open_tasks_at(
            &show,
            &p.clone,
            crate::builder_brief::STAGING,
            &spec,
        );
        open = l7r_records::features::tasks::joined(&open, &staged);
        done = l7r_records::features::tasks::joined(
            &done,
            &l7r_records::features::tasks::done_text_at(
                &p.clone,
                crate::builder_brief::STAGING,
                &name,
            ),
        );
    }
    (open, done)
}

// `make queue-add`: one entry appended to the feature's queue.
fn add(p: &Pool, args: &[String], note: &str) -> Reply {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let items =
        |i: usize| -> Vec<&str> { arg(i).split([' ', ',']).filter(|w| !w.is_empty()).collect() };
    let no = |why: String| refused(format!("queue-add: refused - {why}\n{ADD_USAGE}"));
    let key = feature_key(arg(1));
    if key.is_empty() {
        return no(
            "F=<feature> (or SPECIFY_FEATURE) names the feature whose queue it is".to_owned(),
        );
    }
    let dir = match dir_of(p, &key) {
        Ok(dir) => dir,
        Err(why) => return no(why),
    };
    let mut line = format!("{} {}", items(0).join(","), arg(2));
    for (name, i) in [("jobs", 3), ("measures", 4), ("load", 8)] {
        if !arg(i).is_empty() {
            let _ = write!(line, " {name}={}", arg(i));
        }
    }
    let or_none = |i: usize| {
        Some(items(i).join(","))
            .filter(|l| !l.is_empty())
            .unwrap_or("-".to_owned())
    };
    let _ = write!(line, " crates={} files={}", or_none(5), or_none(6));
    if !items(7).is_empty() {
        let _ = write!(line, " waits={}", items(7).join(","));
    }
    let note: Vec<&str> = note.split_whitespace().collect();
    if !note.is_empty() {
        let _ = write!(line, " note={}", note.join(" "));
    }
    let entry = match queue::parse(&line).map(|all| all.into_iter().next()) {
        Err(why) => return no(why),
        Ok(None) => return no("T=<task(s)> and KIND=<kind> name the entry".to_owned()),
        Ok(Some(e)) => e,
    };
    let at = under(p, &dir);
    let (tasks, done) = boxes(p, &dir);
    if let Some(t) = entry.tasks.iter().find(|t| !waits::boxed(&tasks, t)) {
        return no(format!(
            "{t} has no box in {}: file it first (make task-add)",
            at.replace(l7r_text::names::QUEUE_FILE, "tasks.md")
        ));
    }
    if let Some(why) = waits::refused(p, &key, (&tasks, &done), &at, &entry) {
        return no(why);
    }
    if entry.kind == "closing-half" {
        return no(format!("a closing half needs no line: once the build half of {} is handed in the ranking offers it (make builder-next)", entry.name()));
    }
    let mut entry = entry;
    let procedure = match procedure::copied(&tasks, &entry.tasks, arg(9)) {
        Ok(name) => name,
        Err(why) => return no(why),
    };
    // who it waits on is status, kept with the pool's holds; the line keeps what the task is
    let words = held::taken(p, &key, &mut entry);
    let held = match held::set(p, &key, &entry, &words) {
        Ok(said) => said,
        Err(why) => return no(why),
    };
    if !words.is_empty() && held::says_nothing(p, &dir, &at, &entry) {
        return reply(held, String::new(), 0);
    }
    entry.procedure = procedure;
    let path = dir.join(l7r_text::names::QUEUE_FILE);
    // WAITS= or signed FILES= on an open entry
    match open::amended(p, &dir, &at, &entry) {
        Some(Ok((text, said))) => return written(&dir, &at, &text, held + &said),
        Some(Err(why)) => return no(why),
        None => {}
    }
    let refusal = open::already_open(p, &dir, &at, &entry).or_else(|| open::unopened(&at, &entry));
    if let Some(why) = refusal {
        return no(why);
    }
    let mut text = std::fs::read_to_string(&path).unwrap_or_else(|_| HEADER.to_owned());
    if !text.ends_with('\n') {
        text.push('\n');
    }
    let _ = writeln!(text, "{}", entry.text());
    entry.line = text.lines().count();
    entry.ordinal = queue::parse(&text).map_or(1, |all| {
        all.iter()
            .filter(|o| o.tasks.contains(&entry.tasks[0]))
            .count()
    });
    let line_of = |t: &String| {
        let named = format!("- [ ] {t} ");
        tasks
            .lines()
            .find(|l| format!("{} ", l.trim_start()).starts_with(&named))
            .map(str::to_owned)
    };
    let mut flag = flag(&entry, &key, &line_of, &known(p), "  ");
    // a FLAG alone reads as a refusal, and the command run again would write the line twice, so the line is said to be written first
    if !flag.is_empty() {
        flag.insert_str(0, &format!("  written - the FLAG below is a notice, not a refusal: mend line {} in queue.txt as it says, never by a second make queue-add\n", entry.line));
    }
    let said = format!(
        "{held}queue-add: {at} line {}: {}\n{flag}",
        entry.line,
        entry.text()
    );
    written(&dir, &at, &text, said)
}

// The queue's `text` written to `dir`'s file, `said` on success. A directory staging alone holds is made in the clone for its queue; an
// existing one is left as it is.
fn written(dir: &Path, at: &str, text: &str, said: String) -> Reply {
    match std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(dir.join(l7r_text::names::QUEUE_FILE), text))
    {
        Ok(()) => reply(said, String::new(), 0),
        Err(e) => reply(String::new(), format!("queue-add: {at}: {e}\n"), 1),
    }
}

// Why no pick, each class of work in one clause: the queues' READY entries (each queue's own line says why above), the lane's ready
// repairs, and the open tasks no queue line names, those the ranking passed over counted here and listed by reason after it.
fn no_pick(passed: &[policy::Passed]) -> String {
    let unlisted = if passed.is_empty() {
        "no open task of an open FAITHFUL feature stands outside a queue line, a held tree, a hand-in or its tick".to_owned()
    } else {
        format!("{} open task(s) passed over, by reason:", passed.len())
    };
    format!("no queue has a READY entry free (each queue's line above), no lane repair is ready, and {unlisted}")
}

// What `make builder-next` says first of all: each task whose builder stopped in the tree it still holds, with its brief again, by the
// git common directory `common` and the processes of `proc`; nothing while the pool is paused.
fn stopped_first(common: &Path, proc: &Path) -> String {
    if l7r_lane::pool_hold::paused(common).is_some() {
        return String::new();
    }
    let now = std::time::SystemTime::now();
    let all = l7r_queue::handout::idle::stopped::stopped(common, proc, now);
    all.iter().map(|s| s.said("builder-next")).collect()
}

// `l7r-gate queue|queue-add|builder-next <args>` from `cwd`, the entry's note read from `NOTE`.
#[must_use]
pub fn cli(verb: &str, args: &[String], cwd: &Path) -> Reply {
    let note = std::env::var("NOTE").unwrap_or_default();
    run(verb, args, cwd, &note, queue::builders(Some(cwd)))
}

pub fn run(verb: &str, args: &[String], cwd: &Path, note: &str, builders: usize) -> Reply {
    let p = match builder_tree::pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("{verb}: {no}\n")),
    };
    if verb == "queue-add" {
        // the queue is the clone's: every reader reads it there, and a pool tree's builder writes only its own tree
        if p.top != p.clone {
            return refused(format!("queue-add: refused - run it in the clone, {}: the queue every command reads is the clone's, and this tree is not it\n", p.clone.display()));
        }
        return add(&p, args, note);
    }
    // the ranking, the walk and the count of the builders in flight read the logs once between them: nothing below writes one
    let _memo = queue::memo::Scope::begin();
    let feature = args.first().map_or("", String::as_str);
    // the scheduling policy's handout over the whole clone: F= names the queue listed and the feature preferred, never a rule of its
    // own, so a repair, or another feature's ranked work, needs no queue of the named feature
    let r = policy::ranked(&p.clone, &feature_key(feature));
    let s = said(&p, &r, "  ", builders);
    // the pick, then (an unlisted pick's) the other unlisted work ranked above every entry
    let handout = match (&s.refused, &s.pick) {
        // no pick while every take is refused for the clone's own commits
        (Some(why), _) => format!("{verb}: no pick - {why}\n"),
        (None, pick) => pick
            .as_ref()
            .map_or_else(String::new, |pick| pick.block(verb) + &s.more),
    };
    let named = s.pick.is_some() || s.refused.is_some();
    // a task whose builder stopped in its held tree is briefed again before any new pick, whatever the queues read; the priority's
    // tasks left out are said with F= naming a feature that holds no queue too
    let (mut out, left) = if verb == "builder-next" {
        (
            stopped_first(&p.common, Path::new("/proc")),
            crate::pool_hold::run::first_lines(verb, &policy::run::priority_over(&r)),
        )
    } else {
        (String::new(), String::new())
    };
    let (all, passed) = match boards(&p, feature, &r) {
        Ok(all) => all,
        Err(why) if named || !out.is_empty() => {
            let said = out + &handout + &s.rest + &left;
            return reply(said, format!("{verb}: {why}\n"), 0);
        }
        Err(why) => return refused(format!("{verb}: {why}\n")),
    };
    let known = known(&p);
    if verb == "queue" {
        let mut holds = pool_hold::read(&p.common);
        holds.retain(|h| queue::hold_on::stands(&p.clone, &p.common, h));
        for (b, at) in &all {
            out += &listing(b, at, &known, (&ages(&p, at), &holds));
        }
        out += &handout;
    } else if named {
        out += &handout;
    } else {
        // no pick: nothing the ranking holds is the session's to brief, so each queue says why
        for (b, at) in &all {
            let _ = writeln!(
                out,
                "builder-next: no entry of {at} to hand out - {}",
                b.next.none
            );
            out += &asides(b, "  ");
        }
        // and each other class's reason, since the queues' lines alone say nothing of the open tasks no queue names; with each open box
        // of a feature its spec's Status closes, which no walk reaches
        let mut passed = r.passed.clone();
        passed.extend(policy::closed::passed(&p.clone, &r));
        let _ = writeln!(out, "builder-next: no pick - {}", no_pick(&passed));
        out += &policy::passed::summary(&passed, "  ");
    }
    out += &s.rest;
    if verb == "builder-next" {
        out += &crate::pool_hold::ended::lines(&p.common);
        out += &crate::pool_hold::run::next_line(&r); // the run list's left or done line
        out += &crate::pool_hold::run::over_lines(verb, &s.over);
        out += &left;
        let trees = builder_pool::read(&p.common);
        let (flying, line) = in_flight(&p.common, &trees, builders);
        out += &line;
        // PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
        // each SCHED_OK set-aside kept over an hour is said, whatever the pick, so that no task sits aside unnamed
        let sched = l7r_queue::sched_pass::read(&p.common);
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        // only a pass the ranking still sets its pick aside by (its pick's state unchanged, as `held_over` and the repairs' offer read
        // it): one whose pick has changed stays in sched-pass.json until its lapse, and would be said set aside beside the offered pick
        let stands = |s: &l7r_queue::sched_pass::Pass| {
            let said = s.said();
            r.passed.iter().any(|q| q.why == said)
                || r.offered.passed.iter().any(|(_, why)| *why == said)
        };
        for s in l7r_queue::sched_pass::stale(&sched, at)
            .into_iter()
            .filter(|s| stands(s))
        {
            let hours = s.age(at).unwrap_or_default() / 3600;
            let _ = writeln!(out, "builder-next: set aside by a SCHED_OK over an hour, {} since {} ({hours} h) - {}; make pool-hold CLEAR=1 TASKS=\"{}\" ends it, or it lapses at its bound", s.name, s.utc, s.line, s.name);
        }
        // at the count the handout refuses a tree to tasks holding none; it is said here, so that a session sees it before it briefs
        let held = flying;
        if held >= builders {
            let _ = writeln!(out, "builder-next: at the count - {held} builders' tree(s) held, the count {builders}: the next handout to tasks holding no tree is refused until a builder hands in (make builder-done), a repair or fix-up the lane owes excepted (470 T66)");
        }
        // a stepped count holding the pool under the recorded one is said, with its reading and age
        let recorded = queue::recorded(Some(cwd), queue::BUILDERS);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        if let Some(held) = (builders < recorded)
            .then(|| l7r_lane::builder_auto::holding(&p.common, Path::new("/proc"), recorded, now))
            .flatten()
        {
            let _ = write!(out, "builder-next: {held}");
        }
    }
    reply(
        out,
        passed.replace("passed over ", &format!("{verb}: passed over ")),
        0,
    )
}

mod held;
mod in_flight;
mod open;
mod procedure;
#[cfg(test)]
mod tests;
mod waits;
pub(crate) mod waits_on;
