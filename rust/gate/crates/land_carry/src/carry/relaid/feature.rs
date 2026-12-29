// The change of a feature that is open at the tip, its tasks each their own file there.
//
// ONLY WHAT THE WORK CHANGED IS WRITTEN. A task that reads the same in the parent and the commit is passed over. One that differs is the
// tip's own file with the fields that differ, and the text where it does, set to each side's: so a label the move or a later hand
// added stands, and two edits of one field conflict as any two edits do. A task the task map made standalone is found by it.
//
// A TASK FILED BEFORE THE MOVE ARRIVES AS THE MOVE WOULD HAVE LEFT IT ([`Work::labeled`]): with its type, by the signs of its line, and what
// it touches, by what the overlap rule reads there. One that no sign fits arrives with none, and every list says so.
//
// A task the work ticked goes from the archive, where the old layout's tick puts it, to its own file in `tasks/closed/`, and the archive
// keeps what it held.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};

use karo_queue::builder_queue::policy::held::{named_in, Crates};
use karo_records::features::archive::less::{less, Less};
use karo_records::features::archive::series::Series;
use karo_records::features::archive::{plan_parts, DIR, RECORDS, REVIEW, TASKS_DONE};
use karo_records::features::lookup::{self, At, Feature, Folder, Place, Unit, SPECS};
use karo_records::features::numbered::Kind;
use karo_records::features::task_file::{self, listed_at, split};
use karo_records::features::task_turned::{holds, lists, turned, unpointed, Listed, Lists, Turned};
use karo_records::features::tasks::{self, id_key, line_id, OPEN, POINTER};
use karo_records::features::{archive, task_view, work_type};

use super::{as_was, number, Sides, Work};

// How work of before the move may hold a feature's open tasks: a `tasks.md` split into `tasks/<nn>-<first>-to-<last>.md` parts, listed
// between two marks. It is read here alone, and nothing writes it.
pub(super) const MARK: &str = "<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->";
pub(super) const END: &str =
    "<!-- the open tasks' parts end here: a task below it was filed since the last split -->";
const TASKS: Series = Series {
    file: OPEN,
    dir: tasks::DIR,
    mark: MARK,
    end: END,
    head: None,
    ..plan_parts::SERIES
};

// A task's file as text, read; none where its header is malformed.
fn parsed(text: &str, open: bool) -> Option<Turned> {
    let (fields, rest) = split(text).ok()?;
    Some(Turned {
        open,
        fields: fields
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect(),
        text: rest.strip_prefix('\n').unwrap_or(rest).to_owned(),
    })
}

// `tip`, a task's file there, with what differs between `side` and `other` as `side` has it.
fn over(tip: &Turned, side: &Turned, other: &Turned) -> Turned {
    let mut out = tip.clone();
    for (key, _) in side.fields.iter().chain(&other.fields) {
        let value = side.field(key);
        if value == other.field(key) {
            continue;
        }
        match out.fields.iter_mut().find(|(k, _)| k == key) {
            Some(field) => value.clone_into(&mut field.1),
            None => out.fields.push((key.clone(), value.to_owned())),
        }
    }
    if side.text != other.text {
        out.text.clone_from(&side.text);
    }
    out
}

// The path of a task's file among the open or the finished ones, from its path among either.
fn among(path: &str, open: bool) -> String {
    if let Some((_, name)) = path.split_once("/standalone-tasks/") {
        let folder = if open { "open" } else { "closed" };
        return format!("{SPECS}/{folder}/standalone-tasks/{name}");
    }
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let dir = dir.strip_suffix("/closed").unwrap_or(dir);
    if open {
        format!("{dir}/{name}")
    } else {
        format!("{dir}/closed/{name}")
    }
}

// The id of the standalone task whose file is at `path`, and whether it stands among the open ones.
fn standalone_id(path: &str) -> Option<(String, bool)> {
    let read = lookup::read(path)?;
    match read.unit {
        Unit::Standalone(id) => Some((id.to_owned(), read.folder == Some(Folder::Open))),
        Unit::Feature(_) => None,
    }
}

// One side of a feature's lists: its tasks by their ids' keys, the box line as it was of each that is one, and the rest of each list.
#[derive(Default)]
struct Side {
    tasks: BTreeMap<String, (String, Turned)>,
    boxes: BTreeMap<String, String>,
    lists: Lists,
}

