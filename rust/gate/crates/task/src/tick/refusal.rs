// Every reason `make tick` refuses a task, asked before anything is written (`tick-task.py`'s `refusal` and what it called, feature 449
// T131): the plan's review (feature 243), an open research box, a spec that waits on an open feature (feature 375 D18), an open arbiter
// tooling fix (379), the hourly checkpoint (383), the approach blocks (385 D8, D9), a wording-only task's commits (385 D138) and a
// "landed" note over work that is not on main (385 T79, T113, T139). Each asked in process where the Python ran its command or door.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_shared::plan_text::task_sections;
use l7r_shared::py_text::{split, strip};
use l7r_shared::pyjson::py_str;
use serde_json::Value;

use super::text::{boxes_refusal, re};
use super::{spec_dir, Raise};
use crate::{git, read_strict, wording};

static WAITS: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\*\*Waits on\*\*:\s*(\d+)"));
static LANDED: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\blanded\b"));

// What lands beside every run and moves on its own (append-only rows), so it is never compared with main: the review ledger's
// month files (484 T04, `l7r_shared::ledger::folder`).
fn rider(f: &str) -> bool {
    l7r_shared::ledger::folder::is_ledger(f)
}

// One tick asked about: the repository, the feature's directory, the task and its note; and what the process hands it, read once
// where the command starts so the tests hand their own: `PLAN_REVIEW_OK`, and the tree whose tools the closing check runs (the
// wrapper's `L7R_GATE_TREE`, else the working directory, as `close-check` took it).
pub struct Ask<'a> {
    pub root: &'a Path,
    pub dir: &'a Path,
    pub task: &'a str,
    pub note: &'a str,
    pub escaped: Option<String>,
    pub tree: PathBuf,
    // The tasks the land's first pass asks about (451 T182): a round-arbiter tooling fix pending on one of them (`make arbiter-fix-done
    // ... LANDING=`) holds none of them, its pending row read done where their tick is (486 T16); empty for a plain `make tick`,
    // which it holds.
    pub landing: Vec<String>,
    // The landing's tasks of every feature, qualified (468 T167; empty outside a landing of several, `landing` then all of it): a
    // fix pending on another feature's task for THIS feature's ruling, carried by the landing, holds none of `landing` either.
    pub batch: Vec<l7r_gate_reviews::reviews::closing::landing::Ticked>,
    // What the process's environment says, kept for the event log's line of a task built inside another (451 T307 part 2).
    pub env: Env<'a>,
    // The plan's task-free judgment, kept across the tasks of one first pass ([`super::checks`], 451 T464); None for a tick, which
    // writes what the judgment reads.
    pub shared: Option<&'a l7r_gate_plan::plan::Shared>,
    // Whether the task's plan section is owed at this ask ([`Section`], 461 T44): always at a tick and a landing.
    pub section: Section,
    // The tasks.md text the task's line is read from in place of `dir`'s (477 T200): the lane batch's snapshot's, for a task the first
    // pass lets through on its box there (the land's `snapshot_box.rs`); None reads `dir`'s own.
    pub tasks_text: Option<String>,
    // The tree's changed paths against its base, at a hand-in's own tick (486 T05): the wording-only check reads them in place of
    // the commits since the task's `make task-start`, a window that at the hand-in holds every hand-in on `staging` since (the
    // task's own commit not yet made, its `done` line not yet written); None reads the commits, as a tick and a landing do.
    pub changed: Option<Vec<String>>,
    // The lane repair the hand-in's tree was last briefed for (`make builder-brief REPAIR=`, the task crate's `Found::repair`; 477
    // T653): an ejected task whose repair it is passes [`ejected_refusal`], the hand-in being that repair's. None for a tick, a
    // landing and a hand-in briefed for no repair.
    pub repair: Option<String>,
}

