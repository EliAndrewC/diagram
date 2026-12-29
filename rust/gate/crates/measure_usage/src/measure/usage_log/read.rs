// THE TRANSCRIPTS A TASK'S USAGE LINE IS READ FROM: which are the task's ([`Index`]), and what each holds ([`read`]) - its model turns,
// their tokens and tool calls, and when each call began and ended.
//
// A TASK'S are every transcript under `~/.claude/projects/-diagram*` whose prompt carries the task's `BUILDER-BRIEF` marker, or opens
// `CLOSE-OUT <feature> <task>` (its close-out's agents, `.claude/workflows/close-out.js`), and every agent under one of them. A prompt
// is every text before the first answer: a workflow's agent gets the user's request first and its own task second.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use l7r_base::soft_cap::object;
use l7r_lane_facts::{builder_brief, builder_brief::Marker};
use serde_json::{json, Value};

use super::super::events::ts;
use super::rule_block::on_block;

// How many of a transcript's rows are read for its prompt. GUESS, a margin: a headless session's prompt comes after six rows, and a
// workflow agent's second text follows its first.
// PROCESS: NONE (a record's reading, no process decision)
const OPENING: usize = 24;
// A close-out's agent's first words.
const CLOSE_OUT: &str = "CLOSE-OUT ";

// Whose transcript one is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Head {
    Builder(Marker),
    // The feature's number, the task and the step (its ident first).
    CloseOut(String, String, String),
    Other,
}

// Every transcript of the project, each with its head.
pub struct Index {
    pub all: Vec<(PathBuf, Head)>,
}

// One transcript of a task's.
#[derive(Debug, Clone)]
pub struct Agent {
    pub head: Head,
    // Its `.meta.json`'s type; a session of its own has none, and is a `builder` where its brief says so.
    pub kind: String,
    // The session whose hooks write its calls' `Phase` lines.
    pub sid: String,
    pub turns: Vec<Turn>,
    pub calls: Vec<Call>,
}

// One model call, its streamed rows folded by message id, each figure its largest.
#[derive(Debug, Clone, Default)]
pub struct Turn {
    pub id: String,
    // What it answered: the last prompt or tool result before it.
    pub from: f64,
    // Its first row and its last.
    pub at: f64,
    pub to: f64,
    pub model: String,
    pub tok: Tok,
    // Its tool calls: the name, and the command, the path or nothing.
    pub uses: Vec<(String, String)>,
    // How many of its calls were for the six questions on a process change, one that wrote more counted by its part ([`super::rule_block::on_block`]).
    pub block: f64,
    // Whether a result it answered was a refused or failed call's, a wait not over ([`still_waited`]) being none.
    pub after_red: bool,
}

// A tool call.
#[derive(Debug, Clone, Default)]
pub struct Call {
    // The id its `PreToolUse` line carries too.
    pub id: String,
    pub tool: String,
    pub command: String,
    // When its message was sent, until [`super::phases::Logged::started`] sets it to when the call began.
    pub t0: f64,
    // When its result came; none while it runs.
    pub t1: Option<f64>,
    // Whether its result said that the task's hand-in finished: the `make builder-done` itself, or the read of its output where the
    // harness had moved it to the background.
    pub handed_in: bool,
}

// Tokens by kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tok {
    pub fresh: i64,
    pub cache_write: i64,
    pub cache_read: i64,
    pub output: i64,
}

impl Tok {
    fn of(usage: &Value) -> Self {
        let n = |k: &str| usage[k].as_i64().unwrap_or(0);
        Self {
            fresh: n("input_tokens"),
            cache_write: n("cache_creation_input_tokens"),
            cache_read: n("cache_read_input_tokens"),
            output: n("output_tokens"),
        }
    }

    #[must_use]
    pub fn plus(self, o: Self) -> Self {
        Self {
            fresh: self.fresh + o.fresh,
            cache_write: self.cache_write + o.cache_write,
            cache_read: self.cache_read + o.cache_read,
            output: self.output + o.output,
        }
    }

    fn most(self, o: Self) -> Self {
        Self {
            fresh: self.fresh.max(o.fresh),
            cache_write: self.cache_write.max(o.cache_write),
            cache_read: self.cache_read.max(o.cache_read),
            output: self.output.max(o.output),
        }
    }

