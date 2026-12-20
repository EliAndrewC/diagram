// A KEY ACCOUNT'S MONTH-TO-DATE SPEND (499 T26, the stopgap `~/.local/bin/l7r-key-spend` brought in, which matched the Console on
// 2026-12-20): each builder launch the runner recorded on that account this month (`l7r_lane::lane_wake::launched`, its `account`
// field, `super::super::alone::start`) is matched to its session's transcript - the first `<projects>/<tree, / and . made ->/*.jsonl`
// whose first timestamp is at or after the launch and within [`WITHIN_S`] of it - and the transcript's assistant turns priced by
// their usage at [`PRICES`], each message once. Beyond the stopgap, the session's own sub-agents' transcripts
// (`<session>/subagents/*.jsonl`: a builder's plan review, its message-check) are counted too, billed to the same key: a DELIBERATE
// DEVIATION from the stopgap, which counted the session alone.
//
// Each transcript's dollars are kept in [`CACHE`] by its bytes and read again only once it has grown: a month's launches would
// otherwise read every transcript again at every dispatch.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

// Dollars a million tokens - input, output, cache read, cache write - by model; a model not named is priced as the first. From
// the claude-api skill, cached 2026-11-03 (the stopgap's table).
// PROCESS: NONE
pub const PRICES: [(&str, [f64; 4]); 3] = [
    ("claude-opus-5-5", [4.0, 20.0, 0.20, 5.0]),
    ("claude-sonnet-5-5", [2.0, 10.0, 0.10, 2.5]),
    ("claude-haiku-5-5", [0.10, 0.50, 0.01, 0.125]),
];
// The longest a launch's session takes to write its first line: the stopgap's ten minutes, a GUESS.
// PROCESS: GUESS
pub const WITHIN_S: f64 = 600.0;
// The dollars already counted, by transcript, in the lane's agents' directory.
pub const CACHE: &str = "key-spend.json";

// The directory of Claude Code's transcripts in the runner's environment `env`: `$CLAUDE_CONFIG_DIR/projects`, else
// `$HOME/.claude/projects`.
#[must_use]
pub fn projects(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    env("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| env("HOME").map(|h| Path::new(&h).join(".claude")))
        .map(|d| d.join("projects"))
}

// The month-to-date dollars of `account`'s builders in the clone of `common`, `month` (`YYYY-MM`) the launches counted; none where
// `projects` is unknown.
#[must_use]
pub fn spent(common: &Path, projects: Option<&Path>, account: &str, month: &str) -> f64 {
    let Some(projects) = projects else { return 0.0 };
    let text =
        std::fs::read_to_string(l7r_lane::lane_wake::launched::path(common)).unwrap_or_default();
    let cache_file = l7r_lane::lane_wake::launched::path(common).with_file_name(CACHE);
    let mut cache: Map<String, Value> = std::fs::read_to_string(&cache_file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let before = cache.clone();
    let mut usd = 0.0;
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
        usd += files(&session)
            .iter()
            .map(|f| cached(&mut cache, f))
            .sum::<f64>();
    }
    if cache != before {
        // a cache that cannot be written is read again next time, never a wrong sum
        let _ = std::fs::write(&cache_file, Value::Object(cache).to_string());
    }
    usd
}

// The session transcript of a launch into `tree` at `utc` under `projects` (the module's doc); none found.
#[must_use]
pub fn transcript(projects: &Path, tree: &str, utc: &str) -> Option<PathBuf> {
    let dir = projects.join(tree.replace(['/', '.'], "-"));
    let t0 = l7r_base::iso::epoch(utc);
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
            Some(l7r_base::iso::epoch(&whole)).filter(|e| *e > 0.0)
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

// The dollars of transcript `file`, from `cache` where its bytes are the cached ones, else counted and cached.
fn cached(cache: &mut Map<String, Value>, file: &Path) -> f64 {
    let bytes = std::fs::metadata(file).map_or(0, |m| m.len());
    let key = file.to_string_lossy().into_owned();
    if let Some(usd) = cache
        .get(&key)
        .filter(|c| c["bytes"] == bytes)
        .and_then(|c| c["usd"].as_f64())
    {
        return usd;
    }
    let usd = cost(&std::fs::read_to_string(file).unwrap_or_default());
    cache.insert(key, json!({"bytes": bytes, "usd": usd}));
    usd
}

// The dollars of a transcript's text: each assistant message once (by its id), its usage at its model's [`PRICES`].
#[must_use]
pub fn cost(text: &str) -> f64 {
    let prices: BTreeMap<&str, [f64; 4]> = PRICES.into_iter().collect();
    let mut seen = HashSet::new();
    let mut usd = 0.0;
    for r in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let m = &r["message"];
        if r["type"] != "assistant" || !seen.insert(m["id"].to_string()) {
            continue;
        }
        let p = m["model"]
            .as_str()
            .and_then(|n| prices.get(n))
            .unwrap_or(&PRICES[0].1);
        let u = &m["usage"];
        let fields = [
            "input_tokens",
            "output_tokens",
            "cache_read_input_tokens",
            "cache_creation_input_tokens",
        ];
        #[expect(clippy::cast_precision_loss, reason = "token counts far under 2^52")]
        let sum: f64 = fields
            .iter()
            .zip(p)
            .map(|(f, rate)| u[f].as_u64().unwrap_or(0) as f64 * rate)
            .sum();
        usd += sum / 1e6;
    }
    usd
}