// WHETHER A TASK'S PLAN SECTION IS OWED WHERE IT IS ASKED (461 T44). A build half's section is its closing half's to write, so at
// its hand-in the plan gate's ask of the task (`tick_gate_in`: its stub's blocks have no CLEAR review) and its Approach block's ask
// (`approach_refusal`: part A unanswered) are put off - both refused T44's own stub, observed 2026-11-27, method: `l7r-gate tick
// --land-check 461 <note> T44`. Every other ask stands, and a tick or a landing always owes the section: only the hand-in sets
// [`Section::Closing`], from the kind its tree's brief logged. The feature-close check `tick::checks` asks where the tasks are the
// last open boxes is put off with them (461 T60): its `report.md` and the close's ledger rows are its closing half's work - 451
// T537's build half was refused so at 22:06:03Z on 2026-11-27, its closing half handing in on the same tree 38 minutes later. A
// measurement's hand-in owes its section as a fix's does since 461 T75 (its `Later`, the asks put off while the landing's tick still
// asked them, stopped 462 T278's batch at that tick on 2026-11-28), so no kind but the build half puts anything off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Section {
    // The section is owed: a tick, a landing.
    #[default]
    Owed,
    // The section is owed at a hand-in: a fix's, a closing half's or a measurement's, or one mixing a procedure task with a
    // default one (485 T77) - asked as at [`Section::Owed`], but a procedure task's close-out, which runs after the hand-in
    // (PLAN_REVIEWED_BEFORE_TICK: "The builder's stop and the hand-in ask nothing of it"), is not asked.
    HandIn,
    // Owed later by the closing half, with the feature's close: a build half's hand-in.
    Closing,
}

impl<'a> Ask<'a> {
    // The ask with what `env` says of the process.
    pub fn with_env(
        root: &'a Path,
        dir: &'a Path,
        task: &'a str,
        note: &'a str,
        env: Env<'a>,
    ) -> Self {
        let tree = env("L7R_GATE_TREE").map_or_else(
            || std::env::current_dir().unwrap_or_default(),
            PathBuf::from,
        );
        Self {
            root,
            dir,
            task,
            note,
            escaped: env("PLAN_REVIEW_OK"),
            tree,
            landing: Vec::new(),
            batch: Vec::new(),
            env,
            shared: None,
            section: Section::Owed,
            tasks_text: None,
            changed: None,
            repair: None,
        }
    }
}

// What the process's environment says of a name.
pub type Env<'e> = &'e dyn Fn(&str) -> Option<String>;

// The feature directory's state, by `make speckit-todo`'s one rule, in process (the Python ran `speckit-todo --each-state`, which
// raised on a nonzero exit).
pub(crate) fn state(d: &Path) -> Result<String, String> {
    l7r_shared::speckit::state(d).map_err(|why| format!("speckit-todo: {}: {why}", d.display()))
}

