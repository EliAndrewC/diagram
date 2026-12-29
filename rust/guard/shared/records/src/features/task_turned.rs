// A TASK'S LINE AND ITS PLAN SECTION AS ITS FILE: the one reading that turns `- [ ] T06 [kind: speed/tooling] ...` of a tasks.md, with the
// lines under it and its section of plan.md, into `tasks/F498.T06.md`.
//
// [`lists`] takes a feature's two lists apart, into each task with its section and the rest of each list; [`turned`] makes one task's
// fields and text. `task_view::line` of the file reads as the line did. A `type` and a `touches` are never written: a line says neither.
//
// WHERE EACH THING GOES. The line's leading tags are fields of their own names ([`tags`]); `(waits: T04 lands)` is `waits-on`, while a
// day after a landing, or a time, stays in the title, where it is read; `research:` and `verify:` under the box are fields; a closed
// line's ` built inside T94` and ` Withdrawn <date>: <why>` are `built-inside` and `withdrawn`. Every other line under the box opens the
// text, and the section follows it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::LazyLock;

use fancy_regex::Regex;

use karo_os::plan_text::{leading_tasks, section_places};

use super::task_view::{BUILT_INSIDE, VERIFY, WITHDRAWN};
use super::tasks::{block_end, id_key, line_id, POINTER};
use super::{re, task_file, waits};

const RESEARCH: &str = "research";
// The fields a task has beside the known ones: each is a tag on a line but the last, which is a line's research line.
const TAGS: [&str; 11] = [
    "kind",
    "bugfix",
    "severity",
    "blocking",
    "detection",
    "perf",
    "mechanical",
    "benefit",
    "procedure",
    "regresses",
    RESEARCH,
];

// A moved task's old name, which stands before its tags: `(451 T509) `.
static MOVED: LazyLock<Regex> = LazyLock::new(|| re(r"^\(\d+ T\d+[a-z]?\) +"));
static CLOSED_INSIDE: LazyLock<Regex> = LazyLock::new(|| re(r"^(.*) built inside (T\d+[a-z]?)$"));
static CLOSED_WITHDRAWN: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(.*) Withdrawn (\d{4}-\d{2}-\d{2}: .+)$"));

// Every field a filing writes, to tell a misspelled one by.
#[must_use]
pub fn known() -> Vec<&'static str> {
    [&task_file::KNOWN[..], &TAGS[..]].concat()
}

// The tags among the brackets `title` opens with, as fields; the title without them; and the warnings. A bracket that is no tag's form,
// or one that would give a field twice, stays in the title. It is warned of where it looks like a misspelled tag, which would else be
// lost with nobody told.
#[must_use]
pub fn tags(title: &str) -> (Vec<(String, String)>, String, String) {
    let mut fields: Vec<(String, String)> = Vec::new();
    let (mut kept, mut warned) = (String::new(), String::new());
    let mut rest = title;
    while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
        let (name, value) = tag.split_once(':').unwrap_or((tag, "yes"));
        if !TAGS.contains(&name) || fields.iter().any(|(n, _)| n == name) {
            kept.extend(["[", tag, "] "]);
            if let Some(like) = task_file::misspelled(name, &known()) {
                let _ = writeln!(warned, "task-add: no tool reads the tag `[{tag}]`: `{like}` misspelled? Left in the title as written");
            }
        } else {
            fields.push((name.to_owned(), value.trim().to_owned()));
        }
        rest = after.trim_start();
    }
    (fields, kept + rest, warned)
}

// A feature's lists taken apart: each task of its tasks.md, in order, with its block and its plan section; and the rest of each list.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Lists {
    pub tasks: Vec<Listed>,
    pub tasks_rest: String,
    pub plan_rest: String,
}

// One task as the lists have it: its id, its line with the lines under it, and its section, "" where it has none.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    pub block: String,
    pub section: String,
}

