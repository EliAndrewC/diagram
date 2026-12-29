// `make process-changes`: HOW THE CHANGES TO OUR PROCESS WENT, once each names its rule and answers the six questions. Printed first, one figure
// a line, are the three that judge `PROCESS_CHANGE_NAMES_ITS_RULE` itself; then a row a change; then what the reviewer's strictness is worth;
// then the rules that two models read (`pairs.rs`).
//
// WHAT IS COUNTED: the finished tasks whose file names a rule and holds the six questions answered. The finished tasks that name a rule
// without them were done before the questions were in force, and are given as a number. A field filed before its form was
// refused is read by the rules it cites (`adds A.one` with no sentence, `serves A.one, serves B.two`).
//
// A REPEAT is told by the words of a history entry: "a further attempt after <tasks>, not enough because <reason>", the reason one of the
// table in `docs/process/tooling-checklist.md` ([`REASONS`]) or `other`. One that its task did not call so is told by three things: a verdict
// that blocked on `Attempts`; the words "<task> was a further attempt after" in a later entry; and, to be read by hand, two changes of one
// rule of which none says it is a further attempt.
//
// THE BLOCKS (`rule_first/rounds.rs` of the plan crate writes their rows): borne out, where a later verdict was clear on other answers;
// withdrawn or overruled, where it was clear on the same; else open. That the answers changed does not show that they changed as asked.
//
// THE COST is that of the ledger's rows of MODE 4 which name the task: a plan review reads more than the rule, and its whole cost is in it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::scatter;
use karo_gate_plan::plan::hand_fix;
use karo_gate_plan::plan::questions::six_answered;
use karo_gate_plan::plan::rule::{self, Said};
use karo_records::features::lookup::{features, At, Which};
use karo_records::features::review_record::{DIR as REVIEWS, MOVED_FROM, RULE_ROUNDS, SECONDS};
use karo_records::features::task_file::listed;
use karo_records::ledger::folder;
use serde_json::Value;

use super::usage_log;

mod pairs;

// The reasons of the checklist's table, by their opening words.
const REASONS: [&str; 6] = [
    "a plain bug",
    "the rule was too loose",
    "nothing enforced the rule",
    "the wrong checklist was used",
    "a question was missing",
    "a reviewer did not see it",
];
const OTHER: &str = "other";
const ATTEMPTS: &str = "Attempts";
const ARBITER: &str = "round-arbiter";

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// Tasks as a page names them: `529 T04`, `F529.T04`, `483 T46, T47`, `S2005`.
static TASKS: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bF?(\d{3})[ .](T\d+[a-z]?(?:, T\d+[a-z]?)*)|\bS\d+[a-z]?\b"));
static CITED: LazyLock<Regex> = LazyLock::new(|| re(r"\b[A-Z][A-Z0-9_]*\.[a-z][a-z0-9_]*"));
static REPEAT: LazyLock<Regex> =
    LazyLock::new(|| re(r"a further attempt after (.+?),? not enough because (.{1,60})"));
static UNCALLED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(F?\d{3}[ .]T\d+[a-z]?|\bS\d+[a-z]?) was a further attempt after"));
static WALL: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d+(?:\.\d+)?) s$"));
static TOKENS: LazyLock<Regex> = LazyLock::new(|| re(r"([\d.]+)k in .*/ ([\d.]+)k out"));
static JUDGED: LazyLock<Regex> =
    LazyLock::new(|| re(r"\((?:standalone )?((?:F?\d{3}[ .])?[ST]\d+[a-z]?),"));

// The tasks `text` names, each as `529 T04` or `S2005`.
fn tasks(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for c in TASKS.captures_iter(text).map_while(Result::ok) {
        match c.get(1).zip(c.get(2)) {
            Some((f, list)) => out.extend(
                list.as_str()
                    .split(", ")
                    .map(|t| format!("{} {t}", f.as_str())),
            ),
            None => _ = out.insert(c[0].to_owned()),
        }
    }
    out
}

// `F529.T04` as a page names it, `529 T04`; a standalone task's id as it is.
fn spoken(id: &str) -> String {
    let both = id.strip_prefix('F').and_then(|r| r.split_once('.'));
    both.map_or_else(|| id.to_owned(), |(f, t)| format!("{f} {t}"))
}