// Why `make tick` may not tick in `d`, or "": its spec waits on a feature still open (`**Waits on**: NNN`, feature 375 D18).
fn waits(root: &Path, d: &Path) -> Raise<String> {
    let spec = d.join("spec.md");
    if !spec.is_file() {
        return Ok(String::new());
    }
    let text = read_strict(&spec)?;
    let Some(n) = WAITS
        .captures(&text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_owned())
    else {
        return Ok(String::new());
    };
    let Some(other) = spec_dir(root, &n) else {
        return Ok(String::new());
    };
    if state(&other)? == "closed" {
        return Ok(String::new());
    }
    let name = |p: &Path| {
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    Ok(format!(
        "{} waits on feature {n} ({}), which is still open - its spec says `**Waits on**: {n}`; take its tasks once that one has closed",
        name(d),
        name(&other)
    ))
}

// THE EJECTED TASK IS NOT TICKED (461 T136, plan D21 step 3's rule (i)): why `task` of the feature at `d` may not be ticked, or "" -
// its newest hand-in (the pool's log, `builder-pool.log` of `root`'s git common directory) the lane's log reads ejected
// (`l7r_shared::lane_log::ejected_task`). Under the staged setting the revert keeps the change's record, so its plan section and box
// reach `develop` and main while its code does not; a later hand-in of the task (its repair's) answers it. A tick with no lane or
// pool log refuses nothing; a git that could not name the clone's common directory refuses, saying so (463 T96): its logs unread,
// the ejection cannot be ruled out.
//
// THE REPAIR'S OWN HAND-IN (477 T653, the round arbiter's ask:r576-cannot-tick): `repair`, the repair the hand-in's tree was last
// briefed for, is the ejection's own repair - that hand-in IS the repair's, so it passes. WHY: `make builder-next` briefs an ejected
// task's repair as `make builder-brief T=<task> F=<feature> REPAIR=<r>`, holding the tree as the task, and its hand-in under
// `T=<task>` met this refusal while `T=<r> F=main` held no tree: r576's four hand-ins were refused, the correctness tier frozen from
// 16:19Z on 2026-12-16. A refusal names the commands that land the repair from the tree holding the task.
fn ejected_refusal(root: &Path, d: &Path, task: &str, repair_of_hand_in: Option<&str>) -> String {
    let common = match crate::common_text(root) {
        Ok(c) => PathBuf::from(c),
        Err(why) => {
            return format!("{task}'s hand-in cannot be read against the lane's log, so whether the lane ejected it is unknown - run this again: {why}")
        }
    };
    let pool = l7r_shared::lane_log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
    let lane = l7r_shared::lane_log::lines_of(&l7r_shared::lane_log::write::path(&common));
    if pool.is_empty() || lane.is_empty() {
        return String::new();
    }
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let key: String = name.chars().take_while(char::is_ascii_digit).collect();
    let all = l7r_shared::lane_log::hand_ins(&pool);
    let Some((h, repair)) = l7r_shared::lane_log::ejected_task(&all, &lane, &key, task) else {
        return String::new();
    };
    // 464 T97: its repair answered moot by `make repair-moot` - its change already on origin/main - owes no hand-in
    if l7r_shared::lane_log::mooted(&pool, &repair).is_some() {
        return String::new();
    }
    // 477 T653: the hand-in is the repair's own, its tree briefed for it
    if !repair.is_empty() && repair_of_hand_in == Some(repair.as_str()) {
        return String::new();
    }
    // 465 T04: its repair's done commit on origin/main - an integrate repair's, which hands nothing in to the lane - answers it
    let on_main = |c: &str| {
        crate::git(
            root,
            &["merge-base", "--is-ancestor", c, "refs/remotes/origin/main"],
        )
        .0 == Some(0)
    };
    if l7r_shared::lane_log::answered_on_main(&pool, &repair, on_main) {
        return String::new();
    }
    let short = h.commit.get(..10).unwrap_or(&h.commit);
    let said = format!("{task} was ejected by the lane (its hand-in {short} reverted; its record kept, its code not) - it is ticked only by");
    if repair.is_empty() {
        return format!(
            "{said} its repair's hand-in landing: make builder-next names the repair to hand out"
        );
    }
    let kind = l7r_shared::builder_queue::repairs::open(&common)
        .into_iter()
        .find(|r| r.id == repair)
        .map_or_else(|| "fix".to_owned(), |r| r.kind);
    format!("{said} its repair {repair}'s hand-in landing, a hand-in from a tree whose last brief names REPAIR={repair}: brief the tree holding {key} {task} for it (make builder-brief T={task} F={key} KIND={kind} REPAIR={repair}; where no tree holds it, make builder-next hands one out), carry in the work a stopped hand-in kept at refs/l7r/hand-in/{key}-{task}, then make builder-done T={task} F={key} MSG=... from that tree")
}

// A JSON value's truth, as Python's `bool()` reads it.
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

// `r.get(key)` of a row, which must be an object as the Python's `.get` required (`AttributeError` otherwise).
fn field<'v>(row: &'v Value, key: &str) -> Raise<Option<&'v Value>> {
    match row {
        Value::Object(map) => Ok(map.get(key)),
        other => Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            match other {
                Value::Array(_) => "list",
                Value::String(_) => "str",
                Value::Bool(_) => "bool",
                Value::Null => "NoneType",
                _ => "number",
            }
        )),
    }
}

