// The question lists attached to a task: the questions of `docs/process/question-lists/` that a task's types and its sort of work ask, as
// `make task-add` writes them into the task's file, each over a place for its answer.
//
// WHICH QUESTIONS. Each list's page holds a table, a row a question and a column a sort of work (`New`, `Changed`): `yes` where that sort is
// asked it, `if touched` where it is asked of a change that touches it, which the filing names by number. The filer says the sort, or the
// task's types show it ([`Shown`]). A page may name one lighter way in its prose, which [`LISTS`] holds, its test pinning it to the page. A column of other words (`When`) is no sort: it says when the
// question is due and is printed with it. The words are read from the page as the task is filed.
//
// WHAT THE TASK HOLDS is each question's title and the places for its answers ([`ANSWER`], [`AFTER`], [`TRIAL`], [`COST`]), so that the
// lists of three types fit under the size bar on a .md file with room for what is answered. What settles a question is read from the page
// wherever its list is shown ([`shown`]).
//
// THE AIM COMES FIRST ([`AIM`]): three questions of one page are asked once of every task that has a list, ahead of its types' own, so that
// no list, one written later among them, can leave them out. No filing says a sort for it, and it cannot be taken out of a task.
//
// A block no place of which is filled is part of the task's unfilled stub ([`super::template`]): nothing is decided yet. What is refused
// of the answers: `answers.rs`.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing

use std::fmt::Write as _;
use std::path::Path;

use l7r_os::plan_text::blocks;
use l7r_records::features::lookup::{features, At, Which};
use l7r_records::features::task_file::listed;

mod answers;
mod change;
pub(super) use answers::form_told;
pub use answers::should;
pub use answers::{
    aims_refusal, change_note, change_refusal, damage_named, earlier_attempts, past_cases, refusal,
    six_answered,
};
pub(super) use answers::{measured, with_later, AIMS_FORM};
pub use change::{change_block, changes_a_rule, noted_wanted, CHANGE};

// A list's lighter way for small work: its name, the questions it asks, and whether it asks those the change touches as well, which its
// filing names.
struct Light {
    name: &'static str,
    asks: &'static [usize],
    touches: bool,
}

// A sort of work that no filing says, since the task's types show it: the column `with` where they have `by`, else `without`.
struct Shown {
    by: &'static str,
    with: &'static str,
    without: &'static str,
}

// A type's list.
pub struct List {
    pub of: &'static str,
    page: &'static str,
    light: Option<Light>,
    shown: Option<Shown>,
}

// The type whose list a `PERF=1` filing is asked, whatever its own types are.
pub const SPEED: &str = "Speed-up";

// The type whose list holds what the filing checklist asks (`checklist.rs`).
pub const MEASUREMENT: &str = "Measurement";

// The type of a task that is there to spend fewer tokens.
pub const TOKEN: &str = "Token-efficiency";

const fn list(of: &'static str, page: &'static str) -> List {
    List {
        of,
        page,
        light: None,
        shown: None,
    }
}

// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_work_asked_less
// The lists attached, one for each type of work.
pub const LISTS: &[List] = &[
    List {
        of: "Hook",
        page: "docs/process/question-lists/hooks.md",
        light: Some(Light {
            name: "small change",
            asks: &[1],
            touches: true,
        }),
        shown: None,
    },
    list("Lane", "docs/process/question-lists/lane.md"),
    list(
        "Task handling",
        "docs/process/question-lists/task-handling.md",
    ),
    List {
        of: "Check",
        page: "docs/process/question-lists/checks.md",
        light: Some(Light {
            name: "small change",
            asks: &[1, 5],
            touches: true,
        }),
        shown: None,
    },
    list("Review", "docs/process/question-lists/reviews.md"),
    list("Rule text", "docs/process/question-lists/rule-text.md"),
    List {
        of: MEASUREMENT,
        page: "docs/process/question-lists/measurements.md",
        light: Some(Light {
            name: "quick count",
            asks: &[1, 3, 4, 10],
            touches: true,
        }),
        shown: None,
    },
    list("Map", "docs/process/question-lists/maps.md"),
    list("Research", "docs/process/question-lists/research.md"),
    List {
        of: SPEED,
        page: "docs/process/question-lists/speed-ups.md",
        light: None,
        shown: Some(Shown {
            by: "Map",
            with: "map work",
            without: "other work",
        }),
    },
    List {
        of: TOKEN,
        page: "docs/process/question-lists/token-efficiency.md",
        light: None,
        shown: Some(Shown {
            by: "",
            with: "any work",
            without: "any work",
        }),
    },
    list("Move", "docs/process/question-lists/moves.md"),
];

// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aim_asked_first
// What every task that has a list is asked ahead of it. Its one column is shown by any types at all.
pub const AIM: List = List {
    of: "Aim",
    page: "docs/process/question-lists/aim.md",
    light: None,
    shown: Some(Shown {
        by: "",
        with: "any work",
        without: "any work",
    }),
};

// Every list of a type there is, the aim's first.
pub fn every() -> impl Iterator<Item = &'static List> {
    std::iter::once(&AIM).chain(LISTS)
}

// The header field of a task's file that names the lists it was filed with.
pub const FIELD: &str = "questions";

const RULES: &str = "docs/process/question-lists/answering.md";
// The places under a question: its answer; for one due before the work and after it, what the work showed; and the trial's note.
const ANSWER: &str = "   - **Answer**: ";
const AFTER: &str = "   - **After the work**: ";
const TRIAL: &str = "   - **Trial**: ";
// The place under a list, the trial's too.
const COST: &str = "**What this list cost**: ";
// The place under the process change's six, for the first tasks that answer them.
const CHANGED: &str = "**Changed what was done**: ";
const PROMPT: &str = "<one or two sentences naming what you saw>";
const AFTER_PROMPT: &str = "<what it shows now, or unchanged and what shows it>";
const TRIAL_PROMPT: &str = "<cheap look settled it: yes or no; changed what was done: yes or no>";
const COST_PROMPT: &str = "<minutes and tokens, counted or a GUESS>";
const CHANGED_PROMPT: &str =
    "<the questions whose answer changed what was done, by number, or none>";
// The words before the names of the lists that [`set_aside`] leaves out.
const NOT_BEGUN: &str = "question lists not begun: ";
// How a list of a filing that named no sort is headed.
const NOT_SAID: &str = "sort not said";

// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.first_tasks_noted
// How many tasks that carry the Hook or the Measurement list are filed with a place for the trial's note at each answer, which the trial
// (S1092) counts: 20, a GUESS. Until then every list filed has them.
const TRIAL_TASKS: usize = 20;

// Is a list filed now to have the trial's places? Counted over the task files of the tree at `root`, open and closed. Two filings in trees
// apart may each be the last, which harms nothing.
#[must_use]
pub fn trial_wanted(root: &Path) -> bool {
    let counted = |text: &str| {
        text.contains(TRIAL.trim_end())
            && ["Hook", "Measurement"]
                .iter()
                .any(|of| text.contains(&format!(" Questions: {of},")))
    };
    fewer(root, TRIAL_TASKS, &counted)
}

// Do fewer than `most` task files of the tree at `root`, open and closed, hold what `counted` asks of a text?
fn fewer(root: &Path, most: usize, counted: &dyn Fn(&str) -> bool) -> bool {
    let homes = features(At::Tree(root), Which::All).unwrap_or_default();
    let homes = std::iter::once(None).chain(homes.iter().map(Some));
    homes
        .flat_map(|home| listed(At::Tree(root), home).unwrap_or_default())
        .filter(|f| f.task.as_ref().is_ok_and(|t| counted(&t.text)))
        .take(most)
        .count()
        < most
}

// Does `types`, a task's types parted by commas, name `of`?
fn has(types: &str, of: &str) -> bool {
    types.split(',').any(|t| t.trim().eq_ignore_ascii_case(of))
}

// Is a task of the types `types` a speed-up?
#[must_use]
pub fn is_speed_up(types: &str) -> bool {
    has(types, SPEED)
}

