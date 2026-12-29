// A plan read for its review: each task's section and each block of a plan, their digests, a typo told from a change, and which
// blocks decide nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use karo_os::plan_text::HEAD;
pub(super) use karo_os::plan_text::{
    blocks, leading_task, leading_tasks, ordered_sections, TASK_ID,
};

// The digests, in a file of their own so that the code computing them is one closed set, which the digest index is stamped by.
pub(super) mod digests;
pub(super) use digests::{block_digest, digest, strip_archive};

// `{task id: its section}` ([`karo_os::plan_text::task_sections`]), each parse counted for the tests: parsing the whole plan again
// for every task a judgment reads is easy to write and slow.
pub(super) fn task_sections(plan: &str) -> BTreeMap<String, String> {
    #[cfg(test)]
    PARSES.with(|n| n.set(n.get() + 1));
    karo_os::plan_text::task_sections(plan)
}

// How many times this thread has parsed a plan's task sections ([`task_sections`]), for the tests.
#[cfg(test)]
pub(super) fn parses() -> usize {
    PARSES.with(std::cell::Cell::get)
}

#[cfg(test)]
thread_local! {
    static PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// Words a "typo" may never touch: a number, a quantity, a negation or a quantifier changes a decision however few letters it moves
// - "two" -> "ten", "all" -> "any", "must" -> "may".
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
// no setting: `max` here is a word of English that states a figure, no effort
const GUARDED: [&str; 74] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
    "thirty",
    "forty",
    "fifty",
    "hundred",
    "thousand",
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "half",
    "twice",
    "once",
    "double",
    "triple",
    "not",
    "no",
    "never",
    "none",
    "except",
    "unless",
    "only",
    "all",
    "any",
    "each",
    "every",
    "some",
    "few",
    "many",
    "most",
    "more",
    "less",
    "fewer",
    "may",
    "must",
    "should",
    "shall",
    "can",
    "cannot",
    "before",
    "after",
    "above",
    "below",
    "over",
    "under",
    "min",
    "max",
    "least",
];
// How many words a typo-scale edit may change in the block or section compared.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
const TYPO_WORDS: usize = 3;

// Every plan pattern, its search given no step limit. `fancy_regex` runs a pattern with a word boundary or a lookaround in its own
// backtracking VM, which gives up a search past a million steps, about one a character on an unanchored search, with an `Err` its
// iterators repeat without advancing. On a plan of a megabyte a loop that skips errors then never ends, and a single search quietly
// reads as no match. With no limit the search runs to its end, a fraction of a second on a plan of that size. The VM's stack limit
// still errs on a greedy span near a megabyte, which is why the scans here end at an error (`map_while(Result::ok)`) and never skip
// one.
pub(super) fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// What `pattern`, which reads one line from its start, finds in `text`, each with the place of its line: asked only of the lines `opens`
// lets through, a cheap test that every match passes. WHY: the plan and its archive are some 10 MB, and a pattern with a word boundary
// takes its machine a step or more a character over all of it; three quarters of `make decide`'s own time went there (S2304). A search of one
// short line costs some 9,000 instructions too, so the test asks for more than a heading where the pattern does.
pub(super) fn in_lines<'t>(
    text: &'t str,
    opens: impl Fn(&str) -> bool,
    pattern: &'t Regex,
) -> impl Iterator<Item = (usize, Captures<'t>)> {
    let mut next = 0;
    let lines = text.split('\n').map(move |line| {
        let at = next;
        next += line.len() + 1;
        (at, line)
    });
    let could = lines.filter(move |(_, line)| opens(line));
    could.filter_map(|(at, line)| Some((at, pattern.captures(line).ok()??)))
}

// Does `line` open as a heading does?
pub(super) fn heading(line: &str) -> bool {
    line.starts_with('#')
}

// Is `line` a task's box: whether it is open, and the task.
pub(super) fn boxed(line: &str) -> Option<(bool, &str)> {
    let mark = line.trim_start().strip_prefix("- [")?;
    let (mark, rest) = mark.split_once("] ")?;
    let known = matches!(mark, " " | "x" | "X");
    Some((mark == " ", leading_task(rest)?)).filter(|_| known)
}