// A finished process change: its name, the rules it names, and which of its questions it says altered the work, where it says.
struct Change {
    task: String,
    rules: Vec<String>,
    altered: Option<Vec<usize>>,
}

// The rules that a task's field names, each `<IDENT>.<rule>`.
fn cited(field: &str) -> Vec<String> {
    match rule::read(field) {
        Ok(Said::Rules(named)) => named.iter().map(rule::Named::cited).collect(),
        Ok(_) => Vec::new(),
        Err(_) => {
            let all = CITED.find_iter(field).map_while(Result::ok);
            all.map(|m| m.as_str().to_owned()).collect()
        }
    }
}

// The finished changes that answered the six.
#[derive(Default)]
struct Finished {
    all: Vec<Change>,
    // how many named a rule without them
    before: usize,
}

fn changes(root: &Path) -> Result<Finished, String> {
    let homes = features(At::Tree(root), Which::All)?;
    let mut out = Finished::default();
    for home in std::iter::once(None).chain(homes.iter().map(Some)) {
        for file in listed(At::Tree(root), home)?.iter().filter(|f| !f.open) {
            let Ok(task) = &file.task else { continue };
            let rules = task.other(rule::FIELD).map(cited).unwrap_or_default();
            if rules.is_empty() {
                continue;
            }
            // PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked, PROCESS_CHANGE_NAMES_ITS_RULE.first_tasks_say_what_changed
            let Some(altered) = six_answered(&task.text) else {
                out.before += 1;
                continue;
            };
            out.all.push(Change {
                task: spoken(file.id()),
                rules,
                altered,
            });
        }
    }
    Ok(out)
}

// What the histories say of repeats.
#[derive(Default)]
struct Repeats {
    // each earlier attempt, with the tasks that came after it and the reason
    after: BTreeMap<String, Vec<(String, &'static str)>>,
    // the tasks whose own entry says they are a further attempt
    called: BTreeSet<String>,
    // those a later entry says were one, uncalled
    uncalled: BTreeSet<String>,
}

// The files of every decision's history.
fn histories(root: &Path) -> Vec<String> {
    let under = |dir: &Path| -> Vec<std::path::PathBuf> {
        let all = std::fs::read_dir(dir).into_iter().flatten().flatten();
        all.map(|e| e.path()).collect()
    };
    let mut files = Vec::new();
    for decision in under(&root.join(rule::HOME)) {
        files.push(decision.join("history.md"));
        files.extend(under(&decision.join("history")));
    }
    files
        .iter()
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .collect()
}

fn repeats(root: &Path) -> Repeats {
    let mut out = Repeats::default();
    for text in histories(root) {
        for entry in text.split("\n## ").skip(1) {
            let own = tasks(entry.lines().next().unwrap_or_default());
            let flat = entry.split_whitespace().collect::<Vec<_>>().join(" ");
            for c in REPEAT.captures_iter(&flat).map_while(Result::ok) {
                let reason = REASONS
                    .into_iter()
                    .find(|r| c[2].starts_with(r))
                    .unwrap_or(OTHER);
                out.called.extend(own.iter().cloned());
                let by = own.iter().cloned().collect::<Vec<_>>().join(", ");
                for task in tasks(&c[1]) {
                    out.after
                        .entry(task)
                        .or_default()
                        .push((by.clone(), reason));
                }
            }
            let uncalled = UNCALLED.captures_iter(&flat).map_while(Result::ok);
            out.uncalled.extend(uncalled.map(|c| spoken(&c[1])));
        }
    }
    out
}

// What a task took by the usage log: all its tokens, and those of the six questions; none of the second in a line of before they were kept.
type Took = (f64, Option<f64>);

// Each task's [`Took`]: its last line without `after`, and the `after` lines that follow it. A bundle's line is each of its tasks'.
// `after` holds the time of the line before (`usage_log/after.rs`), so it is asked for as there or not.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted
fn took(common: &Path) -> BTreeMap<String, Took> {
    let text = std::fs::read_to_string(common.join(usage_log::FILE)).unwrap_or_default();
    let mut out: BTreeMap<String, Took> = BTreeMap::new();
    for row in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let Some(all) = row["tokens"]["total"].as_f64() else {
            continue;
        };
        // PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_cost_logged
        let block = row["rule_block"]["tokens"].as_f64();
        let feature = row["feature"].as_str().unwrap_or_default();
        for task in row["tasks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            let name = if task.starts_with('S') {
                task.to_owned()
            } else {
                format!("{feature} {task}")
            };
            match out.get_mut(&name).filter(|_| !row["after"].is_null()) {
                Some(was) => *was = (was.0 + all, was.1.map(|b| b + block.unwrap_or(0.0))),
                None => _ = out.insert(name, (all, block)),
            }
        }
    }
    out
}