// The attached lists of `types`, a task's types parted by commas: the aim's, then each type's; none where no type has one.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aim_asked_first
#[must_use]
pub fn lists(types: &str) -> Vec<&'static List> {
    let mut of: Vec<&List> = LISTS.iter().filter(|l| has(types, l.of)).collect();
    if !of.is_empty() {
        of.insert(0, &AIM);
    }
    of
}

// One sort of work: its name in lower case, the numbers of the questions it is asked, and whether a filing may name more that it touches.
struct Sort {
    name: String,
    asked: Vec<usize>,
    touches: bool,
}

// One question of a page: its number, its title, what is printed under it, and its note from a column that is no sort.
struct Question {
    n: usize,
    title: String,
    looks: String,
    note: String,
}

// A list's page, read.
struct Page {
    sorts: Vec<Sort>,
    questions: Vec<Question>,
}

fn cells(row: &str) -> Vec<&str> {
    row.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

// The table of the page `text`: its header's cells and its rows', a row opening with a question's number.
fn table(text: &str) -> (Vec<&str>, Vec<(usize, Vec<&str>)>) {
    let mut lines = text.lines().skip_while(|l| !l.starts_with("| # |"));
    let header = lines.next().map(cells).unwrap_or_default();
    let rows = lines.skip(1).take_while(|l| l.starts_with('|')).map(cells);
    let rows = rows.filter_map(|row| Some((row.first()?.parse().ok()?, row)));
    (
        header.clone(),
        rows.filter(|(_, row)| row.len() == header.len()).collect(),
    )
}

// Question `n` of the page `text`: its title, and what is printed under it - what the page says there and its two lines of how it is settled.
fn question(text: &str, n: usize) -> Option<(String, String)> {
    let joined = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let (_, rest) = text.split_once(&format!("\n## {n}. "))?;
    let (title, rest) = rest.split_once('\n')?;
    let body = rest.split("\n#").next()?;
    let (said, items) = body.split_once("\n- **")?;
    let said = joined(said);
    let mut looks = if said.is_empty() {
        said
    } else {
        format!("   {said}\n")
    };
    let settles = items
        .split("\n- **")
        .filter(|i| i.starts_with("SETTLED BY") || i.starts_with("DEEPER WHEN"));
    let mut found = 0;
    for item in settles {
        found += 1;
        let _ = writeln!(looks, "   - **{}", joined(item));
    }
    (found == 2).then(|| (title.trim().to_owned(), looks))
}

// The page `text`, or None where it has no table, no sort, or a question of the table is not written out with its two lines.
fn page(text: &str) -> Option<Page> {
    const TOUCHED: &str = "if touched";
    let (header, rows) = table(text);
    let mut sorts = Vec::new();
    let mut notes = Vec::new();
    for (at, name) in header.iter().enumerate().skip(2) {
        let name = name.to_lowercase();
        if rows
            .iter()
            .all(|(_, row)| ["yes", "no", TOUCHED].contains(&row[at]))
        {
            let yes = rows.iter().filter(|(_, row)| row[at] == "yes");
            sorts.push(Sort {
                name,
                asked: yes.map(|(n, _)| *n).collect(),
                touches: rows.iter().any(|(_, row)| row[at] == TOUCHED),
            });
        } else {
            notes.push((at, name));
        }
    }
    let read = |(n, row): &(usize, Vec<&str>)| {
        let (title, looks) = question(text, *n)?;
        let notes: Vec<String> = notes
            .iter()
            .map(|(at, name)| format!(" ({name}: {})", row[*at]))
            .collect();
        Some(Question {
            n: *n,
            title,
            looks,
            note: notes.concat(),
        })
    };
    let questions: Option<Vec<_>> = rows.iter().map(read).collect();
    let questions = questions.filter(|q| !q.is_empty() && !sorts.is_empty())?;
    Some(Page { sorts, questions })
}

impl Page {
    // The numbers `sort` is asked, in the page's order, and whether it may touch more; None where it is no sort of this page's: a sort's
    // name, with the numbers of the questions it touches after it where it takes any.
    fn asked(&self, sort: &str) -> Option<(Vec<usize>, bool)> {
        let sort = sort.to_lowercase();
        self.sorts.iter().find_map(|s| {
            let named = sort.strip_prefix(&s.name)?.trim_start_matches(':');
            let named: Option<Vec<usize>> =
                named.split_whitespace().map(|n| n.parse().ok()).collect();
            let named = named.filter(|n| s.touches || n.is_empty())?;
            let known = |n: &usize| self.questions.iter().any(|q| q.n == *n);
            named
                .iter()
                .all(known)
                .then(|| ([&s.asked[..], &named].concat(), s.touches))
        })
    }

    // The sorts that are asked question `n`, as a list whose filing named none says them.
    fn sorts_of(&self, n: usize) -> String {
        let asks = self.sorts.iter().filter(|s| s.asked.contains(&n));
        let names: Vec<&str> = asks.map(|s| s.name.as_str()).collect();
        names.join(", ")
    }
}

impl List {
    #[must_use]
    pub const fn page(&self) -> &'static str {
        self.page
    }

    fn read(&self, root: &Path) -> Result<Page, String> {
        let text = std::fs::read_to_string(root.join(self.page))
            .map_err(|e| format!("{}: {e}", self.page))?;
        let mut page = page(&text).ok_or_else(|| format!("{}: its table and its questions do not read as a question list's (docs/process/question-lists/CLAUDE.md)", self.page))?;
        page.sorts.extend(self.light.as_ref().map(|l| Sort {
            name: l.name.to_owned(),
            asked: l.asks.to_vec(),
            touches: l.touches,
        }));
        Ok(page)
    }

    // The sorts of work a filing says one of, as a refusal lists them, or None where the task's types show the sort.
    //
    // # Errors
    // The page that cannot be read.
    pub fn sorts(&self, root: &Path) -> Result<Option<String>, String> {
        if self.shown.is_some() {
            return Ok(None);
        }
        let names: Vec<String> = self
            .read(root)?
            .sorts
            .into_iter()
            .map(|s| {
                let touched = if s.touches {
                    " <the numbers of the questions it touches>"
                } else {
                    ""
                };
                s.name + touched
            })
            .collect();
        Ok(Some(format!(
            "{}: {} ({})",
            self.of,
            names.join(" | "),
            self.page
        )))
    }

    // Which of the sorts `given` a filing says are this list's: those said to be its own (`Hook: new`), or where none is, each that names
    // no list and is a sort of its page. The place of each in `given`, itself, and whether it was said to be this list's. None are where the
    // task's types show the sort.
    //
    // # Errors
    // The page that cannot be read.
    pub fn takes<'g>(
        &self,
        root: &Path,
        given: &'g [String],
    ) -> Result<Vec<(usize, &'g str, bool)>, String> {
        if self.shown.is_some() {
            return Ok(Vec::new());
        }
        let page = self.read(root)?;
        let own = |s: &'g str| {
            let (of, sort) = s.split_once(':')?;
            of.trim().eq_ignore_ascii_case(self.of).then(|| sort.trim())
        };
        let mut found: Vec<(usize, &str, bool)> = Vec::new();
        for (at, sort) in given.iter().enumerate() {
            let said = own(sort);
            let sort = said.unwrap_or(sort);
            if page.asked(sort).is_some() {
                found.push((at, sort, said.is_some()));
            }
        }
        let any = found.iter().any(|(_, _, said)| *said);
        found.retain(|(_, _, said)| *said || !any);
        Ok(found)
    }

    // The block of this list's questions that a task of the types `types` is asked as work of `sorts`, or of the sort those types show, `{T}`
    // for its id; with no sort, every question, each with the sorts that are asked it. `trial`: each answer has a place for the trial's note,
    // but for the aim's, which the trial does not count; the process change's block has one place under it, for all six.
    //
    // # Errors
    // The page that cannot be read, or whose table lacks the column the types show.
    pub fn attached(
        &self,
        root: &Path,
        (types, sorts): (&str, &[&str]),
        trial: bool,
    ) -> Result<String, String> {
        let changed = trial && self.of == CHANGE.of;
        let trial = trial && ![AIM.of, CHANGE.of].contains(&self.of);
        let page = self.read(root)?;
        let shown = self.shown.as_ref();
        let shown = shown.map(|s| if has(types, s.by) { s.with } else { s.without });
        if let Some(sort) = shown.filter(|s| page.asked(s).is_none()) {
            return Err(format!("{}: its table has no column `{sort}`", self.page));
        }
        let sorts: Vec<&str> = shown.map_or_else(|| sorts.to_vec(), |s| vec![s]);
        let found: Vec<_> = sorts.iter().filter_map(|s| page.asked(s)).collect();
        let asks = |n: usize| found.is_empty() || found.iter().any(|(asked, _)| asked.contains(&n));
        let asked: Vec<&Question> = page.questions.iter().filter(|q| asks(q.n)).collect();
        let sort = if found.is_empty() {
            NOT_SAID.to_owned()
        } else {
            sorts.join(" and ").to_lowercase()
        };
        let numbers: Vec<String> = asked.iter().map(|q| q.n.to_string()).collect();
        let mut out = format!(
            "\n### {{T}} Questions: {}, {sort} ({})\n\nHow to answer: {RULES}. What settles each: `make plan-section T={{T}} LISTS=1`. Asked: {}.",
            self.of,
            self.page,
            numbers.join(", ")
        );
        if found.is_empty() {
            let _ = write!(out, " The filing did not say what sort of work this is: write it in the heading in place of `{NOT_SAID}`, and answer the questions asked of it.");
        } else if found.iter().any(|(_, touches)| *touches) {
            out += " Answer any other question of the list that the change touches as well, added here in the same form.";
        }
        out += "\n\n";
        for q in asked {
            let of = if found.is_empty() {
                format!(" (asked of: {})", page.sorts_of(q.n))
            } else {
                String::new()
            };
            let _ = writeln!(
                out,
                "{}. **{}**{}{of}\n{ANSWER}{PROMPT}",
                q.n, q.title, q.note
            );
            if q.note.contains(BOTH) {
                let _ = writeln!(out, "{AFTER}{AFTER_PROMPT}");
            }
            if trial {
                let _ = writeln!(out, "{TRIAL}{TRIAL_PROMPT}");
            }
        }
        if trial {
            let _ = writeln!(out, "\n{COST}{COST_PROMPT}");
        }
        if changed {
            let _ = writeln!(out, "\n{CHANGED}{CHANGED_PROMPT}");
        }
        Ok(out)
    }

    // Does `section`, its id still `{T}`, carry this list's questions?
    #[must_use]
    pub fn carried(&self, section: &str) -> bool {
        section
            .lines()
            .any(|l| l.starts_with(&format!("### {{T}} Questions: {},", self.of)))
    }
}

