// What is refused of a task's question lists: a question due and not answered, an answer that names nothing to look up, a question or a
// whole list taken out in silence, and the trial's notes left empty. `make decide` asks for what is due before the work, and the tick, the
// hand-in's own among them, for all of it, at every review tier.
//
// WHAT CANNOT BE TOLD HERE is whether the thing an answer names bears it out: the plan's reviewer opens one or two (`bundle.rs`).
//
// There is no escape: `not settled` with what is missing is an answer to every question. The aim's list is of no type, so no reason takes it
// out.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked

use std::collections::BTreeSet;
use std::ops::Range;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_os::plan_text::task_sections;
use l7r_records::features::task_view;

use super::super::{once, sections::re};
use super::{
    every, has, headed, titled, AFTER, AIM, ANSWER, BOTH, CHANGE, CHANGED, COST, FIELD, LATER,
    MEASUREMENT, NOT_BEGUN, NOT_SAID, PROMPT, RULES, SPEED, TRIAL,
};

mod change;
pub mod should;
mod unfinished;
pub use change::{
    change_note, change_refusal, damage_named, earlier_attempts, past_cases, six_answered,
};

// What an answer names that can be looked up: code in backquotes, a link, a path, a file, a task, a ruling, a decision or a requirement by
// its id, a commit, a date, a make target, a quotation, or the question whose answer serves this one.
static NAMES: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"`[^`]{2,}`|https?://|[\w.-]+/[\w./-]*\.\w+|(?:[\w.-]+/){2,}|\b[\w-]+\.(?:rs|md|jsonl?|sh|toml|html|tsv|txt|log)\b|\b[STD]\d+[a-z]?\b|\b(?:RN|FR|SC)-\d+|\b[A-Z]+(?:_[A-Z]+)+\b|\b(?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])[0-9a-f]{8,40}\b|\b\d{4}-\d\d-\d\d\b|\bmake [a-z]+-[a-z-]+|"[^"]{8,}"|(?i:\bquestion \d+)"#,
    )
});
static WORD: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b(?:yes|no)\b"));
// The same in a builder's words, each kind one that [`NAMES`] knows.
const NAMED_AS: &str = "code or a test's name in backquotes, a path, a file's name, a task or decision by its id, a date, or `question <n>` of the list";
const UNSETTLED: &str = "not settled";
// The aims' answers as one paragraph, to the blank line or the heading after it, for a section that says small change.
static AIMS: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\*\*Aims\.\*\*[ \t]+([^\n]*(?:\n[^\n#][^\n]*)*)"));

// How many questions the aim's list holds, each answered by its number in the paragraph.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed
const AIM_QUESTIONS: usize = 3;

// The places of a list's block, by the words that open each.
const PLACES: [&str; 5] = [ANSWER, AFTER, TRIAL, COST, CHANGED];

// One question as a block holds it: its number, its title's line and what stands in its places.
struct Asked<'t> {
    n: usize,
    title: &'t str,
    places: Vec<(&'static str, Range<usize>)>,
}

// One list's block in a section: its list, its sort of work, the task it was copied here for (`, for S12`), the numbers it was filed with,
// its questions, and what stands under them.
struct Block<'t> {
    of: &'t str,
    sort: &'t str,
    whose: Option<&'t str>,
    filed: Vec<usize>,
    asked: Vec<Asked<'t>>,
    cost: Option<Range<usize>>,
    // which of the six on a process change altered the work
    changed: Option<Range<usize>>,
}

// `line`, a list's heading, as an empty block.
fn opened(line: &str) -> Option<Block<'_>> {
    let (_, rest) = line.trim_end().split_once(" Questions: ")?;
    let (said, page) = rest.split_once(" (docs/process/")?;
    let (of, sort) = said.split_once(',')?;
    Some(Block {
        of: of.trim(),
        sort: sort.trim(),
        whose: page.split_once(", for ").map(|(_, t)| t.trim()),
        filed: Vec::new(),
        asked: Vec::new(),
        cost: None,
        changed: None,
    })
}

// The numbers the line under a list's heading says it was filed with.
fn numbers(line: &str) -> Vec<usize> {
    let said = line
        .split_once(" Asked: ")
        .and_then(|(_, r)| r.split_once('.'));
    said.map_or(Vec::new(), |(all, _)| {
        all.split(", ").filter_map(|n| n.parse().ok()).collect()
    })
}

// The lists' blocks of `text`, in its order. What is written in a place runs to the next place, question, heading or comment.
fn read(text: &str) -> Vec<Block<'_>> {
    let mut out: Vec<Block<'_>> = Vec::new();
    // the place being read: a question's, or what the list cost
    let (mut at, mut inside, mut open) = (0, false, None);
    for line in text.split_inclusive('\n') {
        let start = at;
        at += line.len();
        if line.starts_with('#') {
            let block = headed(line).then(|| opened(line)).flatten();
            inside = block.is_some();
            open = None;
            out.extend(block);
            continue;
        }
        let Some(block) = out.last_mut().filter(|_| inside) else {
            continue;
        };
        if let Some(n) = titled(line) {
            open = None;
            block.asked.push(Asked {
                n,
                title: line,
                places: Vec::new(),
            });
        } else if let Some(place) = PLACES.into_iter().find(|p| line.starts_with(p.trim_end())) {
            let from = start + place.len().min(line.trim_end_matches('\n').len());
            open = Some(place);
            match block.asked.last_mut() {
                _ if place == COST => block.cost = Some(from..at),
                _ if place == CHANGED => block.changed = Some(from..at),
                Some(q) => q.places.push((place, from..at)),
                None => open = None,
            }
        } else if line.starts_with("How to answer: ") {
            block.filed = numbers(line);
        } else if line.starts_with("<!--") {
            open = None;
        } else if let Some(place) = open {
            let last = block.asked.last_mut().and_then(|q| q.places.last_mut());
            let running = match place {
                COST => block.cost.as_mut(),
                CHANGED => block.changed.as_mut(),
                _ => last.map(|(_, place)| place),
            };
            running.into_iter().for_each(|p| p.end = at);
        }
    }
    out
}

