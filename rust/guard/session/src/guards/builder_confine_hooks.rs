// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
//
// `builder-confine-hooks` (feature 470 T06, part 3 of 451 T302; the GM 2026-11-26, confirming "Every session does indeed have its own
// clone"): A BUILDER WRITES ONLY IN ITS OWN TREE. WHY: a builder's shell is reset to the session's clone between calls, so a relative
// write, or an absolute one copied from the session's paths, lands in the clone, where the landing then finds it uncommitted and
// nobody's - on 2026-11-26, of the eleven landings after builders moved to worktrees, the one that took the dirty-clone path was the
// mistaken T270 landing, whose "uncommitted, nobody's" work was the task's own code.
//
// WHO IS CONFINED: a subagent (a payload with `agent_id`) whose brief - the first row of its own transcript, `l7r_lane::context::brief` -
// holds the `BUILDER-BRIEF` marker `make builder-brief` prints (`l7r_lane::builder_brief::parse`); and the lane runner's HEADLESS
// builder (468 T92, `l7r_lane::context::headless`): a session with `L7R_LANE_AGENT` or `CLAUDE_CODE_CHILD_SESSION` (500 T25) and no
// `agent_id`, the marker in its first prompt. Its tree is the one the pool's
// registry (`l7r_base::builder_pool`, the common git directory of the marker's tree) holds for the marker's feature and any of its
// tasks - never the marker's word alone: a tree released at the hand-in and handed to another task is no longer this builder's. The
// main session, a defined agent and an ad-hoc agent with no marker pass before anything else is read; a brief that will not read, a
// marker whose tree resolves no git directory and a clone with no registry pass (a guard that cannot see the pool does not guess it).
//
// WHAT IS REFUSED: its Edit, Write or `NotebookEdit` of a file, or a Bash command's write (`l7r_tree_walk::tree::written`, the coordinator
// guard's reader: a redirect, `sed -i`, `tee`, `cp`, `mv`, a git write's files, a Python literal; and `stray.rs`, a directory a file
// tool names, 490 T73, and the known start of a path built from what the walk cannot read, 495 T72), outside the places it may write:
// its tree; Claude's scratch (`/tmp/claude-<uid>/...`, the scratchpad); its own tasks' scratch, `/tmp/<feature>-t<n>-*`, the place its
// brief names (497 T81: 87 of 93 refusals outside the tree over 60 tasks were of it, 494 T88), another task's refused; `/tmp/l7r-check`; `/dev` (`/dev/null`); and in the common
// git directory, its handoff and report directories (`l7r-handoffs/`, `l7r-reports/`, which its brief names). The rest of the
// common git directory's tooling state is written by the tooling's own commands (`make task-add`, `make builder-done`), whose writes
// a make recipe makes and no word of the command names, so they pass unseen. The refusal names the tree and, where the file lies in
// another tree (the session's clone, another pool tree), the same path in the builder's own.
//
// A GIT WRITE WHERE GIT RUNS, AND A LINE AFTER A `cd` THAT MAY FAIL (477 T232, `stray.rs`): a git write (`add`, `commit`, `reset`,
// `init` and the rest the walk reads) is judged at the place it changes, and every write after a `cd` whose failure the command
// does not stop (`|| exit 1`) also where the shell stood before it - its reset place, the session's clone.
//
// The escapes, each recorded (`make guard-log GUARD=builder-confine`): `BUILDER_CONFINE_OK="<reason>"` in a Bash command; and a
// line of the BRIEF opening `BUILDER_CONFINE_OK: <reason>` - the dispatching session's grant, since only it can say a builder's job
// lies outside its tree. The Edit and Write tools, which carry no command, have the brief's line alone; it opens the job's shell
// writes too, with no token in the command.
//
// ITS PLAN READ BY `make plan-section` (472 T23, `plan.rs`): its Read, Grep or shell read of a plan file refused, `PLAN_READ_OK`
// the escape.
//
// ITS PLAN REVIEW WAITED ON BY ITS REPLY (477 T413, `sleep.rs`): a Bash call that only sleeps while the review it launched is
// unanswered is refused naming `make wait-reply FORM=plan-review`, `REVIEW_SLEEP_OK` the escape.
//
// ITS LARGE FILES READ BY THEIR PART (499 T20, `whole.rs`): its Read with no range, or a `cat` the call shows, of a file over the
// knob `builder-read-bar` is refused naming the file's bytes and lines and a `grep -n` then `sed -n` read, `WHOLE_READ_OK` the escape.
//
// A LIGHT BUILDER BUILDS NOTHING (497 T09, `light.rs`): cargo, rustc and the make targets that compile are refused in a `light<N>` tree.
// GUARD_EDIT_OK: feature 470 T06 - adding a guard, the builder confinement

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

