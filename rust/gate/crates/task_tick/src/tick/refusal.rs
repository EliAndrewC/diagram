// Every reason `make tick` refuses a task, asked before anything is written: the plan's review and its Approach block, an open research
// box, a spec that waits on an open feature, a hand-in the lane ejected, an open arbiter tooling fix, the hourly checkpoint, a wording-only
// task's commits, and a "landed" note over work that is not on main.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_os::plan_text::task_sections;
use karo_text::py_text::{split, strip};
use karo_text::pyjson::py_str;
use serde_json::Value;

use super::{spec_dir, Raise};
use crate::re;
use crate::{git, read_strict, wording};

static WAITS: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\*\*Waits on\*\*:\s*(\d+)"));
static LANDED: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\blanded\b"));

// What lands beside every run and moves on its own, in append-only rows, so it is never compared with main: the review ledger's month
// files.
fn rider(f: &str) -> bool {
    karo_records::ledger::folder::is_ledger(f)
}

// One tick asked about: the repository, the feature's directory, the task and its note; and what the process hands it, read once where the
// command starts so that the tests hand their own: `PLAN_REVIEW_OK`.
pub struct Ask<'a> {
    pub root: &'a Path,
    pub dir: &'a Path,
    pub task: &'a str,
    pub note: &'a str,
    pub escaped: Option<String>,
    // The tasks the land's first pass asks about. A round-arbiter tooling fix pending on one of them (`make arbiter-fix-done ... LANDING=`)
    // holds none of them, its pending row read as done where their tick is. Empty for a plain `make tick`, which such a fix holds.
    pub landing: Vec<String>,
    // The landing's tasks of every feature, each named with its feature; empty outside a landing of several, where `landing` is all of it.
    // A fix pending on another feature's task for this feature's ruling, carried by the landing, holds none of `landing` either.
    pub batch: Vec<karo_gate_reviews::reviews::closing::landing::Ticked>,
    // What the process's environment says, kept for the event log's line of a task built inside another.
    pub env: Env<'a>,
    // The part of the plan's judgment that is the same for every task, kept across the tasks of one first pass ([`super::checks`]). None
    // for a tick, which writes what the judgment reads.
    pub shared: Option<&'a karo_gate_plan::plan::Shared>,
    // What the project says of the task's boxes, where a first pass has asked it already. None asks it.
    pub boxes: Option<&'a crate::project::Boxes>,
    // Whether the task's plan section is owed at this ask ([`Section`]): always at a tick and a landing.
    pub section: Section,
    // The tree's changed paths against its base, at a hand-in's own tick, which the wording-only check reads in place of the task's
    // commits. The hand-in's commit is not yet made nor its `done` line written, so the commits since the task's start would be every other
    // hand-in on `staging`. None reads the commits, as a tick and a landing do.
    pub changed: Option<Vec<String>>,
    // The lane repair the hand-in's tree was last briefed for (`make builder-brief REPAIR=`, the task crate's `Found::repair`). An ejected
    // task whose repair it is passes [`ejected_refusal`], the hand-in being that repair's. None for a tick, a landing and a hand-in briefed
    // for no repair.
    pub repair: Option<String>,
    // What lets a feature's last open lookups go with the tick ([`super::leaving`]). None lets nothing go: a hand-in's tick, which let them go
    // before it, and a first pass, which only asks.
    pub lookups: Option<&'a dyn super::leaving::Lookups>,
}

// Whether a task's plan section is owed where it is asked. A build half's section is its closing half's to write, so at its hand-in the
// plan gate's ask of the task (`tick_gate_in`) and its Approach block's (`approach_refusal`) are put off; both would refuse the section's
// unfilled stub. The feature-close check, which `tick::checks` asks where the tasks are the last open boxes, is put off with them, since
// its `report.md` and the close's ledger rows are the closing half's work too.
//
// Every other ask stands, and a tick or a landing always owes the section: only the hand-in sets [`Section::Closing`], from the kind its
// tree's brief logged. No other kind puts the section off, because the landing's tick would ask it all the same and stop the batch.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Section {
    // The section is owed: a tick, a landing.
    #[default]
    Owed,
    // The section is owed at a hand-in: a fix's, a closing half's or a measurement's, or one mixing a procedure task with a default one. It
    // is asked as at [`Section::Owed`], except for a procedure task's close-out, which runs after the hand-in (PLAN_REVIEWED_BEFORE_TICK:
    // "The builder's stop and the hand-in ask nothing of it").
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
        Self {
            root,
            dir,
            task,
            note,
            // ESCAPE RECORDED ELSEWHERE: PLAN_REVIEW_OK as tick, PLAN_REVIEW_OK as procedure
            escaped: env("PLAN_REVIEW_OK"),
            landing: Vec::new(),
            batch: Vec::new(),
            env,
            shared: None,
            boxes: None,
            section: Section::Owed,
            changed: None,
            repair: None,
            lookups: None,
        }
    }
}