// Whether a question marked with the sorts it is asked of is asked of `sort`, the heading's own words; one with no such mark was filed
// because it is asked.
fn is_asked(q: &Asked, sort: &str) -> bool {
    let Some((_, of)) = q.title.split_once("(asked of: ") else {
        return true;
    };
    let of: Vec<&str> = of
        .split(')')
        .next()
        .unwrap_or_default()
        .split(", ")
        .collect();
    sort.split(" and ").any(|s| {
        let numbered = |c: char| c.is_ascii_digit() || c == ' ' || c == ':';
        let name = s.trim_end_matches(numbered);
        let touched = s[name.len()..]
            .split([' ', ':'])
            .any(|n| n.parse() == Ok(q.n));
        touched || of.iter().any(|o| o.eq_ignore_ascii_case(name.trim()))
    })
}

// What is wrong with an answer, or None: nothing written, nothing named that can be looked up, or `not settled` alone.
fn fault(said: &str) -> Option<&'static str> {
    let said = said.trim();
    if said.is_empty() || said.starts_with('<') {
        return Some("not answered");
    }
    if NAMES.is_match(said).unwrap_or(false) {
        return None;
    }
    match said.to_lowercase().split_once(UNSETTLED) {
        Some((_, missing)) if l7r_base::escape::enough(missing) => None,
        Some(_) => Some("`not settled` without what is missing"),
        None => Some("names nothing that can be looked up"),
    }
}

// Whether a trial's note says both of what it is asked.
fn noted(said: &str) -> bool {
    let says = |part: &str| WORD.is_match(part).unwrap_or(false);
    !said.trim().starts_with('<') && said.split(';').filter(|p| says(p)).count() >= 2
}

// What stands in the place `place` of a question, "" where it has none.
fn said_in<'t>(text: &'t str, q: &Asked, place: &str) -> &'t str {
    let found = q.places.iter().find(|(p, _)| *p == place);
    found.map_or("", |(_, at)| &text[at.clone()])
}

// The faults of a question's places in `text`: those due now, or with `done` all of them; `trial` where its list has the trial's notes.
fn faults(text: &str, q: &Asked, done: bool, trial: bool) -> Vec<&'static str> {
    let of = |place: &str| said_in(text, q, place);
    let mut out = Vec::new();
    if done || !q.title.contains(LATER) {
        out.extend(fault(of(ANSWER)));
    }
    if done && q.title.contains(BOTH) {
        out.extend(fault(of(AFTER)).map(|why| match why {
            "not answered" => "not answered for after the work",
            other => other,
        }));
    }
    if done && trial && !noted(of(TRIAL)) {
        out.push("its trial note not filled in (yes or no, twice)");
    }
    out
}