    #[must_use]
    pub fn total(self) -> i64 {
        self.fresh + self.cache_write + self.cache_read + self.output
    }
}

// A feature's number, as a marker, a close-out and a log line may each spell it.
pub fn number(feature: &str) -> &str {
    feature.split('-').next().unwrap_or_default()
}

// A message's texts, its tool blocks left out.
fn texts(message: &Value) -> Vec<&str> {
    match &message["content"] {
        Value::String(t) => vec![t],
        Value::Array(blocks) => blocks.iter().filter_map(|b| b["text"].as_str()).collect(),
        _ => Vec::new(),
    }
}

// Whose `text` is: a marker on a line of its own, or a first line that opens [`CLOSE_OUT`] (the second, past a stand-in's `Read
// .claude/agents/...`), so a prompt that only quotes one is no close-out's.
fn head_of(text: &str) -> Option<Head> {
    if let Some(m) = builder_brief::parse(text) {
        return Some(Head::Builder(m));
    }
    let line = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(3)
        .find_map(|l| l.strip_prefix(CLOSE_OUT))?;
    let mut words = line.splitn(3, ' ').map(str::to_owned);
    let (feature, task) = (words.next()?, words.next()?);
    Some(Head::CloseOut(
        number(&feature).to_owned(),
        task,
        words.next().unwrap_or_default(),
    ))
}

// Whether a transcript's row, not yet parsed, may hold a head ([`head_of`]) or be the first answer, where the reading ends. The rest, long
// rows of instructions among them, are passed over unparsed: a sweep reads the opening of every transcript since its task began.
fn may_tell(row: &str) -> bool {
    ["assistant", builder_brief::MARKER, CLOSE_OUT]
        .iter()
        .any(|word| row.contains(word))
}

// The head of the transcript at `path`, from its texts before the first answer.
fn head(path: &Path) -> Head {
    let Ok(file) = std::fs::File::open(path) else {
        return Head::Other;
    };
    BufReader::new(file)
        .lines()
        .take(OPENING)
        .map_while(Result::ok)
        .filter(|l| may_tell(l))
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .take_while(|r| r["type"] != "assistant")
        .find_map(|r| texts(&r["message"]).into_iter().find_map(head_of))
        .unwrap_or(Head::Other)
}

// Every `.jsonl` under `dir` last written at or after `since`.
fn walk(dir: &Path, since: f64, out: &mut Vec<PathBuf>) {
    for path in std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
    {
        if path.is_dir() {
            walk(&path, since, out);
        } else if path.extension().is_some_and(|x| x == "jsonl") && written(&path) >= since {
            out.push(path);
        }
    }
}

// When `path` was last written, in epoch seconds; 0 where that cannot be read.
pub fn written(path: &Path) -> f64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64())
}

// The folder of the workflow whose agent's transcript `path` is; none for any other's.
fn flow(path: &Path) -> Option<&Path> {
    path.parent().filter(|d| {
        let up = d.parent().and_then(Path::file_name);
        up.is_some_and(|n| n == "workflows")
    })
}

impl Index {
    // The project's transcripts under `projects` last written at or after `since`.
    pub fn new(projects: &Path, since: f64) -> Self {
        Self::opening(&["-diagram"], projects, since)
    }

    // Those, and the ones of sessions its trials started in a scratch directory. For tokens alone: a trial's prompt may quote a task's
    // brief.
    pub fn with_scratch(projects: &Path, since: f64) -> Self {
        let ours = ["-diagram", "-tmp-", "-home-agent--claude-jobs-"];
        Self::opening(&ours, projects, since)
    }

    // The transcripts under `projects` of the directories whose names open with one of `ours`.
    fn opening(ours: &[&str], projects: &Path, since: f64) -> Self {
        let mut all = Vec::new();
        for project in std::fs::read_dir(projects).into_iter().flatten().flatten() {
            let name = project.file_name();
            let name = name.to_string_lossy();
            if ours.iter().any(|o| name.starts_with(o)) {
                walk(&project.path(), since, &mut all);
            }
        }
        all.sort();
        let all = all.into_iter().map(|p| (head(&p), p));
        Self {
            all: all.map(|(h, p)| (p, h)).collect(),
        }
    }

