// A TASK FILED AS A FILE OF ITS OWN (498 T06; spec FR-001 to FR-005, plan D1 and D2): `make task-add FORM=file`, a feature's with `F=`
// (`tasks/F498.T06.md` in its directory), a standalone one without (`specs/open/standalone-tasks/S123.md`). One new file, and no
// other tracked file changed. The file is `l7r_records::features::task_file`'s, read back by it before it is written, so none is filed
// malformed.
//
// WHERE EACH THING GOES (plan D1's table). The title's leading tags, which the same rules ask and write as on a line ([`super::marked`]),
// are fields: `[kind: speed/tooling]` is `kind: speed/tooling`, `[bugfix]` is `bugfix: yes`. `TYPE=`, `WAITS=` (each task by its id,
// `S118` or `F123.T118`) and `FILES=` are `type`, `waits-on` and `touches`; the research line is `research`. What a line's plan section
// holds is the text under the header, `{T}` its id. A SECTION= file may open with a header of its own, whose fields are added: one that
// looks like a misspelling of a field a tool reads is warned of, and filed as written (FR-003).
//
// THE SAME ROADS AS A LINE'S. The id under the feature's filing lock and in its reservations, so the two forms never give one id;
// `make quick` over the file; and its end: a held pool tree's file its hand-in takes, a released one's committed and filed onto
// `staging`, the coordinator's named in [`super::wrote::Wrote`] for the lane to commit. In place of an in-flight mark (468 T36) the
// tree's lock is held from before the file is written until it is kept or gone, so a hand-in meanwhile waits and never takes it half
// checked.
//
// Not here: a hold, a place on the run list and a conversion's queue entry, which no tool reads for a task's file yet (T07).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::py_text::strip;
use l7r_gate_plan::plan::template::PERFORMANCE;
use l7r_records::features::archive::tasks_parts;
use l7r_records::features::lookup::{self, At, Kind};
use l7r_records::features::{task_file, waits};

use super::id::{free, next_id, next_standalone, release, reserve};
use super::wrote::{Moved, Wrote};
use super::{checked, flags, in_flight, lock, marked, Put, USAGE};
use crate::insert::PHYSICAL;
use crate::tick::{repo_root, Env};
use crate::{raised, reply, Reply};

// The fields a filing writes beside the known ones, a tag of a line each but the last.
const TAGS: [&str; 9] = [
    "kind",
    "bugfix",
    "blocking",
    "detection",
    "perf",
    "benefit",
    "procedure",
    "regresses",
    "research",
];

// The refusal, nothing written, `why` said.
fn refusal(why: &str) -> Reply {
    reply(
        String::new(),
        format!("task-add: refused, nothing written - {why}\n"),
        2,
    )
}

// `words` without `--form file`, none where they hold no `--form`; refused for any other form.
pub(super) fn form(words: &[String]) -> Result<Option<Vec<String>>, Reply> {
    let Some(at) = words.iter().position(|w| w == "--form") else {
        return Ok(None);
    };
    match words.get(at + 1).map(String::as_str) {
        Some("file") => Ok(Some([&words[..at], &words[at + 2..]].concat())),
        given => Err(refusal(&format!(
            "FORM={} is no form: FORM=file files the task as a file of its own (498 T06); without it, a line of the feature's tasks.md",
            given.unwrap_or_default()
        ))),
    }
}

// Every field a filing writes: what a misspelled one is told from.
fn known() -> Vec<&'static str> {
    [&task_file::KNOWN[..], &TAGS[..]].concat()
}