// What is wrong with `block` of `text`, a list of `task`, each fault with the questions it is of; "" where nothing is.
fn judged(text: &str, block: &Block, task: &str, done: bool) -> String {
    let of = block.of;
    if block.sort == NOT_SAID {
        return format!("{of}: its heading still says `{NOT_SAID}` - write the sort of work there, one its questions say they are asked of");
    }
    let asked: Vec<&Asked> = block
        .asked
        .iter()
        .filter(|q| is_asked(q, block.sort))
        .collect();
    if block.asked.is_empty() {
        return format!(
            "{of}: no question stands under its heading in the list's form, {}",
            list_form()
        );
    }
    if asked.is_empty() {
        return format!(
            "{of}: `{}` is no sort its questions are asked of",
            block.sort
        );
    }
    let there: BTreeSet<usize> = block.asked.iter().map(|q| q.n).collect();
    let trial = block.cost.is_some()
        || (block.asked.iter()).any(|q| q.places.iter().any(|(p, _)| *p == TRIAL));
    let mut found: Vec<(&str, Vec<String>)> = Vec::new();
    let mut add = |why: &'static str, n: usize| match found.iter_mut().find(|(w, _)| *w == why) {
        Some((_, all)) => all.push(n.to_string()),
        None => found.push((why, vec![n.to_string()])),
    };
    for n in block.filed.iter().filter(|n| !there.contains(n)) {
        add("taken out of the list", *n);
    }
    for q in asked {
        for why in faults(text, q, done, trial) {
            add(why, q.n);
        }
        let after = said_in(text, q, AFTER);
        if done && of == SPEED && q.n == unfinished::SHOULD_TAKE && fault(after).is_none() {
            unfinished::missing(after, task)
                .into_iter()
                .for_each(|why| add(why, q.n));
        }
    }
    let mut said: Vec<String> = found
        .into_iter()
        .map(|(why, all)| format!("{} {why}", all.join(", ")))
        .collect();
    let cost = block.cost.clone().map_or("", |at| &text[at]);
    if done
        && trial
        && (cost.trim().starts_with('<') || !cost.contains(|c: char| c.is_ascii_digit()))
    {
        said.push("what the list cost not said, in minutes and tokens".to_owned());
    }
    if said.is_empty() {
        return String::new();
    }
    format!("{of}: {}", said.join("; "))
}

// Whether every question due before the work is answered in the Measurement list of `section`'s own task, or None where it holds none. A list
// copied there for a task built inside it says nothing of the section's own work.
pub(in crate::plan) fn measured(section: &str) -> Option<bool> {
    let blocks = read(section);
    let mut own = blocks
        .iter()
        .filter(|b| b.whose.is_none() && b.of.eq_ignore_ascii_case(MEASUREMENT))
        .peekable();
    own.peek()?;
    Some(own.all(|b| judged(section, b, "", false).is_empty()))
}

// Does `section` say, on a line of its own, that the list `of` was taken out, of `whose` where it was another task's? Its reason names
// something that can be looked up, as an answer does: where the task has no plan review nobody else would weigh it.
fn taken_out(section: &str, of: &str, whose: Option<&str>) -> bool {
    let from = whose.map_or(String::new(), |t| format!(" of {t}"));
    let opens = format!("Questions taken out{from}: ");
    section.lines().any(|l| {
        let said = l.trim_start_matches("- ").strip_prefix(&opens);
        said.and_then(|l| l.split_once(" - "))
            .is_some_and(|(named, why)| has(named, of) && NAMES.is_match(why).unwrap_or(false))
    })
}

// What is said where `task`, or `host`'s section it is built in, holds the aim's questions no more: they are asked of every type of work.
fn aim_gone(task: &str, host: Option<&str>) -> String {
    let (at, ends) = host.map_or((task, String::new()), |h| (h, format!(", for {task}")));
    format!("{of}: not in {at}'s section, and asked of all work, so it cannot be taken out - put {task}'s back there, its heading `### {at} Questions: {of}, any work ({page}){ends}`", of = AIM.of, page = AIM.page())
}

// The lists the file of `task` says it was filed with; none where it is no file, or was filed before the field was written.
fn filed_with(dir: &Path, task: &str) -> String {
    let files = once::files(dir);
    let file = task_view::holding(&files, task).and_then(|f| f.task.as_ref().ok());
    file.and_then(|t| t.other(FIELD))
        .unwrap_or_default()
        .to_owned()
}

