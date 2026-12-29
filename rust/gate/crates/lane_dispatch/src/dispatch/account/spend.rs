// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts`
// A key account's month-to-date spend. Each builder launch the runner recorded on that account this month
// (`karo_lane_facts::launched`, its `account` field, written by `super::super::alone::start`) is matched to its session's
// transcript: the first in the tree's directory under `projects` whose first timestamp is at or after the launch and within
// [`WITHIN_S`] of it. The transcript's assistant turns are priced by their usage at the list prices ([`price`]), each message once. The
// transcripts of the session's sub-agents (`<session>/subagents/*.jsonl`: a builder's plan review, its message-check) are counted
// too, since they are billed to the same key.
//
// Each transcript's tokens by model are kept in [`CACHE`] with its size and counted again only once that changes; otherwise every
// dispatch would read all of the month's transcripts again. Tokens are kept, never dollars: a price put right then reaches what was
// counted before it, and an entry that holds dollars alone (written before S1079) is counted again.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use karo_gate_measure_usage::measure::usage_log::list_prices::{price, Unlisted};
use serde_json::{json, Map, Value};

// The longest a launch's session takes to write its first line.
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts`
pub const WITHIN_S: f64 = 600.0;
// The tokens already counted, by transcript, in the lane's agents' directory.
pub const CACHE: &str = "key-spend.json";
// A message's counts in the transcript, in the order [`Tokens`] has them.
const FIELDS: [&str; 4] = [
    "input_tokens",
    "cache_creation_input_tokens",
    "cache_read_input_tokens",
    "output_tokens",
];

// Tokens by model: fresh, cache written, cache read, output.
type Tokens = BTreeMap<String, [u64; 4]>;

// What was spent: the dollars, and each model with no price of its own beside the one it was priced as.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spent {
    pub usd: f64,
    pub unlisted: Unlisted,
}

impl Spent {
    // Adds `tokens` at the list prices, a cache write at the 5-minute one.
    fn add(&mut self, tokens: &Tokens) {
        for (model, [fresh, write, read, output]) in tokens {
            let p = price(model);
            if !p.own {
                self.unlisted.insert(model.clone(), p.row);
            }
            let [fresh_usd, write_usd, _, read_usd, output_usd] = p.dollars;
            let each = [
                (fresh, fresh_usd),
                (write, write_usd),
                (read, read_usd),
                (output, output_usd),
            ];
            #[expect(clippy::cast_precision_loss, reason = "token counts far under 2^52")]
            let sum: f64 = each.iter().map(|(n, usd)| **n as f64 * usd).sum();
            self.usd += sum / 1e6;
        }
    }
}

// The directory of Claude Code's transcripts in the runner's environment `env`: `$CLAUDE_CONFIG_DIR/projects`, else
// `$HOME/.claude/projects`.
#[must_use]
pub fn projects(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    env("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| env("HOME").map(|h| Path::new(&h).join(".claude")))
        .map(|d| d.join("projects"))
}

// What this month so far was spent by `account`'s builders in the clone of `common`, `month` (`YYYY-MM`) the launches counted; nothing where
// `projects` is unknown.
#[must_use]
pub fn spent(common: &Path, projects: Option<&Path>, account: &str, month: &str) -> Spent {
    let mut spent = Spent::default();
    let Some(projects) = projects else {
        return spent;
    };
    let text = std::fs::read_to_string(karo_lane_facts::launched::path(common)).unwrap_or_default();
    let cache_file = karo_lane_facts::launched::path(common).with_file_name(CACHE);
    let mut cache: Map<String, Value> = std::fs::read_to_string(&cache_file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let before = cache.clone();
    for l in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let utc = l["utc"].as_str().unwrap_or_default();
        if l["account"] != account || !utc.starts_with(month) {
            continue;
        }
        let Some(session) = transcript(projects, l["tree"].as_str().unwrap_or_default(), utc)
        else {
            continue;
        };
        for f in files(&session) {
            spent.add(&cached(&mut cache, &f));
        }
    }
    if cache != before {
        // a cache that cannot be written is read again next time, never a wrong sum
        let _ = std::fs::write(&cache_file, Value::Object(cache).to_string());
    }
    spent
}

// The session transcript of a launch into `tree` at `utc` under `projects` (see the module's comment); none where none is found.
#[must_use]
pub fn transcript(projects: &Path, tree: &str, utc: &str) -> Option<PathBuf> {
    let dir = projects.join(tree.replace(['/', '.'], "-"));
    let t0 = karo_os::iso::epoch(utc);
    let entries = std::fs::read_dir(dir).ok()?;
    entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .filter_map(|p| first_at(&p).map(|at| (at, p)))
        .filter(|(at, _)| *at >= t0 && *at <= t0 + WITHIN_S)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p)| p)
}

// The epoch second of the first timestamp in the transcript `file` (its fraction dropped); none where none reads.
fn first_at(file: &Path) -> Option<f64> {
    use std::io::BufRead as _;
    let f = std::fs::File::open(file).ok()?;
    std::io::BufReader::new(f)
        .lines()
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .find_map(|v| {
            let t = v["timestamp"].as_str()?;
            let whole = format!("{}Z", t.get(..19)?);
            Some(karo_os::iso::epoch(&whole)).filter(|e| *e > 0.0)
        })
}

// The session transcript `session` and its sub-agents' (`<session without .jsonl>/subagents/*.jsonl`), sorted.
#[must_use]
pub fn files(session: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(session.with_extension("").join("subagents"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    all.sort();
    all.insert(0, session.to_path_buf());
    all
}

// The tokens of transcript `file`, from `cache` where its bytes are the cached ones, else counted and cached.
fn cached(cache: &mut Map<String, Value>, file: &Path) -> Tokens {
    let bytes = std::fs::metadata(file).map_or(0, |m| m.len());
    let key = file.to_string_lossy().into_owned();
    if let Some(tokens) = cache
        .get(&key)
        .filter(|c| c["bytes"] == bytes)
        .and_then(|c| serde_json::from_value(c["tokens"].clone()).ok())
    {
        return tokens;
    }
    let tokens = count(&std::fs::read_to_string(file).unwrap_or_default());
    cache.insert(key, json!({"bytes": bytes, "tokens": tokens}));
    tokens
}

// The tokens of a transcript's text by model: each assistant message once (by its id), one of no tokens left out (Claude Code writes
// its own notices as messages of a model `<synthetic>`).
fn count(text: &str) -> Tokens {
    let mut seen = HashSet::new();
    let mut tokens = Tokens::new();
    for r in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let m = &r["message"];
        if r["type"] != "assistant" || !seen.insert(m["id"].to_string()) {
            continue;
        }
        let each = FIELDS.map(|f| m["usage"][f].as_u64().unwrap_or(0));
        if each == [0; 4] {
            continue;
        }
        let model = m["model"].as_str().unwrap_or("a model not named");
        let sum = tokens.entry(model.to_owned()).or_default();
        for (s, n) in sum.iter_mut().zip(each) {
            *s += n;
        }
    }
    tokens
}