use l7r_base::builder_pool;
use l7r_base::escape::{enough, escape_or_refuse, Escape};
use l7r_base::layout;
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_lane::builder_brief;
use l7r_lane::context::{brief, builder_transcript};
use l7r_tree_walk::tree::realpath;
use l7r_tree_walk::tree::written::written;

// The guard.
pub const GUARD: Guard = Guard {
    name: "builder-confine-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Edit|Write|NotebookEdit|Read|Grep",
    decide,
};

mod background;
mod light;
mod plan;
mod sleep;
mod stray;
mod whole;

// The escape's token, in a Bash command or opening a line of the brief.
pub(crate) const TOKEN: &str = "BUILDER_CONFINE_OK";

// The places outside its tree any builder may write, by prefix: Claude's own scratch root (the scratchpad lies under it), the
// check scratch the tooling names, and the devices.
const OPEN: [&str; 3] = ["/tmp/claude-", "/tmp/l7r-check", "/dev/"];

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let home = l7r_base::env::opt("HOME").unwrap_or_default();
    let open: Vec<String> = OPEN.iter().map(|p| (*p).to_owned()).collect();
    judge(event, session, &open, &home)
}

// The common git directory's state a builder writes by hand: its handoff and its report (the brief names both).
const STATE_DIRS: [&str; 2] = ["l7r-handoffs", "l7r-reports"];

// A confined builder: its marker, the tree the registry holds for its task (None once released), the common git directory and
// the session's grant from its brief.
struct Builder {
    feature: String,
    task: String,
    tree: Option<PathBuf>,
    common: PathBuf,
    granted: Option<String>,
    plan_granted: Option<String>,
    // the brief's grant of a whole read, and its text, whose named files are read whole (499 T20)
    whole_granted: Option<String>,
    brief: String,
    // the marker's tree, whose `specs/` says which plan sections `make plan-section` prints (472 T23)
    home: PathBuf,
    // its own transcript, where its plan review's launch and notification stand (477 T413)
    own: PathBuf,
}

// The builder behind `input`, or None where the call is no pool builder's or its pool cannot be read.
fn builder(input: &Value) -> Option<Builder> {
    // a subagent's own transcript, or the lane runner's headless builder's session transcript (468 T92)
    let (_, own) = builder_transcript(input, l7r_lane::lane_wake::agent::headless_here())?;
    let text = brief(&own);
    let marker = builder_brief::parse(&text)?;
    let common = layout::common_dir(&marker.tree)?;
    let pool = builder_pool::read_all(&common);
    if pool.is_empty() {
        return None;
    }
    let tasks: Vec<&str> = marker.task.split(',').collect();
    let tree = pool
        .iter()
        .find(|t| {
            t.feature == marker.feature && t.tasks.iter().any(|k| tasks.contains(&k.as_str()))
        })
        .map(|t| realpath(&t.tree));
    let grant = |token: &str| {
        text.lines()
            .find_map(|l| l.trim_start().strip_prefix(token)?.strip_prefix(':'))
            .map(|r| r.trim().to_owned())
            .filter(|r| enough(r))
    };
    Some(Builder {
        feature: marker.feature,
        task: marker.task,
        tree,
        common: realpath(&common),
        granted: grant(TOKEN),
        plan_granted: grant(plan::TOKEN),
        whole_granted: grant(whole::TOKEN),
        brief: text.clone(),
        home: marker.tree,
        own,
    })
}