// The tags among the brackets `title` opens with, as fields, the title without them, and the warnings (FR-003). A bracket that is no
// tag's form, or one that would give a field twice, stays the title's: warned of where it looks like a misspelled tag, which would
// else be lost with nobody told.
fn tags(title: &str) -> (Vec<(String, String)>, String, String) {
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

// Where the task goes and what it is called on the command: its feature's number (none for a standalone one), the directory its lock
// and its reservations are kept under, and the one its file is written in.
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
            .map_or("FORM=file".to_owned(), |n| format!("F={n} FORM=file"))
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

// Where a filing under `feature`, none for a standalone one, goes; the refusal where it cannot.
fn home(
    root: &Path,
    cwd: &Path,
    feature: Option<&String>,
    title: &str,
    section: &str,
    env: Env,
) -> Result<(Home, PathBuf), Reply> {
    if let Some(feature) = feature {
        let (d, section) = super::placed(root, cwd, feature, title, section, env)?;
        let name = d.file_name().unwrap_or_default().to_string_lossy();
        let home = Home {
            number: name.split('-').next().map(str::to_owned),
            dir: d.join(tasks_parts::DIR),
            d,
        };
        return Ok((home, section));
    }
    if let Some(refused) = super::no_task(root, title, env) {
        return Err(refused);
    }
    let section = super::section_file(cwd, section)?;
    let dir = lookup::home(At::Tree(root), Kind::Standalone).map(|rel| root.join(rel));
    let dir = dir.map_err(|why| refusal(&why))?;
    let home = Home {
        number: None,
        d: dir.clone(),
        dir,
    };
    Ok((home, section))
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

    // The file made, never one that stands written over.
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

// What a filing says of its task: the title and its tags, whether its research is physical, and the text for under the header (`{T}`
// its id), which may open with a header of its own.
struct Said<'a> {
    title: String,
    tags: Vec<(String, String)>,
    // the warnings of its tags likely misspelled
    warned: String,
    physical: bool,
    text: String,
    section: &'a str,
}

// The task's file under `id`, and the warnings of fields likely misspelled; or why it would be malformed.
fn composed(said: &Said, id: &str, env: Env) -> Result<(String, String), String> {
    let text = said.text.replace("{T}", id);
    let (drafted, under) = if text.lines().next().map(str::trim_end) == Some(task_file::FENCE) {
        task_file::split(&text).map_err(|faults| faults.join("; "))?
    } else {
        (Vec::new(), text.as_str())
    };
    let given = |name: &str| super::one_line(&env(name).unwrap_or_default()).into_owned();
    let given = ["TASK_TYPE", "TASK_WAITS", "TASK_FILES"].map(given);
    let mut fields = vec![
        ("id", id),
        ("title", &said.title),
        ("type", strip(&given[0])),
        ("waits-on", strip(&given[1])),
        ("touches", strip(&given[2])),
    ];
    fields.extend(said.tags.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let research = if said.physical {
        "physical"
    } else {
        "rendering"
    };
    if !drafted.iter().any(|(k, _)| *k == "research") {
        fields.push(("research", research));
    }
    fields.extend(&drafted);
    let mut warned = said.warned.clone();
    for (key, _) in &drafted {
        if let Some(like) = task_file::misspelled(key, &known()) {
            let _ = writeln!(warned, "task-add: no tool reads the field `{key}` of SECTION={}: `{like}` misspelled? Filed as written, and ignored", said.section);
        }
    }
    let boxes = if said.physical { PHYSICAL } else { "" };
    let whole = task_file::written(
        &fields,
        &format!("{boxes}{}", under.trim_start_matches('\n')),
    );
    match task_file::read(id, &whole) {
        Ok(_) => Ok((whole, warned)),
        Err(faults) => Err(faults.join("; ")),
    }
}

// The title a filing's file has: refused where it holds what a file says in a field, or where the command gives what only a line takes.
fn no_line_words(title: &str, env: Env) -> Result<(), Reply> {
    for (name, word) in [
        ("TASK_FOLD_INTO", "FOLD_INTO="),
        ("TASK_CLOSE_OUT", "CLOSE_OUT="),
    ] {
        if env(name).is_some_and(|v| !strip(&v).is_empty()) {
            return Err(refusal(&format!(
                "{word} is a line's in a feature's tasks.md, and FORM=file files a task of its own: give one"
            )));
        }
    }
    if waits::landing(title).is_some() {
        return Err(refusal("a task's file says what it waits on in its header: take the title's (waits: ...) out and give WAITS=\"F498.T07 S118\", each task by its id"));
    }
    Ok(())
}

// `make task-add FORM=file` with `words` left of the command line, `title` on one line, and whether its kind is asked: the filing's
// reply, or its refusal. What it wrote goes into `wrote`.
pub(super) fn cli(
    words: &[String],
    cwd: &Path,
    title: &str,
    (env, need_kind): (Env, bool),
    wrote: &mut Wrote,
) -> Result<Reply, Reply> {
    let (physical, performance, args, section, tagged) = flags(words, title);
    if args.len() > 1 || tagged.is_empty() {
        return Err(reply(String::new(), USAGE.to_owned(), 2));
    }
    let root = repo_root(cwd);
    no_line_words(&tagged, env)?;
    let (title, wrapped) = marked(&tagged, &root, performance, env, need_kind)?;
    let (home, section_path) = home(&root, cwd, args.first(), &title, &section, env)?;
    // the root, not the folder, which may not stand yet: both answer for the clone's review tier
    let list = super::checklist::asked((&root, &root), &title, &section_path, env, need_kind)?;
    let quick = super::quick_of(&root, env)?;
    let extra = format!("{}{list}", if performance { PERFORMANCE } else { "" });
    let stubless = super::stubless(&root, &section, &extra);
    let raise = |why: String| raised("task-add", String::new(), "", &why);
    let base = super::base_text(stubless, &section, &section_path).map_err(raise)?;
    let (tags, title, warned) = tags(&title);
    let said = Said {
        title,
        tags,
        warned,
        physical,
        text: format!("{base}{extra}"),
        section: &section,
    };
    let _filing = lock(&root, &home.d, env)?;
    let _tree = in_flight::hold(&root).map_err(raise)?;
    let mut done = filed(&root, (&home, &said), quick, env, wrote)?;
    done.stderr.insert_str(0, &wrapped);
    Ok(done)
}

// The file written and taken to its end, under the filing's lock and the tree's.
fn filed(
    root: &Path,
    (home, said): (&Home, &Said),
    (quick_ok, lines): (String, Vec<String>),
    env: Env,
    wrote: &mut Wrote,
) -> Result<Reply, Reply> {
    let raise = |why: String| raised("task-add", String::new(), "", &why);
    // the feature as a refusal's `make task-add F=<it>` names it
    let on_command = format!("{} FORM=file", home.number.as_deref().unwrap_or_default());
    let released = super::tree_of(root, &on_command, &said.title)?;
    if let Some(refused) = home
        .number
        .as_ref()
        .and_then(|_| super::cap::refusal(&home.d))
    {
        return Err(refused);
    }
    let (own, id) = home.next(root).map_err(raise)?;
    free(root, &id).map_err(|why| refusal(&why))?;
    let (text, mut warned) = composed(said, &id, env)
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
    let out = format!("task-add: {} filed in {}\n", put.id, rel.display());
    let done = checked(root, &put, &lines, (out, warned), &quick_ok).map_err(raise)?;
    if done.code != 0 {
        return Err(done);
    }
    wrote.moved.push(Moved {
        path: put.path.clone(),
        before: None,
        after: Some(put.text.clone()),
    });
    Ok(match released {
        Some(r) => {
            let paths = [rel.to_string_lossy().into_owned()];
            super::released::commit(root, &r, (&put.id, &paths), done, env)
        }
        None => done,
    })
}
