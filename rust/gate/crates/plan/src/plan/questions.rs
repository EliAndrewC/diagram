// The question lists attached to a task: the questions of `docs/process/question-lists/` that a task's types and its sort of work ask, as
// `make task-add` writes them into the task's file, each under a slot for its answer.
//
// WHICH QUESTIONS. Each list's page holds a table, a row a question and a column a sort of work (`New`, `Changed`), `yes` where that sort is
// asked it. The filer says the sort, or the task's types show it ([`Sort`]). A list whose sort is said names one lighter way in its prose,
// which [`LISTS`] holds, its test pinning it to the page. A column that is not all `yes`
// and `no` (`When`) is no sort: it is printed with its question. The words are read from the page as the task is filed, so a list mended
// there is mended for the next task.
//
// WHAT READS THEM. A block whose every answer is still the form's own words is part of the task's unfilled stub ([`super::template`]):
// nothing is decided yet. It is known by its form and not byte for byte, since the page may have changed since the filing. Nothing refuses a
// task for an unanswered question yet: S1090.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing

use std::fmt::Write as _;
use std::path::Path;

use l7r_base::plan_text::blocks;

// A type's list.
pub struct List {
    pub of: &'static str,
    page: &'static str,
    sort: Sort,
}

// How the sort of work that a list goes by is known.
enum Sort {
    // the filer says it: a column of the table, or the lighter way the page gives small work
    Said {
        light: &'static str,
        light_asks: &'static [usize],
        // whether light work is asked the questions it touches as well, which its filing names
        touches: bool,
    },
    // the task's types show it: the column `with` where they have `by`, else `without`
    Shown {
        by: &'static str,
        with: &'static str,
        without: &'static str,
    },
}

// The type whose list a `PERF=1` filing is asked, whatever its own types are.
pub const SPEED: &str = "Speed-up";

// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_work_asked_less
// The lists attached: these three first, the other types' from S1090 on.
pub const LISTS: [List; 3] = [
    List {
        of: "Hook",
        page: "docs/process/question-lists/hooks.md",
        sort: Sort::Said {
            light: "small change",
            light_asks: &[1],
            touches: true,
        },
    },
    List {
        of: "Measurement",
        page: "docs/process/question-lists/measurements.md",
        sort: Sort::Said {
            light: "quick count",
            light_asks: &[1, 3, 4, 10],
            touches: false,
        },
    },
    List {
        of: SPEED,
        page: "docs/process/question-lists/speed-ups.md",
        sort: Sort::Shown {
            by: "Map",
            with: "map work",
            without: "other work",
        },
    },
];

const RULES: &str = "docs/process/question-lists/answering.md";
const ANSWER: &str = "   - **Answer**: ";
const PROMPT: &str = "<one or two sentences naming what you saw>";

// Do `types`, a task's types parted by commas, have `one`?
fn has(types: &str, one: &str) -> bool {
    types.split(',').any(|t| t.trim().eq_ignore_ascii_case(one))
}

// The attached lists of `types`.
#[must_use]
pub fn lists(types: &str) -> Vec<&'static List> {
    LISTS.iter().filter(|list| has(types, list.of)).collect()
}

