// THE USAGE LOG (494 T86; the GM, 2026-12-19: "it would be nice if when each task logged its final numbers, if it logged the current
// percentage of weekly usage and the account that was currently logged in"): `<git common dir>/l7r-events/usage/usage.jsonl`, one
// JSON line a finished task - the weekly percentage, its account and the task's own turns and tokens - and one without a task each
// time the percentage moves, so hours with no hand-in, and work that is no task, stand on the line too. Never committed.
//
// WRITTEN BY `make builder-done` at a hand-in that ended 0 ([`finished`]; `land`'s `hand_in/used.rs`) and by the memory sampler after
// a sample ([`moved`]). READ BY nothing yet (494 T84 will). Neither write can fail its caller: a line that cannot be written is lost.
//
// A LINE: `utc`; `feature` and `tasks` (a finished task's alone; a bundle is one line, its tokens not told apart); `percent`, the
// account's 7-day figure; `resets`, when its week resets; `read`, when the figure was read; `account`, its `name` and the first 8
// characters of its `id`, never the email; `turns` and `tokens` (`fresh`, `cache_read`, `output`, `total`: `make spent`'s fold). What
// could not be read, and a figure of a week since reset, is the word `unknown`.
//
// THE ACCOUNT is the login token's, as `~/.claude/hooks/usage_cap.py` reads it: a token's SHA-256 names its account in that hook's
// `tokens.json`. Two accounts take turns here, and `/login` leaves `~/.claude.json` on the one before, so that file is never asked. A
// token the hook has not met yet (it asks the network; this does not) is `unknown`.
//
// A TASK'S TOKENS are those of every transcript under `~/.claude/projects/-diagram*` whose prompt carries the task's
// `BUILDER-BRIEF` marker - a builder, the one after its handoff, a repair's - and of every agent under it, each message once. They
// are the task's WHOLE at the time of the line, so of two lines of one task the last holds the first; a builder's turns after
// its hand-in (its report) are in neither.
//
// A FOLDER OF ITS OWN under `l7r-events/`, as the samples have: every reader of that directory takes a `.jsonl` there for a feature's
// event log, and none descends.

use std::collections::BTreeSet;
use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};

use l7r_base::soft_cap::object;
use l7r_base::{iso, sha256};
use l7r_lane::{builder_brief, context};
use serde_json::{json, Map, Value};

use super::model_trial::fold_usage;

// The log, under the git common directory.
pub const FILE: &str = "l7r-events/usage/usage.jsonl";
// What a line says where a reading is missing or of a week since reset.
pub const UNKNOWN: &str = "unknown";
// How far back [`last`] reads for the last percentage, in bytes: a line is about 350, so some 180 lines.
const TAIL: u64 = 64 << 10;

// Where Claude Code and the user's usage hook keep what a line reads; none where no home is set.
#[derive(Debug, Clone, Default)]
pub struct Homes {
    // The hook's state directory (`l7r_base::soft_cap::cap_dir`).
    pub cap: Option<PathBuf>,
    // The login's credentials.
    pub credentials: Option<PathBuf>,
    // The transcripts' directory.
    pub projects: Option<PathBuf>,
}

impl Homes {
    // Those the variables `var` name: `HOME`, and the hook's own `USAGE_CAP_DIR` and `USAGE_CAP_CREDENTIALS` over it.
    pub fn of(var: &dyn Fn(&str) -> String) -> Self {
        let given = |n: &str| Some(var(n)).filter(|v| !v.is_empty());
        let home = |rel: &str| given("HOME").map(|h| Path::new(&h).join(rel));
        Self {
            cap: l7r_base::soft_cap::cap_dir(&given),
            credentials: given("USAGE_CAP_CREDENTIALS")
                .map(PathBuf::from)
                .or_else(|| home(".claude/.credentials.json")),
            projects: home(".claude/projects"),
        }
    }
}

// A finished task's line: `tasks` of `feature` (its number, or `main` for a lane repair) as its hand-in ended, at `now`.
pub fn finished(common: &Path, (feature, tasks): (&str, &[String]), homes: &Homes, now: u64) {
    let mut row = state(homes, now);
    row.insert("feature".to_owned(), feature.into());
    row.insert("tasks".to_owned(), json!(tasks));
    let spent = homes
        .projects
        .as_deref()
        .map(|p| fold_usage(&records(&transcripts(p, feature, tasks))))
        .filter(|u| u["turns"] != 0);
    let (turns, tokens) = spent.map_or((UNKNOWN.into(), UNKNOWN.into()), |u| {
        let n = |k: &str| u[k].as_i64().unwrap_or(0);
        let (fresh, cached, output) = (n("fresh"), n("cached"), n("output"));
        let total = fresh + cached + output;
        let tokens =
            json!({"fresh": fresh, "cache_read": cached, "output": output, "total": total});
        (u["turns"].clone(), tokens)
    });
    row.insert("turns".to_owned(), turns);
    row.insert("tokens".to_owned(), tokens);
    append(&common.join(FILE), row);
}

// The line without a task, where the percentage or its account is not the last line's that knew one; none while it is unknown.
pub fn moved(common: &Path, homes: &Homes, now: u64) {
    let row = state(homes, now);
    let file = common.join(FILE);
    let what = |r: &Map<String, Value>| (r["percent"].clone(), r["account"]["id"].clone());
    if row["percent"] != UNKNOWN && last(&file).is_none_or(|l| what(&l) != what(&row)) {
        append(&file, row);
    }
}