// The pool tree the builder behind `input` holds, for a guard of its checks (489 T86, `last_run_hooks`): None for any other caller.
// GUARD_EDIT_OK: 489 T86 - a builder's tree read by another guard, no decision changed
pub(crate) fn tree_of(input: &Value) -> Option<PathBuf> {
    caller(input)?.tree
}

// The same, or the tree its brief names once its hand-in released it (497 T14).
// GUARD_EDIT_OK: 497 T14 - a builder's tree read by another guard, no decision changed
pub(crate) fn briefed_tree_of(input: &Value) -> Option<PathBuf> {
    let b = caller(input)?;
    Some(b.tree.unwrap_or(b.home))
}

// The builder whose own call `input` is.
fn caller(input: &Value) -> Option<Builder> {
    if field(input, "agent_id").is_empty() && !l7r_lane::lane_wake::agent::headless_here() {
        return None;
    }
    builder(input)
}

impl Builder {
    // Whether the builder may write `path` (absolute).
    fn may(&self, path: &str, open: &[String]) -> bool {
        let real = realpath(Path::new(path));
        let shown = real.to_string_lossy();
        self.tree.as_ref().is_some_and(|t| real.starts_with(t))
            || open
                .iter()
                .any(|p| path.starts_with(p.as_str()) || shown.starts_with(p.as_str()))
            || STATE_DIRS
                .iter()
                .any(|d| real.starts_with(self.common.join(d)))
            || fresh_mktemp(&real)
            || self.scratch().any(|own| shown.starts_with(&own))
    }

    // The places of its tasks' scratch files (497 T81), judged on the real path, so a link there into a tree is that tree's.
    fn scratch(&self) -> impl Iterator<Item = String> + '_ {
        self.task
            .split(',')
            .map(|t| builder_brief::scratch(&self.feature, t))
    }

    // The same file in its own tree, where `path` lies in another git tree (the session's clone, another pool tree).
    fn in_own(&self, path: &str) -> Option<PathBuf> {
        let tree = self.tree.as_ref()?;
        let real = realpath(Path::new(path));
        let top = real.ancestors().skip(1).find(|a| a.join(".git").exists())?;
        let inner = real.strip_prefix(top).ok()?;
        // the clone's git directory has no counterpart in a linked tree, whose `.git` is a file: the scratchpad is its place
        if inner.starts_with(".git") {
            return None;
        }
        Some(tree.join(inner))
    }

    // The refusal of its reads of the plan files `read`. It states the escape's reason rule (`enough`, both forms) as the
    // escape's own refusal does, or a one-word reason is refused a second time (472 T33, message-check FIDELITY).
    fn plan_refusal(&self, read: &[String]) -> String {
        let first = self.task.split(',').next().unwrap_or_default();
        format!(
            "BLOCKED (builder-confine): read your plan sections with `make plan-section T={first} F={}` (T=D<n> for a decision, CITED=1 for the sections it names), not by reading {}. A section it cannot print: {}=\"<reason>\" in the command, or the brief line `{}: <reason>`, the reason two words or more and eight characters.",
            self.feature,
            read.join(" "),
            plan::TOKEN,
            plan::TOKEN
        )
    }

    // The refusal of the writes `outside`, `shell` whether a Bash command made them and `strayed` whether a git write's place or a
    // line after a `cd` that may fail is among them (477 T232).
    fn refusal(&self, outside: &[String], (shell, strayed): (bool, bool)) -> String {
        let who = format!("{} {}", self.feature, self.task);
        let own = self.scratch().next().unwrap_or_default();
        let mut text = match &self.tree {
            Some(t) => format!(
                "BLOCKED (builder-confine): {who}'s builder writes only in its tree, {}, its scratch files `{own}*`, the scratchpad and its handoff and report directories. Outside it:\n",
                t.display()
            ),
            None => format!(
                "BLOCKED (builder-confine): no pool tree is held for {who} (released at its hand-in?), so its builder writes only its scratch files `{own}*`, the scratchpad and its handoff and report directories. Outside them:\n"
            ),
        };
        // a write to a String cannot fail
        for p in outside {
            let _ = write!(text, "  {p}");
            if let Some(own) = self.in_own(p) {
                let _ = write!(text, "  -> write {}", own.display());
            }
            text.push('\n');
        }
        if let (true, Some(t)) = (shell, &self.tree) {
            let _ = writeln!(
                text,
                "A builder's shell is reset to the session's clone each call: run `cd {} && <command>` in the same command.",
                t.display()
            );
        }
        if shell && strayed {
            text.push_str("A git write lands where git runs, and a line after a `cd` that may fail runs where the shell stood: give git `git -C <dir>`, and make a `cd` sure as `mkdir -p <dir> && cd <dir> || exit 1`.\n");
        }
        let _ = write!(
            text,
            "Only where the job truly lies outside: {TOKEN}=\"<reason>\" in the command, or the dispatching session's brief line `{TOKEN}: <reason>` for the Edit and Write tools, the reason two words or more and eight characters."
        );
        text
    }
}