// A list's page, read.
struct Page {
    // each sort of work, in lower case, with the numbers of the questions it is asked
    sorts: Vec<(String, Vec<usize>)>,
    // each question's number, its text for the task and its note from a column that is no sort
    questions: Vec<(usize, String, String)>,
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

// Question `n` of the page `text` as a task holds it: its title, what it says under it, and its two lines of how it is settled.
fn question(text: &str, n: usize) -> Option<String> {
    let (_, rest) = text.split_once(&format!("\n## {n}. "))?;
    let (title, rest) = rest.split_once('\n')?;
    let body = rest.split("\n#").next()?;
    let (said, items) = body.split_once("\n- **")?;
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = format!("**{title}** {said}").trim_end().to_owned();
    let mut settles = 0;
    for item in items.split("\n- **") {
        if item.starts_with("SETTLED BY") || item.starts_with("DEEPER WHEN") {
            settles += 1;
            let item = item.split_whitespace().collect::<Vec<_>>().join(" ");
            let _ = write!(out, "\n   - **{item}");
        }
    }
    (settles == 2).then_some(out)
}

// The page `text`, or None where it has no table, no sort, or a question of the table is not written out with its two lines.
fn page(text: &str) -> Option<Page> {
    let (header, rows) = table(text);
    let mut sorts = Vec::new();
    let mut notes = Vec::new();
    for (at, name) in header.iter().enumerate().skip(2) {
        let asked = |cell: &str| cell == "yes";
        if rows
            .iter()
            .all(|(_, row)| asked(row[at]) || row[at] == "no")
        {
            let yes = rows.iter().filter(|(_, row)| asked(row[at]));
            sorts.push((name.to_lowercase(), yes.map(|(n, _)| *n).collect()));
        } else {
            notes.push((at, name.to_lowercase()));
        }
    }
    let read = |(n, row): &(usize, Vec<&str>)| {
        let notes: Vec<String> = notes
            .iter()
            .map(|(at, name)| format!(" ({name}: {})", row[*at]))
            .collect();
        Some((*n, question(text, *n)?, notes.concat()))
    };
    let questions: Option<Vec<_>> = rows.iter().map(read).collect();
    let questions = questions.filter(|q| !q.is_empty() && !sorts.is_empty())?;
    Some(Page { sorts, questions })
}

impl Page {
    // The numbers the column `sort` of the table is asked.
    fn column(&self, sort: &str) -> Option<Vec<usize>> {
        let mut sorts = self.sorts.iter();
        let (_, asked) = sorts.find(|(name, _)| name.eq_ignore_ascii_case(sort))?;
        Some(asked.clone())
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
        page(&text).ok_or_else(|| format!("{}: its table and its questions do not read as a question list's (docs/process/question-lists/CLAUDE.md)", self.page))
    }

    // The sorts of work a filing says one of, as a refusal lists them, or None where the task's types show the sort.
    //
    // # Errors
    // The page that cannot be read.
    pub fn sorts(&self, root: &Path) -> Result<Option<String>, String> {
        let Sort::Said { light, touches, .. } = self.sort else {
            return Ok(None);
        };
        let mut names: Vec<String> = self
            .read(root)?
            .sorts
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        let touched = if touches {
            " <the numbers of the questions it touches>"
        } else {
            ""
        };
        names.push(format!("{light}{touched}"));
        Ok(Some(format!(
            "{}: {} ({})",
            self.of,
            names.join(" | "),
            self.page
        )))
    }

    // The numbers `sort`, as a filing says it, is asked, or None where it is no sort of this list's: a column's name, or the lighter way with
    // the numbers of the questions it touches after it.
    fn asked(&self, page: &Page, sort: &str) -> Option<Vec<usize>> {
        let Sort::Said {
            light,
            light_asks,
            touches,
        } = self.sort
        else {
            return None;
        };
        if let Some(asked) = page.column(sort) {
            return Some(asked);
        }
        let sort = sort.to_lowercase();
        let named = sort.strip_prefix(light)?.trim_start_matches(':');
        let named: Option<Vec<usize>> = named.split_whitespace().map(|n| n.parse().ok()).collect();
        let named = named.filter(|n| touches || n.is_empty())?;
        let known = |n: &usize| page.questions.iter().any(|(q, ..)| q == n);
        named
            .iter()
            .all(known)
            .then(|| [light_asks, &named].concat())
    }

    // The block of this list's questions that a task of the types `types` is asked, `{T}` for its id, as work of the sort those types show or
    // one of `sorts` names, which is taken out of `sorts`. None where none of them is this list's, and there `whole` has every question, each
    // with the sorts that are asked it.
    //
    // # Errors
    // The page that cannot be read, or whose table lacks the column the types show.
    pub fn attached(
        &self,
        root: &Path,
        (types, sorts): (&str, &mut Vec<String>),
        whole: bool,
    ) -> Result<Option<String>, String> {
        let page = self.read(root)?;
        if let Sort::Shown { by, with, without } = self.sort {
            let sort = if has(types, by) { with } else { without };
            let asked = page
                .column(sort)
                .ok_or_else(|| format!("{}: its table has no column `{sort}`", self.page))?;
            return Ok(Some(self.block(&page, sort, Some(&asked))));
        }
        let found = sorts
            .iter()
            .enumerate()
            .find_map(|(at, s)| Some((at, self.asked(&page, s)?)));
        Ok(match found {
            Some((at, asked)) => {
                let sort = sorts.remove(at).to_lowercase();
                Some(self.block(&page, &sort, Some(&asked)))
            }
            None if whole => Some(self.block(&page, "sort not said", None)),
            None => None,
        })
    }