static FOUND_WORKING: LazyLock<Regex> = LazyLock::new(|| re(r"found working ([ST]\d+[a-z]?)\b"));
static WORD: LazyLock<Regex> = LazyLock::new(|| re(r"[A-Za-z0-9]+"));
// A part B's heading, one task's or a bundle's (`### T5, T6 part B (`, the one section a red gate's ruling owes the batch).
pub(super) static PART_B: LazyLock<Regex> =
    LazyLock::new(|| re(r"^### [ST]\d+[a-z]?(?:,\s*[ST]\d+[a-z]?)*\s+part B \("));
static DEFINED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\*\*(D\d+[a-z]?) - "));
static APPROACH: LazyLock<Regex> = LazyLock::new(|| re(r"^### [ST]\d+[a-z]?\s+Approach\b"));
static ITEM: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^(\d+)\.\s+\*\*[^*]*\*\*[ \t]*"));
// The ids an approach answer may name and nothing else: decisions, requirements, criteria, research, tasks, a feature, a date.
static IDS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\bD\d+[a-z]?\b|\bFR-\d+[a-z]?\b|\bSC-\d+\b|\bR\d+\b|\b[ST]\d+[a-z]?\b|\bfeature \d{3}\b|\b\d{4}-\d\d-\d\d\b",
    )
});
static DECISION_ID: LazyLock<Regex> = LazyLock::new(|| re(r"\bD\d+[a-z]?\b"));
static FILLER: LazyLock<Regex> = LazyLock::new(|| re(r"(?:\s|[,;.:]|\band\b)+"));
static LANDS_OPEN: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\*\*Lands open\*\*:.*$"));
static BARE_TASK: LazyLock<Regex> = LazyLock::new(|| re(r"\b[ST]\d+[a-z]?\b"));
pub(super) static REPEAT: LazyLock<Regex> = LazyLock::new(|| re(r"#\d+$"));
static PARENTHETICAL: LazyLock<Regex> = LazyLock::new(|| re(r"\s*\([^()]*\)\s*$"));
static DECISIONS_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^#{3,4}\s+[ST]\d+[a-z]?\s+Decisions\s*$"));
static NEXT_HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{2,4}\s"));
static DECISION_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\*\*D\d+[a-z]?\s+-\s"));

// The Damerau-Levenshtein distance of two short words (a transposition is one edit).
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev2: Vec<usize> = Vec::new();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i];
        for j in 1..=b.len() {
            let mut best = (prev[j] + 1)
                .min(cur[j - 1] + 1)
                .min(prev[j - 1] + usize::from(a[i - 1] != b[j - 1]));
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(prev2[j - 2] + 1);
            }
            cur.push(best);
        }
        prev2 = std::mem::replace(&mut prev, cur);
    }
    prev[b.len()]
}

fn words(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    WORD.find_iter(&lower)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect()
}

// Whether `new` differs from `old` by typos alone: white space, re-wrapping, case and punctuation; at most [`TYPO_WORDS`] words
// replaced, each by a near spelling, none of them with a digit or a guarded word; no word added or removed. Anything else counts as
// a decision added or changed, which errs toward another review: a decision that nobody reviewed is what this gate exists to stop.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
pub(super) fn typo_only(old: &str, new: &str) -> bool {
    let (a, b) = (words(old), words(new));
    if a.len() != b.len() {
        return false;
    }
    let changed: Vec<(&String, &String)> = a.iter().zip(&b).filter(|(x, y)| x != y).collect();
    changed.len() <= TYPO_WORDS
        && changed.iter().all(|(x, y)| {
            let guarded = GUARDED.contains(&x.as_str()) || GUARDED.contains(&y.as_str());
            let digit = x.chars().chain(y.chars()).any(char::is_numeric);
            let allowed = if x.chars().count().min(y.chars().count()) <= 4 {
                1
            } else {
                2
            };
            !guarded && !digit && distance(x, y) <= allowed
        })
}

// The tasks split off from each task of a plan and its archive, read on the first ask and kept: reading them parses both texts whole, and
// a judgment asks once for each block that changed. A split is recorded when the new task's heading says it was "found working <task>".
pub(super) struct Splits<'p> {
    // the plan and its archive as one text
    whole: Box<dyn Fn() -> String + 'p>,
    of: std::cell::OnceCell<BTreeMap<String, Vec<String>>>,
}