// `text` with the byte spans `out` taken from it, in order, and no blank line left doubled where one stood.
fn without(text: &str, out: &[(usize, usize)]) -> String {
    if out.is_empty() {
        return text.to_owned();
    }
    let (mut rest, mut at) = (String::new(), 0);
    for (from, to) in out {
        rest += &text[at..*from];
        at = *to;
        if rest.is_empty() || rest.ends_with("\n\n") {
            // never past the next span, which a blank line may stand before
            let after = &text[at..];
            at += after.len() - after.trim_start_matches('\n').len();
        }
    }
    rest += &text[at..];
    match rest.trim_end() {
        "" => String::new(),
        said => format!("{said}\n"),
    }
}

// Each task block of `text`, a tasks.md read whole, outside its code fences: its id, and its span.
fn blocks(text: &str) -> Vec<(String, (usize, usize))> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let (mut out, mut at, mut i, mut fenced) = (Vec::new(), 0, 0, false);
    while i < lines.len() {
        fenced ^= lines[i].starts_with("```");
        let id = line_id(lines[i]).filter(|_| !fenced);
        let end = id.map_or(i + 1, |_| block_end(&lines, i));
        let long: usize = lines[i..end].iter().map(|l| l.len()).sum();
        if let Some(id) = id {
            out.push((id.to_owned(), (at, at + long)));
        }
        (at, i) = (at + long, end);
    }
    out
}

// The feature's `tasks` and `plan`, each read whole, taken apart. `closed` are the tasks this reading takes from the archive too, each with
// what the archive holds of its line and its section; the plan may hold a section of one still. A section that belongs to several tasks
// goes to the first of them.
#[must_use]
pub fn lists(tasks: &str, plan: &str, closed: &[Listed]) -> Lists {
    let found = blocks(tasks);
    let open = found.iter().map(|(id, (from, to))| Listed {
        id: id.clone(),
        block: tasks[*from..*to].to_owned(),
        section: String::new(),
    });
    let mut all: Vec<Listed> = open.chain(closed.iter().cloned()).collect();
    let mut cut: Vec<(usize, usize)> = Vec::new();
    for task in &mut all {
        for (from, to) in section_places(plan, &task.id) {
            let title = plan[from..].lines().next().unwrap_or_default();
            let title = title.trim_start_matches('#').trim();
            // a heading that only mentions the task is not its own
            let own = leading_tasks(title).contains(&task.id.as_str());
            if own && cut.iter().all(|(a, b)| to <= *a || *b <= from) {
                task.section += &plan[from..to];
                cut.push((from, to));
            }
        }
    }
    cut.sort_unstable();
    let spans: Vec<(usize, usize)> = found.into_iter().map(|(_, span)| span).collect();
    Lists {
        tasks: all,
        tasks_rest: without(tasks, &spans),
        plan_rest: without(plan, &cut),
    }
}

// `tasks` without the line that says where its ticked tasks went ([`POINTER`]).
#[must_use]
pub fn unpointed(tasks: &str) -> String {
    let line = format!("{POINTER}\n");
    match tasks.find(&line) {
        Some(at) => without(tasks, &[(at, at + line.len())]),
        None => tasks.to_owned(),
    }
}

// A task as its file has it: whether it is open, its fields in their order, `id` among them, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turned {
    pub open: bool,
    pub fields: Vec<(String, String)>,
    pub text: String,
}

impl Turned {
    // The file.
    #[must_use]
    pub fn written(&self) -> String {
        let fields = self.fields.iter().map(|(k, v)| (k.as_str(), v.as_str()));
        task_file::written(&fields.collect::<Vec<_>>(), &self.text)
    }

    // The value of the field `key`, "" where it has none.
    #[must_use]
    pub fn field(&self, key: &str) -> &str {
        let field = self.fields.iter().find(|(k, _)| k == key);
        field.map_or("", |(_, value)| value)
    }

    // The words `more` added to the list the field `key` holds, each once; a new field stands after the title.
    pub fn list(&mut self, key: &str, more: &[String]) {
        let words = self.field(key).split(", ").map(str::to_owned);
        let mut all: Vec<String> = words.filter(|w| !w.is_empty()).collect();
        for word in more.iter().filter(|w| !w.is_empty()) {
            if !all.contains(word) {
                all.push(word.clone());
            }
        }
        let said = all.join(", ");
        match self.fields.iter_mut().find(|(k, _)| k == key) {
            Some(field) => field.1 = said,
            None if said.is_empty() => {}
            None => self.fields.insert(2, (key.to_owned(), said)),
        }
    }
}

