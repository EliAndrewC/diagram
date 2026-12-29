// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
//
// A BUILDER WRITES ONLY IN ITS OWN TREE. Its shell is reset to the session's clone between calls, so a relative write, or an absolute one
// copied from the session's paths, lands in that clone. The builder's tree then lacks its own work, and a landing meets the work in the
// clone as an uncommitted change that is nobody's.
//
// WHO IS CONFINED: a subagent (a payload with `agent_id`) whose brief, the first row of its own transcript (`karo_lane_facts::context::brief`),
// holds the `BUILDER-BRIEF` marker `make builder-brief` prints (`karo_lane_facts::builder_brief::parse`); and a headless builder
// (`karo_lane_facts::context::headless`), which has no `agent_id`: a session that the lane's runner or another session started, with the marker
// in its first prompt. Its tree is the one the pool's registry (`karo_text::builder_pool`, in the common git directory of the marker's
// tree) holds for the marker's feature and any of its tasks. The marker's word alone is not enough: a tree released at the hand-in and
// handed to another task is no longer this builder's. The main session and an agent with no marker pass. So do a brief that cannot be
// read, a marker whose tree has no git directory and a clone with no registry: a guard that cannot see the pool does not guess at it.
//
// WHAT IS REFUSED: a write outside the places the builder may write, by the Edit, Write or `NotebookEdit` tool or by a Bash command.
// What a command writes is read by `karo_tree_walk::tree::written`, as the coordinator's guard reads it (a redirect, `sed -i`, `tee`,
// `cp`, `mv`, a git write's files, a Python literal). `stray.rs` adds a directory that a file tool names, and the known start of a path
// the walk can read only in part. The places it may write:
// - its tree;
// - Claude's scratch (`/tmp/claude-<uid>/...`, the scratchpad), `/tmp/karo-check` and `/dev` (`/dev/null`);
// - its own tasks' scratch files, `/tmp/<feature>-t<n>-*`, which its brief names, `/tmp/<feature>-t<n>.*` too, and no other task's;
// - their large scratch, by the same name on the external drive, `/ext/builds/scratch/<feature>-t<n>-*`, and on the repository's own disk,
//   `<common git directory>/karo-tmp-kept/builders/<feature>-t<n>-*` (`builder_brief::large_scratch_homes`);
// - the build folder of a copy of the tree it made there, `~/.cache/l7r-cargo-target/<feature>-t<n>-*`, named for the copy;
// - a directory `mktemp` makes, where no git tree holds it;
// - its handoff and report directories in the common git directory (`karo-handoffs/`, `karo-reports/`), which its brief names.
// The rest of the common git directory is written by the tooling's own commands (`make task-add`, `make builder-done`). A make recipe
// makes those writes and no word of the command names them, so they pass unseen. The refusal names the builder's tree and, where the file
// lies in another tree (the session's clone, another pool tree), the same path in the builder's own.
//
// A GIT WRITE WHERE GIT RUNS, AND A LINE AFTER A `cd` THAT MAY FAIL (`stray.rs`): a git write (`add`, `commit`, `reset`, `init` and the
// rest the walk reads) is judged at the place it changes. Every write after a `cd` whose failure the command does not stop (`|| exit 1`)
// is judged also where the shell stood before that `cd`: for the first `cd`, the session's clone.
//
// The escapes, each recorded (`make guard-log GUARD=builder-confine`): `BUILDER_CONFINE_OK="<reason>"` in a Bash command, and a line of
// the BRIEF opening `BUILDER_CONFINE_OK: <reason>`. The second is the dispatching session's grant, since only it can say that a builder's
// job lies outside its tree. The Edit and Write tools carry no command, so they have the brief's line alone; that line opens the job's
// shell writes too, with no token in the command.
//
// What else is asked of a builder's call, each in its own file:
// - `plan.rs`: it reads its plan by `make plan-section`, the escape `PLAN_READ_OK`.
// - `sleep.rs`: it waits on its plan review by the reply and not by a sleep, the escape `REVIEW_SLEEP_OK`.
// - `wait.rs`: a runner-started builder's wait ends before its prompt cache does.
// - `whole.rs`: its reads of files together stay under the knob `builder-read-bar`, the escape `WHOLE_READ_OK`.
// - `trial.rs`: a speed-up's timed trials, and any task's replays over past cases, take 10 minutes in all, the escape `TRIAL_OK`.
// - `light.rs`: in a light tree (`light<N>`) it runs nothing that compiles.
// - `background.rs`: its long make runs in the foreground.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

