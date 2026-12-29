// EVERYTHING A FILING LACKS, IN ONE REFUSAL. `make task-add` asks its fields in steps, some of which hang on another's answer. Each step
// gives its refusal to [`Asks`] and the filing goes on with a stand-in value, so that the filer is told of all of them at once and not of
// one a try. Under them stands the whole line to run again, each field not given in its place as `NAME='<what goes there>'`.
//
// A place left unfilled is no answer: such a value is read as not given ([`given`]), so that the line run as it was printed is refused again.
//
// A program's filing (`need` false) is told its refusals with no line: it has no one to fill it in.
//
// PROCESS: TASK_IS_ITS_OWN_FILE.refused_in_one

use std::path::{Path, PathBuf};

use karo_lane::class_tags::severity::PLACE;
use karo_records::features::waits;
use karo_text::py_text::strip;

use super::{one_line, own_file};
use crate::tick::Env;
use crate::{reply, Reply};

// The fields a filing gives in the environment, in the order the line has them: the name on the make line, the variable, and what an empty
// place says goes there ("" for one that is never asked for).
pub(super) const FIELDS: &[(&str, &str, &str)] = &[
    ("KIND", "TASK_KIND", "<kind>/<domain>"),
    ("PRIORITY", "TASK_PRIORITY", "<first, last: reason, or no>"),
    ("BLOCKING", "TASK_BLOCKING", "<1 or 0>"),
    ("BUGFIX", "TASK_BUGFIX", PLACE),
    (
        "RESEARCH",
        "TASK_RESEARCH",
        "<sources, physical or rendering>",
    ),
    ("LANDS_CODE", "TASK_LANDS_CODE", "<what code, or none>"),
    ("DOCS_MINUTES", "TASK_DOCS_MINUTES", "<whole minutes>"),
    ("TYPE", "TASK_TYPE", "<what the work is on>"),
    ("SORT", "TASK_SORT", "<the sort of work>"),
    (
        "SPEEDUP",
        "TASK_SPEEDUP",
        "<no:why, or out with Speed-up in TYPE>",
    ),
    (
        "TOKENS",
        "TASK_TOKENS",
        "<no:why, or out with Token-efficiency in TYPE>",
    ),
    (
        "FIGURE",
        "TASK_FIGURE",
        "<a name in .settings/pace.json, or none:why; out if no speed-up>",
    ),
    (
        "RULE",
        "TASK_RULE",
        "<serves, changes or adds IDENT.rule, or none: why>",
    ),
    ("BENEFIT", "TASK_BENEFIT", "<n min/day, source>"),
    ("FIGURES", "TASK_FIGURES", "<each figure and its method>"),
    ("POPULATION", "TASK_POPULATION", "<what is counted>"),
    ("BEFORE", "TASK_BEFORE", "<what it must run before>"),
    ("FILES", "TASK_FILES", ""),
    ("WAITS", "TASK_WAITS", ""),
    ("REGRESSES", "TASK_REGRESSES", ""),
    ("PROCEDURE", "TASK_PROCEDURE", ""),
    ("FOLD_INTO", "TASK_FOLD_INTO", ""),
    ("CLOSE_OUT", "TASK_CLOSE_OUT", ""),
    // ESCAPE RECORDED ELSEWHERE: BENEFIT_OK
    ("BENEFIT_OK", "BENEFIT_OK", ""),
    // ESCAPE RECORDED ELSEWHERE: QUICK_OK
    ("QUICK_OK", "QUICK_OK", ""),
    // ESCAPE RECORDED ELSEWHERE: DUPLICATE_OK
    ("DUPLICATE_OK", "DUPLICATE_OK", ""),
    (super::trivial::ESCAPE, super::trivial::ESCAPE, ""),
];

// The place of a filing's `F=`.
const HOME: &str = "<feature, or standalone>";

// The class marks a filing asks for by yes or no: the name on the make line, the variable, and the flag. The recipe hands on the flag of
// each that was given a value, and the value in its variable; a flag with no variable is a program's yes.
const MARKS: [(&str, &str, &str); 4] = [
    ("PERF", "TASK_PERF", "--performance"),
    ("BUGFIX", "TASK_BUGFIX", "--bugfix"),
    ("DETECTION", "TASK_DETECTION", "--detection"),
    ("BLOCKING", "TASK_BLOCKING", "--blocking"),
];

