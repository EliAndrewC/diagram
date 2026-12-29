// What a landing and a hand-in ask of the research claims (F532.T79). Each answer is the crate `l7r_gate_claims`' own, handed over as text:
// a line each, or JSON where a line would not hold it.
// PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind

use std::path::Path;

use karo_gate_core::Reply;
use l7r_gate_claims::claims;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::json;

fn read<T: DeserializeOwned>(input: &str) -> Result<T, String> {
    serde_json::from_str(input).map_err(|e| format!("its input is not what it reads: {e}"))
}

fn lines(input: &str) -> Vec<String> {
    input.lines().map(str::to_owned).collect()
}

// The bundles of the checks in flight, a path a line.
pub fn in_flight(root: &Path) -> Result<String, String> {
    claims::flight_live(root).map(|b| b.join("\n"))
}

// A landing's changed files, and the base its claims are read against ("" for none).
#[derive(Deserialize)]
struct Change {
    base: String,
    changed: Vec<String>,
}

// The open findings in the changed Rust files, each a line of the claims' report; a report that cannot be made is an error.
pub fn open(root: &Path, input: &str) -> Result<String, String> {
    let of: Change = read(input)?;
    let base = format!("--delta-base={}", of.base);
    let words = ["--root", &root.to_string_lossy(), &base, "report"].map(str::to_owned);
    let said = claims::cli(&words);
    if said.code != 0 {
        return Err(said.stderr);
    }
    Ok(claims::open_in(&said.stdout, &of.changed).join("\n"))
}

// Findings to file as an open task of the feature whose directory is `dir`, an absolute path.
#[derive(Deserialize)]
struct Carry {
    dir: String,
    keys: Vec<String>,
    ruling: String,
}

// What was filed. A caller that hears nothing knows by it that no program filed.
pub fn carry(input: &str) -> Result<String, String> {
    let of: Carry = read(input)?;
    claims::carry_keys(Path::new(&of.dir), "", &of.keys, &of.ruling)
}

// The keys of the claims that the checks in flight judge, one a line.
pub fn judged(root: &Path) -> String {
    let keys: Vec<String> = claims::in_flight_keys(root).into_iter().collect();
    keys.join("\n")
}

// The claims the changed files, a path a line, owe a check, a JSON list of each one's `key`, `why` and `by`, the files it is owed through.
pub fn owed(root: &Path, input: &str) -> Result<String, String> {
    let owed = claims::owed_in(root, &lines(input))?;
    let rows = owed
        .iter()
        .map(|o| json!({"key": o.key, "why": o.why, "by": o.by}));
    Ok(json!(rows.collect::<Vec<_>>()).to_string())
}

// `claims rekey` against the base `words` names, asked only where one of the changed files, a path a line, can move a row: it reads every
// claimed unit.
pub fn rekey(root: &Path, words: &[String], input: &str) -> Reply {
    let mut args = vec!["--root".to_owned(), root.to_string_lossy().into_owned()];
    args.extend(words.iter().map(|base| format!("--delta-base={base}")));
    args.push("rekey".to_owned());
    if input.lines().any(claims::rekeys) {
        return claims::cli(&args);
    }
    super::reply(String::new(), String::new(), 0)
}

// A hand-in's work: the files it changed, and whose it is.
#[derive(Deserialize)]
struct Work {
    from: String,
    files: Vec<String>,
}

// A task filed for each decision the files draw that waits for its research, a line for each.
pub fn follow_ups(root: &Path, input: &str) -> Result<String, String> {
    let of: Work = read(input)?;
    claims::backlog::filed(root, Some(&of.files), &of.from).map(|said| said.join("\n"))
}

#[cfg(test)]
mod tests;
