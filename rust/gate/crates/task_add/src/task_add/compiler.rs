// WHAT OF A TASK NEEDS A COMPILER, asked as it is filed. A task whose line says it compiles nothing goes to a light tree
// (`karo_queue::builder_queue::light`), and every other takes a compiling builder's place, so a task needing no compiler that was typed
// `KIND=local/tooling` held a place for nothing.
//
// Two answers are asked of a filing its line does not already give to a light tree. `LANDS_CODE=` says what of it needs a compiler, or
// `none`; where it is not given, `FILES=` answers. With none, the task's kind becomes `docs`. With some, all of it is one task, but where
// the part that needs no compiler, and could go apart, would take long (`DOCS_MINUTES=`, at the setting `docs-apart-min`): that part is
// filed first, on its own, so as not to keep a compiling builder from other work.
//
// Which files a light tree's hand-in takes is that hand-in's own rule (`comment_form::only`). Where the files and the answer disagree
// the reply says so and the kind typed stands: a task sent to a compiling builder without need costs a place, one sent to a light tree
// wrongly is turned back and costs a second builder.
//
// Each answer is a row of the guard log (`make guard-log GUARD=task-add`), its rule `needs-compiler:` and the outcome - docs, code,
// disagree or apart - by which the change is judged.
//
// Not asked: a note under another box, which files no task. A tier review's carry is a program's filing, which has no one to ask: its
// kind is taken from the files its finding names ([`names_documents`]).

use std::path::Path;

use karo_base::escape::enough;
use karo_gate_comments::comment_form::only::{comments_only, of_record};
use karo_gate_core::change_kind::{of, OPEN};
use karo_lane_facts::knobs::docs_apart_at;
use karo_queue::builder_queue::light;

use super::{one_line, record, strip};
use crate::tick::Env;
use crate::{reply, Reply};

const ASK: &str = "say what of it needs a compiler: LANDS_CODE=\"<what code>\" with DOCS_MINUTES=<how long the part that needs none would take as a task of its own>, or LANDS_CODE=none, which files it as docs with FIGURES=, POPULATION= and BEFORE= (none of the three for TYPE=Measurement). FILES=\"<every path it changes>\" answers in place of LANDS_CODE=";

fn read(env: Env, name: &str) -> String {
    strip(&one_line(&env(name).unwrap_or_default())).to_owned()
}

// What `LANDS_CODE=` says needs a compiler: `None` where it is not given, "" where it says nothing does.
fn answer(env: Env) -> Option<String> {
    let said = read(env, "TASK_LANDS_CODE");
    let none = ["none", "no", "nothing"].contains(&said.to_lowercase().as_str());
    (!said.is_empty()).then(|| if none { String::new() } else { said })
}

// Does a light tree's hand-in take any change of `path`? A folder of documents is one named with no extension.
fn light_file(path: &str) -> bool {
    let homes = ["docs/", "specs/", "research/"];
    let folder = Path::new(path).extension().is_none()
        && homes.iter().any(|d| path.starts_with(d))
        && !karo_text::settings_dir::holds(path);
    folder || of_record(path) || comments_only(path, "one", "other")
}

// Does `text` name files, every one of them a document? A file is a word with a folder and an extension, a `:<line>` after it or not.
#[must_use]
pub fn names_documents(text: &str) -> bool {
    let mut files = text
        .split(|c: char| c.is_whitespace() || "`'\"(),;:".contains(c))
        .map(|w| w.trim_end_matches('.'))
        .filter(|w| w.contains('/') && Path::new(w).extension().is_some())
        .peekable();
    files.peek().is_some() && files.all(light_file)
}

// `title` with its kind made `docs`, its domain kept.
fn documents(title: &str, domain: &str) -> String {
    let (before, tag) = title.split_once(OPEN).unwrap_or((title, ""));
    let after = tag.split_once(']').map_or("", |(_, after)| after);
    format!("{before}{OPEN}docs/{domain}]{after}")
}

fn refused<T>(why: &str) -> Result<T, Reply> {
    let said = format!("task-add: refused, nothing written - {why}\n");
    Err(reply(String::new(), said, 2))
}

