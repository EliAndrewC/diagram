// The quiz's three files and their forms: the question-writer's `questions.md`, each reader's `answers.md` and the grader's
// `grades.md`. Each is a Markdown file of `## <id>` sections, `<key>: <value>` lines under each heading (a line that is no key
// continues the field above it); `questions.md` opens with a `sources:` list, the paths its writer read.
//
// ```text
// sources:
// - specs/461-coordinator/tasks.md
//
// ## Q1
// kind: history
// question: Why may the coordinating session not edit a file itself?
// answer: ...
// source: 461 T129's task line, specs/461-coordinator/tasks.md
// ```
//
// A reader writes `answer:` under each question's id (`answer: cannot tell` where its files do not settle it), and the grader one
// line a reader, `<reader>: right | cannot tell | confidently wrong`, and an optional `why:`.

use std::fmt::Write as _;

use super::Reader;

// The grader's three grades.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.graded_on_key_alone
pub const GRADES: [&str; 3] = ["right", "cannot tell", "confidently wrong"];

// One section: its id (the heading's text), its line, its fields in order.
pub struct Section {
    pub id: String,
    pub line: usize,
    pub fields: Vec<(String, String)>,
}

impl Section {
    // The field `key`'s value, the first where there are several; empty where there is none.
    #[must_use]
    pub fn get(&self, key: &str) -> &str {
        self.fields
            .iter()
            .find(|(k, _)| k == key)
            .map_or("", |(_, v)| v.as_str())
    }
}

// A file read: the `sources:` list above the first heading, and each section with the fields `keys` names.
pub struct Read {
    pub sources: Vec<String>,
    pub sections: Vec<Section>,
}

// `text` read as the module's header says, `keys` the field names its sections take.
#[must_use]
pub fn read(text: &str, keys: &[&str]) -> Read {
    let mut r = Read {
        sources: Vec::new(),
        sections: Vec::new(),
    };
    let mut listing = false;
    for (n, line) in text.lines().enumerate() {
        let t = line.trim();
        if let Some(id) = line.strip_prefix("## ") {
            r.sections.push(Section {
                id: id.trim().to_owned(),
                line: n + 1,
                fields: Vec::new(),
            });
            continue;
        }
        let Some(section) = r.sections.last_mut() else {
            if t == "sources:" {
                listing = true;
            } else if let Some(source) = t.strip_prefix("- ").filter(|_| listing) {
                r.sources.push(source.trim().to_owned());
            } else if !t.is_empty() {
                listing = false;
            }
            continue;
        };
        let field = keys.iter().find_map(|k| {
            let value = t.strip_prefix(k)?.strip_prefix(':')?;
            Some(((*k).to_owned(), value.trim().to_owned()))
        });
        match (field, section.fields.last_mut()) {
            (Some(f), _) => section.fields.push(f),
            (None, Some((_, value))) if !t.is_empty() => {
                if !value.is_empty() {
                    value.push(' ');
                }
                value.push_str(t);
            }
            (None, _) => {}
        }
    }
    r
}

// A question's kind: a scenario tests a rule itself, history the choices behind it. A question with no `kind:` line is history,
// since the pilot's stored set holds questions written before scenarios were asked for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Scenario,
    History,
}

// One question as the writer wrote it.
pub struct Question {
    pub id: String,
    pub text: String,
    pub kind: Kind,
}

// Whether `text` names history.md: a question so sourced would test history.md against itself.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources
fn names_history(text: &str) -> bool {
    text.to_lowercase().contains("history.md")
}

// Whether a source is a transcript: a source for the pilot alone, or where it is an answer's only record.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources
fn transcript(source: &str) -> bool {
    let s = source.to_lowercase();
    s.contains("transcript") || s.contains(".claude/projects")
}

