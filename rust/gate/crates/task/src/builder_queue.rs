// `l7r-gate queue`, `queue-add` and `builder-next` (feature 451 T313, with T395 and the first half of T297; the GM, 2026-11-26:
// "what you are doing sounds like something that we want our tooling to actually enforce. Because otherwise you just have to
// remember to keep our tasks in flight"): THE BUILDERS' QUEUE LISTED, WRITTEN AND ASKED FOR ITS NEXT TASK. The format, each
// state, the overlap rule and the next entry are `l7r_queue::builder_queue`'s, which the Stop guard reads too
// (`rust/guard/session/src/guards/pool_idle_hooks.rs`); this module is the three commands over it and `make builder-done`'s first line.
//
// - `make queue [F=<feature>]` lists `specs/<feature>/queue.txt` (every queue of this repository where no feature is named), each
//   entry with its state computed: landed, built, in flight, waiting on what, READY. A malformed line is an error naming the
//   line, and nothing is listed.
// - `make queue-add T= KIND= [JOBS= MEASURES= LOAD=1 CRATE= FILES= WAITS= NOTE=]` appends one entry, read back through the one
//   parser before it is written, refused for a task with no box in the feature's `tasks.md` (the clone's, or at `staged`
//   `staging`'s as the ranking reads it, 477 T163) and outside the clone (the queue
//   every command reads is the clone's file, whatever tree asks). With `WAITS=` on an entry already open - its own tasks and
//   kind - it adds those waits to that line in place (`open.rs`, 477 T604), and with `FILES="+<path> -<path>"` adds and drops
//   paths of its `files=` (490 T60), since the coordinator guard refuses a plain edit.
// - `make builder-next [F=<feature>]` prints THE SCHEDULING POLICY'S PICK (461 T82, FR-011: `l7r_queue::builder_queue::policy`'s
//   `ranked` over every queue, lane repair and unlisted task of the clone, `F=` its preferred feature, split by `policy::handout`
//   as the pool-idle Stop guard splits it): the READY entry, repair or - since 461 T178, FR-012's builder tier queuing nothing -
//   open task no queue line names to hand out, with its exact `make builder-brief` command (an unlisted pick followed by the other
//   unlisted work ranked above every entry, each by its brief), what its queue passed over, each held tree
//   whose task the queue does not list, and the pool's count against `L7R_BUILDERS`; with no work to hand out, why. `make queue`
//   says the same pick after its listing. No command here keeps a rule of its own (the old `offer` and `LANE_REPAIR_FIRST` order
//   are gone), so none names a brief `make builder-brief`'s departure refusal turns away.
// - [`dispatch`] is that pick as `make builder-done`'s step 1, where a placeholder stood while the queue was prose (451 T394).
// - A fix entry `make builder-brief` would refuse - one of its tasks' lines names a new mechanism by the brief's own test,
//   `l7r_lane::builder_brief::mechanism` - is FLAGGED by each of the four (`l7r_queue::builder_queue::flag`, 451 T412, which the
//   pool-idle Stop block says too, 451 T481), never skipped: see there.
// - With no feature named, a `queue.txt` that does not parse is PASSED OVER, a line on stderr each (451 T418): another feature may
//   hold a file of that name in another form (the page sessions' queues of features 269 and 280), as the Stop guard's walk passes it.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_gate_core::Reply;
use l7r_lane::builder_brief::targets;
use l7r_queue::builder_queue::{self as queue, flag, flagged, policy, Board, State};
use l7r_queue::handout;

use crate::builder_brief::{feature_dir, task_line};
use crate::builder_tree::{self, feature_key, refused, Pool};
use crate::reply;