// `r.get("files") or []` as the names Python iterated: a list's items, a string's characters.
fn files_of(row: &Value) -> Raise<Vec<String>> {
    let Some(v) = field(row, "files")?.filter(|v| truthy(Some(v))) else {
        return Ok(Vec::new());
    };
    Ok(match v {
        Value::Array(items) => items.iter().map(py_str).collect(),
        Value::String(s) => s.chars().map(String::from).collect(),
        Value::Object(o) => o.keys().cloned().collect(),
        other => {
            return Err(format!(
                "TypeError: '{}' object is not iterable",
                py_str(other)
            ))
        }
    })
}

// WHILE THE TIERS ARE LIVE A HAND TICK IS NEVER MADE ON MAIN (464 T69 (2); the GM 2026-11-29: "Are your process mistakes still
// things you need to remember not to do ... If not that should be a task"): at `hand-in-base` `staged`, a tree with the branch
// `main` checked out is refused a `make tick` - on 2026-11-29 the coordinator ticked and committed on main under the tiers
// (c5e9c576da, "23 landed tasks ticked"), so main's tasks.md and `staging`'s diverged. A tick reaches main by a landing (the lane's
// `make land` and its direct route tick with `landing`, never asked this) or reaches `staging` by `make file-staged`, which leaves the
// clone detached at `staging`'s tip. A decision: the branch checked out is what is read, not where a detached HEAD stands - a clone
// with its own commits beside a `staging` a hand-in moved is neither behind nor ahead of it, and is the coordinator's normal state.
pub(crate) fn on_main(root: &Path) -> Option<String> {
    // a git that could not name the clone's common directory cannot say the tiers' setting: refused, saying so (463 T96)
    let common = match crate::common_text(root) {
        Ok(c) => c,
        Err(why) => {
            return Some(format!(
                "tick: refused - the hand-in base cannot be read, so whether a tick here is allowed is unknown; run this again: {why}"
            ))
        }
    };
    if common.is_empty()
        || l7r_shared::tiers::hand_in_base(Path::new(&common))
            != Ok(l7r_shared::builder_pool::Base::Staged)
    {
        return None;
    }
    let (_, branch) = git(root, &["symbolic-ref", "-q", "--short", "HEAD"]);
    (strip(&String::from_utf8_lossy(&branch)) == "main").then(|| format!(
        "tick: refused - hand-in-base is staged and {} has main checked out: under the tiers a tick reaches main only by a landing, and \
         staging by make file-staged - stand the clone at staging's tip (git -C {} checkout --detach refs/heads/staging), tick there, \
         then make file-staged MSG=\"<subject>\"",
        root.display(),
        root.display()
    ))
}

// Does `f` differ from origin/main (`git diff --quiet origin/main -- f` exits nonzero)?
fn off_main(root: &Path, f: &str) -> bool {
    git(root, &["diff", "--quiet", "origin/main", "--", f]).0 != Some(0)
}

// The files of THIS task's own commits that HEAD holds and origin/main does not, one a line (464 T109): a commit ahead of
// origin/main, no commit of the same patch on main (`--cherry-pick`), and either kept under the task's done ref
// (`refs/l7r/done/<key>-<task>`) or a task branch naming it (463 T152), or naming the feature's key and the task in its subject (`461 T194, T199: ...`). WHY: under the
// staged tiers the coordinator's clone stands at staging's tip, ahead of main with every other task's hand-in, and the whole of
// `origin/main..HEAD` refused 13 ticks on 2026-11-30 ~05:20Z over other tasks' files (`Makefile`).
fn own_ahead(root: &Path, feature: &str, task: &str) -> String {
    let key = crate::builder_tree::feature_key(feature);
    // its done ref's commit and each task branch's naming it (463 T152, by T148's reader); an unreadable read keeps none, as a
    // failed rev-parse did
    let name = format!("{key}-{task}");
    let done: Vec<String> = l7r_shared::builder_queue::task_refs::read(root)
        .unwrap_or_default()
        .into_iter()
        .filter(|r| r.name == name)
        .map(|r| r.commit)
        .collect();
    let own_subject = |subject: &str| {
        let words: Vec<&str> = subject
            .split(|c: char| !c.is_ascii_alphanumeric())
            .collect();
        words.contains(&key.as_str()) && words.contains(&task)
    };
    let (_, out) = git(
        root,
        &[
            "log",
            "--no-merges",
            "--cherry-pick",
            "--right-only",
            "--format=%H %s",
            "origin/main...HEAD",
        ],
    );
    let mut files = String::new();
    for line in String::from_utf8_lossy(&out).lines() {
        let (sha, subject) = line.split_once(' ').unwrap_or((line, ""));
        if done.iter().any(|d| d == sha) || own_subject(subject) {
            let (_, names) = git(root, &["show", "--name-only", "--format=", sha]);
            files.push_str(&String::from_utf8_lossy(&names));
        }
    }
    files
}