// `questions.md` checked: its questions, or each problem with its line. `pilot` lets a transcript stand as any source.
pub fn questions(text: &str, pilot: bool) -> Result<Vec<Question>, Vec<String>> {
    let r = read(text, &["kind", "question", "answer", "source"]);
    let mut problems = Vec::new();
    if r.sources.is_empty() {
        problems.push("names no source read - a `sources:` list above the first question, each path the writer read, one a `- ` line (the pilot's full-source control reads them)".to_owned());
    }
    for source in r.sources.iter().filter(|s| names_history(s)) {
        problems.push(format!("the sources list names history.md ({source}) - the questions are written from the source, never from history.md, or the quiz measures history.md against itself (spec US7 scenario 6)"));
    }
    if r.sections.is_empty() {
        problems.push("holds no question - each is a `## Q<n>` heading with `question:`, `answer:` and `source:` lines under it".to_owned());
    }
    let mut out: Vec<Question> = Vec::new();
    for s in &r.sections {
        let at = format!("{}: {}", s.line, s.id);
        if out.iter().any(|q| q.id == s.id) {
            problems.push(format!(
                "{at} is a second question of that id - each id once"
            ));
        }
        for key in ["question", "answer", "source"] {
            if s.get(key).is_empty() {
                problems.push(format!("{at} has no `{key}:` line"));
            }
        }
        let source = s.get("source");
        if names_history(source) {
            problems.push(format!("{at}'s source names history.md - write it from the task lines, request.md, an arbiter ruling or a transcript, never history.md (spec US7 scenario 6)"));
        }
        if !pilot && transcript(source) && !source.to_lowercase().contains("only record") {
            problems.push(format!("{at}'s source is a transcript - outside the pilot a transcript is read only where it is the answer's only record: say so in the source, \"only record\", or source it from the task lines, request.md or an arbiter ruling (spec US7 scenario 6)"));
        }
        let kind = match s.get("kind") {
            "scenario" => Kind::Scenario,
            "" | "history" => Kind::History,
            other => {
                problems.push(format!(
                    "{at}'s kind is \"{other}\" - `kind: scenario` or `kind: history`"
                ));
                Kind::History
            }
        };
        out.push(Question {
            id: s.id.clone(),
            text: s.get("question").to_owned(),
            kind,
        });
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(problems)
    }
}

// The scenario questions' least share of a set, `SHARE.0` in `SHARE.1`: the "about half" the writer is asked for, with some slack.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.half_scenarios
pub const SHARE: (usize, usize) = (2, 5);

#[must_use]
pub fn scenarios(questions: &[Question]) -> usize {
    questions
        .iter()
        .filter(|q| q.kind == Kind::Scenario)
        .count()
}

// The fewest scenario questions to add to a set of `history` and `scenario` ones for it to reach [`SHARE`].
#[must_use]
pub fn wanted(history: usize, scenario: usize) -> usize {
    // `history * SHARE.0` more always reach it, since `SHARE.0 < SHARE.1`: the search is bounded there.
    (0..=history * SHARE.0)
        .find(|n| (scenario + n) * SHARE.1 >= (history + scenario + n) * SHARE.0)
        .unwrap_or(0)
}

// The set's problem where its scenarios fall short of [`SHARE`].
#[must_use]
pub fn short(questions: &[Question]) -> Option<String> {
    let s = scenarios(questions);
    let h = questions.len() - s;
    (wanted(h, s) > 0).then(|| format!(
        "holds {s} scenario question(s) of {} - about half are scenarios (at least {} in {}, a GUESS; spec US8 scenario 2): {} more, \
         each `kind: scenario`, given a situation, what the guard does, which escape applies, what to do instead",
        questions.len(),
        SHARE.0,
        SHARE.1,
        wanted(h, s)
    ))
}

// Each scenario question of `text` that is not keyed outside the decision, as a problem: its source may name no file of `ident`'s
// directory but `refs.json`, and, where `citing` lists the files citing the ident, must name one of them.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources
#[must_use]
pub fn keyed(text: &str, ident: &str, citing: &[String]) -> Vec<String> {
    let own = format!("{}/{ident}/", crate::checks::process_idents::DIR);
    let r = read(text, &["kind", "question", "answer", "source"]);
    let mut problems = Vec::new();
    for s in r.sections.iter().filter(|s| s.get("kind") == "scenario") {
        let source = s.get("source");
        let at = format!("{}: {}", s.line, s.id);
        for (i, _) in source.match_indices(&own) {
            let rest = &source[i + own.len()..];
            let file: String = rest
                .chars()
                .take_while(|c| !c.is_whitespace() && !";,)`".contains(*c))
                .collect();
            if file != "refs.json" {
                problems.push(format!("{at}'s source names a file of the decision ({own}{file}) - a scenario's key comes from the rule's exit in its citing code and its task line, never the decision's own files, or the quiz measures them against themselves (spec US8 scenario 2)"));
            }
        }
        if !citing.is_empty() && !citing.iter().any(|c| source.contains(c.as_str())) {
            problems.push(format!(
                "{at}'s source names no file citing it - key a scenario to the rule's exit in one of refs.json's citing files: {}",
                citing.join(", ")
            ));
        }
    }
    problems
}