use karo_base::escape::{enough, escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_lane_facts::builder_brief;
use karo_lane_facts::{context::brief, context::builder_transcript};
use karo_os::log;
use karo_os::session::Session;
use karo_text::builder_pool;
use karo_text::layout;
use karo_tree_walk::tree::realpath;
use karo_tree_walk::tree::written::written;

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
mod trial;
mod wait;
mod whole;

// The escape's token, in a Bash command or opening a line of the brief.
pub(crate) const TOKEN: &str = "BUILDER_CONFINE_OK";

// The places outside its tree any builder may write, by prefix: Claude's own scratch root (the scratchpad lies under it), the
// check scratch the tooling names, and the devices.
const OPEN: [&str; 3] = ["/tmp/claude-", "/tmp/karo-check", "/dev/"];

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let home = karo_text::env::opt("HOME").unwrap_or_default();
    let open: Vec<String> = OPEN.iter().map(|p| (*p).to_owned()).collect();
    judge(event, session, &open, &home)
}

// The common git directory's state a builder writes by hand: its handoff and its report (the brief names both).
const STATE_DIRS: [&str; 2] = ["karo-handoffs", "karo-reports"];

// A confined builder: its marker, the tree the registry holds for its task (None once released), the common git directory and
// the session's grant from its brief.
struct Builder {
    feature: String,
    task: String,
    tree: Option<PathBuf>,
    common: PathBuf,
    granted: Option<String>,
    plan_granted: Option<String>,
    // the brief's grant of a whole read, and its text, which orders some files read whole (`whole.rs`'s `ORDERED`)
    whole_granted: Option<String>,
    brief: String,
    // the marker's tree, whose `specs/` says which plan sections `make plan-section` prints
    home: PathBuf,
    // its own transcript, where its plan review's launch and notification stand
    own: PathBuf,
}