// The usage as it stands at `now`: the fields every line holds.
fn state(homes: &Homes, now: u64) -> Map<String, Value> {
    let account = account(homes).unwrap_or_default();
    let id = account.get("uuid").and_then(Value::as_str);
    let read = id
        .zip(homes.cap.as_deref())
        .map(|(id, dir)| object(&dir.join(format!("account-{id}.json"))))
        .filter(|r| at(r, "seven_day_resets_at").is_none_or(|t| now <= t))
        .unwrap_or_default();
    let when = |key: &str| at(&read, key).map_or(UNKNOWN.into(), |t| Value::from(iso::utc(t)));
    let percent = read.get("seven_day").filter(|p| p.is_number());
    let mut row = Map::new();
    row.insert("utc".to_owned(), iso::utc(now).into());
    row.insert(
        "percent".to_owned(),
        percent.cloned().unwrap_or_else(|| UNKNOWN.into()),
    );
    row.insert("resets".to_owned(), when("seven_day_resets_at"));
    row.insert("read".to_owned(), when("at"));
    let named = id.map_or(
        UNKNOWN.into(),
        |id| json!({"name": name(&account), "id": id.chars().take(8).collect::<String>()}),
    );
    row.insert("account".to_owned(), named);
    row
}

// An account's name; unknown where it has none, or where the hook, finding none, wrote the opening of its email there.
fn name(account: &Map<String, Value>) -> &str {
    let text = |k: &str| account.get(k).and_then(Value::as_str).unwrap_or_default();
    let (name, email) = (text("name"), text("email"));
    let of_email = name.contains('@') || email.split('@').next() == Some(name);
    if name.is_empty() || of_email {
        UNKNOWN
    } else {
        name
    }
}

// A moment a reading holds in epoch seconds, whole.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "epoch seconds, whose part of a second is dropped; a negative one reads 0"
)]
fn at(reading: &Map<String, Value>, key: &str) -> Option<u64> {
    Some(reading.get(key)?.as_f64()? as u64)
}

// The login token's account, as the hook's `tokens.json` names it by the token's hash.
fn account(homes: &Homes) -> Option<Map<String, Value>> {
    let login = object(homes.credentials.as_deref()?);
    let login = login.get("claudeAiOauth")?;
    let known = object(&homes.cap.as_deref()?.join("tokens.json"));
    ["accessToken", "refreshToken"]
        .iter()
        .filter_map(|k| login[*k].as_str())
        .find_map(|t| known.get(&sha256::hex(t.as_bytes()))?.as_object().cloned())
}

// The last line of the log that knew the percentage.
fn last(file: &Path) -> Option<Map<String, Value>> {
    let mut f = std::fs::File::open(file).ok()?;
    let from = f.metadata().ok()?.len().saturating_sub(TAIL);
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut tail = Vec::new();
    f.read_to_end(&mut tail).ok()?;
    String::from_utf8_lossy(&tail)
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Map<String, Value>>(l).ok())
        .find(|r| r.contains_key("account") && r.get("percent").is_some_and(Value::is_number))
}

// `row` at the log's end in one write, its folder made.
fn append(file: &Path, row: Map<String, Value>) {
    let _ = file.parent().map(std::fs::create_dir_all);
    let open = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file);
    if let Ok(mut f) = open {
        let _ = f.write_all(format!("{}\n", Value::Object(row)).as_bytes());
    }
}

// Every `.jsonl` under `dir`.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for path in std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
    {
        if path.is_dir() {
            walk(&path, out);
        } else if path.extension().is_some_and(|x| x == "jsonl") {
            out.push(path);
        }
    }
}

// The transcripts of one of `tasks` of `feature`: each whose prompt carries its marker, and the agents under it - a headless
// session's whole `subagents` folder, a subagent's own by the parent their `.meta.json` names.
fn transcripts(projects: &Path, feature: &str, tasks: &[String]) -> BTreeSet<PathBuf> {
    let mut all = Vec::new();
    for project in std::fs::read_dir(projects).into_iter().flatten().flatten() {
        if project
            .file_name()
            .to_string_lossy()
            .starts_with("-diagram")
        {
            walk(&project.path(), &mut all);
        }
    }
    let ours = |p: &&PathBuf| {
        builder_brief::parse(&context::brief(p)).is_some_and(|m| {
            m.feature.split('-').next() == Some(feature)
                && m.task.split(',').any(|t| tasks.iter().any(|w| w == t))
        })
    };
    let mut found = BTreeSet::new();
    let mut todo: Vec<PathBuf> = all.iter().filter(ours).cloned().collect();
    while let Some(path) = todo.pop() {
        let under = agents_under(&path, &all);
        if found.insert(path) {
            todo.extend(under);
        }
    }
    found
}

// The transcripts of `all` that `path`'s agent started.
fn agents_under(path: &Path, all: &[PathBuf]) -> Vec<PathBuf> {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let Some(agent) = stem.strip_prefix("agent-") else {
        let folder = path.with_extension("");
        let under = all.iter().filter(|p| p.starts_with(&folder));
        return under.cloned().collect();
    };
    all.iter()
        .filter(|p| p.parent() == path.parent())
        .filter(|p| {
            let meta = object(&p.with_extension("meta.json"));
            meta.get("parentAgentId").and_then(Value::as_str) == Some(agent)
        })
        .cloned()
        .collect()
}

// The assistant records of `paths`, each cut to what the fold reads: a builder's transcript runs to 50 MB, its text not held.
fn records(paths: &BTreeSet<PathBuf>) -> Vec<Value> {
    let mut out = Vec::new();
    for file in paths.iter().filter_map(|p| std::fs::File::open(p).ok()) {
        for line in BufReader::new(file).lines().map_while(Result::ok) {
            if !line.contains("\"usage\"") {
                continue;
            }
            let Ok(r) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            let m = &r["message"];
            out.push(json!({"type": r["type"], "message": {"id": m["id"], "model": m["model"], "usage": m["usage"]}}));
        }
    }
    out
}

#[cfg(test)]
pub(crate) mod tests;