// How a verdict that blocked on a rule ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum End {
    BorneOut,
    Withdrawn,
    Overruled,
    Open,
}

// Each task's blocks on its rule: how each ended and what it was for.
fn blocks(rows: &[Value]) -> Vec<(End, Vec<String>)> {
    let mut rows = rows.to_vec();
    rows.dedup();
    let clear = |r: &Value| r["blocked"].as_array().is_none_or(Vec::is_empty);
    let mut out = Vec::new();
    for (n, row) in rows.iter().enumerate().filter(|(_, r)| !clear(r)) {
        let mut later = rows[n..].iter().filter(|r| clear(r)).peekable();
        let any = later.peek().is_some();
        let same = later.find(|r| r["answers_sha256"] == row["answers_sha256"]);
        let end = match same {
            Some(r) if r["by"] == ARBITER => End::Overruled,
            Some(_) => End::Withdrawn,
            None if any => End::BorneOut,
            None => End::Open,
        };
        let on = row["blocked"].as_array().into_iter().flatten();
        out.push((
            end,
            on.filter_map(Value::as_str).map(str::to_owned).collect(),
        ));
    }
    out
}

// The kept verdicts of every feature, by task. A moved task's rows were copied with it, so those under a name it had before are left out.
#[derive(Default)]
struct Kept {
    rounds: BTreeMap<String, Vec<Value>>,
    // Opus's, where it read the rule too
    seconds: BTreeMap<String, Value>,
}

fn kept(common: &Path) -> Kept {
    let mut out = Kept::default();
    let mut left = BTreeSet::new();
    for file in std::fs::read_dir(common.join(REVIEWS))
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = file.file_name().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(file.path()).unwrap_or_default();
        // PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_verdicts_kept
        // most hold no such row, and parsing them all takes longer than the rest of the report
        let held = Some(text).filter(|t| t.contains(RULE_ROUNDS) || t.contains(SECONDS));
        let record: Value = held
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        let number = name.split('-').next().unwrap_or_default();
        let named = |task: &str| {
            if task.starts_with('S') {
                task.to_owned()
            } else {
                format!("{number} {task}")
            }
        };
        for row in record[RULE_ROUNDS].as_array().into_iter().flatten() {
            let task = named(row["task"].as_str().unwrap_or_default());
            let names = row[MOVED_FROM].as_array().into_iter().flatten();
            left.extend(names.filter_map(Value::as_str).map(str::to_owned));
            out.rounds.entry(task).or_default().push(row.clone());
        }
        for (task, second) in record[SECONDS].as_object().into_iter().flatten() {
            out.seconds.insert(named(task), second.clone());
        }
    }
    out.rounds.retain(|task, _| !left.contains(task));
    out
}

// A pass of the plan reviewer: which of the ledger's it is, its seconds and its thousands of tokens.
type Pass = (usize, f64, f64);

// The passes of the plan reviewer on each task, by the ledger. A pass has a row a finding, all with its one time and count of tokens, by
// which its rows are told as one. A pass on several tasks is each one's, under its one number.
fn passes(root: &Path) -> BTreeMap<String, Vec<Pass>> {
    let mut out: BTreeMap<String, Vec<Pass>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for file in folder::files(&root.join(folder::DIR)) {
        for line in folder::read(&file).unwrap_or_default().lines() {
            let cells: Vec<String> = line
                .trim()
                .trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_owned())
                .collect();
            if cells.len() != 10
                || !cells[2].contains("MODE 4")
                || !seen.insert([0, 2, 8, 9].map(|n| cells[n].clone()))
            {
                continue;
            }
            let number = |re: &Regex, text: &str, n: usize| -> f64 {
                let c = re.captures(text).ok().flatten();
                c.and_then(|c| c[n].parse().ok()).unwrap_or(0.0)
            };
            let pass = (
                seen.len(),
                number(&WALL, &cells[8], 1),
                number(&TOKENS, &cells[9], 1) + number(&TOKENS, &cells[9], 2),
            );
            for c in JUDGED.captures_iter(&cells[2]).map_while(Result::ok) {
                out.entry(spoken(&c[1])).or_default().push(pass);
            }
        }
    }
    out
}