// The builder behind `input`, or None where the call is no pool builder's or its pool cannot be read.
fn builder(input: &Value) -> Option<Builder> {
    // a subagent's own transcript, or a headless builder's session transcript
    let (_, own) = builder_transcript(input, karo_lane_facts::agent::headless_here())?;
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
            .filter_map(|l| l.trim_start().strip_prefix(token)?.strip_prefix(':'))
            .map(|r| r.trim().to_owned())
            .find(|r| enough(r))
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

// The pool tree the builder behind `input` holds, for a guard of its checks (`last_run_hooks`): None for any other caller.
pub(crate) fn tree_of(input: &Value) -> Option<PathBuf> {
    caller(input)?.tree
}

// The same, or the tree its brief names once its hand-in released it.
pub(crate) fn briefed_tree_of(input: &Value) -> Option<PathBuf> {
    let b = caller(input)?;
    Some(b.tree.unwrap_or(b.home))
}

// The builder whose own call `input` is.
fn caller(input: &Value) -> Option<Builder> {
    if field(input, "agent_id").is_empty() && !karo_lane_facts::agent::headless_here() {
        return None;
    }
    builder(input)
}

impl Builder {
    // Whether the builder may write `path` (absolute).
    fn may(&self, path: &str, open: &[String], home: &str) -> bool {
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
            // the folder of the large scratch, made where the sweep left none; one that stands holds other tasks' too
            || (builder_brief::large_scratch_homes(&self.common).contains(&real) && !real.exists())
            || self
                .scratch()
                .chain(self.large_scratch())
                .chain(self.scratch_builds(home))
                .any(|own| names_task(&shown, &own))
    }

    // The places of its tasks' scratch files. `may` compares the real path with them, so a link there that leads into a tree counts as that
    // tree's.
    fn scratch(&self) -> impl Iterator<Item = String> + '_ {
        self.task
            .split(',')
            .map(|t| builder_brief::scratch(&self.feature, t))
    }

    // The places of their large scratch, the one a new file goes to first.
    fn large_scratch(&self) -> impl Iterator<Item = String> + '_ {
        let homes = builder_brief::large_scratch_homes(&self.common);
        homes.into_iter().flat_map(move |home| {
            self.scratch()
                .map(move |own| own.replacen("/tmp", &home.to_string_lossy(), 1))
        })
    }

    // The build folders of the copies of its tree, under the account's `home`.
    fn scratch_builds<'a>(&'a self, home: &'a str) -> impl Iterator<Item = String> + 'a {
        self.task
            .split(',')
            .map(move |t| builder_brief::scratch_build(home, &self.feature, t))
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

    // The refusal of its reads of the plan files `read`. It states the escape's reason rule (`enough`, both forms) as the escape's own
    // refusal does, or a one-word reason is refused a second time.
    fn plan_refusal(&self, read: &[String]) -> String {
        let first = self.task.split(',').next().unwrap_or_default();
        format!(
            "BLOCKED (builder-confine): read your plan sections with `make plan-section T={first} F={}` (T=D<n> a decision, CITED=1 those it names), not {}. One it cannot print: {}=\"<reason: 2+ words, 8+ characters>\" in the command, or `{}: <reason>` in the brief.",
            self.feature,
            read.join(" "),
            plan::TOKEN,
            plan::TOKEN
        )
    }

    // The refusal of the writes `outside`: `shell` says whether a Bash command made them, and `strayed` whether a git write's place or a
    // line after a `cd` that may fail is among them.
    fn refusal(&self, outside: &[String], (shell, strayed): (bool, bool)) -> String {
        let who = format!("{} {}", self.feature, self.task);
        let own = self.scratch().next().unwrap_or_default();
        let large = self.large_scratch().next().unwrap_or_default();
        let mut text = match &self.tree {
            Some(t) => format!(
                "BLOCKED (builder-confine): {who}'s builder writes only in {}, `{own}*` (large scratch `{large}*`), the scratchpad and its handoff and report directories. Outside:\n",
                t.display()
            ),
            None => format!(
                "BLOCKED (builder-confine): no pool tree is held for {who} (released at its hand-in?), so its builder writes only `{own}*` (large scratch `{large}*`), the scratchpad and its handoff and report directories. Outside:\n"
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
                "The shell is reset each call: `cd {} && <command>` in the same command.",
                t.display()
            );
        }
        if shell && strayed {
            text.push_str("For git, `git -C <dir>`; for a `cd` that may fail, `mkdir -p <dir> && cd <dir> || exit 1`.\n");
        }
        let _ = write!(
            text,
            "Truly outside: {TOKEN}=\"<reason: 2+ words, 8+ characters>\" in the command, or `{TOKEN}: <reason>` in the brief for Edit and Write."
        );
        text
    }
}

// Whether `path` opens with the scratch name `own` (`/tmp/497-t81-`), or with another mark in place of its last hyphen (`/tmp/497-t81.pl`),
// which the landing's sweep takes for the task's as well; a letter or a digit there is another name.
fn names_task(path: &str, own: &str) -> bool {
    path.strip_prefix(own.trim_end_matches('-'))
        .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
}