// The task `task` of the feature numbered `number` as its file; `ids` are the feature's tasks, for a wait that names a range of them.
#[must_use]
pub fn turned(number: &str, task: &Listed, ids: &[String]) -> Turned {
    let (line, under) = task.block.split_once('\n').unwrap_or((&task.block, ""));
    let open = line.starts_with("- [ ]");
    let words = line.split_once(&task.id).map_or("", |(_, words)| words);
    let mut title = words.trim().to_owned();
    // the fields that stand on lines of their own or at the line's end
    let mut said: BTreeMap<&str, String> = BTreeMap::new();
    if !open {
        for (key, end) in [
            (WITHDRAWN, &CLOSED_WITHDRAWN),
            (BUILT_INSIDE, &CLOSED_INSIDE),
        ] {
            if let Some(c) = end.captures(&title).ok().flatten() {
                said.insert(key, c[2].to_owned());
                title = c[1].trim_end().to_owned();
            }
        }
    }
    let (title, waits_on) = waits(number, title, ids);
    let moved = MOVED.find(&title).ok().flatten().map_or(0, |m| m.end());
    let (mut tagged, rest, _) = tags(&title[moved..]);
    let mut title = format!("{}{rest}", &title[..moved]).trim().to_owned();
    if title.is_empty() {
        title.clone_from(&task.id);
    }
    if let Some(at) = tagged.iter().position(|(key, _)| key == RESEARCH) {
        said.insert(RESEARCH, tagged.remove(at).1);
    }
    let mut text = String::new();
    for line in under.split_inclusive('\n') {
        match [RESEARCH, VERIFY]
            .into_iter()
            .find_map(|k| under_line(line, k))
        {
            Some((key, value)) if !said.contains_key(key) => {
                said.insert(key, value);
            }
            _ => text += line,
        }
    }
    let texts: Vec<String> = [text.as_str(), &task.section]
        .iter()
        .map(|t| t.trim_matches('\n').trim_end())
        .filter(|t| !t.is_empty())
        .map(|t| format!("{t}\n"))
        .collect();
    let mut fields = vec![
        ("id".to_owned(), format!("F{number}.{}", task.id)),
        ("title".to_owned(), title),
    ];
    if !waits_on.is_empty() {
        fields.push(("waits-on".to_owned(), waits_on));
    }
    fields.extend(tagged);
    for key in [RESEARCH, VERIFY, BUILT_INSIDE, WITHDRAWN] {
        fields.extend(said.remove(key).map(|value| (key.to_owned(), value)));
    }
    Turned {
        open,
        fields,
        text: texts.join("\n"),
    }
}

// The field `key` a line under a box says, `research: rendering`; none for any other line.
fn under_line<'k>(line: &str, key: &'k str) -> Option<(&'k str, String)> {
    let said = line.trim().strip_prefix(key)?.strip_prefix(": ")?.trim();
    (!said.is_empty()).then(|| (key, said.to_owned()))
}

// `title` without a wait its file says in a field, and that field's value: "" where there is none, or none of `ids` is waited on.
fn waits(number: &str, title: String, ids: &[String]) -> (String, String) {
    if let Some((left, named)) = waits::cut(&title) {
        let on = ids.iter().filter(|id| named(id));
        let on: Vec<String> = on.map(|id| format!("F{number}.{id}")).collect();
        if !on.is_empty() {
            return (left, on.join(", "));
        }
    }
    (title, String::new())
}

// Whether `ids` holds the task `id`, its leading zeros aside.
#[must_use]
pub fn holds<'a>(ids: impl IntoIterator<Item = &'a str>, id: &str) -> bool {
    let key = id_key(id);
    ids.into_iter().any(|other| id_key(other) == key)
}

#[cfg(test)]
mod tests;