// Why `task` of the feature at `dir` is held for its questions, or None. `host` is the task whose section it was built inside, where its
// lists are then answered, each copied there under a heading that ends `, for <task>`: its own section stays unwritten. `done` asks for
// every answer, as the tick does; without it, for those due before the work.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked
#[must_use]
pub fn refusal(dir: &Path, task: &str, host: Option<&str>, done: bool) -> Option<String> {
    let sum = should::owed(dir, task, host, done, true);
    let whys = unanswered(dir, task, host, done, None);
    if whys.is_empty() {
        return sum;
    }
    let sum = sum.map_or_else(String::new, |s| format!("; {s}"));
    let when = if done { "" } else { " due before the work" };
    let bound = super::super::small::UNDER;
    Some(format!("{task}'s questions{when} are not all answered - {}. {}. A change under {bound} code lines owes none of them, and one under the setting `small-change-lines` whose section says small change its three aims alone: make it first, then ask again{sum}", whys.join("; "), an_answer()))
}

// What a small change (`small.rs`) still owes of `task`'s questions, or None: its aims, and a speed-up's sum (`should.rs`). Where its section says small change no plan review rules on
// its three aims, so the builder answers them, in one `**Aims.**` paragraph or in the list; no other list is asked, since nobody would read
// it. A task built inside another's section answers in its own list there, the paragraph being of the host's.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed
#[must_use]
pub fn aims_refusal(dir: &Path, task: &str, host: Option<&str>, done: bool) -> Option<String> {
    let own = once::sections(dir).get(task).cloned();
    let said = own.filter(|s| host.is_none() && super::super::checklist::says_small_change(s));
    let whys = match said.as_deref().and_then(paragraph) {
        Some(said) => aims_faults(said),
        None => unanswered(dir, task, host, done, Some(AIM.of)),
    };
    let sum = should::owed(dir, task, host, done, false);
    if whys.is_empty() {
        return sum;
    }
    let sum = sum.map_or_else(String::new, |s| format!("; {s}"));
    let lead = host.map_or_else(
        || format!("{task}'s section says small change"),
        |h| format!("{task} is built in {h}'s section, which says small change"),
    );
    let form = host.map_or_else(
        || format!("One paragraph does, {AIMS_FORM}, in place of every question list"),
        |h| format!("The `**Aims.**` paragraph there answers for {h} alone: {task}'s three are answered in {task}'s own list, {}", list_form()),
    );
    Some(format!("{lead}, so no plan review rules on its three aims and its builder answers them - {}. {form}. {}{sum}", whys.join("; "), an_answer()))
}

// The form of a small change's aims.
pub(crate) const AIMS_FORM: &str = "`**Aims.** (1) <is the complaint right> (2) <is the thing counted right, and why so much> (3) <what takes the cause away>`";

// How a question and its answer are written in a list, as [`titled`] and [`read`] know them.
fn list_form() -> String {
    format!("each of its questions a line `<number>. **<the question>**` and under it a line `{ANSWER}<what was seen>`")
}

// The `**Aims.**` paragraph of `section`, or None.
fn paragraph(section: &str) -> Option<&str> {
    let found = AIMS.captures(section).ok().flatten()?;
    found.get(1).map(|m| m.as_str())
}

// What is wrong with the aims' paragraph `said`: a question whose `(<n>)` is not there or has no words after it, or nothing named in the
// whole of it that can be looked up.
fn aims_faults(said: &str) -> Vec<String> {
    let mut parts = vec![""; AIM_QUESTIONS];
    for (n, part) in parts.iter_mut().enumerate() {
        let after = said.split_once(&format!("({})", n + 1));
        let rest = after.map_or("", |(_, rest)| rest);
        let next = rest.find(&format!("({})", n + 2)).unwrap_or(rest.len());
        *part = rest[..next].trim();
    }
    let open: Vec<String> = (1..)
        .zip(&parts)
        .filter(|(_, p)| p.is_empty() || p.starts_with('<'))
        .map(|(n, _)| format!("({n})"))
        .collect();
    if !open.is_empty() {
        return vec![format!(
            "its `**Aims.**` paragraph does not answer {}",
            open.join(", ")
        )];
    }
    let why = fault(said).map(|why| format!("its `**Aims.**` paragraph {why}"));
    why.into_iter().collect()
}

