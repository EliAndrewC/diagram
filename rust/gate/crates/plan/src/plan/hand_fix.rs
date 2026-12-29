// THE ANSWERS OF A FIX MADE BY HAND. Such a fix has no task and no plan section, so its answers to `docs/process/hand-edit-checklist.md`
// were read by nobody once it was filed. `make hand-fix COMMIT=<commit> ANSWERS=<file>` checks that each question is answered and keeps
// the answers in the git common directory, by the commit. There the process rule can be judged as any other change's is, once the fix has
// landed: `make hand-fix COMMIT= DO=bundle` prints the dispatch and `make plan-verdict HANDFIX=<commit>` records the verdict beside them.
// A speed-up's sum is judged apart from its rule, by the plan's reviewer: `DO=bundle-sum` prints that dispatch, and its verdict has a place of
// its own in the kept row ([`SUM_VERDICT`]).
//
// THE FORM: each answer opens its line with its number, `1.` to `9.` and, for the six questions on a process change, `10.1` to `10.6`; a
// line that opens with no number goes on with the answer before it. `10.1` is written as a task's `rule` field is (`rule.rs`), and
// `none: <why>` there leaves the other five out.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answers_kept

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use karo_gate_core::plan::{git_line, pretty};
use karo_lane::owed_due::mend;
use karo_records::features::review_record::RULE_CHECK;
use serde_json::{json, Value};

pub use super::checklist::lands_code;
use super::questions::should;
use super::record::{Stop, REVIEWER};
use super::rule::{self, Said, Way};
pub use super::rule_first::alone::mended::names_alone;
use super::rule_first::alone::mended::ASKED;
pub use super::rule_first::alone::shapes_process;
use super::rule_first::alone::{one_in, ruled};
use super::rule_first::bundle::{write, Subject};
use super::rule_first::cut::Own;
use super::rule_first::{findings, hidden, FOUND};
use super::sections::digest;

pub mod unanswered;

// Where they are kept, under the git common directory.
const DIR: &str = "karo-hand-fixes";
// The questions of the page, the last of which is the six on a process change.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answered_whole
const PLAIN: std::ops::RangeInclusive<usize> = 1..=9;
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answered_whole
const CHANGE: std::ops::RangeInclusive<usize> = 2..=6;
const RULE: &str = "10.1";

fn refused<T>(why: impl Into<String>) -> Result<T, Stop> {
    Err(Stop::Refused(why.into()))
}

// The number of a question that `line` opens with, `3.` or `10.2`, and the words after it.
fn numbered(line: &str) -> Option<(String, &str)> {
    let (first, rest) = line.split_once(char::is_whitespace)?;
    let number = first.strip_suffix('.').unwrap_or(first);
    let plain = PLAIN
        .map(|n| n.to_string())
        .any(|n| first == format!("{n}."));
    let change = number == RULE || CHANGE.map(|n| format!("10.{n}")).any(|n| number == n);
    (plain || change).then(|| (number.to_owned(), rest.trim()))
}

// The answers of `text`, each by its number.
fn answers(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        if let Some((number, words)) = numbered(line) {
            out.push((number, words.to_owned()));
        } else if let Some((_, words)) = out.last_mut() {
            *words = format!("{words} {}", line.trim()).trim().to_owned();
        }
    }
    out
}

// The rule the answers name, written as a task's field is, or everything wrong with them.
fn checked(root: &Path, text: &str) -> Result<String, String> {
    let all = answers(text);
    let of = |n: &str| all.iter().find(|(m, _)| m == n).map(|(_, a)| a.as_str());
    let rule = of(RULE).unwrap_or_default();
    // the page's own words for work that bears on no rule
    let rule = rule
        .strip_prefix("no rule")
        .map_or_else(|| rule.to_owned(), |why| format!("none{why}"));
    let said = rule::read(&rule);
    let mut asked: Vec<String> = PLAIN.map(|n| n.to_string()).collect();
    if !matches!(said, Ok(Said::None(_))) {
        asked.extend(CHANGE.map(|n| format!("10.{n}")));
    }
    let mut wrong: Vec<String> = asked
        .iter()
        .filter(|n| !of(n).is_some_and(karo_base::escape::enough))
        .map(|n| format!("{n} is not answered"))
        .collect();
    let of_rule = |why: String| format!("{RULE}, its rule: {why}");
    match &said {
        Err(why) => wrong.push(of_rule(why.clone())),
        Ok(Said::Unsettled) => wrong.push(of_rule("`unsettled` is a program's word".to_owned())),
        // the fix has landed, so a rule it adds stands on its card already
        Ok(Said::Rules(named)) => {
            let old: Vec<_> = named
                .iter()
                .filter(|n| n.way != Way::Adds)
                .cloned()
                .collect();
            wrong.extend(rule::unknown(root, &Said::Rules(old)).map(of_rule));
        }
        Ok(Said::None(_)) => {}
    }
    if wrong.is_empty() {
        Ok(rule)
    } else {
        Err(wrong.join("; "))
    }
}