impl Work<'_> {
    // The files `files` that the work changes of the feature `name`, open at `home`.
    pub(super) fn open_feature(
        &mut self,
        name: &str,
        home: &str,
        files: BTreeMap<String, Sides>,
    ) -> Result<(), String> {
        let old = Feature {
            name: name.to_owned(),
            path: format!("{SPECS}/{name}"),
            folder: Folder::Open, // read by nothing here: the path is the old place
        };
        let revs = self.revs.clone();
        let store = &self.store;
        let read = |rev: usize| {
            let seen: RefCell<BTreeMap<String, Option<String>>> = RefCell::default();
            let (rev, path) = (&revs[rev], &old.path);
            move |file: &str| -> Option<String> {
                let mut seen = seen.borrow_mut();
                let text = seen
                    .entry(file.to_owned())
                    .or_insert_with(|| store.text(rev, &format!("{path}/{file}")));
                text.clone()
            }
        };
        let (before, after) = (read(0), read(1));
        let done = |read: archive::Read| -> Vec<String> {
            let text = archive::text(read, TASKS_DONE);
            text.lines()
                .filter_map(line_id)
                .map(str::to_owned)
                .collect()
        };
        let (had, has) = (done(&before), done(&after));
        let had: HashSet<String> = had.iter().map(|id| id_key(id)).collect();
        let gone: Vec<String> = has
            .into_iter()
            .filter(|id| !had.contains(&id_key(id)))
            .collect();
        let less = if gone.is_empty() {
            Less::default()
        } else {
            less(&before, &after, &gone)
        };
        let whole = |read: archive::Read| {
            (
                TASKS.full_with(read),
                Series {
                    head: None,
                    ..plan_parts::SERIES
                }
                .full_with(read),
            )
        };
        let (was, mut is) = (whole(&before), whole(&after));
        if !was.0.contains(POINTER) {
            is.0 = unpointed(&is.0);
        }
        let mut tip = String::new();
        for file in [OPEN, plan_parts::PLAN] {
            tip += &store
                .text(&self.tip, &format!("{home}/{file}"))
                .unwrap_or_default();
        }
        let at_tip = Feature {
            path: home.to_owned(),
            ..old.clone()
        };
        let mut standing = BTreeMap::new();
        for file in listed_at(self.root, &self.tip, &[at_tip]).concat() {
            let text = store.text(&self.tip, &file.path).unwrap_or_default();
            tip += &text;
            if let Some(task) = parsed(&text, file.open) {
                let id = id_key(task_view::own_id(&file));
                standing.insert(id, (file.path, task));
            }
        }
        let texts = [&was.0, &was.1].map(|t| as_was(t, &tip));
        let as_was: HashSet<&str> = texts.into_iter().flatten().collect();
        let sides = [
            self.side(&old, 0, &was, &[], &as_was),
            self.side(&old, 1, &is, &less.tasks, &as_was),
        ];
        self.tasks(name, home, &sides, &standing)?;
        for (file, pick) in [
            (OPEN, tasks_rest as fn(&Side) -> &str),
            (plan_parts::PLAN, plan_rest),
        ] {
            let rests = [pick(&sides[0]), pick(&sides[1])];
            if rests[0] != rests[1] {
                self.put_texts(&format!("{home}/{file}"), rests)?;
            }
        }
        for (file, sides) in files {
            self.file(home, &file, sides, &less)?;
        }
        Ok(())
    }

    // One side's lists, `tasks` and `plan` read whole and `closed` the tasks it ticked, with its tasks that are files already.
    fn side(
        &self,
        old: &Feature,
        rev: usize,
        (tasks, plan): &(String, String),
        closed: &[Listed],
        as_was: &HashSet<&str>,
    ) -> Side {
        let turn = |text: &str| self.turned(text, Kind::Markdown, as_was);
        // as they were, whose paths and tags the signs and the overlap rule read
        let box_of = |line: &str| Some((id_key(line_id(line)?), line.to_owned()));
        let boxes = tasks.lines().filter_map(box_of).collect();
        let closed: Vec<Listed> = closed
            .iter()
            .map(|t| Listed {
                id: t.id.clone(),
                block: turn(&t.block),
                section: turn(&t.section),
            })
            .collect();
        let lists = lists(&turn(tasks), &turn(plan), &closed);
        let mut ids: Vec<String> = lists.tasks.iter().map(|t| t.id.clone()).collect();
        let done = archive::text(
            &|file| {
                self.store
                    .text(&self.revs[rev], &format!("{}/{file}", old.path))
            },
            TASKS_DONE,
        );
        for id in done.lines().filter_map(line_id) {
            if !holds(ids.iter().map(String::as_str), id) {
                ids.push(id.to_owned());
            }
        }
        let number = number(&old.name);
        let mut tasks: BTreeMap<String, (String, Turned)> = lists
            .tasks
            .iter()
            .map(|t| (id_key(&t.id), (t.id.clone(), turned(number, t, &ids))))
            .collect();
        for file in listed_at(self.root, &self.revs[rev], std::slice::from_ref(old)).concat() {
            let text = self.store.text(&self.revs[rev], &file.path);
            if let Some(task) = text.and_then(|t| parsed(&turn(&t), file.open)) {
                let id = task_view::own_id(&file).to_owned();
                tasks.insert(id_key(&id), (id, task));
            }
        }
        Side {
            tasks,
            boxes,
            lists,
        }
    }

    // The standalone tasks' files `files` that the work changes, each side by its path: the tasks laid over the tip's as a feature's are. One
    // that a side holds malformed is written as it is.
    pub(super) fn standalone_tasks(
        &mut self,
        files: BTreeMap<String, Sides>,
    ) -> Result<(), String> {
        let home = lookup::home(lookup::Kind::Standalone);
        let mut sides = [Side::default(), Side::default()];
        let mut standing = BTreeMap::new();
        for (path, entries) in files {
            let Some((id, open)) = standalone_id(&path) else {
                continue;
            };
            let tip = self.store.text(&self.tip, &path);
            let texts = entries.each_ref().map(|side| {
                let side = side.as_ref()?;
                self.store.blob(&side.blob)
            });
            let before = texts[0].as_deref().unwrap_or_default();
            let as_was = as_was(before, tip.as_deref().unwrap_or_default());
            let read = texts.each_ref().map(|text| {
                let text = text.as_ref()?;
                parsed(&self.turned(text, Kind::Markdown, &as_was), open)
            });
            if (0..2).any(|i| read[i].is_none() && entries[i].is_some()) {
                self.at_path(&path, entries)?;
                continue;
            }
            for (side, task) in sides.iter_mut().zip(read) {
                if let Some(task) = task {
                    side.tasks.insert(id_key(&id), (id.clone(), task));
                }
            }
            if let Some(task) = tip.and_then(|text| parsed(&text, open)) {
                standing.insert(id_key(&id), (path, task));
            }
        }
        self.tasks("", &home, &sides, &standing)
    }

    // `task`, `id` of the feature numbered `number`, "" for a standalone one, as it arrives at a tip that lacks it: an open one with its type
    // where it has none, and one that was the line `line` with what it touches.
    fn labeled(&self, (number, id): (&str, &str), task: &Turned, line: Option<&String>) -> Turned {
        let mut task = task.clone();
        if !task.open || !task.field(task_file::TYPE).is_empty() {
            return task;
        }
        let own = if number.is_empty() {
            id.to_owned()
        } else {
            format!("F{number}.{id}")
        };
        let said = line.cloned().unwrap_or_else(|| {
            task_view::line(&task_file::Listed {
                path: String::new(),
                open: true,
                task: task_file::read(&own, &task.written()),
            })
        });
        if line.is_some() {
            let crates = self.crates.get_or_init(|| Crates::read(self.root));
            let paths = named_in(&said, crates);
            let turned = |path: &String| self.turned(path, Kind::Markdown, &HashSet::new());
            let paths: Vec<String> = paths.iter().map(turned).collect();
            task.list(task_file::TOUCHES, &paths);
        }
        task.list(task_file::TYPE, &[work_type::of(&said)]);
        task
    }

    // Each task that differs between the two sides, written at its place at the tip; `standing` are the feature's own files there. With no
    // `name` they are the standalone tasks.
    fn tasks(
        &mut self,
        name: &str,
        home: &str,
        sides: &[Side; 2],
        standing: &BTreeMap<String, (String, Turned)>,
    ) -> Result<(), String> {
        let number = number(name);
        let keys: std::collections::BTreeSet<&String> =
            sides.iter().flat_map(|s| s.tasks.keys()).collect();
        for key in keys {
            let [was, is] = sides.each_ref().map(|s| s.tasks.get(key));
            if was == is {
                continue;
            }
            let id = was.or(is).map_or(key, |(id, _)| id);
            let found = standing
                .get(key)
                .cloned()
                .or_else(|| self.standalone(number, id));
            let own = if number.is_empty() {
                format!("{home}/{id}.md")
            } else {
                format!("{home}/tasks/F{number}.{id}.md")
            };
            match (was.map(|(_, t)| t), is.map(|(_, t)| t)) {
                (Some(was), Some(is)) => {
                    let (path, laid) = match &found {
                        Some((path, tip)) => {
                            (path.clone(), [over(tip, was, is), over(tip, is, was)])
                        }
                        None => (among(&own, was.open), [was.clone(), is.clone()]),
                    };
                    let to = if was.open == is.open {
                        path.clone()
                    } else {
                        among(&path, is.open)
                    };
                    let [was, is] = laid.map(|t| t.written());
                    if to == path {
                        self.put_texts(&path, [&was, &is])?;
                    } else {
                        self.put_texts(&path, [&was, ""])?;
                        // the tip may have closed it already
                        self.put_texts(&to, ["", &is])?;
                    }
                }
                (None, Some(is)) => {
                    let path = match &found {
                        // filed at the tip already
                        Some((_, tip))
                            if tip.field("title") == is.field("title") && tip.open == is.open =>
                        {
                            continue
                        }
                        Some((path, _)) => path.clone(),
                        None => among(&own, is.open),
                    };
                    let is = self.labeled((number, id), is, sides[1].boxes.get(key));
                    self.put_texts(&path, ["", &is.written()])?;
                }
                (was, _) => {
                    if let (Some(_), Some((path, tip))) = (was, &found) {
                        self.put_texts(path, [&tip.written(), ""])?;
                    }
                }
            }
        }
        Ok(())
    }

    // The task `id` of the feature numbered `number`, "" for a standalone one, where the task map of the tip has it as a file elsewhere: its path, and the task.
    fn standalone(&self, number: &str, id: &str) -> Option<(String, Turned)> {
        let at = At::Rev(self.root, &self.tip);
        let found = lookup::task(at, format!("{number} {id}").trim_start()).ok()?;
        if found.place != Place::File {
            return None;
        }
        let text = self.store.text(&self.tip, &found.path)?;
        let task = parsed(&text, found.open)?;
        Some((found.path, task))
    }

    // The file `file` of the feature, `sides` as the work has it: nothing where the lists' tasks and rests have said it, else at the same
    // place in `home`.
    fn file(
        &mut self,
        home: &str,
        file: &str,
        mut sides: Sides,
        less: &Less,
    ) -> Result<(), String> {
        let path = format!("{home}/{file}");
        let part = file.split_once('/').is_some_and(|(dir, name)| {
            [tasks::DIR, plan_parts::DIR].contains(&dir)
                && name.starts_with(|c: char| c.is_ascii_digit())
        });
        if part || file == OPEN || file == plan_parts::PLAN {
            return Ok(());
        }
        if file.starts_with(&format!("{}/F", tasks::DIR))
            || file.starts_with(&format!("{}/closed/F", tasks::DIR))
        {
            let read = |side: &Option<super::Entry>| {
                let text = side.as_ref().and_then(|e| self.store.blob(&e.blob));
                text.is_none_or(|t| parsed(&t, true).is_some())
            };
            if sides.iter().all(read) {
                return Ok(());
            }
        }
        if RECORDS.contains(&file) || file == REVIEW || file.starts_with(&format!("{DIR}/")) {
            if let Some(text) = less.files.get(file) {
                sides[1] = match text {
                    Some(text) => Some(self.store.entry(super::FILE, text)?),
                    None => None,
                };
            }
            self.put(&path, sides);
            return Ok(());
        }
        self.at_path(&path, sides)
    }
}

fn tasks_rest(side: &Side) -> &str {
    &side.lists.tasks_rest
}

fn plan_rest(side: &Side) -> &str {
    &side.lists.plan_rest
}
