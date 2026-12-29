// WHAT A LOOK'S READER ANSWERED, taken from its last message by `make pace-answered`: a line for each figure past its limit,
// `<figure>: <answer>`, the answer opening with one of [`KINDS`]; and one for each closed speed task it names, `<its id>: <answer>`. The answers are a row of their own, which the next look's page quotes.
//
// A figure with no such line, or a look whose reader never ran or said nothing, is left for promotion's runner to file
// (`karo_lane_facts::watch_filing`), so that nothing found is lost. While its task is open a later one is a note in it.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::fmt::Write as _;
use std::path::Path;

use karo_lane_facts::watch_filing::Filing;
use serde_json::{json, Map, Value};

use super::{keep, mends, page_of, rows, walk};

// The answers there are, and whether each names a task: a note in an open task, a new task put first, a task that takes the landing out, chance
// with its why, and a task that sets a wrong limit right.
const KINDS: [(&str, bool); 5] = [
    ("NOTE", true),
    ("TASK", true),
    ("OUT", true),
    ("CHANCE", false),
    ("LIMIT", true),
];

// Whether `word` is a task's id: `S12`, or `F529.T02`.
#[must_use]
pub fn is_id(word: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let after = |s: &str, c: char| s.strip_prefix(c).is_some_and(digits);
    after(word, 'S')
        || word
            .split_once('.')
            .is_some_and(|(f, t)| after(f, 'F') && after(t, 'T'))
}

// The answer to `figure` in `said`, where it has one that holds.
fn answer(said: &str, figure: &str) -> Option<String> {
    let opens = format!("{figure}:");
    let line = said.lines().rev().find_map(|l| {
        l.trim_start_matches(['-', ' ', '`', '*'])
            .strip_prefix(&opens)
    })?;
    let line = line.trim();
    let mut words = line.split(|c: char| c.is_whitespace() || c == ',');
    let kind = words.next()?;
    let (_, names) = KINDS.iter().find(|(k, _)| *k == kind)?;
    let holds = if *names {
        is_id(words.next()?.trim_end_matches([':', '-', '.']))
    } else {
        // a chance says why
        words.filter(|w| w.len() > 1).count() > 2
    };
    holds.then(|| line.to_owned())
}

fn filing(look: &Value, figure: &str, page: &Path) -> Filing {
    let utc = look["utc"].as_str().unwrap_or_default();
    // a figure of the whole look is past its limit in no task
    let of = match look["past"][figure].as_u64() {
        Some(n) if n > 0 => format!(" in {n} tasks"),
        _ => String::new(),
    };
    let page = page.display();
    let unmended = mends::said(look, figure);
    if !unmended.is_empty() {
        return Filing {
            key: format!("pace-{figure}-{utc}"),
            mark: format!("the look at finished tasks, {figure} and what it was to lower"),
            title: format!("{unmended}, and the look's reader gave no answer: find what still holds it up and mend it ({page})"),
            note: format!("{unmended}, unanswered: {page}"),
            asks: "Read the page as `.claude/agents/pace-look.md` says and do what the closed task was to. It is done when the figure has fallen.".to_owned(),
            ..Filing::default()
        };
    }
    if let Some(stands) = walk::said(look, figure) {
        let of = look["walk"]["task"].as_str().unwrap_or_default();
        return Filing {
            key: format!("pace-{figure}-{utc}"),
            mark: format!("the look at finished tasks, the step {figure}"),
            title: format!("{figure} took {of} {stands}, and the look's reader gave no answer: find why, and make it take what it should ({page})"),
            note: format!("{figure} took {of} {stands}, unanswered: {page}"),
            asks: "Read the page as `.claude/agents/pace-look.md` says and mend the cause. It is done when a look after it no longer asks of the step.".to_owned(),
            ..Filing::default()
        };
    }
    Filing {
        key: format!("pace-{figure}-{utc}"),
        mark: format!("the look at finished tasks, {figure}"),
        title: format!("{figure} was past its limit in the look of {utc} and its reader gave no answer: find the cause and mend it ({page})"),
        note: format!("{figure} past its limit{of} at {utc}, unanswered: {page}"),
        asks: "Read the page as `.claude/agents/pace-look.md` says and mend the cause. It is done when a look after it no longer names the figure.".to_owned(),
        ..Filing::default()
    }
}

// The answers to the look `utc` in its reader's log `at`, kept and what has none filed; what was done.
//
// # Errors
// There is no such look, or a file could not be written.
pub fn take(common: &Path, utc: &str, at: &Path) -> Result<String, String> {
    let all = rows(common);
    let look = all.iter().find(|r| r["utc"] == utc);
    let look = look.ok_or_else(|| format!("no look of {utc} in karo-lane/pace.jsonl"))?;
    let said = std::fs::read_to_string(at).unwrap_or_default();
    let mut answers = Map::new();
    let mut out = String::new();
    for figure in look["past"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, _)| k)
    {
        let given = answer(&said, figure);
        if given.is_none() {
            let left = filing(look, figure, &page_of(common, utc)).keep(common);
            left.map_err(|e| format!("its filing could not be written: {e}"))?;
        }
        let given = given.unwrap_or_else(|| "no answer, left to be filed".to_owned());
        let _ = writeln!(out, "{figure}: {given}");
        answers.insert(figure.clone(), json!(given));
    }
    keep(common, &json!({"answered": utc, "answers": answers}))?;
    Ok(out)
}