// `commit` as its whole id.
fn whole(root: &Path, commit: &str) -> Result<String, Stop> {
    let name = format!("{commit}^{{commit}}");
    let id = git_line(root, &["rev-parse", "--verify", "--quiet", &name]);
    // a name that opens with a dash would be read as an option
    if id.is_empty() || commit.starts_with('-') {
        return refused(format!("`{commit}` names no commit here"));
    }
    Ok(id)
}

// The file of the commit `id`.
fn kept_at(root: &Path, id: &str) -> PathBuf {
    let common = karo_text::layout::common_dir(root).unwrap_or_else(|| root.to_path_buf());
    common.join(DIR).join(format!("{id}.json"))
}

fn put(path: &Path, row: &Value) -> Result<(), Stop> {
    let _ = std::fs::create_dir_all(path.parent().unwrap_or(path));
    std::fs::write(path, pretty(row)).map_err(|e| Stop::Refused(format!("{}: {e}", path.display())))
}

fn kept(root: &Path, id: &str) -> Result<Value, Stop> {
    let text = std::fs::read_to_string(kept_at(root, id)).unwrap_or_default();
    serde_json::from_str(&text).or_else(|_| {
        refused(format!(
            "no answers of {id} are kept: make hand-fix COMMIT={id} ANSWERS=<file>"
        ))
    })
}

// Keep the answers `text` of the fix `commit`. Kept again, they take the place of the first and of the verdict on them.
fn keep(root: &Path, commit: &str, text: &str) -> Result<String, Stop> {
    let id = whole(root, commit)?;
    let rule = checked(root, text).or_else(|why| {
        refused(format!("{why}. Each answer opens its line with its number, `1.` to `9.` and `10.1` to `10.6` (docs/process/hand-edit-checklist.md); `10.1` is {}", rule::FORM))
    })?;
    let subject = git_line(root, &["show", "-s", "--format=%s", &id]);
    let authored = git_line(root, &["show", "-s", "--format=%at", &id]);
    let row = json!({"commit": id, "subject": subject, "authored": authored, "kept": super::now_utc(), "rule": rule, "answers": text, PASSED_OVER: passed_over(root, &subject)});
    put(&kept_at(root, &id), &row)?;
    let owed = owed_mend(root, &id);
    Ok(format!(
        "hand-fix: the answers of {} are kept, its rule `{rule}`\n{owed}",
        &id[..12]
    ))
}

// What a fix `id` kept while promotion stands red is told: filed is not fixed, and how its mend is owed; empty where promotion is not red.
// PROCESS: COORDINATOR_KEPT_AWAKE.mend_owed_till_passed
fn owed_mend(root: &Path, id: &str) -> String {
    let common = karo_text::layout::common_dir(root).unwrap_or_else(|| root.to_path_buf());
    let log = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    let red = mend::red_now(&karo_lane::lane_log::lines_with(&log, &["\"check\""]));
    red.map_or_else(String::new, |batch| {
        format!("hand-fix: promotion stands red ({batch}). If this fix mends it, it is not fixed yet: once it is filed, make promotion-mend C={} BATCH={batch}, which keeps it owed until a batch that holds it has passed; say it is fixed only then\n", &id[..12])
    })
}