// Refuses a class mark whose value is neither 1 nor 0, naming every one; `BUGFIX=` says a severity (`severity.rs`).
// PROCESS: TASK_IS_ITS_OWN_FILE.mark_yes_or_no
pub(super) fn marks_read(env: Env) -> Result<(), Reply> {
    let wrong: Vec<String> = MARKS
        .iter()
        .filter(|(name, ..)| *name != "BUGFIX")
        .filter_map(|(name, var, _)| Some((name, env(var)?)))
        .filter(|(_, value)| !["", "0", "1"].contains(&strip(value)))
        .map(|(name, value)| format!("{name}={}", one_line(strip(&value))))
        .collect();
    if wrong.is_empty() {
        return Ok(());
    }
    let why = format!(
        "task-add: refused, nothing written - {}: give 1 for yes, 0 for no\n",
        wrong.join(", ")
    );
    Err(reply(String::new(), why, 2))
}

// Is `value` a place of the printed line that nobody filled in?
fn unfilled(value: &str) -> bool {
    let value = strip(value);
    value.starts_with('<') && value.ends_with('>')
}

// The environment's `name`, none where its place was left unfilled. Of the types and the sorts, which are lists, each one left unfilled is out
// (`Move, <what the work is on>`, `Lane: <the sort of work>`).
pub(super) fn given(env: Env, name: &str) -> Option<String> {
    let value = env(name).filter(|value| !unfilled(value))?;
    if !["TASK_TYPE", "TASK_SORT"].contains(&name) {
        return Some(value);
    }
    let open = |part: &str| unfilled(part.split_once(':').map_or(part, |(_, sort)| sort));
    if !value.split(',').any(open) {
        return Some(value);
    }
    let left: Vec<&str> = value.split(',').filter(|part| !open(part)).collect();
    Some(left.join(",")).filter(|left| !left.is_empty())
}

// `words` less what the Makefile made of a place left unfilled, a feature, a class mark's flag and `--physical`, and of a mark given as 0. A `BUGFIX=`
// left unfilled is a bug all the same, and is asked its severity.
pub(super) fn filled(words: &[String], env: Env) -> Vec<String> {
    let open = |name: &str| env(name).is_some_and(|value| unfilled(&value));
    let no = |name: &str| open(name) || env(name).is_some_and(|value| strip(&value) == "0");
    let research = open("TASK_RESEARCH");
    let unmarked: Vec<&str> = MARKS
        .iter()
        .filter(|(name, var, _)| no(var) && !(*name == "BUGFIX" && open(var)))
        .map(|(.., flag)| *flag)
        .collect();
    let out = |w: &str| w == HOME || unmarked.contains(&w) || (research && w == "--physical");
    words.iter().filter(|w| !out(w)).cloned().collect()
}

// `value` as one word of a shell's make line.
fn quoted(value: &str) -> String {
    let value = one_line(strip(value)).replace('$', "$$");
    format!("'{}'", value.replace('\'', r"'\''"))
}

// A filing's refusals so far, with what its line is printed from.
pub(super) struct Asks<'a> {
    env: Env<'a>,
    need: bool,
    title: &'a str,
    words: &'a [String],
    refused: Vec<Reply>,
    // the names of the fields that are owed and not given
    owed: Vec<&'static str>,
    // what the line gives for a field in place of its own value: the part of it that was given, and a place for each part that was not
    parts: Vec<(&'static str, String)>,
}

impl<'a> Asks<'a> {
    // Of the filing of `title` by `words`, the form's among them; `need` is whether `make task-add` itself files.
    pub(super) fn of((words, title): (&'a [String], &'a str), env: Env<'a>, need: bool) -> Self {
        Self {
            env,
            need,
            title,
            words,
            refused: Vec::new(),
            owed: Vec::new(),
            parts: Vec::new(),
        }
    }

    // The environment, and whether `make task-add` itself files.
    pub(super) fn who(&self) -> (Env<'a>, bool) {
        (self.env, self.need)
    }

    // Refuses a filing by hand that names no home; its steps go on as a standalone task's.
    pub(super) fn homeless(&mut self) {
        self.refused.push(own_file::refusal(
            "it names no feature: give F=<feature>, or F=standalone for a task of its own",
        ));
        self.owed.push("F");
    }

    // Does the filing name no home?
    pub(super) fn is_homeless(&self) -> bool {
        self.owed.contains(&"F")
    }