// What the process's environment says of a name.
pub use karo_gate_task_base::place::Env;

// The feature directory's state, by `make open-features`'s one rule.
pub(crate) fn state(d: &Path) -> Result<String, String> {
    karo_records::features::state(d).map_err(|why| format!("open-features: {}: {why}", d.display()))
}

// PROCESS: LANDING_TAKES_FINISHED_WORK.waits_on_holds_ticks
// Why `make tick` may not tick in `d`, or "": its spec waits on a feature still open (`**Waits on**: NNN`).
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

// Why `task` of the feature at `d` may not be ticked, or "": the lane ejected its newest hand-in (the pool's log, `builder-pool.log` of
// `root`'s git common directory, read against the lane's by `karo_lane::lane_log::ejected_task`). Under the staged setting the revert keeps
// the change's record, so its plan section and box reach `develop` and main while its code does not. A later hand-in of the task, its
// repair's, answers it.
//
// A tick with no lane log or no pool log refuses nothing. A git that could not name the clone's common directory refuses and says so: with
// the logs unread, an ejection cannot be ruled out.
//
// `repair_of_hand_in` is the repair the hand-in's tree was last briefed for. Where it is the ejection's own repair the hand-in passes,
// because `make builder-next` briefs an ejected task's repair as `make builder-brief T=<task> F=<feature> REPAIR=<r>`, the tree held as the
// task, so the repair can only be handed in under `T=<task>`. A refusal names the commands that land the repair from the tree holding the
// task.
pub(crate) fn ejected_refusal(
    root: &Path,
    d: &Path,
    task: &str,
    repair_of_hand_in: Option<&str>,
) -> String {
    let common = match crate::common_text(root) {
        Ok(c) => PathBuf::from(c),
        Err(why) => {
            return format!("{task}'s hand-in cannot be read against the lane's log, so whether the lane ejected it is unknown - run this again: {why}")
        }
    };
    let pool = karo_lane::lane_log::kept::hand_in_lines(&common);
    let lane = karo_lane::lane_log::kept::fate_lines(&common);
    if pool.is_empty() || lane.is_empty() {
        return String::new();
    }
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let key = karo_text::names::key_of(&name);
    let all = karo_lane::lane_log::hand_ins(&pool);
    let Some((h, repair)) = karo_lane::lane_log::ejected_task(&all, &lane, &key, task) else {
        return String::new();
    };
    // a repair answered as moot by `make repair-moot`, its change already landed, owes no hand-in
    if karo_lane::lane_log::mooted(&pool, &repair).is_some() {
        return String::new();
    }
    // the hand-in is the repair's own, its tree briefed for it
    if !repair.is_empty() && repair_of_hand_in == Some(repair.as_str()) {
        return String::new();
    }
    // a repair whose done commit is on `develop` (`karo_os::work_base`) is answered. An integrate repair can be answered only so, since it hands nothing in to
    // the lane
    let develop = karo_os::work_base::of(root);
    let landed =
        |c: &str| crate::git(root, &["merge-base", "--is-ancestor", c, develop]).0 == Some(0);
    if karo_lane::lane_log::answered_on_main(&pool, &repair, landed) {
        return String::new();
    }
    let short = h.commit.get(..10).unwrap_or(&h.commit);
    let said = format!("{task} was ejected by the lane (its hand-in {short} reverted; its record kept, its code not) - it is ticked only by");
    if repair.is_empty() {
        return format!(
            "{said} its repair's hand-in landing: make builder-next names the repair to hand out"
        );
    }
    let kind = karo_queue::builder_queue::repairs::open(&common)
        .into_iter()
        .find(|r| r.id == repair)
        .map_or_else(|| "fix".to_owned(), |r| r.kind);
    format!("{said} its repair {repair}'s hand-in landing, a hand-in from a tree whose last brief names REPAIR={repair}: brief the tree holding {key} {task} for it (make builder-brief T={task} F={key} KIND={kind} REPAIR={repair}; where no tree holds it, make builder-next hands one out), carry in the work a stopped hand-in kept at refs/karo/hand-in/{key}-{task}, then make builder-done T={task} F={key} MSG=... from that tree")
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

// The field `key` of a row. A row that is no object is an error.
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

// The names a row's `files` holds, none where it is absent or empty: a list's items, a string's characters, an object's keys, as Python
// would iterate them.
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

// Where the tiers stand (`staging` exists) a hand tick is never made on main: a tree with the branch `main` checked out is
// refused a `make tick`, because main's tasks.md and `staging`'s would diverge. A tick reaches main by a landing (`make land` ticks with
// `landing`, and is never asked this) or reaches `staging` by `make file-staged`, which leaves the clone detached at `staging`'s tip.
//
// What is read is the branch checked out, not where a detached HEAD stands: a clone with its own commits beside a `staging` that a hand-in
// moved is neither behind nor ahead of it, and is the coordinator's normal state.
pub(crate) fn on_main(root: &Path) -> Option<String> {
    // a git that could not name the clone's common directory cannot say whether the tiers stand: refused, saying so
    let common = match crate::common_text(root) {
        Ok(c) => c,
        Err(why) => {
            return Some(format!(
                "tick: refused - the clone cannot be read, so whether a tick here is allowed is unknown; run this again: {why}"
            ))
        }
    };
    if common.is_empty() || !karo_os::work_base::tiered(Path::new(&common)) {
        return None;
    }
    let (_, branch) = git(root, &["symbolic-ref", "-q", "--short", "HEAD"]);
    (strip(&String::from_utf8_lossy(&branch)) == "main").then(|| format!(
        "tick: refused - {} has main checked out: under the tiers a tick reaches main only by a landing, and \
         staging by make file-staged - stand the clone at staging's tip (git -C {} checkout --detach refs/heads/staging), tick there, \
         then make file-staged MSG=\"<subject>\"",
        root.display(),
        root.display()
    ))
}

// Does `f` differ from what has landed: from the branch landed work stands on (`karo_os::work_base`) and from main, where `make
// land-tooling` puts it (`git diff --quiet` exits nonzero)?
fn unlanded(root: &Path, f: &str) -> bool {
    [karo_os::work_base::of(root), karo_os::work_base::MAIN]
        .iter()
        .all(|branch| git(root, &["diff", "--quiet", branch, "--", f]).0 != Some(0))
}

// The files of this task's own commits that HEAD holds and the branch landed work stands on does not, one a line. A commit is the task's own where it is
// the one the task's done ref (`refs/karo/done/<key>-<task>`) or a task branch naming it points at, or names the feature's key and the task
// in its subject; one whose patch that branch already has is left out (`--cherry-pick`).
//
// The whole of the range would not do: under the staged tiers the coordinator's clone stands at `staging`'s tip, ahead of `develop` by
// other tasks' hand-ins, and a tick would be refused over their files.
fn own_ahead(root: &Path, feature: &str, task: &str) -> String {
    let key = karo_gate_task_base::place::feature_key(feature);
    // its done ref's commit and that of each task branch naming it; refs that cannot be read give none
    let name = format!("{key}-{task}");
    let done: Vec<String> = karo_lane::task_refs::read(root)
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
            &format!("{}...HEAD", karo_os::work_base::of(root)),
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

// Why the note may not say "landed" (any case), or "": the task's last `make land-tooling` failed, or a file it named differs from
// the branch landed work stands on. A task with no run is refused only where one of its own commits holds a file, outside the records,
// that differs from it. Files that reached it another way pass.
fn landed_refusal(root: &Path, feature: &str, task: &str, note: &str) -> Raise<String> {
    if !LANDED.is_match(note).unwrap_or(false) {
        return Ok(String::new());
    }
    let gd = crate::common_text(root)?;
    let log = (!gd.is_empty()).then(|| PathBuf::from(&gd).join("land-tooling.jsonl"));
    let mut every: Vec<Value> = Vec::new();
    if let Some(log) = log.filter(|l| l.is_file()) {
        for line in karo_records::features::splitlines(&read_strict(&log)?) {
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
        // ...compared by content: `make land-tooling` lands a file as a new commit, so a commit ahead of that branch may hold a file it
        // already has
        let mut off: Vec<&str> = split(&ahead)
            .into_iter()
            .filter(|f| {
                // records need no landing of their own; an older commit may hold them under `dev/` or `docs/records/`
                !f.starts_with("specs/")
                    && !f.starts_with("dev/")
                    && !f.starts_with("docs/process/")
                    && !f.starts_with("docs/records/")
                    && !karo_text::logs_dir::holds(f)
                    && unlanded(root, f)
            })
            .collect();
        off.sort_unstable();
        off.dedup();
        return Ok(off.first().map_or(String::new(), |f| format!("the NOTE says landed, but {f} is committed here and not on {} - land it (scripts/sync-with-main.sh done, or make land F= T=<task> NOTE=, which lands it and ticks nothing), then tick", karo_os::work_base::word(karo_os::work_base::of(root)))));
    };
    let mut last = &every[at];
    // a later run of the same files lands them, whichever task was active when it ran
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
        .filter(|f| !rider(f) && unlanded(root, f))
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
        format!("the NOTE says landed, but {f} differs from {} - land it (make land-tooling FILES=...), then tick", karo_os::work_base::word(karo_os::work_base::of(root)))
    }))
}