// Every fix whose answers are kept under the git common directory `common`, by its commit; one that does not read is passed over.
#[must_use]
pub fn all(common: &Path) -> Vec<Value> {
    let files = std::fs::read_dir(common.join(DIR)).into_iter().flatten();
    let mut paths: Vec<PathBuf> = files.flatten().map(|e| e.path()).collect();
    paths.sort();
    let texts = paths.iter().filter_map(|p| std::fs::read_to_string(p).ok());
    texts
        .filter_map(|t| serde_json::from_str(&t).ok())
        .collect()
}

// The key of a kept row under which a speed-up's sum stands, by its task's id.
pub const SUM: &str = "sum";
// The key of the verdict on that sum alone. One judged before the two were parted has its ruling among the decisions of `verdict`.
pub const SUM_VERDICT: &str = "sum_verdict";

fn said_of<'v>(row: &'v Value, key: &str) -> &'v str {
    row[key].as_str().unwrap_or_default()
}

// Whether the decision `d` of a verdict rules on a speed-up's sum.
#[must_use]
pub fn rules_on_sum(d: &Value) -> bool {
    said_of(d, "id").starts_with(should::DECISION)
}

// The verdict of the kept `row` that rules on its sum, if any does.
#[must_use]
pub fn sum_ruled(row: &Value) -> Option<&Value> {
    let on_sum = |v: &&Value| {
        let all = v["decisions"].as_array();
        all.is_some_and(|d| d.iter().any(rules_on_sum))
    };
    [&row[SUM_VERDICT], &row["verdict"]]
        .into_iter()
        .find(on_sum)
}

// Whether the process rule of the kept `row` is still to be judged.
#[must_use]
pub fn rule_waits(row: &Value) -> bool {
    row["verdict"].is_null() && row[PASSED_OVER] != true
}

// The key of a kept row whose rule nobody judges, the lot having passed it over as it was kept.
pub const PASSED_OVER: &str = "passed_over";

// Does the lot pass over the landed change `subject` of the repository `root`? By a digest of its subject, which it keeps where a landing gives
// the commit a new id.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.one_in_five_judged
fn passed_over(root: &Path, subject: &str) -> bool {
    let sum = digest(subject.as_bytes());
    let number = u32::from_str_radix(sum.get(..8).unwrap_or_default(), 16).unwrap_or(0);
    number % one_in(root) != 0
}

// Whether the kept `row` holds a speed-up's sum that nobody has judged.
#[must_use]
pub fn sum_waits(row: &Value) -> bool {
    !said_of(row, SUM).is_empty() && sum_ruled(row).is_none()
}

// The fix as the bundle's writers read a task: its short id, and a line that carries its rule.
fn as_task(row: &Value) -> (String, String) {
    let of = |key: &str| row[key].as_str().unwrap_or_default();
    let id: String = of("commit").chars().take(12).collect();
    (id, format!("{} [rule: {}]", of("subject"), of("rule")))
}