    // What a step answered, or its `stand_in` with the refusal kept. Of `fields`, those the step asks for, each that its refusal names and
    // the filing does not give gets a place in the line.
    pub(super) fn or<T>(
        &mut self,
        got: Result<T, Reply>,
        fields: &[&'static str],
        stand_in: impl FnOnce() -> T,
    ) -> T {
        got.unwrap_or_else(|refused| {
            let named = |f: &&str| refused.stderr.contains(&format!("{f}="));
            let owed = fields.iter().copied().filter(|f| named(f) && self.lacks(f));
            let owed: Vec<_> = owed.collect();
            self.owed.extend(owed);
            self.refused.push(refused);
            stand_in()
        })
    }

    // Has the line give `value`, which holds a place, for the field `name`.
    pub(super) fn part(&mut self, name: &'static str, value: String) {
        self.owed.push(name);
        self.parts.push((name, value));
    }

    // Is the field `name` not given?
    pub(super) fn lacks(&self, name: &str) -> bool {
        let var = FIELDS.iter().find(|(own, ..)| *own == name);
        let value = var.and_then(|(_, var, _)| (self.env)(var));
        value.is_none_or(|value| strip(&value).is_empty())
    }

    // The word after `flag` in the command line's.
    fn after(&self, flag: &str) -> Option<&str> {
        let at = self.words.iter().position(|w| w == flag)?;
        self.words.get(at + 1).map(String::as_str)
    }

    // The whole line to run again.
    fn line(&self) -> String {
        let (_, _, args, ..) = super::flags(self.words, "");
        let feature = args
            .iter()
            .find(|a| !["--form", "file"].contains(&a.as_str()));
        let mut home = Vec::new();
        if self.is_homeless() {
            home.push(("F", HOME));
        } else if let Some(feature) = feature {
            home.push(("F", feature));
        }
        if let Some(form) = self.after("--form") {
            home.push(("FORM", form));
        }
        self.line_in(&home, self.title, "")
    }

    // The line that files the same words as a standalone task; none for a program's filing, which has no one to run it. A standalone task has no
    // feature for a title's `(waits: T07 lands)` to be of, so the line gives that wait as `waits_on`, the ids the filing read it as.
    pub(super) fn standalone(&self, waits_on: &str) -> Option<String> {
        let cut = waits::cut(self.title).map(|(left, _)| left);
        let title = cut.as_deref().unwrap_or(self.title);
        self.need
            .then(|| self.line_in(&[("FORM", "file")], title, waits_on))
    }

    // The line that files `title` where the words of `home` say, `waits_on` put before the WAITS= given.
    fn line_in(&self, home: &[(&str, &str)], title: &str, waits_on: &str) -> String {
        let has = |flag: &str| self.words.iter().any(|w| w == flag);
        let mut line = "make task-add".to_owned();
        let mut put = |name: &str, value: &str| line += &format!(" {name}={}", quoted(value));
        for (name, value) in home {
            put(name, value);
        }
        let (_, _, _, section, _) = super::flags(self.words, "");
        if !section.is_empty() {
            put("SECTION", &section);
        }
        for &(name, var, place) in FIELDS {
            let part = self.parts.iter().find(|(own, _)| *own == name);
            let mut value = part
                .map(|(_, value)| value.clone())
                .or_else(|| (self.env)(var))
                .filter(|v| !strip(v).is_empty());
            if name == "WAITS" && !waits_on.is_empty() {
                value = Some(format!("{waits_on} {}", value.unwrap_or_default()));
            }
            // the two that an older make line gives as a flag alone
            let flagged = match name {
                "BLOCKING" if has("--blocking") => Some("1".to_owned()),
                "RESEARCH" if has("--physical") => Some("physical".to_owned()),
                _ => None,
            };
            if let Some(value) = value.or(flagged) {
                put(name, &value);
            } else if self.owed.contains(&name) {
                put(name, place);
            }
        }
        for (name, var, flag) in &MARKS {
            if has(flag) && !FIELDS.iter().any(|(own, ..)| own == name) {
                let value = (self.env)(var).filter(|v| !strip(v).is_empty());
                put(name, value.as_deref().unwrap_or("1"));
            }
        }
        put("TITLE", title);
        line
    }

    // The one refusal of all that was refused, or nothing where nothing was.
    pub(super) fn end(&self) -> Result<(), Reply> {
        let mut said = match self.refused.as_slice() {
            [] => return Ok(()),
            [one] => one.stderr.clone(),
            many => {
                let whys = many.iter().map(|r| {
                    let why = r.stderr.trim_start_matches("task-add: ");
                    format!(
                        "- {}",
                        why.trim_start_matches("refused, nothing written - ")
                    )
                });
                let whys: String = whys.collect();
                format!("task-add: refused, nothing written - all of these:\n{whys}")
            }
        };
        if self.need && !self.owed.is_empty() {
            said += &format!(
                "Run it again with each '<...>' filled in:\n{}\n",
                self.line()
            );
        }
        Err(reply(String::new(), said, 2))
    }

    // The SECTION= file `section` and its path from `cwd`; where it is none, a filing with no such file.
    pub(super) fn section(&mut self, cwd: &Path, section: String) -> (String, PathBuf) {
        let path = super::section_file(cwd, &section).map(|path| (section, path));
        self.or(path, &[], || (String::new(), cwd.to_owned()))
    }
}