    // Those of the one project directory `dir`.
    pub fn of_project(dir: &Path, since: f64) -> Self {
        let mut all = Vec::new();
        walk(dir, since, &mut all);
        let all = all.into_iter().map(|p| (head(&p), p));
        Self {
            all: all.map(|(h, p)| (p, h)).collect(),
        }
    }

    // The transcripts the tasks' lines are read from, each last written at or after `since`, a time no transcript of theirs is older
    // than. A builder's workflow is read whole whatever its times: whose fix round the builder is, an agent done before it may say.
    pub fn with_flows(projects: &Path, since: f64) -> Self {
        let mut index = Self::new(projects, since);
        let builders = index
            .all
            .iter()
            .filter(|(_, h)| matches!(h, Head::Builder(_)));
        let flows: BTreeSet<&Path> = builders.filter_map(|(p, _)| flow(p)).collect();
        let mut beside = Vec::new();
        for dir in flows {
            walk(dir, 0.0, &mut beside);
        }
        beside.retain(|p| index.all.iter().all(|(q, _)| q != p));
        index
            .all
            .extend(beside.into_iter().map(|p| (p.clone(), head(&p))));
        index.all.sort_by(|a, b| a.0.cmp(&b.0));
        index
    }

    // When the oldest of them was last written; one whose time cannot be read, deleted since it was listed, is not asked.
    pub fn oldest(&self) -> f64 {
        let times = self.all.iter().map(|(p, _)| written(p));
        times.filter(|t| *t > 0.0).fold(f64::MAX, f64::min)
    }

    // Each task a builder was briefed on: its feature's number and its tasks as the marker gives them.
    pub fn briefed(&self) -> BTreeSet<(String, String)> {
        let of = |h: &Head| match h {
            Head::Builder(m) => Some((number(&m.feature).to_owned(), m.task.clone())),
            _ => None,
        };
        self.all.iter().filter_map(|(_, h)| of(h)).collect()
    }

    // Every hand-in asked in any of them, a session's among them, and when.
    pub fn asked(&self) -> Vec<(String, Vec<String>, f64)> {
        let mut out = Vec::new();
        for file in self
            .all
            .iter()
            .filter_map(|(p, _)| std::fs::File::open(p).ok())
        {
            for line in BufReader::new(file).lines().map_while(Result::ok) {
                if !line.contains("make builder-done") || !line.contains("\"tool_use\"") {
                    continue;
                }
                let row: Value = serde_json::from_str(&line).unwrap_or_default();
                let Some(at) = row["timestamp"].as_str().and_then(|t| ts(t).ok()) else {
                    continue;
                };
                let blocks = row["message"]["content"].as_array().into_iter().flatten();
                let commands = blocks.map(|b| said(&b["input"])).filter(|c| asks(c));
                out.extend(commands.flat_map(|c| hand_ins(&c)).map(|(f, t)| (f, t, at)));
            }
        }
        out
    }