    // The questions `asked` of `page`, or all of them, as a task holds them under a heading that names `sort`.
    fn block(&self, page: &Page, sort: &str, asked: Option<&[usize]>) -> String {
        let touched =
            matches!(self.sort, Sort::Said { light, touches: true, .. } if sort.starts_with(light));
        let mut out = format!(
            "\n### {{T}} Questions: {}, {sort} ({})\n\nHow to answer: {RULES}.",
            self.of, self.page
        );
        if asked.is_none() {
            out += " The filing did not say what sort of work this is: answer those asked of its sort.";
        } else if touched {
            out += " Answer any other question of the list that the change touches as well.";
        }
        out += "\n\n";
        for (n, text, note) in &page.questions {
            let of = match asked {
                Some(asked) if !asked.contains(n) => continue,
                Some(_) => String::new(),
                None => {
                    let names = page.sorts.iter().filter(|(_, asks)| asks.contains(n));
                    let names: Vec<&str> = names.map(|(name, _)| name.as_str()).collect();
                    format!(" (asked of: {})", names.join(", "))
                }
            };
            // the title's own closing stars, which the note follows
            let text = text.replacen("?**", &format!("?**{note}{of}"), 1);
            let _ = writeln!(out, "{n}. {text}\n{ANSWER}{PROMPT}");
        }
        out
    }

    // Does `section`, its id still `{T}`, carry this list's questions?
    #[must_use]
    pub fn carried(&self, section: &str) -> bool {
        section
            .lines()
            .any(|l| l.starts_with(&format!("### {{T}} Questions: {},", self.of)))
    }
}

// Is `block` one of `task`'s lists as it was filed: no question answered, and nothing written after the last?
pub(super) fn filed(block: &str, task: &str) -> bool {
    let written = |l: &&str| !l.trim().is_empty() && !l.trim_start().starts_with("<!--");
    let answers = block.lines().filter_map(|l| l.strip_prefix(ANSWER));
    block.starts_with(&format!("### {task} Questions: "))
        && answers.clone().all(|a| a == PROMPT)
        && block
            .lines()
            .rfind(written)
            .is_some_and(|l| l.strip_prefix(ANSWER).is_some())
}

// `plan` without `task`'s lists as filed.
pub(super) fn without_filed(plan: &str, task: &str) -> String {
    let kept = blocks(plan)
        .into_iter()
        .filter(|(_, block, _)| !filed(block, task));
    kept.map(|(_, block, _)| block).collect()
}

// `section` with the lists' own words blanked, every answer left where it stands: what the plan lint reads, since a page's sentence is not the
// author's to mend. The lines are those [`List::attached`] writes, each question's title and its two lines on one line apiece.
pub(super) fn unasked(section: &str) -> String {
    let mut inside = false;
    let lines = section.split_inclusive('\n').map(|line| {
        if line.starts_with('#') {
            inside =
                line.contains(" Questions: ") && line.contains("(docs/process/question-lists/");
        }
        let title = line
            .split_once(". **")
            .is_some_and(|(n, _)| n.parse::<usize>().is_ok());
        let own = [
            "#",
            "How to answer: ",
            "   - **SETTLED BY",
            "   - **DEEPER WHEN",
        ];
        if inside && (title || own.iter().any(|o| line.starts_with(o))) {
            let words = line.trim_end_matches('\n');
            return format!("{}{}", " ".repeat(words.len()), &line[words.len()..]);
        }
        line.to_owned()
    });
    lines.collect()
}

#[cfg(test)]
mod tests;