// What `make decide` takes for an answer, said by `make plan-section` of `shown`, what it prints, while an answer is still to be written; ""
// where none is.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answer_can_be_looked_up
pub(in crate::plan) fn form_told(shown: &str) -> String {
    if !shown.contains(PROMPT) && !shown.contains(NOT_BEGUN) {
        return String::new();
    }
    format!("Each answer names what was seen, as {NAMED_AS}; or says `{UNSETTLED}: <what is missing>`. `make decide` refuses one that does neither, but for 3, 5 and 6 on a process change.\n")
}

// How an answer is written, said after what is missing.
fn an_answer() -> String {
    format!("An answer names what was seen, as {NAMED_AS}; `not settled: <what is missing>` is one too ({RULES}; `make plan-section T=<task> LISTS=1` prints what settles each)")
}

// What stands unanswered of `task`'s lists, as [`refusal`] asks it: of every list, or of the list `only` alone where its section says small
// change, and nothing where it does not.
fn unanswered(
    dir: &Path,
    task: &str,
    host: Option<&str>,
    done: bool,
    only: Option<&str>,
) -> Vec<String> {
    let open = once::sections(dir);
    let own = open.get(task).map_or("", String::as_str);
    let archived;
    let section = match host {
        None => own,
        Some(h) => match open.get(h) {
            Some(section) => section,
            None => {
                archived = task_sections(&once::plan_done(dir));
                archived.get(h).map_or("", String::as_str)
            }
        },
    };
    if only.is_some() && !super::super::checklist::says_small_change(section) {
        return Vec::new();
    }
    let within = |of: &str| only.is_none_or(|o| o.eq_ignore_ascii_case(of));
    let whose = host.map(|_| task);
    let blocks = read(section);
    let here: Vec<&Block> = blocks
        .iter()
        // the process change's block is asked by `change.rs`, before the review alone
        .filter(|b| b.whose == whose && within(b.of) && b.of != CHANGE.of)
        .collect();
    let mut whys: Vec<String> = here
        .iter()
        .map(|b| judged(section, b, task, done))
        .collect();
    whys.retain(|w| !w.is_empty());
    let header = filed_with(dir, task);
    let in_own = read(own);
    for list in every().filter(|l| within(l.of)) {
        let owed = has(&header, list.of) || in_own.iter().any(|b| b.of == list.of);
        let there = here.iter().any(|b| b.of.eq_ignore_ascii_case(list.of));
        // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aim_asked_first
        if owed && !there && list.of == AIM.of {
            whys.push(aim_gone(task, host));
        } else if owed && !there && !taken_out(section, list.of, whose) {
            whys.push(host.map_or_else(
                || format!("{of}: the task was filed with this list and holds it no more - put it back, or say on a line of its own `Questions taken out: {of} - <why, naming what shows it: a path, a commit>`", of = list.of),
                |h| format!("{of}: not in {h}'s section, where {task} is built - copy {task}'s list there, its heading `### {h} Questions: {of}, <its sort> ({page}), for {task}`, or say there `Questions taken out of {task}: {of} - <why, naming what shows it: a path, a commit>`", of = list.of, page = list.page()),
            ));
        }
    }
    whys
}

// What no plan review reads, as `now` holds it, put back as `was` has it: the answers due after the work, the trial's notes and what a list
// cost. A section that differs from its reviewed text in these alone is that text.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.later_answers_void_nothing
pub(in crate::plan) fn with_later(was: &str, now: &str) -> String {
    let later = |text: &str| -> Vec<((String, usize, &'static str), Range<usize>)> {
        let mut out = Vec::new();
        for b in read(text) {
            let list = format!("{} {}", b.of, b.whose.unwrap_or_default());
            for q in b.asked {
                let due = q.title.contains(LATER);
                let places = q.places.into_iter().filter(|(p, _)| due || *p != ANSWER);
                out.extend(places.map(|(p, at)| ((list.clone(), q.n, p), at)));
            }
            out.extend(b.cost.map(|at| ((list.clone(), 0, COST), at)));
            out.extend(b.changed.map(|at| ((list, 0, CHANGED), at)));
        }
        out
    };
    let before = later(was);
    let mut out = now.to_owned();
    // from the end, so that a place's offsets hold until it is reached
    let mut places = later(now);
    places.sort_by_key(|(_, at)| at.start);
    for (key, at) in places.into_iter().rev() {
        if let Some((_, then)) = before.iter().find(|(k, _)| *k == key) {
            out.replace_range(at, &was[then.clone()]);
        }
    }
    out
}

#[cfg(test)]
mod tests;