impl<'p> Splits<'p> {
    pub(super) fn of(whole: impl Fn() -> String + 'p) -> Self {
        Self {
            whole: Box::new(whole),
            of: std::cell::OnceCell::new(),
        }
    }

    // The tasks split off from `task`, in the order of their ids.
    fn from(&self, task: &str) -> &[String] {
        let read = || {
            let mut of: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for (split, section) in task_sections(&(self.whole)()) {
                let title = section.split('\n').next().unwrap_or("");
                for found in FOUND_WORKING.captures_iter(title).map_while(Result::ok) {
                    let first = of.entry(found[1].to_owned()).or_default();
                    if split != found[1] && !first.contains(&split) {
                        first.push(split.clone());
                    }
                }
            }
            of
        };
        self.of
            .get_or_init(read)
            .get(task)
            .map_or(&[], Vec::as_slice)
    }
}

// `old`, a text of `task`'s, with one other task id in it renamed to a task split off from `task` ([`Splits`]), where that rename (typos
// aside) is the whole edit; else `old` as it is.
pub(super) fn repointed(old: &str, new: &str, task: &str, splits: &Splits<'_>) -> String {
    let splits = splits.from(task);
    if splits.is_empty() {
        return old.to_owned();
    }
    let named: BTreeSet<&str> = TASK_ID
        .find_iter(old)
        .map_while(Result::ok)
        .map(|m| m.as_str())
        .collect();
    for b in splits {
        for a in named.iter().filter(|a| **a != b && **a != task) {
            let candidate = re(&format!(r"\b{}\b", fancy_regex::escape(a)))
                .replace_all(old, b.as_str())
                .into_owned();
            if typo_only(&candidate, new) {
                return candidate;
            }
        }
    }
    old.to_owned()
}

// The section without its part B blocks that decide nothing.
pub(super) fn quiet_out(section: &str, plan: &str) -> String {
    let mut out = section.to_owned();
    for (key, body, _) in blocks(section) {
        if decides_nothing(&key, &body, plan, "") {
            out = out.replace(&body, "");
        }
    }
    out
}

fn defined_ids(text: &str) -> BTreeSet<String> {
    DEFINED
        .captures_iter(text)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect()
}

fn decision_ids(text: &str) -> BTreeSet<String> {
    DECISION_ID
        .find_iter(text)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect()
}

// `make task-add`'s own wording for items 6 and 9: an answer that is the template's says nothing new. Item 6 is read from the
// template itself ([`super::template`]), as its line after the bold label.
fn template_answers() -> BTreeMap<u32, String> {
    let item6 = super::template::TEMPLATE
        .lines()
        .find(|l| l.starts_with("6."))
        .and_then(|l| l.splitn(3, "**").nth(2))
        .unwrap_or("");
    BTreeMap::from([
        (6, item6.trim().to_owned()),
        (9, "Its tests red without D<n>.".to_owned()),
    ])
}

// An approach block that matches the template and decides nothing: every answer, its ids set aside, is bare or the template's own
// wording, it holds no number outside those ids, and every `D<n>` it names is defined elsewhere. An archive marker on its tail is
// no part of its last answer.
fn approach_decides_nothing(block: &str, plan: &str, done: &str) -> bool {
    let body = strip_archive(block);
    let marks: Vec<(u32, usize, usize)> = ITEM
        .captures_iter(&body)
        .map_while(Result::ok)
        .map(|c| {
            (
                c[1].parse().unwrap_or(0),
                c.get(0).map_or(0, |g| g.start()),
                c.get(0).map_or(0, |g| g.end()),
            )
        })
        .collect();
    if marks.is_empty() {
        return false;
    }
    let template = template_answers();
    let mut own = body.clone();
    for (i, (n, _, end)) in marks.iter().enumerate() {
        let stop = marks.get(i + 1).map_or(body.len(), |m| m.1);
        let answer = body[*end..stop]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if let Some(wording) = template.get(n) {
            let first = DECISION_ID
                .find(&answer)
                .ok()
                .flatten()
                .map_or("D<n>", |m| m.as_str());
            if answer == wording.replace("D<n>", first) {
                if *n == 6 {
                    own = own.replace(wording, "");
                }
                continue;
            }
        }
        let rest = IDS.replace_all(&answer, " ");
        if rest.chars().any(char::is_numeric) {
            return false;
        }
        let bare = FILLER.replace_all(&rest, " ").trim().to_lowercase();
        if !["", "n/a", "none", "yes", "one landing"].contains(&bare.as_str()) {
            return false;
        }
    }
    decision_ids(&own).is_subset(&defined_ids(&format!("{}{done}", plan.replace(block, ""))))
}