// The notes of the `When` column by which a question is due later than the rest.
const BOTH: &str = "(when: both)";
const LATER: &str = "(when: after)";

// Is `line` a question's title as [`List::attached`] writes it, and of which number?
fn titled(line: &str) -> Option<usize> {
    line.split_once(". **")?.0.parse().ok()
}

// Is `line` the heading of a list's block, the process change's among them?
fn headed(line: &str) -> bool {
    line.starts_with('#')
        && line.contains(" Questions: ")
        && (line.contains("(docs/process/question-lists/") || line.contains(CHANGE.page))
}

// The list whose block `line` heads, None where it heads none.
pub(super) fn list_of(line: &str) -> Option<&str> {
    let (_, rest) = line.split_once(" Questions: ").filter(|_| headed(line))?;
    rest.split_once(',').map(|(of, _)| of.trim())
}

// Is `block` one of `task`'s lists as it was filed: no place filled, and nothing written beside them?
pub(super) fn filed(block: &str, task: &str) -> bool {
    let places = [
        (ANSWER, PROMPT),
        (AFTER, AFTER_PROMPT),
        (TRIAL, TRIAL_PROMPT),
        (COST, COST_PROMPT),
        (CHANGED, CHANGED_PROMPT),
    ];
    let own = |line: &str| {
        line.trim().is_empty()
            || line.starts_with("<!--")
            || line.starts_with("How to answer: ")
            || titled(line).is_some()
            || places
                .iter()
                .any(|(place, prompt)| line.strip_prefix(place) == Some(prompt))
    };
    block.starts_with(&format!("### {task} Questions: ")) && block.lines().skip(1).all(own)
}