#[expect(clippy::cast_precision_loss, reason = "counts of tasks")]
fn share(part: usize, all: usize) -> f64 {
    100.0 * part as f64 / all.max(1) as f64
}

fn said(all: impl IntoIterator<Item = String>) -> String {
    let all: Vec<String> = all.into_iter().collect();
    if all.is_empty() {
        "none".to_owned()
    } else {
        all.join(", ")
    }
}

// The three figures and a row a change.
fn changed(done: &Finished, repeats: &Repeats, took: &BTreeMap<String, Took>) -> String {
    let all = &done.all;
    let again = all
        .iter()
        .filter(|c| repeats.after.contains_key(&c.task))
        .count();
    let kept: Vec<(f64, f64)> = all
        .iter()
        .filter_map(|c| took.get(&c.task))
        .filter_map(|(all, six)| Some((*all, (*six)?)))
        .collect();
    let (whole, six) = kept
        .iter()
        .fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
    let part = 100.0 * six / f64::max(whole, 1.0);
    let shares: Vec<_> = kept.iter().map(|(all, six)| (*six, *all)).collect();
    let error = scatter::ratio(&shares).map(|e| 100.0 * e);
    let mut md = format!("# Process changes finished\n\nIt was used: {} changes answered the six questions ({} more named a rule before those were asked).\nIt works: {:.1}%{} of them were tried again, {again} (its line: 10%).\nIt broke nothing else: the six took {part:.1}%{} of the tokens of the {} whose cost was kept (its line: 5%).\n", all.len(), done.before, share(again, all.len()), scatter::behind(scatter::share(again, all.len())), scatter::behind(error), kept.len());
    md.push_str("\n| change | rules | the six, % of its tokens | answers that changed the work | tried again by, and why it was not enough |\n|---|---|---|---|---|\n");
    for c in all {
        let cost = took
            .get(&c.task)
            .and_then(|(all, six)| Some(100.0 * (*six)? / f64::max(*all, 1.0)));
        let cost = cost.map_or_else(|| "not kept".to_owned(), |x| format!("{x:.1}"));
        let altered = c.altered.as_ref().map_or_else(
            || "not said".to_owned(),
            |a| said(a.iter().map(usize::to_string)),
        );
        let after = repeats.after.get(&c.task).into_iter().flatten();
        let after = said(after.map(|(by, why)| format!("{by}: {why}")));
        let _ = writeln!(
            md,
            "| {} | {} | {cost} | {altered} | {after} |",
            c.task,
            c.rules.join(", ")
        );
    }
    let told: Vec<&Vec<usize>> = all.iter().filter_map(|c| c.altered.as_ref()).collect();
    let _ = write!(
        md,
        "\nEach question's answer changed the work, of the {} that say:",
        told.len()
    );
    for n in 1..=7 {
        let _ = write!(
            md,
            " {n}: {};",
            told.iter().filter(|a| a.contains(&n)).count()
        );
    }
    md.push('\n');
    md
}

// The reasons of every repeat the histories tell, whichever tasks they are of, and the repeats that were not called so.
fn repeated(all: &[Change], repeats: &Repeats, blocked: &BTreeSet<String>) -> String {
    let mut md = "\n## Repeats, in every history\n\n".to_owned();
    let whys: BTreeSet<(&String, &str)> = repeats
        .after
        .values()
        .flatten()
        .map(|(by, why)| (by, *why))
        .collect();
    for reason in REASONS.into_iter().chain([OTHER]) {
        let _ = writeln!(
            md,
            "- {reason}: {}",
            whys.iter().filter(|(_, w)| *w == reason).count()
        );
    }
    let mut of: BTreeMap<&String, Vec<&String>> = BTreeMap::new();
    for c in all {
        c.rules
            .iter()
            .for_each(|r| of.entry(r).or_default().push(&c.task));
    }
    let silent = of
        .iter()
        .filter(|(_, by)| by.len() > 1 && by.iter().all(|t| !repeats.called.contains(*t)));
    let silent = silent.map(|(rule, by)| {
        format!(
            "{rule} ({})",
            by.iter().map(|t| t.as_str()).collect::<Vec<_>>().join(" ")
        )
    });
    let _ = writeln!(md, "\nNot called a repeat by the task:\n- found by the reviewer: {}\n- let through, and told by a later entry: {}\n- to be read, one rule changed twice and no repeat said: {}", said(blocked.iter().cloned()), said(repeats.uncalled.iter().cloned()), said(silent));
    md
}