const ADD_USAGE: &str = "usage: make queue-add T=<task(s)> KIND=fix|measurement|build-half|closing-half [F=<feature>] [JOBS=<1-3>] [MEASURES=<things measured>] [LOAD=1] [CRATE=\"<crate dirs>\"] [FILES=\"<paths or prefixes>\"] [WAITS=\"<T<n> GM:<f>#<row> lane:<batch|repair> alone session>\"] [NOTE=\"<a note>\"] [PROCEDURE=<name>: the task line's own, which is copied with none given]; WAITS= on an entry already open (its tasks and kind) adds to its waits, and FILES=\"+<path> -<path>\" adds and drops paths of its files\n";
const HEADER: &str = "# The builders' queue of this feature: one entry a line, in the order to hand out. make queue lists it with each entry's state\n# computed (landed, built, in flight, waiting, READY); make builder-next names the next; make queue-add appends, and with WAITS=\n# on an entry already open adds to its waits, with FILES=\"+<path> -<path>\" adds and drops its files. A line STAYS until its task is landed; a task that needs another builder gets another line. The format and the\n# rules: rust/guard/shared/queue/src/builder_queue.rs.\n# <task[,task]> <kind> [jobs=<1-3>] [measures=<n>] [load=1] crates=<dir,dir|-> files=<path,prefix|-> [procedure=<name>] [waits=<T<n>,<feature>:T<n>,GM[:<f>#<row>],lane:<batch|repair>,alone,session>] [note=<the rest of the line>]\n";
const RULE: &str = "  (two entries overlap where a crate or path of one is the other's, or lies under it by whole path components)\n";

// `dir` as a reader names it: its path under the clone.
fn under(p: &Pool, dir: &Path) -> String {
    let file = dir.join(l7r_base::names::QUEUE_FILE);
    file.strip_prefix(&p.clone)
        .unwrap_or(&file)
        .display()
        .to_string()
}

// The feature directories a command reads: the one `feature` names, else every one of the clone that holds a queue.
fn dirs(p: &Pool, feature: &str) -> Result<Vec<PathBuf>, String> {
    let key = feature_key(feature);
    let start = "make queue-add T=<task(s)> KIND=<kind> F=<feature> starts one";
    if key.is_empty() {
        let all = queue::queues(&p.clone);
        if all.is_empty() {
            return Err(format!(
                "no specs/*/queue.txt in {} - {start}",
                p.clone.display()
            ));
        }
        return Ok(all);
    }
    let dir = dir_of(p, &key);
    dir.map(|d| vec![d])
        .ok_or_else(|| format!("no specs/{key}-* directory in {}", p.clone.display()))
}

// Feature `key`'s directory as the queue's commands find it: the clone's `specs/<key>-*`, else, at `hand-in-base` `staged`, the
// one `staging` holds, named under the clone though the clone lacks it (`make queue-add` makes it, its `queue.txt` the clone's).
// WHY (477 T164): T163 read the boxes from `staging` but the directory from the clone alone, so a feature filed onto `staging`
// was refused "no specs/<key>-* directory" by `make queue-add` and `make queue F=` until main held it.
fn dir_of(p: &Pool, key: &str) -> Option<PathBuf> {
    feature_dir(&p.clone, key).or_else(|| {
        if l7r_lane::tiers::hand_in_base(&p.common) != Ok(builder_pool::Base::Staged) {
            return None;
        }
        let listed = crate::git_out(
            &p.clone,
            &[
                "ls-tree",
                "-d",
                "--name-only",
                crate::builder_brief::STAGING,
                "specs/",
            ],
        )
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
        let prefix = format!("specs/{key}-");
        // ls-tree lists in name order, as feature_dir's sorted read picks the first
        let found = listed
            .lines()
            .find(|l| *l == format!("specs/{key}") || l.starts_with(&prefix));
        found.map(|d| p.clone.join(d))
    })
}

// The boards of the queues `feature` names, each with its file's path under the clone, and a line for each file passed over. A
// queue named by `feature` that cannot be read or parsed is the error; with no feature named, such a file is passed over (451
// T418: features 269 and 280 hold a page session's `queue.txt`), and only where none parses is the first one's error the answer.
//
// A board the ranking `r` read is taken from it, not read again (472 T31: 4 git starts a `make builder-next F=`).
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