// Whether `real` lies in a place `mktemp` makes fresh - the walk places `$(mktemp -d)` at its template, `tmp.XXXXXXXXXX` or the
// command's own, mktemp's at least three trailing `X`s kept - with no git tree above it: a fixture's directory no tree holds. The
// replay of 2026-12-01's 260 builders (470 T06's closing half) found two of its six refusals were such fixtures; one made inside a
// tree (`mktemp -d -p <clone>`) dirties that tree and stays refused.
fn fresh_mktemp(real: &Path) -> bool {
    real.ancestors()
        .find(|a| {
            a.file_name()
                .is_some_and(|n| n.to_string_lossy().ends_with("XXX"))
        })
        .and_then(Path::parent)
        .is_some_and(|above| !above.ancestors().any(|a| a.join(".git").exists()))
}

// The verdict on `event`, the places outside a builder's tree it may write given by prefix in `open` (the tests' seam: a fixture
// lies under `TMPDIR`, which may itself lie in Claude's scratch).
pub(crate) fn judge(event: &Event, session: &Session, open: &[String], home: &str) -> Vec<Answer> {
    let said = confine(event, session, open, home);
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    // 497 T09: a light builder's call that builds
    if said.is_empty() && event.tool() == "Bash" {
        if let Some(refused) = light_verdict(event, session, field(input, "command")) {
            return refused;
        }
    }
    // 477 T413: a call that only sleeps while its plan review is unanswered waits on the reply instead
    if said.is_empty() && event.tool() == "Bash" && sleep::only_sleeps(field(input, "command")) {
        if let Some(refused) = sleep_verdict(event, session, field(input, "command")) {
            return refused;
        }
    }
    // 468 T263: a call the confinement lets through, a builder's long make in the background, runs in the foreground
    match background::long(input).filter(|_| said.is_empty() && event.tool() == "Bash") {
        Some(target) if builder(&event.input).is_some() => {
            log::fire(
                "builder-confine",
                "rewrote",
                &target,
                "background-make",
                &event.input,
                session,
            );
            background::rewrite(input, &target)
        }
        _ => said,
    }
}

// The refusal of a light builder's call `cmd` that builds (497 T09); None passes it.
fn light_verdict(event: &Event, session: &Session, cmd: &str) -> Option<Vec<Answer>> {
    let what = light::builds(cmd)?;
    let tree = tree_of(&event.input).filter(|t| builder_pool::is_light(t))?;
    log::fire(
        "builder-confine",
        "blocked",
        &what,
        "light-build",
        &event.input,
        session,
    );
    Some(vec![Answer::Refuse(light::refusal(&what, &tree))])
}