// A NOTE saying "landed" (any case) while the task's last `make land-tooling` failed, or a file it named differs from origin/main
// (feature 385 T79, plan D98: T72 was ticked "landed" over a failed landing). A task with no run is not refused, unless something of
// it outside the feature's records stands off main (T113, D130); files that reached main another way pass (T139, D150).
fn landed_refusal(root: &Path, feature: &str, task: &str, note: &str) -> Raise<String> {
    if !LANDED.is_match(note).unwrap_or(false) {
        return Ok(String::new());
    }
    let gd = crate::common_text(root)?;
    let log = (!gd.is_empty()).then(|| PathBuf::from(&gd).join("land-tooling.jsonl"));
    let mut every: Vec<Value> = Vec::new();
    if let Some(log) = log.filter(|l| l.is_file()) {
        for line in l7r_shared::speckit::splitlines(&read_strict(&log)?) {
            if let Ok(v) = serde_json::from_str::<Value>(line) {
                every.push(v);
            }
        }
    }
    let mut mine = Vec::new();
    for (i, r) in every.iter().enumerate() {
        if field(r, "feature")? == Some(&Value::from(feature))
            && field(r, "task")? == Some(&Value::from(task))
        {
            mine.push(i);
        }
    }
    let Some(&at) = mine.last() else {
        let _ = git(root, &["fetch", "-q", "origin"]);
        let ahead = own_ahead(root, feature, task);
        // ...compared by CONTENT, as T79 compares: `make land-tooling` lands a file as a new commit on main, so a commit ahead of
        // origin/main may hold a file main already has
        let mut off: Vec<&str> = split(&ahead)
            .into_iter()
            .filter(|f| {
                // the process records left dev/ for docs/process/ (484 T10), the others for docs/records/ (484 T11): records still
                !f.starts_with("specs/")
                    && !f.starts_with("dev/")
                    && !f.starts_with("docs/process/")
                    && !f.starts_with("docs/records/")
                    && off_main(root, f)
            })
            .collect();
        off.sort_unstable();
        off.dedup();
        return Ok(off.first().map_or(String::new(), |f| format!("the NOTE says landed, but {f} is committed here and not on origin/main - land it (scripts/sync-with-main.sh done, or make land F= T=<task> NOTE=, which lands it and ticks nothing), then tick")));
    };
    let mut last = &every[at];
    // a later run of the same files lands them, whichever task was active when it ran (T79's own reland was booked to T81)
    let files = files_of(last)?;
    for r in &every[at + 1..] {
        let theirs = files_of(r)?;
        if files.iter().all(|f| theirs.contains(f)) {
            last = r;
        }
    }
    let _ = git(root, &["fetch", "-q", "origin"]);
    let files = files_of(last)?;
    let off: Vec<&String> = files
        .iter()
        .filter(|f| !rider(f) && off_main(root, f))
        .collect();
    let outcome = field(last, "outcome")?;
    if outcome != Some(&Value::from("landed"))
        && (!off.is_empty() || !truthy(field(last, "files")?))
    {
        let said = |v: Option<&Value>| v.map_or_else(|| "None".to_owned(), py_str);
        return Ok(format!(
            "the NOTE says landed, but {task}'s last make land-tooling ended '{}' ({}) - land it, then tick",
            said(outcome),
            said(field(last, "log")?)
        ));
    }
    Ok(off.first().map_or(String::new(), |f| {
        format!("the NOTE says landed, but {f} differs from origin/main - land it (make land-tooling FILES=...), then tick")
    }))
}