// Whether `real` lies in a place `mktemp` makes fresh, with no git tree above it. The walk places `$(mktemp -d)` at its template,
// `tmp.XXXXXXXXXX` or the command's own, whose three or more trailing `X`s are kept. A test fixture made there is in nobody's tree; one
// made inside a tree (`mktemp -d -p <clone>`) dirties that tree and stays refused.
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
    // a light builder's call that builds
    if said.is_empty() && event.tool() == "Bash" {
        if let Some(refused) = light_verdict(event, session, field(input, "command")) {
            return refused;
        }
    }
    // a call that only sleeps while its plan review is unanswered waits on the reply instead
    if said.is_empty() && event.tool() == "Bash" && sleep::only_sleeps(field(input, "command")) {
        if let Some(refused) = sleep_verdict(event, session, field(input, "command")) {
            return refused;
        }
    }
    if said.is_empty() && event.tool() == "Bash" {
        if let Some(refused) = trial_verdict(event, session, field(input, "command")) {
            return refused;
        }
    }
    if !said.is_empty() || event.tool() != "Bash" {
        return said;
    }
    // a call the confinement lets through, a builder's long make in the background, runs in the foreground
    let long = background::long(input).filter(|_| builder(&event.input).is_some());
    // PROCESS: AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed
    // a runner-started builder's wait, one the move to the foreground makes among them, ends before its prompt cache does
    let waited = match &long {
        Some(t) if t == "lint-fix" => None,
        _ => held_wait(event, input, long.is_some()),
    };
    if let Some(wait::Held::Refused(ends)) = waited {
        let rules = ["long-wait-ok", "BUILDER_CONFINE_OK-no-reason", "long-wait"];
        let call = (field(input, "command"), TOKEN);
        return unless_escaped(event, session, call, rules, wait::refusal(ends)).unwrap_or(said);
    }
    let cut = match waited {
        Some(wait::Held::Cut(ms)) => Some(ms),
        _ => None,
    };
    match (long, cut) {
        (Some(target), _) => {
            fired(event, session, &target, "background-make");
            background::rewrite(input, &target, cut.unwrap_or(background::TIMEOUT_MS))
        }
        (None, Some(ms)) => {
            fired(event, session, &ms.to_string(), "wait-cut");
            wait::rewrite(input, ms)
        }
        (None, None) => said,
    }
}

// The rewrite of rule `rule`, recorded.
fn fired(event: &Event, session: &Session, what: &str, rule: &str) {
    log::fire(
        "builder-confine",
        "rewrote",
        what,
        rule,
        &event.input,
        session,
    );
}

// What a runner-started builder's call gets for its wait (`wait.rs`); `moved`: it is about to run in the foreground.
fn held_wait(event: &Event, input: &Value, moved: bool) -> Option<wait::Held> {
    if !field(&event.input, "agent_id").is_empty()
        || !karo_lane_facts::agent::headless_here()
        || (!moved && input.get("run_in_background") == Some(&Value::Bool(true)))
    {
        return None;
    }
    let mut call = input.clone();
    if moved {
        call["timeout"] = Value::from(background::TIMEOUT_MS);
    }
    let b = builder(&event.input)?;
    let id = field(&event.input, "tool_use_id");
    wait::held(&call, id, &b.own, karo_os::iso::now())
}

// The refusal of a light builder's call `cmd` that builds; None passes it.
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

// PROCESS: `NO_POLLING.review_waited_by_reply`
// The refusal of a builder's call `cmd` that only sleeps while the plan review it launched is unanswered; None passes it.
fn sleep_verdict(event: &Event, session: &Session, cmd: &str) -> Option<Vec<Answer>> {
    let b = builder(&event.input)?;
    let review = crate::guards::builder_stop_hooks::review_in_flight(&b.own)?;
    let who = format!("{} {}", b.feature, b.task);
    let text = sleep::refusal(&who, review.output.as_deref());
    let rules = [
        "review-sleep-ok",
        "REVIEW_SLEEP_OK-no-reason",
        "review-sleep",
    ];
    unless_escaped(event, session, (cmd, sleep::TOKEN), rules, text)
}

// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out
// The refusal of a builder's timed trial or replay `cmd` once those it is held to have taken their minutes; None passes it.
fn trial_verdict(event: &Event, session: &Session, cmd: &str) -> Option<Vec<Answer>> {
    if !trial::may_count(cmd) {
        return None;
    }
    let b = caller(&event.input)?;
    let held = trial::held(&b.home, &b.feature, &b.task)?;
    let spent = trial::minutes(&b.own, held, cmd, (&b.feature, &b.task))
        .filter(|m| *m > trial::MOST_MIN)?;
    let text = trial::refusal(&format!("{} {}", b.feature, b.task), held, spent);
    let rules = ["trial-ok", "TRIAL_OK-no-reason", "trial-minutes"];
    unless_escaped(event, session, (cmd, trial::TOKEN), rules, text)
}

// The refusal `text` of the call `cmd`, unless its escape `token` passes it, recorded under `rules`: the escape's, a bare token's and the
// refusal's own.
fn unless_escaped(
    event: &Event,
    session: &Session,
    (cmd, token): (&str, &str),
    [passed, bare, rule]: [&str; 3],
    text: String,
) -> Option<Vec<Answer>> {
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
    match escape_or_refuse(cmd, token) {
        Escape::Escaped(why) => {
            // ESCAPE RECORDED HERE: REVIEW_SLEEP_OK, TRIAL_OK, BUILDER_CONFINE_OK
            record("escaped", &why, passed);
            None
        }
        Escape::Refused(text) => {
            record("blocked", cmd, bare);
            Some(vec![Answer::Refuse(text)])
        }
        Escape::None => {
            record("blocked", cmd, rule);
            Some(vec![Answer::Refuse(text)])
        }
    }
}

// The verdict on `event`'s reads, of plan files and of files over the bar, and on its writes.
fn confine(event: &Event, session: &Session, open: &[String], home: &str) -> Vec<Answer> {
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let shell = event.tool() == "Bash";
    let cmd = field(input, "command");
    // the cheap screen: neither a subagent nor a session the lane's runner or another session started, so no file is read
    if field(&event.input, "agent_id").is_empty() && !karo_lane_facts::agent::headless_here() {
        return Vec::new();
    }
    let read = plan::read(event.tool(), input);
    if !read.is_empty() {
        if let Some(refused) = plan_verdict(event, session, cmd, &read) {
            return refused;
        }
    }
    // the call's reads of files, together over the bar
    let whole = whole::read(event.tool(), input, field(&event.input, "cwd"));
    if !whole.is_empty() {
        if let Some(refused) = whole_verdict(event, session, cmd, &whole) {
            return refused;
        }
    }
    let file = Some(field(input, "file_path"))
        .filter(|p| !p.is_empty())
        .unwrap_or(field(input, "notebook_path"));
    // a read is judged above, and a call that names no file to write has nothing left to judge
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
    // a git write's place, and for every write after a `cd`, the place it would land if that `cd` failed
    let strayed = strays.iter().any(|p| !b.may(p, open, home));
    // and a write whose path is known only in part, by its start
    for p in strays.into_iter().chain(begun) {
        if !paths.contains(&p) {
            paths.push(p);
        }
    }
    let outside: Vec<String> = paths
        .into_iter()
        .filter(|p| !b.may(p, open, home))
        .collect();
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

// The refusal of a builder's call that reads the plan files `read`. None sends the call on to the write check, so a read that
// `make plan-section` does not serve, or an escaped one, is no pass for the same command's writes.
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

// The refusal of a builder's call whose reads `read` print more than the bar together. None sends it on, so an escaped read is no pass
// for the same command's writes.
fn whole_verdict(
    event: &Event,
    session: &Session,
    cmd: &str,
    read: &[(PathBuf, whole::Part)],
) -> Option<Vec<Answer>> {
    let b = builder(&event.input)?;
    let bar = whole::bar_at(
        karo_lane::tiers::read_bar(&b.common)?,
        &b.own,
        karo_lane_facts::knobs::context_cap_at(&b.home),
    );
    let over = whole::over(read, bar, &b.brief);
    if over.is_empty() {
        return None;
    }
    let shown: Vec<String> = over.iter().map(|f| f.path.display().to_string()).collect();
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
