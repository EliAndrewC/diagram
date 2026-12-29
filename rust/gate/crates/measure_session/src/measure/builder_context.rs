// `make builder-context`: what the read bar of a pool builder's call does, over the builders of every kind started in a window (S1508). It
// takes the place of the scripts that `docs/process/audits/builder-read-bar.md` was measured with (499 T15, 501 T80, S1048), and prints:
// - the share of builders past the context cap, by the bar in force when each started, its model and its kind of tree;
// - after each refused read, what the builder went on to read of the same files.
//
// A CHAIN is a refusal and every later one within `NEAR` calls that names a file it named. ASKED is what the first refused call would have
// read, held to what one result can bring (`RESULT`). READ BACK is every later result, up to `NEAR` calls after the chain's last refusal, of
// a call naming one of the chain's files, at the share of the paths it names that are the chain's. A read of another part of the file,
// wanted anyway, counts as read back. A CALL is one assistant message.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::record::bundle::thousands;
use karo_gate_core::scatter;
use serde_json::Value;

use super::events::re;
use super::model_trial::text_of;
use super::reads::every_transcript;
use crate::Reply;

// PROCESS: NONE - the size past which a session counts as over the cap, S1048's: fixed here, so that a knob moved later leaves the shares
// comparable.
const CAP: u64 = 300_000;
// PROCESS: NONE - the calls after a refusal in which a read counts as its answer, S1048's.
const NEAR: usize = 5;
// PROCESS: NONE - the bytes a shell result can bring, the harness's own limit.
const RESULT: usize = 30_000;
// PROCESS: NONE - each bar and the time it came into force, a record of the past: a bar moved later is a new row at the end.
const BARS: [(&str, &str); 5] = [
    ("", "none"),
    ("2026-12-21T00:01", "8,000 a file"),
    ("2026-12-22T22:00", "8,000 a call"),
    ("2026-12-28T02:11", "24,000 early, 8,000 late"),
    ("2026-12-28T17:26", "24,000 early, 16,000 late"),
];

// a task's brief, or that of a repair of a red gate (`main r708`)
static BRIEF: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^BUILDER-BRIEF \S+ [STr]\d"));
static TREE: LazyLock<Regex> = LazyLock::new(|| re(r"\bTREE=\S*/([a-z]+)\d*(?=\s|$)"));
static REFUSED: LazyLock<Regex> = LazyLock::new(|| {
    re(r"a builder's call reads at most ([\d,]+) bytes of files\b[^;\n]*; this one reads ([\d,]+)")
});
// a file a refusal names, in its form of today (`path: 9 of 9 bytes`) and in the first ones (`path 9 of its 9 bytes`)
static NAMED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^  (/\S+?):? \d+ of (?:its )?\d+ bytes"));
static PATH: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"[\w./$*{},-]*[\w*}]\.(?:rs|md|toml|jsonl?|sh|mk|py|js|tsv|txt|log)\b|(?:[\w./$-]*/)?\bMakefile\b",
    )
});

// A refused read and what followed it.
#[derive(Debug, PartialEq)]
struct Chain {
    bar: usize,
    files: BTreeSet<String>,
    last: usize,
    refusals: usize,
    asked: usize,
    back: f64,
    // the bytes of the refusals' text and of the commands typed for them
    beside: usize,
    // whether a read after it gave WHOLE_READ_OK
    whole: bool,
}

#[derive(Debug, PartialEq)]
struct Session {
    began: String,
    model: String,
    tree: String,
    calls: usize,
    peak: u64,
    spent: u64,
    chains: Vec<Chain>,
}