// `plan` without `task`'s lists as filed.
pub(super) fn without_filed(plan: &str, task: &str) -> String {
    let kept = blocks(plan)
        .into_iter()
        .filter(|(_, block, _)| !filed(block, task));
    kept.map(|(_, block, _)| block).collect()
}

// `text`, `task`'s section or stub, without the lists nobody has begun to answer, and the line that names them, "" where there is none or
// `all` are wanted. The questions on a process change stay: a task that names a rule answers them at any size.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing
pub(super) fn set_aside(text: &str, task: &str, all: bool) -> (String, String) {
    let mut kept = String::new();
    let mut names = Vec::new();
    for (_, block, _) in blocks(text) {
        let list = LISTS.iter().chain([&AIM]);
        let mut list = list.filter(|l| block.contains(&format!("({})\n", l.page)));
        match list.next().filter(|_| !all && filed(&block, task)) {
            Some(list) => names.push(list.of),
            None => kept += &block,
        }
    }
    if names.is_empty() {
        return (kept, String::new());
    }
    let line = format!(
        "{task}: {NOT_BEGUN}{}. A small change owes only what `make builder-checks` prints of its section's form; for other work, or once `make decide` asks, `make plan-section T={task} LISTS=1` prints them with what settles each\n",
        names.join(", ")
    );
    (kept, line)
}