// The refusal of a builder's call `cmd` that only sleeps while the plan review it launched is unanswered (477 T413); None passes it.
fn sleep_verdict(event: &Event, session: &Session, cmd: &str) -> Option<Vec<Answer>> {
    let b = builder(&event.input)?;
    let review = crate::guards::builder_stop_hooks::review_in_flight(&b.own)?;
    let record = |what: &str, detail: &str, rule: &str| {
        let detail: String = detail.chars().take(400).collect();
        log::fire(
            "builder-confine",
            what,
            &detail,
            rule,
            &event.input,
            session,
        );
    };
    match escape_or_refuse(cmd, sleep::TOKEN) {
        Escape::Escaped(why) => {
            record("escaped", &why, "review-sleep-ok");
            None
        }
        Escape::Refused(text) => {
            record("blocked", cmd, "REVIEW_SLEEP_OK-no-reason");
            Some(vec![Answer::Refuse(text)])
        }
        Escape::None => {
            record("blocked", cmd, "review-sleep");
            let who = format!("{} {}", b.feature, b.task);
            Some(vec![Answer::Refuse(sleep::refusal(
                &who,
                review.output.as_deref(),
            ))])
        }
    }
}

// The confinement's verdict on `event`: its writes and its plan reads.
fn confine(event: &Event, session: &Session, open: &[String], home: &str) -> Vec<Answer> {
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let shell = event.tool() == "Bash";
    let cmd = field(input, "command");
    // the cheap screen: no subagent, and no session the lane's runner or another session started (468 T92's headless builder, 500
    // T25's child session), reads no file
    if field(&event.input, "agent_id").is_empty() && !l7r_lane::lane_wake::agent::headless_here() {
        return Vec::new();
    }
    let read = plan::read(event.tool(), input);
    if !read.is_empty() {
        if let Some(refused) = plan_verdict(event, session, cmd, &read) {
            return refused;
        }
    }
    // 499 T20: a whole read of a large file
    let whole = whole::read(event.tool(), input, field(&event.input, "cwd"));
    if !whole.is_empty() {
        if let Some(refused) = whole_verdict(event, session, cmd, &whole) {
            return refused;
        }
    }
    let file = Some(field(input, "file_path"))
        .filter(|p| !p.is_empty())
        .unwrap_or(field(input, "notebook_path"));
    // ...nor a read, nor a call that writes nothing
    if matches!(event.tool(), "Read" | "Grep")
        || (shell && cmd.is_empty())
        || (!shell && !file.starts_with('/'))
    {
        return Vec::new();
    }
    let Some(b) = builder(&event.input) else {
        return Vec::new();
    };
    let record = |what: &str, detail: &str, rule: &str| {
        let detail: String = detail.chars().take(400).collect();
        log::fire(
            "builder-confine",
            what,
            &detail,
            rule,
            &event.input,
            session,
        );
    };
    let (mut paths, (strays, begun)) = if shell {
        let dir = field(&event.input, "cwd");
        (written(cmd, dir, home), stray::stray(cmd, dir, home))
    } else {
        (vec![file.to_owned()], (Vec::new(), Vec::new()))
    };
    // 477 T232: a git write's place, and where a write lands had a `cd` before it failed
    let strayed = strays.iter().any(|p| !b.may(p, open));
    // 495 T72: and a write whose path is known only in part, by its start
    for p in strays.into_iter().chain(begun) {
        if !paths.contains(&p) {
            paths.push(p);
        }
    }
    let outside: Vec<String> = paths.into_iter().filter(|p| !b.may(p, open)).collect();
    if outside.is_empty() {
        return Vec::new();
    }
    if shell {
        match escape_or_refuse(cmd, TOKEN) {
            Escape::Escaped(why) => {
                record("escaped", &why, "builder-confine-ok");
                return Vec::new();
            }
            Escape::Refused(text) => {
                record("blocked", cmd, "BUILDER_CONFINE_OK-no-reason");
                return vec![Answer::Refuse(text)];
            }
            Escape::None => {}
        }
    }
    if let Some(why) = &b.granted {
        record(
            "escaped",
            &format!("{}: {why}", outside.join(" ")),
            "brief-grant",
        );
        return Vec::new();
    }
    record("blocked", &outside.join(" "), "outside-tree");
    vec![Answer::Refuse(b.refusal(&outside, (shell, strayed)))]
}