fn float(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn number(digits: &str) -> usize {
    digits.replace(',', "").parse().unwrap_or(0)
}

// A path's name and the name of its folder, empty where it shows none.
fn ends(path: &str) -> (&str, &str) {
    let mut parts = path.rsplit('/');
    (
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
    )
}

// The share of the paths `cmd` names that are of `files`: a path matches by its name and, where it shows one, its folder.
fn share(files: &BTreeSet<String>, cmd: &str) -> f64 {
    let hit = |path: &str| {
        let (name, dir) = ends(path);
        files.iter().map(|f| ends(f)).any(|(n, d)| {
            n == name && (dir.is_empty() || dir == "." || dir.contains('$') || dir == d)
        })
    };
    let named: Vec<bool> = PATH
        .find_iter(cmd)
        .flatten()
        .map(|m| hit(m.as_str()))
        .collect();
    float(named.iter().filter(|h| **h).count()) / float(named.len().max(1))
}

// One result, of the `n`th call that ran `cmd`, booked to the chains.
fn book(chains: &mut Vec<Chain>, n: usize, cmd: &str, said: &str, error: bool) {
    let refusal = REFUSED.captures(said).ok().flatten().filter(|_| error);
    if let Some(m) = refusal {
        let files: BTreeSet<String> = NAMED
            .captures_iter(said)
            .flatten()
            .map(|c| c[1].to_owned())
            .collect();
        let beside = said.len() + cmd.len();
        let old = chains
            .iter_mut()
            .rev()
            .find(|c| n - c.last <= NEAR && !c.files.is_disjoint(&files));
        if let Some(c) = old {
            c.files.extend(files);
            c.last = n;
            c.refusals += 1;
            c.beside += beside;
        } else {
            chains.push(Chain {
                bar: number(&m[1]),
                files,
                last: n,
                refusals: 1,
                asked: number(&m[2]).min(RESULT),
                back: 0.0,
                beside,
                whole: false,
            });
        }
        return;
    }
    if cmd.contains("make ") {
        return;
    }
    for c in chains.iter_mut().filter(|c| n - c.last <= NEAR) {
        let part = share(&c.files, cmd);
        if part > 0.0 {
            c.back += float(said.len()) * part;
            c.beside += cmd.len();
            c.whole |= cmd.contains("WHOLE_READ_OK");
            // a result answers one chain
            return;
        }
    }
}

// The records of the transcript at `path`; None where it is no builder's or began outside the window, told by its first prompt, so that the
// rest of a long one is not read.
fn builder(path: &Path, since: &str, until: &str) -> Option<Vec<Value>> {
    let mut lines = BufReader::new(std::fs::File::open(path).ok()?)
        .split(b'\n')
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_slice::<Value>(&l).ok());
    let first = lines.find(|r| r["type"] == "user")?;
    let began = first["timestamp"].as_str().unwrap_or_default();
    let ours = BRIEF
        .is_match(&text_of(&first["message"]["content"]))
        .unwrap_or(false);
    if !ours || began < since || began >= until {
        return None;
    }
    let mut out = vec![first];
    out.extend(lines.filter(|r| r["type"] == "user" || r["type"] == "assistant"));
    Some(out)
}

// What a builder's `records` count, its prompt the first; None where it never called the model.
fn one(records: &[Value]) -> Option<Session> {
    let first = records.first()?;
    let brief = text_of(&first["message"]["content"]);
    let began = first["timestamp"].as_str().unwrap_or_default();
    let tree = match TREE.captures(&brief).ok().flatten() {
        Some(m) if &m[1] == "b" => "Rust",
        Some(m) if &m[1] == "light" => "light",
        _ => "other",
    };
    let (mut out, mut last) = (
        Session {
            began: began.to_owned(),
            model: String::new(),
            tree: tree.to_owned(),
            calls: 0,
            peak: 0,
            spent: 0,
            chains: Vec::new(),
        },
        &Value::Null,
    );
    // each read's call and command, by its id
    let mut typed: BTreeMap<&str, (usize, &str)> = BTreeMap::new();
    for r in records {
        let message = &r["message"];
        let parts = message["content"].as_array().into_iter().flatten();
        if r["type"] == "assistant" {
            let used = &message["usage"];
            let context = [
                "input_tokens",
                "cache_read_input_tokens",
                "cache_creation_input_tokens",
            ]
            .iter()
            .filter_map(|k| used[k].as_u64())
            .sum::<u64>();
            // a message of no tokens is the harness's own, no call; one message stands in several records
            if context > 0 && *last != message["id"] {
                last = &message["id"];
                out.calls += 1;
                out.spent += context;
                out.peak = out.peak.max(context);
                if out.model.is_empty() {
                    message["model"]
                        .as_str()
                        .unwrap_or("unknown")
                        .clone_into(&mut out.model);
                }
            }
            for part in parts.filter(|p| p["name"] == "Bash" || p["name"] == "Read") {
                let input = &part["input"];
                let cmd = input["command"].as_str().or(input["file_path"].as_str());
                if let (Some(id), Some(cmd)) = (part["id"].as_str(), cmd) {
                    typed.insert(id, (out.calls, cmd));
                }
            }
        } else {
            for part in parts {
                let id = part["tool_use_id"].as_str().unwrap_or_default();
                if let Some((n, cmd)) = typed.get(id) {
                    let said = text_of(&part["content"]);
                    book(&mut out.chains, *n, cmd, &said, part["is_error"] == true);
                }
            }
        }
    }
    (out.calls > 0).then_some(out)
}

// Which of `BARS` was in force at `began`.
fn bar_at(began: &str) -> usize {
    BARS.iter()
        .rposition(|(from, _)| *from <= began)
        .unwrap_or(0)
}

fn median(of: impl Iterator<Item = u64>) -> usize {
    let mut v: Vec<u64> = of.collect();
    v.sort_unstable();
    let n = v.len();
    let middle = if n == 0 {
        0
    } else {
        v[(n - 1) / 2].midpoint(v[n / 2])
    };
    usize::try_from(middle).unwrap_or(usize::MAX)
}

fn mean(of: impl Iterator<Item = f64>, n: usize) -> f64 {
    // the sum of none is -0 by `sum`
    of.fold(0.0, |a, b| a + b) / float(n.max(1))
}

fn whole(x: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a mean of byte counts"
    )]
    thousands(x.round() as usize)
}