// PROCESS: TASK_IS_ITS_OWN_FILE.long_docs_apart
// Refuses a filing whose part that needs no compiler is long enough to be a task of its own, or that does not say how long it is.
fn apart(root: &Path, env: Env, row: &dyn Fn(&str, &str)) -> Result<(), Reply> {
    let given = read(env, "TASK_DOCS_MINUTES");
    let line = docs_apart_at(root);
    let Ok(minutes) = given.parse::<usize>() else {
        return refused(&format!("say how long the part of it that needs no compiler would take as a task of its own: DOCS_MINUTES=<whole minutes>, 0 where no part could be one, not \"{given}\". At {line} or more it is filed apart"));
    };
    if minutes < line {
        return Ok(());
    }
    row("refused", "needs-compiler:apart");
    refused(&format!("{minutes} minutes of work that needs no compiler is a task of its own ({line} or more: docs-apart-min, make tiers), so that it holds no compiling builder. File that part first, KIND=docs/<domain>, then this one without it, DOCS_MINUTES=0, and WAITS= only where one part needs the other"))
}

// `title` with the kind its answers give it, and the note said of it; or the refusal, nothing written. `need` is whether
// `make task-add` itself files, `known` whether its kind is its own and no stand-in, whose answers are no row of the log.
// PROCESS: TASK_IS_ITS_OWN_FILE.compiler_asked
pub(super) fn asked(
    title: &str,
    root: &Path,
    env: Env,
    (need, known): (bool, bool),
) -> Result<(String, String), Reply> {
    let row = |event: &str, rule: &str| {
        if known {
            record(event, title, rule);
        }
    };
    let same = |note: &str| Ok((title.to_owned(), note.to_owned()));
    let filed = need && read(env, "TASK_FOLD_INTO").is_empty();
    let Some(Ok(tag)) = of(title).filter(|_| filed) else {
        return same("");
    };
    let files = read(env, "TASK_FILES");
    let split = |c: char| c == ',' || c.is_whitespace();
    let files: Vec<&str> = files.split(split).filter(|f| !f.is_empty()).collect();
    let coded: Vec<&str> = files.iter().copied().filter(|f| !light_file(f)).collect();
    let turned = format!(
        "a light tree's hand-in takes a change of {} in its comments alone, and turns any other back",
        coded.join(", ")
    );
    let said = answer(env);
    if light::line(title) {
        if said.is_some_and(|code| !code.is_empty()) {
            return refused("a docs task, a measurement and a conversion go to a builder that compiles nothing, and LANDS_CODE= names what needs a compiler: file it as its code change, with that kind and a title that says the change and not the measuring, or LANDS_CODE=none");
        }
        if tag.kind.word == "docs" && !coded.is_empty() {
            row("noted", "needs-compiler:disagree");
            return same(&format!("task-add: filed as docs, but {turned}\n"));
        }
        return same("");
    }
    match said.as_deref() {
        None if files.is_empty() => return refused(ASK),
        Some("") if !coded.is_empty() => {
            row("noted", "needs-compiler:disagree");
            return same(&format!("task-add: LANDS_CODE=none and FILES= disagree, so it keeps its kind and goes to a builder that compiles: {turned}. Where it changes only those, KIND=docs/{}\n", tag.domain));
        }
        Some("") | None if coded.is_empty() => {
            row("noted", "needs-compiler:docs");
            let note = format!("task-add: filed as docs/{}, not {}: nothing in it needs a compiler\n", tag.domain, tag.written());
            return Ok((documents(title, tag.domain), note));
        }
        Some(code) if !enough(code) => return refused("LANDS_CODE needs a REASON, not just a value - two words and eight characters: what code the task lands, or none"),
        _ => {}
    }
    apart(root, env, &row)?;
    if !files.is_empty() && coded.is_empty() {
        row("noted", "needs-compiler:disagree");
        return same("task-add: LANDS_CODE= names code and FILES= only documents, so it keeps its kind: LANDS_CODE=none where they are all it changes\n");
    }
    row("noted", "needs-compiler:code");
    same("")
}