// Whether a part B block decides nothing: item 4 "No", item 5 "Neither", and every `D<n>` defined elsewhere. An approach block is
// asked in its own form ([`approach_decides_nothing`]), and any other block decides something.
pub(super) fn decides_nothing(key: &str, body: &str, plan: &str, done: &str) -> bool {
    if APPROACH.is_match(key).unwrap_or(false) {
        return approach_decides_nothing(body, plan, done);
    }
    if !PART_B.is_match(key).unwrap_or(false) {
        return false;
    }
    let answer = |n: u32| -> String {
        re(&format!(r"(?m)^{n}\.\s+\*\*[^*]*\*\*\s*(.*)$"))
            .captures(body)
            .ok()
            .flatten()
            .map_or(String::new(), |c| c[1].trim().to_lowercase())
    };
    re(r"^no\b").is_match(&answer(4)).unwrap_or(false)
        && re(r"^neither\b").is_match(&answer(5)).unwrap_or(false)
        && decision_ids(body).is_subset(&defined_ids(&format!("{}{done}", plan.replace(body, ""))))
}

fn task_tokens(line: &str) -> Vec<&str> {
    BARE_TASK
        .find_iter(line)
        .map_while(Result::ok)
        .map(|m| m.as_str())
        .collect()
}

// `body` with its `**Lands open**:` line put back as `earlier` had it, where the line's task ids are the earlier ones with others
// appended and nothing else is written: any other word, before, among or after them, may be a decision, so the line then stands as it is.
pub(super) fn lands_open_appended(earlier: &str, body: &str) -> String {
    let (Ok(Some(was)), Ok(Some(now))) = (LANDS_OPEN.find(earlier), LANDS_OPEN.find(body)) else {
        return body.to_owned();
    };
    let (a, b) = (task_tokens(was.as_str()), task_tokens(now.as_str()));
    let unique = b.iter().collect::<BTreeSet<_>>().len() == b.len();
    let head = was.as_str().trim_end_matches([' ', ',', ';', '.']);
    let ids_alone = now.as_str().strip_prefix(head).is_some_and(|added| {
        let bare = BARE_TASK.replace_all(added, " ");
        FILLER.replace_all(&bare, " ").trim().is_empty()
    });
    if !ids_alone || b.len() < a.len() || b[..a.len()] != a[..] || !unique {
        return body.to_owned();
    }
    format!(
        "{}{}{}",
        &body[..now.start()],
        was.as_str(),
        &body[now.end()..]
    )
}

// A block's heading without its closing parenthetical and without a repeat's `#2`.
pub(super) fn stem(key: &str) -> String {
    let bare = REPEAT.replace(key, "");
    PARENTHETICAL.replace(&bare, "").trim().to_owned()
}

// A block's text below its heading line, archive lines aside.
pub(super) fn below_heading(text: &str) -> String {
    strip_archive(text.split_once('\n').map_or("", |(_, rest)| rest))
        .trim()
        .to_owned()
}

// Does the task section's Decisions block declare wording only, with no decision beside it?
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
#[must_use]
pub fn wording_only(section: &str) -> bool {
    let Ok(Some(m)) = DECISIONS_BLOCK.find(section) else {
        return false;
    };
    let rest = &section[m.end()..];
    let body = NEXT_HEAD
        .find(rest)
        .ok()
        .flatten()
        .map_or(rest, |n| &rest[..n.start()]);
    body.contains("**Wording only.**") && !DECISION_LINE.is_match(body).unwrap_or(true)
}

// A heading's text, its `#`s and spaces gone.
pub(super) fn heading_text(key: &str) -> String {
    HEAD.replace_all(key, "$2").trim().to_owned()
}

#[cfg(test)]
mod tests;