// What the reviewer's strictness is worth, over every task whose rule was judged since the verdicts are kept.
fn strict(
    rounds: &BTreeMap<String, Vec<Value>>,
    passes: &BTreeMap<String, Vec<Pass>>,
) -> (String, BTreeSet<String>) {
    let mut found = BTreeSet::new();
    let (mut ends, mut on) = (
        BTreeMap::<End, usize>::new(),
        BTreeMap::<String, usize>::new(),
    );
    for (task, rows) in rounds {
        for (end, ids) in blocks(rows) {
            *ends.entry(end).or_default() += 1;
            if ids.iter().any(|i| i == ATTEMPTS) {
                found.insert(task.clone());
            }
            ids.into_iter().for_each(|i| *on.entry(i).or_default() += 1);
        }
    }
    let of = |e: End| ends.get(&e).copied().unwrap_or(0);
    let own: Vec<&Vec<Pass>> = rounds.keys().filter_map(|t| passes.get(t)).collect();
    let sum = |skip: usize| {
        let mut counted = BTreeSet::new();
        let each = own.iter().flat_map(|p| p.iter().skip(skip));
        let each = each.filter(|(pass, ..)| counted.insert(*pass));
        each.fold((0, 0.0, 0.0), |(n, s, k), (_, wall, tokens)| {
            (n + 1, s + wall / 60.0, k + tokens / 1000.0)
        })
    };
    let ((n, min, tok), (n2, min2, tok2)) = (sum(0), sum(1));
    let on = said(on.into_iter().map(|(id, n)| format!("{id} {n}")));
    let md = format!("\n## What the reviewer's strictness is worth\n\n{} tasks had their rule judged since the verdicts are kept.\n\n- blocks borne out, the answers then changed: {}\n- blocks withdrawn on the same answers: {}\n- blocks the round arbiter overruled: {}\n- blocks with no clear verdict yet: {}\n- what they blocked on: {on}\n- all their reviews, whole plan reviews among them: {n}, {min:.0} minutes, {tok:.1}M tokens, the builder's own work between two of them left out\n- of those, the ones past a task's first: {n2}, {min2:.0} minutes, {tok2:.1}M tokens\n", rounds.len(), of(End::BorneOut), of(End::Withdrawn), of(End::Overruled), of(End::Open));
    (md, found)
}

// How many of the landed changes kept as `rows` the lot passed over, so that nobody judges their rule.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.one_in_five_judged
fn passed_over(rows: &[Value]) -> String {
    let n = rows.iter().filter(|r| r[hand_fix::PASSED_OVER] == true);
    format!(
        "- landed changes that the lot passed over, their rule judged by nobody: {}\n",
        n.count()
    )
}

// The whole report on the tree at `root`, whose git common directory is `common`.
fn report(root: &Path, common: &Path) -> Result<String, String> {
    let done = changes(root)?;
    let repeats = repeats(root);
    let kept = kept(common);
    let (strict, found) = strict(&kept.rounds, &passes(root));
    Ok(changed(&done, &repeats, &took(common))
        + &repeated(&done.all, &repeats, &found)
        + &strict
        + &passed_over(&hand_fix::all(common))
        + &pairs::section(&kept.rounds, &kept.seconds))
}

// `karo-gate measure process-changes`.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    if !args.is_empty() {
        return super::reply(String::new(), "usage: make process-changes\n".to_owned(), 2);
    }
    let common = karo_text::layout::common_dir(root).unwrap_or_else(|| root.join(".git"));
    match report(root, &common) {
        Ok(md) => super::reply(md, String::new(), 0),
        Err(why) => super::reply(String::new(), format!("process-changes: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