// Why `ask`'s task may not close built inside `host`'s section, or "": its own section is filled in (a decision of its own, never removed),
// the host's section has no current CLEAR verdict, or the host is neither in this landing nor ticked.
fn inside_refusal(
    ask: &Ask,
    host: &karo_gate_plan::plan::Host,
    tasks: &str,
    plan: &str,
) -> Raise<String> {
    let (task, h) = (ask.task, host.task.as_str());
    let name = ask.dir.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or_default();
    let mut whys = Vec::new();
    if !karo_gate_plan::plan::filed::unworked(ask.dir, plan, task) {
        whys.push(format!("its own plan section has been filled in, and a section somebody filled is a decision its host's review never read - decide it on its own and drop the `Built here: {task}` line from {h}'s section, or put back its template or the text it was filed with"));
    }
    // past the builder's review tier no section owes a verdict, since the tier's batched review reads the host's work; the tier is the one
    // the host's brief carried. A procedure host never has a verdict: its close-out row, asked in its place by [`refusal`], stands for it
    if !host.clear
        && !karo_gate_plan::plan::replaces_plan_review(ask.dir, h)
        && super::briefed::tier(ask.root, ask.dir, h).at_builder()
    {
        whys.push(format!("{h}'s section carries no current CLEAR verdict - make decide F={number} T={h}, then its plan review"));
    }
    let line = super::text::task_line("[xX]", h);
    let ticked = tasks.lines().any(|l| line.is_match(l).unwrap_or(false))
        || karo_records::features::tasks::archived(
            &karo_records::features::tasks::done_text(ask.dir)?,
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

// `(refusal, message)`: every reason `make tick` refuses the task, all together, so that a landing is not refused for one reason at a time;
// and what the plan gate says to print. `landed` false leaves out the landed check, which `make land` asks of each task before it lands
// them. The plan gate is asked before the task is even looked up, so a refused tick writes nothing.
//
// # Errors
// A file, a feature's state or the task's start could not be read.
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
    // a task built inside another's section is judged by its host's: the plan gate is asked of the host, and the host's Approach, not a
    // block of its own, must answer for it; [`inside_refusal`] is asked beside the rest
    // PROCESS: TASK_APPROACH_ANSWERED.where_section_owed
    let host = karo_gate_plan::plan::built_inside(dir, task);
    let gated = host.as_ref().map_or(task, |h| h.task.as_str());
    // the plan gate's ask of the task, and its Approach block's, are put off where its section is owed later. They are not asked either at
    // a review tier past the builder's, where no task owes a section and the tier's batched review stands in their place
    // (`karo_gate_plan::plan::tier_review_owed`). The tier is the one the task's brief carried, not the one in force now
    // PROCESS: TASK_APPROACH_ANSWERED.where_section_owed
    let later =
        ask.section == Section::Closing || !super::briefed::tier(root, dir, gated).at_builder();
    // a task whose procedure replaces the plan review is held on its close-out record at every tier, asked here in place of the plan gate
    // and its Approach block, but not at a hand-in, which comes before the close-out. A task built inside such a task's section is held on
    // its host's close-out row, which stands for the CLEAR verdict a procedure task never has
    let closing = if karo_gate_plan::plan::replaces_plan_review(dir, task) {
        Some(task)
    } else {
        Some(gated).filter(|h| *h != task && karo_gate_plan::plan::replaces_plan_review(dir, h))
    };
    let procedure = closing.is_some();
    // PLAN_REVIEW_OK opens it as it opens any row the gate holds, and is recorded
    // PROCESS: `PLAN_REVIEWED_BEFORE_TICK.escape_when_held`
    let (permitted, message) = if procedure {
        if ask.section == Section::Owed {
            karo_gate_plan::plan::procedure_gate_in(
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
        karo_gate_plan::plan::tick_gate_in(dir, root, ask.escaped.as_deref(), gated, ask.shared)
    };
    let plan = dir.join("plan.md");
    // the whole plan, its rolled-over parts too: a section in a part is the task's section, and so is the text of a task's own file
    let plan_text = if karo_records::features::spec_dir::has_plan(dir) {
        if plan.is_file() {
            read_strict(&plan)?;
        }
        karo_records::features::archive::plan_parts::full(dir)
    } else {
        String::new()
    };
    let mut sections = task_sections(&plan_text);
    // a hand-in's tree holds its work alone, and a small change owes no part A and the aims at most; a tick by hand has no such tree
    // a host is closed first in its own hand-in, and its section is then in the open plan no more: read from the host itself, wherever it is
    // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
    let small = !procedure && ask.changed.is_some() && {
        let own = || sections.get(task).map_or("", String::as_str);
        let planned = host.as_ref().map_or_else(own, |h| h.section.as_str());
        karo_gate_plan::plan::small_change(root, planned)
    };
    let section = sections.remove(task);
    let mut whys: Vec<String> = (!permitted)
        .then(|| strip(&message).to_owned())
        .into_iter()
        .collect();
    // the whole open tasks, and the standalone ones, which have no list
    let text = if karo_records::features::spec_dir::has_tasks(dir) {
        crate::open_tasks::whole(dir)?
    } else {
        String::new()
    };
    let asked = [
        match ask.boxes {
            Some(own) => own.refusal(boxes).to_owned(),
            None => crate::project::boxes(root, &text, task)?
                .refusal(boxes)
                .to_owned(),
        },
        waits(root, dir)?,
        ejected_refusal(root, dir, task, ask.repair.as_deref()),
        // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held
        // an open tooling fix holds the tick, but not one landing with this landing's tasks, nor one being worked that this task has no
        // part in; then the hourly checkpoint
        {
            use karo_gate_reviews::reviews::closing::landing;
            let all = [landing::of(dir, &ask.landing), ask.batch.clone()].concat();
            landing::fix_hold_landing(dir, root, &all, &[task.to_owned()])
        },
        karo_gate_checkpoint::checkpoint::hold(root, None),
        // PROCESS: TASK_APPROACH_ANSWERED.answered_before_tick
        // PROCESS: TASK_APPROACH_ANSWERED.where_section_owed
        // PROCESS: TASK_APPROACH_ANSWERED.trigger_answered
        // what a trigger owes is asked at every review tier and of a procedure's task too, part A only where a section is owed; a build
        // half's hand-in is asked neither
        if ask.section == Section::Closing {
            String::new()
        } else {
            let inside = host.as_ref().map(|h| h.task.as_str());
            let part_a = !(later || procedure || small);
            karo_gate_plan::plan::approach_refusal(dir, root, task, inside, part_a)
                .unwrap_or_default()
        },
        // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked
        // every answer, at every review tier and of a procedure's task too: nobody is left to answer once its hand-in is made. A build
        // half's hand-in is asked none, since its closing half hands the task in
        // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed
        if ask.section == Section::Closing && !procedure {
            String::new()
        } else {
            use karo_gate_plan::plan::questions::{aims_refusal, refusal};
            let inside = host.as_ref().map(|h| h.task.as_str());
            let of = if small { aims_refusal } else { refusal };
            let why = of(dir, task, inside, true).unwrap_or_default();
            karo_gate_plan::plan::speed_aims::note_stop(root, dir, task, inside, &why);
            why
        },
        match &host {
            Some(h) => inside_refusal(ask, h, &text, &plan_text)?,
            None => String::new(),
        },
        match &ask.changed {
            Some(changed) => wording::hand_in_refusal(root, dir, task, section.as_deref(), changed),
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