// The refusal of a builder's call that reads the plan files `read` (472 T23); None sends it on to the write check, so a read
// `make plan-section` does not serve, or one escaped, is no pass for the same command's writes.
fn plan_verdict(
    event: &Event,
    session: &Session,
    cmd: &str,
    read: &[String],
) -> Option<Vec<Answer>> {
    let b = builder(&event.input)?;
    // only where plan-section prints one of its sections from that file
    let tasks: Vec<&str> = b.task.split(',').collect();
    let read: Vec<String> = read
        .iter()
        .filter(|p| plan::served(p, &b.home, &b.feature, &tasks))
        .cloned()
        .collect();
    if read.is_empty() {
        return None;
    }
    let record = |what: &str, detail: &str, rule: &str| {
        let detail: String = detail.chars().take(400).collect();
        log::fire(
            "builder-confine",
            what,
            &detail,
            rule,
            &event.input,
            session,
        );
    };
    if event.tool() == "Bash" {
        match escape_or_refuse(cmd, plan::TOKEN) {
            Escape::Escaped(why) => {
                record("escaped", &why, "plan-read-ok");
                return None;
            }
            Escape::Refused(text) => {
                record("blocked", cmd, "PLAN_READ_OK-no-reason");
                return Some(vec![Answer::Refuse(text)]);
            }
            Escape::None => {}
        }
    } else if let Some(why) = &b.plan_granted {
        record(
            "escaped",
            &format!("{}: {why}", read.join(" ")),
            "brief-plan-grant",
        );
        return None;
    }
    record("blocked", &read.join(" "), "plan-read");
    Some(vec![Answer::Refuse(b.plan_refusal(&read))])
}

// The refusal of a builder's call that reads the files `read` whole (499 T20), those over the bar; None sends it on, so an escaped
// read is no pass for the same command's writes.
fn whole_verdict(
    event: &Event,
    session: &Session,
    cmd: &str,
    read: &[PathBuf],
) -> Option<Vec<Answer>> {
    let b = builder(&event.input)?;
    let bar = l7r_lane::tiers::read_bar(&b.common)?;
    let over: Vec<(PathBuf, u64, usize)> = read
        .iter()
        .filter_map(|p| {
            whole::over(p, bar, &b.brief).map(|(bytes, lines)| (p.clone(), bytes, lines))
        })
        .collect();
    if over.is_empty() {
        return None;
    }
    let shown: Vec<String> = over.iter().map(|o| o.0.display().to_string()).collect();
    let record = |what: &str, detail: &str, rule: &str| {
        let detail: String = detail.chars().take(400).collect();
        log::fire(
            "builder-confine",
            what,
            &detail,
            rule,
            &event.input,
            session,
        );
    };
    let shell = event.tool() == "Bash";
    if shell {
        match escape_or_refuse(cmd, whole::TOKEN) {
            Escape::Escaped(why) => {
                record("escaped", &why, "whole-read-ok");
                return None;
            }
            Escape::Refused(text) => {
                record("blocked", cmd, "WHOLE_READ_OK-no-reason");
                return Some(vec![Answer::Refuse(text)]);
            }
            Escape::None => {}
        }
    } else if let Some(why) = &b.whole_granted {
        record(
            "escaped",
            &format!("{}: {why}", shown.join(" ")),
            "brief-whole-grant",
        );
        return None;
    }
    record("blocked", &shown.join(" "), "whole-read");
    Some(vec![Answer::Refuse(whole::refusal(&over, bar, shell))])
}

#[cfg(test)]
pub(crate) mod tests;