// `make builder-next`'s count of the builders in flight among `trees` under `common` and its line: the lane's runners' own
// builders said apart, outside the count (468 T219), and the trees held idle (477 T698: a recorded wait, no live builder) too,
// each named.
pub(crate) fn in_flight(
    common: &Path,
    trees: &[builder_pool::Tree],
    builders: usize,
) -> (usize, String) {
    let free = trees.iter().filter(|t| t.free() && !t.light()).count();
    let outside = l7r_queue::builder_queue::repairs::runner_held(common, trees).len();
    let mut beside = if outside == 0 {
        String::new()
    } else {
        format!(" (+{outside} the lane's runners started, outside the count)")
    };
    let proc = Path::new("/proc");
    let idle = l7r_queue::handout::idle::held_idle_in(common, proc, trees);
    if !idle.is_empty() {
        let said = l7r_queue::handout::idle::said(&idle);
        let _ = write!(
            beside,
            " (+{} held idle, outside the count: {said})",
            idle.len()
        );
    }
    let light = l7r_queue::builder_queue::light::held(common, proc, trees).len();
    if light > 0 {
        let _ = write!(beside, " (+{light} light, by their own count)");
    }
    let flying = builder_tree::count::held(common, proc, trees).len();
    (flying, format!("builder-next: {flying} of {builders} builders in flight (L7R_BUILDERS){beside}, {free} pool tree(s) free\n"))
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

// HOW LONG EACH LINE HAS STOOD (468 T90: 468 T87's `waits=GM` held ~4 h unseen): each line's last change by `git blame` of the
// clone's file at `at`, a committed line its committer time, an uncommitted one none; empty where git cannot blame the file.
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
fn listing(b: &Board, at: &str, known: &BTreeSet<String>, ages: &[Option<u64>]) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let words: Vec<String> = b.states.iter().map(word).collect();
    let count = |opens: &str| words.iter().filter(|w| w.starts_with(opens)).count();
    let mut out = format!(
        "queue: {at} - {} entries: {} landed, {} built, {} in flight, {} waiting, {} READY\n",
        words.len(),
        count("landed"),
        count("built"),
        count("in flight"),
        count("waiting"),
        count("READY")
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

// THE POLICY'S HANDOUT AS THE COMMANDS SAY IT (461 T82, FR-011: every handout path reads the one policy, none keeping a rule of its
// own): of [`policy::ranked`]'s ranking, split by [`policy::handout`] as the pool-idle Stop guard splits it, the work to hand out
// (`pick`: a queue entry, a repair, or since 461 T178 an unlisted task by its brief); where the pick is unlisted, the other unlisted
// work ranked above every entry, under one heading, each by its brief (`more`, said after the pick, empty where none); and the
// repairs passed over and a malformed record's errors (`rest`), `pad` before each line.
struct Said {
    more: String,
    pick: Option<Pick>,
    rest: String,
    // 477 T134: every take refused for the clone's own commits (`l7r_lane::clone_refused`), said in place of any pick.
    refused: Option<String>,
    // 494 T67: the run list's tasks passed over above the pick, by place, each with why.
    over: Vec<(usize, policy::Passed)>,
}

// The work to hand out: its command, what it is (a queue entry by its line, the lane's repair said as a FRESH builder's, or an
// unlisted task by its box),
// why the policy ranks it first, and its flag and what its queue passed over (`pad` before each line).
struct Pick {
    command: String,
    what: String,
    why: String,
    // What is known of its overlap with the tasks in flight, its punctuation first: `, overlapping no task in flight` for listed
    // work, the unchecked files for an unlisted task (461 T178).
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

// A repair's pick, said as a FRESH builder's with what the lane ejected and what to read.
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

// An unlisted task's pick (461 T178): offered by its `make builder-brief` as an entry is, with where its box stands and what its
// feature's queue passed over; no line names its files, so its overlap is unchecked.
fn unlisted_pick(p: &Pool, r: &policy::Ranking, w: &policy::Ranked, pad: &str) -> Pick {
    let at = dir_of(p, &w.work.key).map_or_else(String::new, |d| {
        let tasks = d.join("tasks.md");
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

// 470 T164: the ranking WALKED as the pool-idle Stop walks it (470 T160, `l7r_queue::builder_queue::served`) - each pick asked of
// the handout's own refusal (`l7r_queue::handout::refusal`: the count) over the pool of `p` and `builders`, the first it serves the pick; where it refuses every one, the ranking's
// first. WHY: `make builder-next` named the ranking's first unasked, so where the handout refused it a lower pick it would serve
// went unnamed.
fn walked<'a>(
    p: &Pool,
    work: &[&'a policy::Ranked],
    builders: usize,
) -> Option<queue::Served<'a, handout::Refusal>> {
    let trees = builder_pool::read(&p.common);
    let held: Vec<builder_pool::Tree> = trees.iter().filter(|t| !t.free()).cloned().collect();
    let pool = handout::Pool {
        common: &p.common,
        counted: builder_tree::count::held(&p.common, Path::new("/proc"), &trees).len(),
        held: &held,
        builders,
        // 477 T249: no reading of the lane here, the repairs owed read afresh as before
        read: None,
        lights: &queue::light::Lights::new(&p.clone, &p.common),
    };
    let mut owed = None;
    queue::served(work, &mut |pick| {
        handout::refusal_in(&pool, pick, &mut owed)
    })
}

fn said(p: &Pool, r: &policy::Ranking, pad: &str, builders: usize) -> Said {
    let (all, taken) = crate::builder_brief::offered::of(p, r); // 477 T419, T602: the runner's picks and the built passed over
    let walk = walked(p, &all, builders);
    // 477 T134: while every take is refused for the clone's own commits no pick is named, the refusal and its route said instead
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
    // 472 T31: the ranking's own offer, never a second read of the lane's log and repairs
    let offered = &r.offered;
    let over = policy::run::passed_over(r, pick.map(|w| &w.work));
    // 461 T225: the pick is owned, a small unlisted one bundled with its small related neighbors
    let pick = pick.as_ref().map(|w| match &w.work.source {
        policy::Source::Repair(id) => repair_pick(w, id, &offered.ready),
        policy::Source::Entry(line) => entry_pick(p, r, w, *line, pad),
        policy::Source::Unlisted(_) => unlisted_pick(p, r, w, pad),
    });
    // 470 T164: a pick below work the handout refuses is briefed with its SCHED_OK (the brief's departure test ranks the refused
    // work first), and each piece passed is said with its refusal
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
    // 461 T200: a READY entry whose own brief the sizing refuses is never the pick; named here so its line is mended or split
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
    // 464 T37: a hand-in already on origin/main or develop owes its tick, never a builder; one on staging alone is listed below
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
    // 464 T80: and the work handed in onto staging alone, its box ticked when the correctness tier promotes it to develop (477 T203)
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

// 494 T67: the run list's tasks passed over above the pick of the pool `p`, as `make pool-run` lists them.
pub(crate) fn passed_over(p: &Pool) -> Vec<(usize, policy::Passed)> {
    let r = policy::ranked(&p.clone, "");
    said(p, &r, "", queue::builders(Some(&p.clone))).over
}
// PROCESS: `POOL_TREES_KEPT_BUSY.next_named`
// THE NEXT DISPATCH, as `make builder-done` prints it after `  1. `: the scheduling policy's handout over EVERY queue, repair and
// unlisted task of the clone ([`said`], the done task's own feature preferred at the policy's step 3), with what it passed over; or
// why there is none: no entry to hand out, the feature's queue malformed or its directory missing (never a refusal: the tree is
// committed). A feature with no queue.txt is no error (470 T17): the pick is named alone, or with none a plain line.
pub(crate) fn dispatch(p: &Pool, feature: &str) -> String {
    let key = feature_key(feature);
    let r = policy::ranked(&p.clone, &key);
    let s = said(p, &r, "     ", queue::builders(Some(&p.clone)));
    if let Some(why) = s.refused {
        return format!("no next dispatch: {why}\n");
    }
    let mut out = String::new();
    // every line after the first under step 1's `  1. `, as `asides` pads its own
    let lead = |out: &str| -> &'static str {
        if out.is_empty() {
            ""
        } else {
            "     "
        }
    };
    let own = r.boards.iter().find(|b| b.key == key);
    // 470 T17: a feature with no queue.txt is no error - the policy ranks its open work unlisted (470 T16), so step 1 is the
    // ranking's pick as make builder-next names it, and with none a plain line; never the missing file's OS error
    let unqueued = own.is_none() && dir_of(p, &key).is_some_and(|d| !d.join("queue.txt").exists());
    if unqueued && s.pick.is_none() {
        let _ = writeln!(
            out,
            "no next dispatch: the scheduling policy ranks no work free to hand out, and feature {key} has no queue.txt (make builder-next F={key} names what each feature waits on)"
        );
    }
    if own.is_none() && !unqueued {
        let why = boards(p, feature, &r).err().unwrap_or_default();
        let pad = lead(&out);
        let _ = writeln!(
            out,
            "{}no next dispatch named: {} - make queue-add T=<task(s)> KIND=<kind> F={feature} starts the queue",
            pad,
            why.lines().next().unwrap_or_default()
        );
    }
    match (s.pick, own) {
        (Some(pick), _) => {
            let pad = lead(&out);
            out + pad + &pick.line() + &s.more + &s.rest
        }
        (None, Some(b)) => format!(
            "{out}{}no next dispatch: {} (make queue F={})\n{}",
            lead(&out),
            b.next.none,
            b.key,
            s.rest
        ),
        (None, None) => out + &s.rest,
    }
}

// THE OVERLAP AT A HANDOUT (451 T408, the first half of T297's line: "at dispatch, name the overlap"): a tree handed to `tasks` of
// `feature` - by `make builder-tree`, or `make builder-brief T=<a task picked by hand>` through it - says on stderr each task in
// flight, in any queue of the clone, whose entry the task's own open entry overlaps ([`queue::overlap`], the one rule `make
// builder-next` passes an entry over by). A notice, never a refusal: the second of the two to land meets the first's edits at its
// carry. Nothing where the task's paths overlap no held tree's.
//
// WHOSE PATHS (470 T30): `policy::held`'s (470 T27), the ranking's own - the task's open queue entry's, else the paths its box line
// names ([`policy::held::named_in`], its Rust names read as their crates, r132); a held builder tree's, its entry in flight's,
// else its tasks' box lines'. Until T30 only queue entries were read, so a task no queue line names - every task of features 467
// to 474 - briefed by hand beside a held tree on its crate said nothing. `staged` reads the lines as the brief does, at `staging`
// under `hand-in-base` `staged`.
pub(crate) fn overlapping(p: &Pool, tasks: &[String], feature: &str, staged: bool) -> String {
    let trees = builder_pool::read(&p.common);
    let all: Vec<(Board, String)> = queue::queues(&p.clone)
        .iter()
        .filter_map(|dir| {
            let b = queue::board(&p.clone, &p.common, dir, &trees).ok()?;
            Some((b, under(p, dir)))
        })
        .collect();
    let crates = policy::held::Crates::read(&p.clone);
    let lined = |key: &str, ids: &[String]| -> queue::Entry {
        let all = crate::builder_brief::spec_of(&p.clone, key, false, staged)
            .map(|(_, all)| all)
            .unwrap_or_default();
        let mut files: Vec<String> = Vec::new();
        for line in ids.iter().filter_map(|t| task_line(&all, t)) {
            let open = line.trim_start().starts_with("- [ ]");
            for path in policy::held::named_in(&line, &crates)
                .into_iter()
                .filter(|_| open)
            {
                if !files.contains(&path) {
                    files.push(path);
                }
            }
        }
        queue::Entry {
            files,
            ..queue::Entry::default()
        }
    };
    let open = |(e, s): &(&queue::Entry, &State)| {
        e.tasks.iter().any(|t| tasks.contains(t)) && !matches!(s, State::Landed | State::Built(_))
    };
    let own = all
        .iter()
        .find(|(b, _)| b.key == feature)
        .and_then(|(b, at)| {
            let (e, _) = b.entries.iter().zip(&b.states).find(open)?;
            Some((
                e.clone(),
                format!("queue entry (line {} of {at})", e.line),
                e.name(),
            ))
        });
    let (mine, said, who) = own.unwrap_or_else(|| {
        (
            lined(feature, tasks),
            "task line".to_owned(),
            tasks.join(","),
        )
    });
    let mut out = String::new();
    for t in trees.iter().filter(|t| !t.free() && !t.reserved()) {
        if t.feature == feature && t.tasks.iter().any(|x| tasks.contains(x)) {
            continue;
        }
        let flying = all
            .iter()
            .find(|(b, _)| b.key == t.feature)
            .and_then(|(b, _)| {
                let ours = |(e, s): &(&queue::Entry, &State)| {
                    e.tasks.iter().any(|x| t.tasks.contains(x)) && matches!(s, State::InFlight(_))
                };
                b.entries
                    .iter()
                    .zip(&b.states)
                    .find(ours)
                    .map(|(e, _)| e.clone())
            });
        // ...else its brief's crates where its lines name nothing, as the ranking reads it (470 T35)
        let (theirs, name) = if let Some(e) = flying {
            (e.clone(), e.name())
        } else {
            let mut e = lined(&t.feature, &t.tasks);
            if e.files.is_empty() {
                e.files = builder_pool::crates_of(&p.common, &t.tree);
            }
            (e, t.tasks.join(","))
        };
        let Some(path) = queue::overlap(&mine, &theirs) else {
            continue;
        };
        let _ = writeln!(out, "builder-tree: NOTICE - {feature} {}'s {said} overlaps {} {name} in flight at {path} ({}): the second of the two to land meets the first's edits; make builder-next names an entry that overlaps nothing in flight", who, t.feature, t.tree.display());
    }
    out
}

// Why `make queue-add` refuses entry `e`'s waits, if it does: a waited-on task with no box, a GM wait no open question names, or a
// lane wait the lane's log names no batch for.
fn unmet_waits(
    p: &Pool,
    done: &str,
    key: &str,
    at: &str,
    entry: &queue::Entry,
    boxed: &dyn Fn(&String) -> bool,
) -> Option<String> {
    // a waited-on task is the line's own feature's (470 T37): 472 T23's `waits=T27` named a T27 472 never filed, read as 470's
    let archived = |t: &String| {
        done.lines()
            .any(|l| format!("{} ", l.trim_start()).starts_with(&format!("- [x] {t} ")))
    };
    if let Some(t) = entry.waits.iter().find(|t| !boxed(t) && !archived(t)) {
        return Some(format!(
            "waits={t}: {t} has no box in {} or tasks-done.md - a waits= task is its own feature's: file it first (make task-add F={key}), or name the task meant",
            at.replace(l7r_base::names::QUEUE_FILE, "tasks.md")
        ));
    }
    // 468 T90: a GM wait holds only while an open GM question names it - refused here, flagged and not held where a plain edit wrote it
    if entry.gm && queue::gm::asked(&p.clone, key, entry).is_none() {
        return Some(format!("waits=GM: no open GM question names {} (make gm-review lists them) - ask it first (make gm-question F={key} Q=\"<the question, naming the task>\" SOURCE=\"<what raised it>\") and write WAITS=\"GM:<feature>#<the row it prints>\"; a lane condition is no GM wait: WAITS=\"lane:lane-<n>\" or WAITS=\"lane:r<n>\", ended when that batch lands; a task wait WAITS=\"T<n>\"", entry.name()));
    }
    // 468 T94: a lane wait holds only while the lane's log forms its batch - refused here, flagged and not held where a plain edit wrote it
    // 477 T280: `resolve` takes the batches formed once (477 T265), not the log's lines
    let batches = l7r_lane::lane_log::batches(&l7r_lane::lane_log::lines_of(
        &l7r_lane::lane_log::write::path(&p.common),
    ));
    let repairs = l7r_lane::lane_log::write::repairs(&p.common);
    let id = entry
        .lane
        .iter()
        .find(|id| queue::lane::resolve(id, &batches, &repairs).is_none())?;
    Some(format!("waits=lane:{id}: the lane's log names no such batch or repair (make lane lists them) - name a batch (lane-<n>) or a repair (r<n>) whose batch must land first"))
}

// The boxes `make queue-add` reads for feature directory `dir`: its open tasks' text and its archived tasks', each the clone's own
// and, at `hand-in-base` `staged`, `staging`'s after it - where the ranking reads them (464 T154) and the coordinator files.
// WHY (477 T163): the clone's files alone were read, so 484 T10-T13, filed by 484 T01's hand-in and offered by `make builder-next`,
// could not be queued from the coordinator's tree, which syncs from main alone, until the batch reached main.
fn boxes(p: &Pool, dir: &Path) -> (String, String) {
    // the whole open tasks, a rolled-over part's too (477 T330), here and on `staging`
    let mut open = l7r_records::features::tasks::open_text(dir).unwrap_or_default();
    let mut done = l7r_records::features::tasks::done_text(dir).unwrap_or_default();
    if l7r_lane::tiers::hand_in_base(&p.common) == Ok(builder_pool::Base::Staged) {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        let spec = format!("specs/{name}");
        let show = |rel: &str| {
            let at = format!("{}:{spec}/{rel}", crate::builder_brief::STAGING);
            let shown = crate::git_out(&p.clone, &["show", &at]).ok()?;
            Some(String::from_utf8_lossy(&shown.stdout).into_owned())
        };
        let staged = l7r_records::features::archive::tasks_parts::full_with(&show);
        open = l7r_records::features::tasks::joined(&open, &staged);
        done = l7r_records::features::tasks::joined(
            &done,
            &l7r_records::features::tasks::done_text_at(
                &p.clone,
                crate::builder_brief::STAGING,
                &spec,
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
    let Some(dir) = dir_of(p, &key) else {
        return no(format!(
            "no specs/{key}-* directory in {}",
            p.clone.display()
        ));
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
    let boxed = |t: &String| {
        let named = format!("] {t} ");
        tasks
            .lines()
            .any(|l| l.trim_start().starts_with("- [") && format!("{l} ").contains(&named))
    };
    if let Some(t) = entry.tasks.iter().find(|t| !boxed(t)) {
        return no(format!(
            "{t} has no box in {}: file it first (make task-add)",
            at.replace(l7r_base::names::QUEUE_FILE, "tasks.md")
        ));
    }
    if let Some(why) = unmet_waits(p, &done, &key, &at, &entry, &boxed) {
        return no(why);
    }
    let mut entry = entry;
    match procedure::copied(&tasks, &entry.tasks, arg(9)) {
        Ok(name) => entry.procedure = name,
        Err(why) => return no(why),
    }
    let path = dir.join(l7r_base::names::QUEUE_FILE);
    // 477 T604, 490 T60: WAITS= or signed FILES= on an open entry
    match open::amended(p, &dir, &at, &entry) {
        Some(Ok((text, said))) => return written(&dir, &at, &text, said),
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
    // 477 T64: a FLAG was read as a refusal and the command run again, the line written twice - so say it is written first
    if !flag.is_empty() {
        flag.insert_str(0, &format!("  written - the FLAG below is a notice, not a refusal: mend line {} in queue.txt as it says, never by a second make queue-add\n", entry.line));
    }
    let said = format!(
        "queue-add: {at} line {}: {}\n{flag}",
        entry.line,
        entry.text()
    );
    written(&dir, &at, &text, said)
}

// The queue's `text` written to `dir`'s file, `said` on success. A directory staging alone holds is made in the clone for its queue
// (477 T164); an existing one is left as it is.
fn written(dir: &Path, at: &str, text: &str, said: String) -> Reply {
    match std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(dir.join(l7r_base::names::QUEUE_FILE), text))
    {
        Ok(()) => reply(said, String::new(), 0),
        Err(e) => reply(String::new(), format!("queue-add: {at}: {e}\n"), 1),
    }
}

// WHY NO PICK (470 T68), each class of work in one clause: the queues' READY entries (each queue's own line says why above), the
// lane's ready repairs, and the open tasks no queue line names - those the ranking passed over counted, listed by reason after it.
fn no_pick(passed: &[policy::Passed]) -> String {
    let unlisted = if passed.is_empty() {
        "no open task of an open FAITHFUL feature stands outside a queue line, a held tree, a hand-in or its tick".to_owned()
    } else {
        format!("{} open task(s) passed over, by reason:", passed.len())
    };
    format!("no queue has a READY entry free (each queue's line above), no lane repair is ready, and {unlisted}")
}

// `l7r-gate queue|queue-add|builder-next <args>` from `cwd`, the entry's note read from `NOTE`.
#[must_use]
pub fn cli(verb: &str, args: &[String], cwd: &Path) -> Reply {
    let note = std::env::var("NOTE").unwrap_or_default();
    run(verb, args, cwd, &note, queue::builders(Some(cwd)))
}

pub(crate) fn run(verb: &str, args: &[String], cwd: &Path, note: &str, builders: usize) -> Reply {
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
    let feature = args.first().map_or("", String::as_str);
    // the scheduling policy's handout over the whole clone (461 T82): F= names the queue listed and the feature preferred, never a
    // rule of its own - a repair, or another feature's ranked work, needs no queue of the named feature
    let r = policy::ranked(&p.clone, &feature_key(feature));
    let s = said(&p, &r, "  ", builders);
    // the pick, then (an unlisted pick's) the other unlisted work ranked above every entry
    let handout = match (&s.refused, &s.pick) {
        // 477 T134: no pick while every take is refused for the clone's own commits
        (Some(why), _) => format!("{verb}: no pick - {why}\n"),
        (None, pick) => pick
            .as_ref()
            .map_or_else(String::new, |pick| pick.block(verb) + &s.more),
    };
    let named = s.pick.is_some() || s.refused.is_some();
    let (all, passed) = match boards(&p, feature, &r) {
        Ok(all) => all,
        Err(why) if named => return reply(handout + &s.rest, format!("{verb}: {why}\n"), 0),
        Err(why) => return refused(format!("{verb}: {why}\n")),
    };
    let known = known(&p);
    let mut out = String::new();
    if verb == "queue" {
        for (b, at) in &all {
            out += &listing(b, at, &known, &ages(&p, at));
        }
        out += &handout;
    } else if named {
        out += &handout;
    } else {
        // no pick: the ranking is empty, so no queue has a free READY entry (each one ranks) and no unlisted task stands (461 T178:
        // the READY entry an unlisted task outranks is no longer held back unnamed - the unlisted task is the pick)
        for (b, at) in &all {
            let _ = writeln!(
                out,
                "builder-next: no entry of {at} to hand out - {}",
                b.next.none
            );
            out += &asides(b, "  ");
        }
        // 470 T68: and each other class's reason - on 2026-12-02 the queues' lines were all it said, with some 80 open tasks standing
        // 470 T153: and each open box of a feature its spec's Status closes, which no walk reaches
        let mut passed = r.passed.clone();
        passed.extend(policy::closed::passed(&p.clone, &r));
        let _ = writeln!(out, "builder-next: no pick - {}", no_pick(&passed));
        out += &policy::passed::summary(&passed, "  ");
    }
    out += &s.rest;
    if verb == "builder-next" {
        out += &crate::pool_hold::run::next_line(&r); // 477 T344: the run list's left or done line
        out += &crate::pool_hold::run::over_lines(verb, &s.over);
        let trees = builder_pool::read(&p.common);
        let (flying, line) = in_flight(&p.common, &trees, builders);
        out += &line;
        // PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
        // 477 T240: each SCHED_OK set-aside kept over an hour, whatever the pick - 477 T193, T197 and T206 sat unnamed ~12 hours
        let sched = l7r_queue::sched_pass::read(&p.common);
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        // 477 T247: only a pass the ranking still sets its pick aside by (its pick's state unchanged, as `held_over` and the repairs'
        // offer read it) - one whose pick changed stood in sched-pass.json until its lapse, said set aside beside the offered pick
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
        // 470 T67: at the count the handout refuses a tree to tasks holding none (470 T66's count-refused) - said here, so a session
        // sees it before it briefs
        let held = flying;
        if held >= builders {
            let _ = writeln!(out, "builder-next: at the count - {held} builders' tree(s) held, the count {builders}: the next handout to tasks holding no tree is refused until a builder hands in (make builder-done), a repair or fix-up the lane owes excepted (470 T66)");
        }
        // 470 T61: a stepped count holding the pool under the recorded one is said, with its reading and age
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

mod open;
mod procedure;
#[cfg(test)]
mod tests;