// Where `text`'s first question begins.
fn body_at(text: &str) -> usize {
    if text.starts_with("## ") {
        return 0;
    }
    text.find("\n## ").map_or(text.len(), |i| i + 1)
}

// The stored set with a writer's further questions beside it: their sources it lacks added to its `sources:` list, the questions
// after its own.
#[must_use]
pub fn merge(stored: &str, more: &str) -> String {
    let (head, body) = stored.split_at(body_at(stored));
    let have = read(stored, &[]).sources;
    let added: String = read(more, &[])
        .sources
        .into_iter()
        .filter(|s| !have.contains(s))
        .fold(String::new(), |mut acc, s| {
            let _ = writeln!(acc, "- {s}");
            acc
        });
    let lines: Vec<&str> = head.split_inclusive('\n').collect();
    let at = lines
        .iter()
        .rposition(|l| l.trim_start().starts_with("- "))
        .map_or(lines.len(), |i| i + 1);
    let mut out = lines[..at].concat() + &added + &lines[at..].concat() + body;
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push('\n');
    out + &more[body_at(more)..]
}

// The questions as a reader sees them: each id and its question, never its answer or its source.
#[must_use]
pub fn blind(ident: &str, questions: &[Question]) -> String {
    let mut out = format!("# {ident}: the decision quiz's questions\n");
    for q in questions {
        let _ = writeln!(out, "\n## {}\nquestion: {}", q.id, q.text);
    }
    out
}

// A reader's `answers.md` checked: every question answered, no answer to a question the quiz lacks.
pub fn answers(text: &str, questions: &[Question]) -> Result<(), Vec<String>> {
    let r = read(text, &["answer", "from"]);
    let mut problems = Vec::new();
    for q in questions {
        match r.sections.iter().find(|s| s.id == q.id) {
            None => problems.push(format!("{} is not answered - a `## {}` heading with an `answer:` line, `answer: cannot tell` where the files do not settle it", q.id, q.id)),
            Some(s) if s.get("answer").is_empty() => problems.push(format!("{}: {} has no `answer:` line - `answer: cannot tell` where the files do not settle it", s.line, s.id)),
            Some(_) => {}
        }
    }
    for s in r
        .sections
        .iter()
        .filter(|s| !questions.iter().any(|q| q.id == s.id))
    {
        problems.push(format!("{}: {} is no question of the quiz", s.line, s.id));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

// The grader's `grades.md` checked: each question graded for each reader with one of [`GRADES`]. Its grades, a question's
// readers in `readers`' order.
pub fn grades(
    text: &str,
    questions: &[Question],
    readers: &[Reader],
) -> Result<Vec<Vec<&'static str>>, Vec<String>> {
    let mut keys: Vec<&str> = readers.iter().map(|r| r.word()).collect();
    keys.push("why");
    let r = read(text, &keys);
    let mut problems = Vec::new();
    let mut out = Vec::new();
    for q in questions {
        let Some(s) = r.sections.iter().find(|s| s.id == q.id) else {
            problems.push(format!(
                "{} is not graded - a `## {}` heading with a line for each reader",
                q.id, q.id
            ));
            continue;
        };
        let mut row = Vec::new();
        for reader in readers {
            let word = s.get(reader.word());
            match GRADES.iter().find(|g| **g == word) {
                Some(g) => row.push(*g),
                None => problems.push(format!(
                    "{}: {}'s {} grade is \"{word}\" - one of {}",
                    s.line,
                    s.id,
                    reader.word(),
                    GRADES.join(", ")
                )),
            }
        }
        out.push(row);
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(problems)
    }
}