// Why `ask`'s task may not close BUILT INSIDE `host`'s section (451 T307 part 2), or "": its own section filled in (a decision of
// its own, never removed), the host's section without a current CLEAR verdict, or the host neither in this landing nor ticked.
fn inside_refusal(
    ask: &Ask,
    host: &l7r_gate_plan::plan::Host,
    tasks: &str,
    plan: &str,
) -> Raise<String> {
    let (task, h) = (ask.task, host.task.as_str());
    let name = ask.dir.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or_default();
    let mut whys = Vec::new();
    if l7r_gate_plan::plan::template::without_stub(plan, task).is_err() {
        whys.push(format!("its own plan section has been filled in ({name}/plan.md), and a section somebody filled is a decision its landing would remove - decide it on its own and drop the `Built here: {task}` line from {h}'s section, or empty it back to its template"));
    }
    // past the builder's review tier no section owes a verdict (461 T173, FR-012 as amended 2026-11-28): the tier's batched review
    // reads the host's work, so its missing CLEAR refuses nothing (464 T67: 461 T154 and T158 refused at lane-24 for T152's, whose
    // `Built here:` lines were written after its review)
    // ...the host's tier the one its brief carried (477 T309)
    // ...nor does a procedure host's (485 T102): its close-out row, asked in its place by [`refusal`]'s gate, stands for the verdict
    // a procedure task never has
    if !host.clear
        && !l7r_gate_plan::plan::replaces_plan_review(ask.dir, h)
        && super::briefed::tier(ask.root, ask.dir, h).at_builder()
    {
        whys.push(format!("{h}'s section carries no current CLEAR verdict - make decide F={number} T={h}, then its plan review"));
    }
    let line = super::text::task_line("[xX]", h);
    let ticked = tasks.lines().any(|l| line.is_match(l).unwrap_or(false))
        || l7r_shared::speckit::tasks::archived(
            &l7r_shared::speckit::tasks::done_text(ask.dir)?,
            h,
        );
    if !ticked && !ask.landing.iter().any(|t| t == h) {
        whys.push(format!(
            "{h} is neither in this landing nor ticked - make land F={number} T=\"{h} {task}\""
        ));
    }
    if whys.is_empty() {
        return Ok(String::new());
    }
    Ok(format!(
        "{task} is named built inside {h}'s section (`Built here: {task} - {}`), but {}",
        host.what,
        whys.join("; and ")
    ))
}