fn capped_row(out: &mut String, title: &str, of: &[&Session]) {
    let past = of.iter().filter(|s| s.peak > CAP).count();
    // the bars its refusals named, which show a bar that has no row of `BARS` yet
    let mut named: BTreeMap<usize, usize> = BTreeMap::new();
    for c in of.iter().flat_map(|s| &s.chains) {
        *named.entry(c.bar).or_default() += 1;
    }
    let named: Vec<String> = named
        .iter()
        .map(|(bar, n)| format!("{} ({n})", thousands(*bar)))
        .collect();
    #[expect(clippy::cast_precision_loss, reason = "token counts far below 2^52")]
    let spent = mean(of.iter().map(|s| s.spent as f64), of.len()) / 1e6;
    let _ = writeln!(
        out,
        "| {title} | {} | {past} | {:.1}%{} | {} | {} | {spent:.2} | {} |",
        of.len(),
        100.0 * mean(std::iter::once(float(past)), of.len()),
        scatter::behind(scatter::share(past, of.len())),
        thousands(median(of.iter().map(|s| s.peak))),
        median(of.iter().map(|s| s.calls as u64)),
        named.join(", "),
    );
}

fn chain_row(out: &mut String, title: &str, of: &[&Chain]) {
    let n = of.len();
    let pairs: Vec<(f64, f64)> = of.iter().map(|c| (c.back, float(c.asked))).collect();
    let asked = mean(pairs.iter().map(|p| p.1), n);
    let back = mean(pairs.iter().map(|p| p.0), n);
    let _ = writeln!(
        out,
        "| {title} | {n} | {} | {} | {} | {:.0}%{} | {} | {} |",
        of.iter().map(|c| c.refusals).sum::<usize>(),
        whole(asked),
        whole(back),
        100.0 * back / asked.max(1.0),
        scatter::behind(scatter::ratio(&pairs).map(|e| e * 100.0)),
        of.iter().filter(|c| c.back == 0.0).count(),
        whole(mean(of.iter().map(|c| float(c.beside)), n)),
    );
}

fn report(found: &[Session]) -> String {
    let mut out = "| the bar at its start, model, tree | builders | past 300,000 tokens | share | peak, median | calls, median | M tokens read a builder | refusals by the bar they named |\n|---|---:|---:|---:|---:|---:|---:|---|\n".to_owned();
    for (at, (_, bar)) in BARS.iter().enumerate() {
        let of: Vec<&Session> = found.iter().filter(|s| bar_at(&s.began) == at).collect();
        let mut kinds: BTreeMap<(&str, &str), Vec<&Session>> = BTreeMap::new();
        for s in &of {
            kinds.entry((&s.model, &s.tree)).or_default().push(s);
        }
        if !of.is_empty() {
            capped_row(&mut out, &format!("{bar}: all"), &of);
        }
        for ((model, tree), of) in kinds {
            capped_row(&mut out, &format!("{bar}: {model}, {tree}"), &of);
        }
    }
    out += "\n| after a refused read | chains | refusals | bytes asked, mean | read back in 5 calls, mean | share | nothing read back | refusal and commands, bytes, mean |\n|---|---:|---:|---:|---:|---:|---:|---:|\n";
    let every: Vec<&Chain> = found.iter().flat_map(|s| &s.chains).collect();
    chain_row(&mut out, "all", &every);
    let bars: BTreeSet<usize> = every.iter().map(|c| c.bar).collect();
    for bar in bars {
        let of: Vec<&Chain> = every.iter().filter(|c| c.bar == bar).copied().collect();
        chain_row(
            &mut out,
            &format!("refused at {} bytes", thousands(bar)),
            &of,
        );
    }
    let (given, parts): (Vec<&Chain>, Vec<&Chain>) = every.iter().partition(|c| c.whole);
    chain_row(&mut out, "WHOLE_READ_OK then given", &given);
    chain_row(&mut out, "without it", &parts);
    out
}

// `measure builder-context <since, ISO UTC> [<until, ISO UTC>]`
pub fn cli(args: &[String], projects: &Path) -> Reply {
    let (since, until) = match args {
        [since] => (since.as_str(), "9999"),
        [since, until] => (since.as_str(), until.as_str()),
        _ => ("", ""),
    };
    let Some(from) = karo_check_rounds::checks::arbiter::iso_seconds(since) else {
        return super::reply(
            String::new(),
            "usage: make builder-context SINCE=<ISO UTC> [UNTIL=<ISO UTC>]\n".to_owned(),
            2,
        );
    };
    // a transcript last written before the window began in no part of it
    let fresh = |p: &Path| {
        let at = std::fs::metadata(p).and_then(|m| m.modified()).ok();
        at.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .is_some_and(|t| t.as_secs_f64() >= from)
    };
    let found: Vec<Session> = every_transcript(projects, fresh)
        .iter()
        .filter_map(|p| one(&builder(p, since, until)?))
        .collect();
    super::reply(report(&found), String::new(), 0)
}

#[cfg(test)]
mod tests;
