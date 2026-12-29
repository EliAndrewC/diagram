// A TASK FILED AS A FILE OF ITS OWN, as every new task is: a feature's by `make task-add F=` (`tasks/F498.T06.md` in its directory), a
// standalone one by `F=standalone`, or by `FORM=file` with no `F=` (`S123`), so that a forgotten `F=` files none. It adds one file and changes no other tracked one. The file is written
// by `karo_records::features::task_file` and read back by it first, so that none is filed malformed.
//
// WHERE EACH THING GOES. The title's leading tags, which [`super::marked`] asks for, become fields: `[kind:
// speed/tooling]` is `kind: speed/tooling`, `[bugfix]` is `bugfix: yes`. `TYPE=`, `WAITS=` (each task by its id, `S118` or `F123.T118`)
// and `FILES=` are `type`, `waits-on` and `touches`; a feature's title may give its waits as a line does, `(waits: T07 lands)`, which goes
// to `waits-on`; the research line is `research`. From the features' new layout on a filing must give its
// type, in `TYPE=` or in the SECTION= file's header ([`typed`]), and the questions of its types go after its text
// ([`super::questions`]), a tooling task's block on the rule it serves after them ([`super::change`]), once one whose words speak of time, memory or tokens has said whether it is there to save them ([`speed_up`]) and a speed-up has named the figure it is to lower ([`super::figure`]). What a line's plan section would hold is the text under the header, with `{T}` for the id as a plan section writes it, `T06`: every reader of a section knows its headings by that bare
// id (`plan_text::leading_tasks`), so one opening `F498.T06` would be in no task's section (T34). A SECTION= file may open with a header of
// its own, whose fields are added, `{T}` there the whole id.
//
// ITS END. The id is taken under the feature's filing lock and in its reservations, past those of the lines there still are; `make quick`
// runs over the file; a held pool tree's hand-in takes it, a released tree's is committed and filed onto `staging`, and the coordinator's
// is named in [`super::wrote::Wrote`] for the lane to commit. The tree's lock is held from before the file is written until it is kept or
// gone, so a hand-in meanwhile waits and never takes it half checked ([`super::in_flight`]).
//
// It is told of a task it could fold into, held or put on the run list, and given its place on the priority's list. A conversion's
// `touches` names the ident's directory, before `FILES=`.
// PROCESS: TASK_IS_ITS_OWN_FILE.one_file_a_task
// PROCESS: TASK_IS_ITS_OWN_FILE.standalone_task

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_plan::plan::questions::{FIELD, MEASUREMENT};
use karo_gate_plan::plan::rule;
use karo_lane_facts::figure::FIELD as FIGURE;
use karo_records::features::lookup::{self, Kind};
use karo_records::features::open_work::RESEARCH;
use karo_records::features::task_turned::{known, tags};
use karo_records::features::{task_file, tasks, waits, work_type};
use karo_text::py_text::strip;

use super::asks::Asks;
use super::id::{free, next_id, next_standalone, release, reserve};
use super::wrote::{Moved, Wrote};
use super::{checked, flags, in_flight, lock, marked, speed_up, Put, USAGE};
use crate::tick::{repo_root, Env};
use crate::{raised, reply, Reply};

pub(super) fn refusal(why: &str) -> Reply {
    reply(
        String::new(),
        format!("task-add: refused, nothing written - {why}\n"),
        2,
    )
}

// What a filing writes, with its words less `--form`: a task's own file, or a note under another task. `Homeless` names neither a feature,
// nor a task to go under, nor `FORM=file`.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Form {
    File(Vec<String>),
    Note(Vec<String>),
    Homeless,
}

// What `words` ask for. Refused for a form there is none of.
pub(super) fn form(words: &[String], env: Env) -> Result<Form, Reply> {
    let Some(at) = words.iter().position(|w| w == "--form") else {
        return Ok(if noted(env) {
            Form::Note(words.to_vec())
        } else if flags(words, "").2.is_empty() {
            Form::Homeless
        } else {
            Form::File(words.to_vec())
        });
    };
    match words.get(at + 1).map(String::as_str) {
        Some("file") => Ok(Form::File([&words[..at], &words[at + 2..]].concat())),
        given => Err(refusal(&format!(
            "FORM={} is no form: every task is filed as a file of its own, so a feature's is asked for by F= alone and a standalone one by FORM=file with no F= (498 T36)",
            given.unwrap_or_default()
        ))),
    }
}