// `(refusal, message)`: every reason `make tick` refuses the task, together (feature 444 T20, D2: an `or`-chain showed a landing only
// the first, and T19 took four landing rounds), and what the plan gate says to print. `landed` false leaves out the landed check, which
// `make land` asks of each task before it lands them (feature 385 T117, D135; feature 405 T33). A PLAN'S DECISIONS ARE REVIEWED BEFORE
// ITS TASKS ARE TICKED (feature 243), asked before the task is even looked up, so a refused tick writes nothing.
//
// # Errors
// What the Python raised: a file that cannot be read, a feature state that cannot be read, a wording check that cannot say.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
pub fn refusal(ask: &Ask, landed: bool, boxes: bool) -> Raise<(String, String)> {
    let Ask {
        root,
        dir,
        task,
        note,
        ..
    } = *ask;
    // A TASK BUILT INSIDE ANOTHER'S SECTION (451 T307 part 2) is judged by its host's: the plan gate asked of the host, no Approach
    // block of its own asked, and [`inside_refusal`] beside the rest
    let host = l7r_gate_plan::plan::built_inside(dir, task);
    let gated = host.as_ref().map_or(task, |h| h.task.as_str());
    // the plan gate's ask of the task, and its Approach block's, put off where its section is owed later (461 T44) - and at a review
    // tier past the builder's (461 T173, FR-012 as amended 2026-11-28), where no task owes a section: the tier's batched review is
    // asked in their place (`l7r_gate_plan::plan::tier_review_owed`), at a tick, a landing and a hand-in alike; the tier the task's
    // brief carried, not the one in force at the ask (477 T309: a switch is never applied to work briefed before it)
    let later =
        ask.section == Section::Closing || !super::briefed::tier(root, dir, gated).at_builder();
    // A TASK WHOSE PROCEDURE REPLACES THE PLAN REVIEW (485 T04, plan D5) is held on its close-out record at every tier, a hand-in
    // (`Section::Closing`, `Section::HandIn`: 485 T77) aside: its close-out asked here in place of the plan gate and its Approach
    // block, at every tier
    // ...and a task built inside such a task's section is held on its host's close-out row, which stands for the CLEAR verdict a
    // procedure task never has (485 T102: 485 T35, built inside 485 T64's, was refused for T64's missing CLEAR on 2026-12-15)
    let closing = if l7r_gate_plan::plan::replaces_plan_review(dir, task) {
        Some(task)
    } else {
        Some(gated).filter(|h| *h != task && l7r_gate_plan::plan::replaces_plan_review(dir, h))
    };
    let procedure = closing.is_some();
    // ...and PLAN_REVIEW_OK opens it as any row the gate holds, recorded (485 T80, `escape_when_held`)
    // PROCESS: `PLAN_REVIEWED_BEFORE_TICK.escape_when_held`
    let (permitted, message) = if procedure {
        if ask.section == Section::Owed {
            l7r_gate_plan::plan::procedure_gate_in(
                dir,
                root,
                ask.escaped.as_deref(),
                closing.unwrap_or(task),
            )
        } else {
            (true, String::new())
        }
    } else if later {
        (true, String::new())
    } else {
        l7r_gate_plan::plan::tick_gate_in(dir, root, ask.escaped.as_deref(), gated, ask.shared)
    };
    let plan = dir.join("plan.md");
    // the whole plan, its rolled-over parts too (477 T238): a section in a part is the task's section
    let plan_text = if plan.is_file() {
        read_strict(&plan)?;
        l7r_shared::speckit::archive::plan_parts::full(dir)
    } else {
        String::new()
    };
    let section = task_sections(&plan_text).remove(task);
    let mut whys: Vec<String> = (!permitted)
        .then(|| strip(&message).to_owned())
        .into_iter()
        .collect();
    let tasks = dir.join("tasks.md");
    let text = match &ask.tasks_text {
        Some(text) => text.clone(),
        // the whole open tasks, a rolled-over part's too (477 T330)
        None if tasks.is_file() => crate::open_tasks::read(dir)?,
        None => String::new(),
    };
    let asked = [
        boxes_refusal(
            &text,
            task,
            boxes,
            l7r_shared::switches::research(root).deferred(),
        ),
        waits(root, dir)?,
        ejected_refusal(root, dir, task, ask.repair.as_deref()),
        // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held
        // 379: an open tooling fix, but one landing with this landing's tasks (451 T182); 383: the hour
        {
            use l7r_gate_reviews::reviews::closing::landing;
            let all = [landing::of(dir, &ask.landing), ask.batch.clone()].concat();
            landing::fix_hold_landing(dir, root, &all)
        },
        l7r_gate_reviews::reviews::checkpoint::hold(root, None),
        match &host {
            Some(h) => inside_refusal(ask, h, &text, &plan_text)?,
            None if later || procedure => String::new(),
            None => l7r_gate_plan::plan::approach_refusal(dir, root, task).unwrap_or_default(),
        },
        match &ask.changed {
            Some(changed) => {
                wording::hand_in_refusal(root, dir, task, section.as_deref(), changed)?
            }
            None => wording::refusal(root, dir, task, section.as_deref())?,
        },
    ];
    whys.extend(asked.into_iter().filter(|w| !w.is_empty()));
    if whys.is_empty() && landed {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        whys.extend(Some(landed_refusal(root, &name, task, note)?).filter(|w| !w.is_empty()));
    }
    if whys.is_empty() {
        return Ok((String::new(), message));
    }
    let why = if whys.len() == 1 {
        whys.remove(0)
    } else {
        whys.iter()
            .enumerate()
            .fold(String::new(), |mut all, (i, w)| {
                let _ = write!(all, "\n  ({}) {w}", i + 1);
                all
            })
    };
    Ok((
        format!("tick: refused - {why}"),
        if permitted { message } else { String::new() },
    ))
}

#[cfg(test)]
mod tests;