// `text`, a plan's section or a block of it, with what settles each question of its lists printed under the question, as its page has it now.
// A list whose page cannot be read is left as it stands.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing
pub(super) fn shown(root: &Path, text: &str) -> String {
    let mut page: Option<Page> = None;
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        out += line;
        if line.starts_with('#') {
            let of = |l: &&List| headed(line) && line.contains(&format!("({})", l.page));
            let mut all = every().chain([&CHANGE]);
            page = all.find(|l| of(l)).and_then(|l| l.read(root).ok());
        }
        let asked = page.as_ref().zip(titled(line));
        if let Some(q) = asked.and_then(|(p, n)| p.questions.iter().find(|q| q.n == n)) {
            out += &q.looks;
        }
    }
    out
}

// Does `section` hold a list's block, the process change's among them?
pub(super) fn holds_any(section: &str) -> bool {
    section.lines().any(headed)
}

// Does `section` hold a list's block that its reviewer judges?
pub(super) fn held(section: &str) -> bool {
    (section.lines()).any(|l| headed(l) && !l.contains(CHANGE.page))
}

// `section` with the lists' own words and the trial's notes blanked, every answer left where it stands: what the plan lint reads, since a
// page's sentence is not the author's to mend and a note decides nothing.
pub(super) fn unasked(section: &str) -> String {
    let mut inside = false;
    let lines = section.split_inclusive('\n').map(|line| {
        if line.starts_with('#') {
            inside = headed(line);
        }
        let own = ["#", "How to answer: ", TRIAL, COST, CHANGED];
        // a place still empty holds the form's words
        let empty = [PROMPT, AFTER_PROMPT]
            .iter()
            .any(|p| line.trim_end().ends_with(p));
        let form = empty || titled(line).is_some() || own.iter().any(|o| line.starts_with(o));
        if inside && form {
            let words = line.trim_end_matches('\n');
            return format!("{}{}", " ".repeat(words.len()), &line[words.len()..]);
        }
        line.to_owned()
    });
    lines.collect()
}

#[cfg(test)]
pub(super) mod tests;