// Whether the filing is a note under another task, `FOLD_INTO=`.
fn noted(env: Env) -> bool {
    env("TASK_FOLD_INTO").is_some_and(|v| !strip(&v).is_empty())
}

// Where the task goes: its feature's number (none for a standalone one), the directory its lock and its reservations are kept under, and
// the one its file is written in.
struct Home {
    number: Option<String>,
    d: PathBuf,
    dir: PathBuf,
}

impl Home {
    // The words that name it on `make task-add`.
    fn again(&self) -> String {
        self.number
            .as_ref()
            .map_or("FORM=file".to_owned(), |n| format!("F={n}"))
    }

    // Its next id: `T07` or `S12`, and as its file writes it, `F498.T07` or `S12`.
    fn next(&self, root: &Path) -> Result<(String, String), String> {
        let Some(number) = &self.number else {
            let id = next_standalone(root, &self.d);
            return Ok((id.clone(), id));
        };
        let own = next_id(&self.d)?;
        let id = format!("F{number}.{own}");
        Ok((own, id))
    }
}

// The standalone tasks' folder.
pub(super) fn folder(root: &Path) -> PathBuf {
    root.join(lookup::home(Kind::Standalone))
}

// Where a filing under `feature`, none for a standalone one, goes; the refusal where it cannot go.
fn home(root: &Path, feature: Option<&String>) -> Result<Home, Reply> {
    if let Some(feature) = feature {
        let d = super::placed(root, feature)?;
        let name = d.file_name().unwrap_or_default().to_string_lossy();
        return Ok(Home {
            number: name.split('-').next().map(str::to_owned),
            dir: d.join(karo_records::features::tasks::DIR),
            d,
        });
    }
    let dir = folder(root);
    Ok(Home {
        number: None,
        d: dir.clone(),
        dir,
    })
}

// A task's file as this filing puts it.
struct OwnFile<'a> {
    home: &'a Home,
    // `T07` or `S12`, as [`Home::next`] gives the two.
    own: String,
    id: String,
    path: PathBuf,
    text: String,
}

impl Put for OwnFile<'_> {
    fn tid(&self) -> &str {
        &self.id
    }

    fn logged(&self) -> String {
        self.id.clone()
    }

    fn take_out(&self) -> Result<(), String> {
        let said = |why: String| format!("{}: {why}", self.path.display());
        let now = std::fs::read_to_string(&self.path).map_err(|e| said(e.to_string()))?;
        if now != self.text {
            return Err(said(format!("something else edited {} while make quick's checks ran, so it is not taken out: remove it by hand", self.id)));
        }
        std::fs::remove_file(&self.path).map_err(|e| said(e.to_string()))?;
        // a folder this file was the first in: gone with it, and one that holds more stays
        for dir in self.path.ancestors().skip(1).take(2) {
            let _ = std::fs::remove_dir(dir);
        }
        Ok(())
    }

    // Makes the file, and fails where one already stands rather than write over it.
    fn put_back(&self) -> Result<(), String> {
        std::fs::create_dir_all(&self.home.dir)
            .and_then(|()| std::fs::File::create_new(&self.path))
            .and_then(|mut f| std::io::Write::write_all(&mut f, self.text.as_bytes()))
            .map_err(|e| format!("{}: {e}", self.path.display()))
    }

    fn release(&self) {
        release(&self.home.d, &self.own);
    }

    fn withdrawn(&self) -> &'static str {
        "its file removed"
    }

    fn again(&self) -> String {
        self.home.again()
    }
}

// What a filing says of its task; `text` goes under the file's header and may open with a header of its own.
struct Said<'a> {
    title: String,
    tags: Vec<(String, String)>,
    // what it waits on by its title, and touches by its procedure, each before what the command gives
    waits_on: String,
    touches: String,
    // its `type`, "" where the text's own header gives it, or none is owed
    work: String,
    // the warnings of its tags likely misspelled
    warned: String,
    // its `research` field and the boxes it is filed with
    research: super::research::Filed,
    text: String,
    section: &'a str,
}