// Write the bundle of the fix `commit` and return its dispatch: its process rule for `rule-check`, or with `on_sum` its speed-up's sum alone
// for the plan's reviewer, which is shown no answer on the rule.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look
fn bundle(root: &Path, out_root: &Path, commit: &str, on_sum: bool) -> Result<String, Stop> {
    let id = whole(root, commit)?;
    let row = kept(root, &id)?;
    let summed = said_of(&row, SUM);
    if on_sum && summed.is_empty() {
        return refused(format!("{id} holds no speed-up's sum"));
    }
    let task = as_task(&row);
    let apart = if on_sum { "-sum" } else { "" };
    let out = out_root.join(format!("hand-fix-{}{apart}", task.0));
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::create_dir_all(&out);
    let said = git_line(root, &["show", "-s", "--format=%B", &id]);
    let files = git_line(root, &["show", "--format=", "--name-only", &id]);
    let shown = format!("{said}\n\n{files}");
    let _ = std::fs::write(out.join("change.md"), hidden(&shown) + "\n");
    // a small change's task file holds its answers, which are opened last
    let diff = git_line(
        root,
        &["show", "--format=", &id, "--", ".", ":(exclude)specs"],
    );
    let _ = std::fs::write(out.join("change.diff"), diff + "\n");
    let tree = std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf());
    let (what, order, form, who, open) = if on_sum {
        let _ = std::fs::write(out.join("sum.md"), format!("{summed}\n"));
        let order = format!(
            "{}It stands in `sum.md`, by task; `none given` is refused.\n\n",
            should::JUDGED
        );
        let form = "{\"decisions\": [...]}".to_owned();
        ("the sum of its speed-up", order, form, REVIEWER, "")
    } else {
        let subject = Subject {
            tree: &tree,
            tasks: &[task],
            answers: row["answers"].as_str().unwrap_or_default().to_owned() + "\n",
            marks: BTreeSet::new(),
            earlier: String::new(),
            later: false,
            own: Own::of_commit(root, &id),
        };
        let form = format!("{{\"decisions\": [...], \"{FOUND}\": [...]}}");
        let open = " but the process rules' histories, as its MANIFEST says";
        let order = write(&out, &subject);
        ("its process rule", order, form, RULE_CHECK, open)
    };
    let manifest = out.join("MANIFEST.md");
    let but = if on_sum { "" } else { " but what step 2 opens" };
    let _ = std::fs::write(&manifest, format!("# What is judged of a landed change - {id}\n\nA fix made by hand, or a small change, has landed with no plan review. Judge {what} and nothing else. `change.md` is its message and the files it\nchanged, `change.diff` the change itself. Read these and nothing in the repository{but}.\n\n{order}{ASKED}\n\nRecord it: the JSON is `{form}`, written under /tmp, then `make -C {} plan-verdict HANDFIX={id} FILE=<it> AS={who}`.\n", tree.display()));
    Ok(format!("MODE 4: PLAN REVIEW of a fix made by hand or a small change, commit {id} ({what} alone, 529 FR-010), on its bundle: read {} and the files beside it, and nothing in the repository{open}.\n", manifest.display()))
}

// The verdict `review` on the fix `commit`, kept beside its answers: on its sum where every decision rules on that, else on its process rule.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look
fn record(root: &Path, commit: &str, review: &Value, declared: &str) -> Result<String, Stop> {
    let (decisions, verdict) = ruled(review, declared)?;
    let id = whole(root, commit)?;
    let row = kept(root, &id)?;
    let all = decisions.as_array().into_iter().flatten();
    let (sums, rest): (Vec<&Value>, Vec<&Value>) = all.partition(|d| rules_on_sum(d));
    let who = if sums.is_empty() {
        RULE_CHECK
    } else {
        REVIEWER
    };
    if declared != who || !(sums.is_empty() || rest.is_empty()) {
        return refused(format!("a landed change's process rule is judged by `{RULE_CHECK}` and its speed-up's sum, a decision `{}`, by `{REVIEWER}`, each in a verdict of its own", should::DECISION));
    }
    let mut kept_as = json!({"reviewed": super::today(), "declared": declared, "verdict": verdict, "decisions": decisions});
    let key = if sums.is_empty() {
        kept_as[FOUND] = json!(findings(root, &format!("{id}^"), review, &[as_task(&row)])?);
        "verdict"
    } else {
        SUM_VERDICT
    };
    // read again: the judge of the other part may have recorded its own meanwhile
    let mut row = kept(root, &id)?;
    row[key] = kept_as;
    put(&kept_at(root, &id), &row)?;
    Ok(format!(
        "plan-verdict: {verdict} recorded for the hand fix {}\n",
        &id[..12]
    ))
}

// `plan hand-fix keep <commit> <answers>`, `plan hand-fix bundle|bundle-sum <commit>` or `plan hand-fix record <commit> <json> --as <who>`.
pub(super) fn cli(words: &[String], root: &Path, out_root: &Path) -> Option<crate::Reply> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["hand-fix", "keep", commit, file] => std::fs::read_to_string(file)
            .map_err(|e| Stop::Refused(format!("{file}: {e}")))
            .and_then(|text| keep(root, commit, &text)),
        ["hand-fix", "bundle", commit] => bundle(root, out_root, commit, false),
        ["hand-fix", "bundle-sum", commit] => bundle(root, out_root, commit, true),
        ["hand-fix", "record", commit, file, "--as", who] => {
            super::parse_file(file).and_then(|v| record(root, commit, &v, who))
        }
        _ => return None,
    };
    Some(done.map_or_else(|stop| super::stop_reply("hand-fix", stop), super::said))
}

#[cfg(test)]
mod tests;