    // The transcripts of one of `tasks` of `feature` (its number), each with its head.
    pub fn of(&self, feature: &str, tasks: &[String]) -> Vec<&(PathBuf, Head)> {
        let mine = |t: &str| tasks.iter().any(|w| w == t);
        let ours = |(_, h): &&(PathBuf, Head)| match h {
            Head::Builder(m) => number(&m.feature) == feature && m.task.split(',').any(mine),
            Head::CloseOut(f, t, _) => f == feature && mine(t),
            Head::Other => false,
        };
        let mut found = BTreeSet::new();
        let mut todo: Vec<&(PathBuf, Head)> = self.all.iter().filter(ours).collect();
        let mut out = Vec::new();
        while let Some(one) = todo.pop() {
            if found.insert(&one.0) {
                out.push(one);
                todo.extend(self.under(&one.0));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    // The transcripts `path`'s agent started: a session's whole `subagents` folder, a subagent's own by the parent their `.meta.json`
    // names. One with a head of its own is its own task's, found by it.
    fn under(&self, path: &Path) -> Vec<&(PathBuf, Head)> {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let free = self.all.iter().filter(|(_, h)| *h == Head::Other);
        let Some(agent) = stem.strip_prefix("agent-") else {
            let folder = path.with_extension("");
            return free.filter(|(p, _)| p.starts_with(&folder)).collect();
        };
        free.filter(|(p, _)| p.parent() == path.parent())
            .filter(|(p, _)| meta(p, "parentAgentId") == agent)
            .collect()
    }

    // The task whose close-out started the builder at `path`: the one its workflow's other agents name.
    pub fn fix_round_of(&self, path: &Path) -> Option<(String, String)> {
        let dir = flow(path)?;
        self.all.iter().find_map(|(p, h)| match h {
            Head::CloseOut(f, t, _) if p.parent() == Some(dir) => Some((f.clone(), t.clone())),
            _ => None,
        })
    }
}

// A text of `path`'s `.meta.json`, empty where it has none.
pub fn meta(path: &Path, key: &str) -> String {
    let meta = object(&path.with_extension("meta.json"));
    let text = meta.get(key).and_then(Value::as_str);
    text.unwrap_or_default().to_owned()
}

// The session a transcript's calls are logged under: the folder above `subagents`, else its own name.
fn session(path: &Path) -> String {
    let folder = path
        .ancestors()
        .find(|a| a.file_name().is_some_and(|n| n == "subagents"))
        .and_then(Path::parent);
    let of = folder.unwrap_or(path).file_stem().unwrap_or_default();
    of.to_string_lossy().into_owned()
}

// What of a tool call's input the rules read: a command, or the file written or read.
fn said(input: &Value) -> String {
    let text = |k: &str| input[k].as_str();
    text("command")
        .or_else(|| text("file_path"))
        .unwrap_or_default()
        .to_owned()
}

// Whether `command` asks a hand-in, and not only to bring work onto `staging`.
fn asks(command: &str) -> bool {
    command.contains("make builder-done") && !command.contains("ONTO_STAGING")
}

// What a command gives `make builder-done` as `name=`, its first word, quotes off.
fn given<'a>(words: &'a str, name: &str) -> Option<&'a str> {
    let word = words.split_whitespace().find_map(|w| w.strip_prefix(name));
    word.map(|w| w.trim_matches(['"', '\'']))
}

// Every hand-in `command` asks: the feature's number and the tasks.
fn hand_ins(command: &str) -> Vec<(String, Vec<String>)> {
    let asked = command.split("make builder-done").skip(1);
    let named = asked.filter_map(|words| Some((given(words, "F=")?, given(words, "T=")?)));
    let of = |(f, t): (&str, &str)| {
        (
            number(f).to_owned(),
            t.split(',').map(str::to_owned).collect(),
        )
    };
    named.map(of).collect()
}

// Whether `text` holds the line of a hand-in that finished: a commit made (a task's, a fix-up's, a repair's, a withdrawal's) or a
// repair answered moot, of the tree `tree` where the transcript's marker names one, so another builder's line read in a log is not it.
fn finished(text: &str, tree: &str) -> bool {
    let done = [" committed as ", " answered moot"];
    let says = |l: &str| {
        let line = l.trim_start().strip_prefix("builder-done: ");
        line.is_some_and(|l| {
            !l.starts_with("refused") && l.contains(tree) && done.iter().any(|w| l.contains(w))
        })
    };
    text.lines().any(says)
}

// Whether a turn's `text` is a builder's headline saying it handed in (the report form `builder-green.sh` prints).
fn headline(text: &str) -> bool {
    let mut lines = text.lines();
    lines.any(|l| l.starts_with("STATE: ") && l.contains("; handed in: "))
}

// What a call says whose wait ended before what it waits on: a check or a hand-in that goes on without it
// (`rust/guard/builders/src/guards/last_run_hooks`), and a review not answered yet (`rust/gate/crates/wait_reply`).
const WAITS_ON: [&str; 2] = [
    "last-run: this call was stopped, ",
    "wait-reply: no final reply yet",
];

// Whether a failed call's `text` says that it only waits on. The builders' rules have them ask so, `timeout 170 make ...` again and
// again, so its exit is no red: a red of the check comes with the call that sees its end (S2398).
fn still_waited(text: &str) -> bool {
    let says = |l: &str| WAITS_ON.iter().any(|w| l.starts_with(w));
    text.lines().any(says)
}

// A tool result's text.
fn result_text(block: &Value) -> String {
    match &block["content"] {
        Value::String(t) => t.clone(),
        other => texts(&json!({ "content": other })).join("\n"),
    }
}

// The transcript at `path` of head `head`: its turns and calls. A row that does not parse (the last of one being written) is skipped.
pub fn read((path, head): &(PathBuf, Head)) -> Agent {
    let mut agent = Agent {
        head: head.clone(),
        kind: match (meta(path, "agentType"), head) {
            (none, Head::Builder(_)) if none.is_empty() => "builder".to_owned(),
            (none, _) if none.is_empty() => super::UNKNOWN.to_owned(),
            (kind, _) => kind,
        },
        sid: session(path),
        turns: Vec::new(),
        calls: Vec::new(),
    };
    let mut of_turn: HashMap<String, usize> = HashMap::new();
    let mut of_call: HashMap<String, usize> = HashMap::new();
    let (mut from, mut red) = (None, false);
    let tree = match head {
        Head::Builder(m) => m.tree.display().to_string(),
        _ => String::new(),
    };
    // the last hand-in asked, and whether one is known to have finished
    let (mut asked, mut done): (Option<usize>, bool) = (None, false);
    let lines = std::fs::File::open(path).map(|f| BufReader::new(f).lines());
    for line in lines.into_iter().flatten().map_while(Result::ok) {
        // the other rows, a third of the bytes, are never parsed
        if !line.contains("\"type\":\"assistant\"") && !line.contains("\"type\":\"user\"") {
            continue;
        }
        let Ok(row) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let Some(at) = row["timestamp"].as_str().and_then(|t| ts(t).ok()) else {
            continue;
        };
        let blocks = row["message"]["content"].as_array();
        let blocks = || blocks.into_iter().flatten();
        if row["type"] == "user" {
            let mut failed = false;
            for b in blocks().filter(|b| b["type"] == "tool_result") {
                failed |= b["is_error"] == true && !still_waited(&result_text(b));
                let id = b["tool_use_id"].as_str().unwrap_or_default();
                if let Some(&i) = of_call.get(id) {
                    let call = &mut agent.calls[i];
                    call.t1 = Some(at);
                    call.handed_in = asked.is_some() && finished(&result_text(b), &tree);
                    done |= call.handed_in;
                }
            }
            red |= failed;
            from = Some(at);
        } else if row["type"] == "assistant" && row["message"]["usage"].is_object() {
            let message = &row["message"];
            let Some(id) = message["id"].as_str() else {
                continue;
            };
            let next = agent.turns.len();
            let i = *of_turn.entry(id.to_owned()).or_insert(next);
            if i == next {
                agent.turns.push(Turn {
                    id: id.to_owned(),
                    from: from.unwrap_or(at).min(at),
                    at,
                    model: message["model"].as_str().unwrap_or("unknown").to_owned(),
                    after_red: std::mem::take(&mut red),
                    ..Turn::default()
                });
            }
            let turn = &mut agent.turns[i];
            turn.to = turn.to.max(at);
            turn.tok = turn.tok.most(Tok::of(&message["usage"]));
            // its output never read here, the headline alone tells: the hand-in is the last one asked
            if let Some(i) = asked.filter(|_| !done) {
                done = blocks().filter_map(|b| b["text"].as_str()).any(headline);
                agent.calls[i].handed_in = done;
            }
            for b in blocks().filter(|b| b["type"] == "tool_use") {
                let text = |k: &str| b[k].as_str().unwrap_or_default().to_owned();
                let (tool, command) = (text("name"), said(&b["input"]));
                turn.block += on_block(&said(&b["input"]), &b["input"]);
                turn.uses.push((tool.clone(), command.clone()));
                if asks(&command) {
                    asked = Some(agent.calls.len());
                }
                of_call.insert(text("id"), agent.calls.len());
                agent.calls.push(Call {
                    id: text("id"),
                    tool,
                    command,
                    t0: at,
                    ..Call::default()
                });
            }
        }
    }
    agent
}

// The agents of `found`, in the order they began, each message counted once: a session resumed into a new transcript opens with the
// rows of the one before.
pub fn agents(found: &[&(PathBuf, Head)]) -> Vec<Agent> {
    let mut all: Vec<Agent> = found.iter().map(|one| read(one)).collect();
    let start = |a: &Agent| a.turns.first().map_or(f64::MAX, |t| t.at);
    all.sort_by(|a, b| start(a).total_cmp(&start(b)));
    let mut seen = HashSet::new();
    for agent in &mut all {
        agent.turns.retain(|t| seen.insert(t.id.clone()));
    }
    all
}

#[cfg(test)]
mod tests;