// The task's file under its ids `(own, id)`, as [`Home::next`] gives the two, and the warnings of fields likely misspelled; or
// why it would be malformed.
fn composed(said: &Said, (own, id): (&str, &str), env: Env) -> Result<(String, String), String> {
    let [header, text] = [id, own].map(|t| said.text.replace("{T}", t));
    let (drafted, under) = if text.lines().next().map(str::trim_end) == Some(task_file::FENCE) {
        let of = |text| task_file::split(text).map_err(|faults| faults.join("; "));
        (of(&header)?.0, of(&text)?.1)
    } else {
        (Vec::new(), text.as_str())
    };
    let given = |(own, name): (&str, &str)| {
        let given = env(name).unwrap_or_default();
        format!("{own} {}", super::one_line(&given))
    };
    let given = [
        (said.waits_on.as_str(), "TASK_WAITS"),
        (&said.touches, "TASK_FILES"),
    ]
    .map(given);
    let mut fields = vec![
        ("id", id),
        ("title", &said.title),
        (task_file::TYPE, &said.work),
        ("waits-on", strip(&given[0])),
        ("touches", strip(&given[1])),
    ];
    fields.extend(said.tags.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    if !said.research.field.is_empty() && !drafted.iter().any(|(k, _)| *k == RESEARCH) {
        fields.push((RESEARCH, &said.research.field));
    }
    fields.extend(&drafted);
    let mut warned = said.warned.clone();
    let ours = |key: &str| [rule::FIELD, rule::CONFIRMED, FIGURE].contains(&key);
    for (key, _) in drafted.iter().filter(|(key, _)| !ours(key)) {
        if let Some(like) = task_file::misspelled(key, &known()) {
            let _ = writeln!(warned, "task-add: no tool reads the field `{key}` of SECTION={}: `{like}` misspelled? Filed as written, and ignored", said.section);
        }
    }
    let whole = task_file::written(
        &fields,
        &format!("{}{}", said.research.boxes, under.trim_start_matches('\n')),
    );
    match task_file::read(id, &whole) {
        Ok(_) => Ok((whole, warned)),
        Err(faults) => Err(faults.join("; ")),
    }
}

// `types` as a filing may give them: with a place for what the work is on where they do not say it.
fn with_subject(types: &str, need: bool) -> String {
    let place = super::subject::asked(types, need).map_or(", <what the work is on>", |()| "");
    format!("{types}{place}")
}

// PROCESS: TASK_IS_ITS_OWN_FILE.type_owed
// The `type` that the filing in `home` writes, and the task's types: `line` is the task's as a line with its FILES=, `text` what goes under
// its header. It writes `TYPE=` as it is given where the layout owes none; else the types as the list has them, "" where `text`'s own header
// gives them. A filing that gives none is refused with what the signs of its line suggest, and the sorts of work their question lists go by;
// one whose caller is asked for no kind (`need`), a tier review's carry, takes what they show, and is refused where they show nothing, which
// its reader answers by hand.
fn typed(
    home: &Home,
    (line, text): (&str, &str),
    (env, need): (Env, bool),
) -> Result<(String, String), Reply> {
    let given = env("TASK_TYPE").unwrap_or_default();
    let given = super::one_line(&given);
    let given = strip(&given);
    let (root, rel) = lookup::place_of(&home.d);
    if !work_type::owed_at(&rel) {
        return Ok((given.to_owned(), given.to_owned()));
    }
    // a header that does not read is refused where the file is composed
    let header = task_file::split(text).map_or(Vec::new(), |(fields, _)| fields);
    let own = header
        .iter()
        .find(|(k, v)| *k == task_file::TYPE && !v.is_empty());
    let signs = work_type::of(line);
    // the sorts are told with the type, and which types do not stand alone
    let sorts = if need {
        let table = super::questions::table(&root, None);
        format!("{}{table}", super::subject::BESIDE)
    } else {
        String::new()
    };
    let named = |types: &str| {
        work_type::named(types).map_err(|why| refusal(&format!("TYPE=: {why}{sorts}")))
    };
    if let Some((_, own)) = own.filter(|_| given.is_empty()) {
        return named(own).map(|types| (String::new(), types));
    }
    if !given.is_empty() {
        return named(given).map(|types| (types.clone(), types));
    }
    if !need && !signs.is_empty() {
        return Ok((signs.clone(), signs));
    }
    let like = if signs.is_empty() {
        String::new()
    } else {
        format!("; its line shows TYPE=\"{}\"", with_subject(&signs, need))
    };
    Err(refusal(&format!(
        "a task's file says what its work is on (498 FR-002): give TYPE=, {}{like}{sorts}",
        work_type::all()
    )))
}

// Refuses a note under another task, which is no task to file.
fn no_note(env: Env) -> Result<(), Reply> {
    if noted(env) {
        return Err(refusal("FOLD_INTO= writes a note under another task, and FORM=file files a task of its own: give one"));
    }
    Ok(())
}

// `title` without its `(waits: T07 lands)`, and the tasks that names by their ids across features, "" where it waits on no landing.
// Refused for a standalone task, which has no feature for a bare `T07` to be of, and where the clause names no task of the feature.
fn waiting(title: String, home: &Home) -> Result<(String, String), Reply> {
    let Some((left, named)) = waits::cut(&title) else {
        return Ok((title, String::new()));
    };
    let on: Vec<String> = home.number.as_ref().map_or_else(Vec::new, |number| {
        let all = tasks::all_text(&home.d).unwrap_or_default();
        let ids = all.lines().filter_map(tasks::line_id);
        ids.filter(|id| named(id))
            .map(|id| format!("F{number}.{id}"))
            .collect()
    });
    if on.is_empty() {
        return Err(refusal("the title's (waits: ...) names no task of the feature it is filed in: take it out and give WAITS=\"F498.T07 S118\", each task by its id"));
    }
    Ok((left, on.join(" ")))
}

// What the asks of a task's types answered.
struct Types {
    // the `type` written, and the task's types, as [`typed`] gives the two
    work: String,
    types: String,
    // to [`speed_up::SPEED_UP`] and [`speed_up::TOKENS`]
    said: [speed_up::Answer; 2],
    asked: super::questions::Asked,
}

// The asks that go by the types of the task `line`, `title` its title without the tags, `shows` its line with its FILES=, `text` what goes
// under its header. Where the type is not given, the types its line shows stand in, and `<type>` where it shows none, so that a line that
// speaks of time or of tokens is still asked about it.
fn types_of(
    asks: &mut Asks,
    home: &Home,
    (root, performance): (&Path, bool),
    (line, title, shows, text): (&str, &str, &str, &str),
) -> Types {
    let (env, need) = asks.who();
    let typed = typed(home, (shows, text), (env, need));
    let known = typed.is_ok();
    let (work, types) = asks.or(typed, &["TYPE", "SORT"], || {
        let signs = work_type::of(shows);
        let none = signs.is_empty();
        let types = if none { "<type>".to_owned() } else { signs };
        (String::new(), types)
    });
    if !known && asks.lacks("TYPE") && super::subject::asked(&types, need).is_err() {
        asks.part("TYPE", format!("<what the work is on, and {types}>"));
    }
    let said = [&speed_up::SPEED_UP, &speed_up::TOKENS].map(|ask| {
        let said = speed_up::asked(ask, (line, title), &types, env, need);
        let said = said.map_err(|why| refusal(&why));
        asks.or(said, &[ask.field, "FIGURE"], || speed_up::Answer::NotAsked)
    });
    let mut asked = super::questions::Asked::default();
    // a refused type has told of its sorts, and of no subject
    if known {
        asked = sorted(asks, root, (&types, text), performance);
    }
    Types {
        work,
        types,
        said,
        asked,
    }
}

// The questions of the task's `types`, given, `text` what goes under its header. Refused where they do not say what the work is on, or a sort
// is wanting: the line then keeps what was given of the two and has a place for each part that was not.
fn sorted(
    asks: &mut Asks,
    root: &Path,
    (types, text): (&str, &str),
    performance: bool,
) -> super::questions::Asked {
    use super::{questions, subject};
    let (env, need) = asks.who();
    let sorts = questions::asked(root, (types, text), (env, performance), need);
    let mut place = sorts.as_ref().err().and_then(|r| r.sorts.clone());
    if let Err(why) = subject::asked(types, need) {
        let table = questions::table(root, Some(&subject::SUBJECTS));
        asks.or(Err(refusal(&format!("{why}{table}"))), &[], || ());
        asks.part("TYPE", with_subject(types, need));
        let own = place.or_else(|| env("TASK_SORT"));
        let own = own.filter(|own| !strip(own).is_empty()).into_iter();
        let next = format!("<its type>: {}", questions::PLACE);
        let sorts: Vec<String> = own.chain([next]).collect();
        place = Some(sorts.join(", "));
    }
    if let Some(place) = place {
        asks.part("SORT", place);
    }
    asks.or(
        sorts.map_err(|r| refusal(&r.why)),
        &[],
        questions::Asked::default,
    )
}

// Where the filing goes, and whether that is where it asked to: a home not given or not there is refused, and the standalone tasks'
// stands in.
fn home_of(asks: &mut Asks, root: &Path, feature: Option<&String>) -> Result<(Home, bool), Reply> {
    match home(root, feature) {
        Ok(home) => Ok((home, !asks.is_homeless())),
        Err(refused) => {
            asks.or(Err(refused), &[], || ());
            Ok((home(root, None)?, false))
        }
    }
}

// The title of `line` without its wait, and what it waits on ([`waiting`]). Where the home is a stand-in (`housed` false) the wait is not
// read: its `T07` is of a feature not known.
fn waits_of(asks: &mut Asks, line: &str, (home, housed): (&Home, bool)) -> (String, String) {
    let as_is = || (line.to_owned(), String::new());
    if housed {
        asks.or(waiting(line.to_owned(), home), &[], as_is)
    } else {
        as_is()
    }
}

// The filing of a task's own file, with the `words` left of the command line and `title` on one line.
pub(super) fn cli(
    words: &[String],
    cwd: &Path,
    title: &str,
    asks: &mut Asks,
    wrote: &mut Wrote,
) -> Result<Reply, Reply> {
    let (env, _) = asks.who();
    let (physical, performance, args, section, tagged) = flags(words, title);
    if args.len() > 1 || tagged.is_empty() {
        return Err(reply(String::new(), USAGE.to_owned(), 2));
    }
    karo_os::steps::at("task-add:asks");
    let root = repo_root(cwd);
    asks.or(no_note(env), &[], || ());
    let (title, wrapped) = marked(&tagged, &root, performance, asks);
    let place = super::placing(&title, asks);
    asks.or(super::no_task(&root, &title, env), &[], || ());
    // the standalone tasks' home named as a feature is (`F=standalone`, a brief's own word for it) files a standalone task
    let feature = args.first().filter(|f| !lookup::is_home(f));
    let (home, housed) = home_of(asks, &root, feature)?;
    let (section, section_path) = asks.section(cwd, section);
    let quick = asks.or(super::quick_of(&root, env), &[], Default::default);
    let raise = |why: String| raised("task-add", String::new(), "", &why);
    // the line it would have been, by which a hint and a list read it
    let line = title;
    let touches = super::procedure::touched(&line).unwrap_or_default();
    let (title, waits_on) = waits_of(asks, &line, (&home, housed));
    let (mut tags, title, warned) = tags(&title);
    // the SECTION= file, "" where none is given; one that does not read is refused below, where the text is written
    let given = std::fs::read_to_string(&section_path).unwrap_or_default();
    let files = env("TASK_FILES").unwrap_or_default();
    let shows = format!("{line} {}", super::one_line(&files));
    let of = (
        line.as_str(),
        title.as_str(),
        shows.as_str(),
        given.as_str(),
    );
    let Types {
        work,
        types,
        said: answers,
        asked,
    } = types_of(asks, &home, (&root, performance), of);
    // by the types and not the lists attached, so that a filing refused for its sort is not asked for the checklist beside it
    let measured = (types.split(',')).any(|t| t.trim().eq_ignore_ascii_case(MEASUREMENT));
    // the root, not the folder, which may not stand yet: both answer for the clone's review tier
    karo_os::steps::at("task-add:lists");
    let list = super::listed((&root, &root), &line, &section_path, measured, asks);
    let stubless = super::stubless(&root, &section, performance || !list.is_empty());
    let base = super::base_text(stubless, &line, &section, &section_path).map_err(raise)?;
    let mut text = format!("{base}{list}");
    // a header that does not read is refused where the file is composed
    let header = task_file::split(&text).map_or(Vec::new(), |(fields, _)| fields);
    let own = header.iter().any(|(k, _)| *k == RESEARCH);
    let research = super::researched(&root, (own, physical), asks);
    let drafted = header.iter().find(|(k, _)| *k == rule::FIELD);
    karo_os::steps::at("task-add:rule");
    let named = super::rule::asked(&root, &line, drafted.map(|(_, v)| *v), asks.who());
    let named = named.map_err(|why| refusal(&why));
    let named = asks.or(named, &["RULE"], String::new);
    let drafted = header.iter().find(|(k, _)| *k == FIGURE).map(|(_, v)| *v);
    let figure = super::figure::asked(&root, &types, drafted, asks.who());
    let figure = figure.map_err(|why| refusal(&why));
    let figure = asks.or(figure, &["FIGURE"], String::new);
    let change = super::change::block(&root, &line, &text).map_err(|why| refusal(&why))?;
    asks.end()?;
    text += &asked.blocks;
    text += &change;
    if !asked.lists.is_empty() {
        tags.push((FIELD.to_owned(), asked.lists));
    }
    if !named.is_empty() {
        tags.push((rule::FIELD.to_owned(), named));
    }
    if !figure.is_empty() {
        tags.push((FIGURE.to_owned(), figure));
    }
    // a filer who has said that it is no speed-up, or saves no tokens, is not told that it looks like one
    let mut settled = types.clone();
    for (ask, said) in [&speed_up::SPEED_UP, &speed_up::TOKENS].iter().zip(answers) {
        if said.is_no() {
            settled = format!("{settled}, {}", ask.of);
        }
    }
    let also = super::questions::also(&root, &shows, &settled, &text);
    let said = Said {
        title,
        tags,
        waits_on,
        touches,
        work,
        warned,
        research,
        text,
        section: &section,
    };
    karo_os::steps::at("task-add:lock");
    let _filing = lock(&root, &home.d, env)?;
    karo_os::steps::at("task-add:id");
    let tree = in_flight::hold(&root).map_err(raise)?;
    let (own, mut done) = filed(&root, (&home, &said), quick, asks, wrote)?;
    drop(tree);
    if done.code == 0 {
        done.stderr.insert_str(0, &also);
        for (ask, answer) in [&speed_up::SPEED_UP, &speed_up::TOKENS].iter().zip(answers) {
            answer.counted(ask, &said.title);
        }
    }
    done.stderr.insert_str(0, &wrapped);
    karo_os::steps::at("task-add:holds");
    let done = super::fold::told(&root, &home.d, &own, &line, env, done);
    let done = super::paused(&root, &home.d, &own, done, env);
    Ok(super::priority::put(
        (&root, &home.d),
        (&own, &line),
        &place,
        done,
    ))
}

// The file written and taken to its end, under the filing's lock and the tree's; its id in its feature, and what was said.
fn filed(
    root: &Path,
    (home, said): (&Home, &Said),
    (quick_ok, lines): (String, Vec<String>),
    asks: &Asks,
    wrote: &mut Wrote,
) -> Result<(String, Reply), Reply> {
    let (env, _) = asks.who();
    let raise = |why: String| raised("task-add", String::new(), "", &why);
    // the feature as a refusal's `make task-add F=<it>` names it
    let on_command = home
        .number
        .clone()
        .unwrap_or_else(|| " FORM=file".to_owned());
    let released = super::tree_of(root, &on_command, &said.title)?;
    if let Some(refused) = home
        .number
        .as_ref()
        .and_then(|_| super::cap::refusal(&home.d))
    {
        return Err(super::cap::or_standalone(
            refused,
            asks.standalone(&said.waits_on),
        ));
    }
    let (own, id) = home.next(root).map_err(raise)?;
    free(root, &id).map_err(|why| refusal(&why))?;
    let (text, mut warned) = composed(said, (&own, &id), env)
        .map_err(|why| refusal(&format!("the task's file would be malformed: {why}")))?;
    if !said.section.is_empty() && super::lacks_red_exit(&said.text) {
        warned.push_str(&super::red_exit_note(said.section));
    }
    reserve(&home.d, &own).map_err(raise)?;
    let put = OwnFile {
        path: home.dir.join(format!("{id}.md")),
        home,
        own,
        id,
        text,
    };
    put.put_back().map_err(raise)?;
    let rel = put.path.strip_prefix(root).unwrap_or(&put.path);
    // the id its feature knows it by, as a line's filing says it: the carry's record, the close-out's script and a builder's report take it
    let out = format!("task-add: {} filed in {}\n", put.own, rel.display());
    karo_os::steps::at("task-add:checks");
    let done = checked(root, &put, &lines, (out, warned), &quick_ok).map_err(raise)?;
    if done.code != 0 {
        return Err(done);
    }
    wrote.moved.push(Moved {
        path: put.path.clone(),
        before: None,
        after: Some(put.text.clone()),
    });
    karo_os::steps::at("task-add:commit");
    let done = match released {
        Some(r) => {
            let paths = [rel.to_string_lossy().into_owned()];
            super::released::commit(root, &r, (&put.id, &paths), done, env)
        }
        None => done,
    };
    Ok((put.own, done))
}
