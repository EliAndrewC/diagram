// `make specs-move [DRY=1] [TYPES=<file>]`: THE ONE MOVE OF `specs/` TO THE NEW LAYOUT (498 T12, FR-008, FR-009). Each feature goes to the
// folder of its state; each open task of an open feature becomes a file of its own, its line and its plan section in it ([`turn`]); the
// general features' open tasks become standalone tasks, by `make task-move`'s own code ([`super::run`]) but for the held ones; and every
// reference by path in the living documents and code becomes a number ([`refs`]). The move is left staged and nothing is committed.
//
// THE DRY RUN IS THE MOVE, made in a throwaway clone of the commit, so its counts are the move's. The real run makes it first, and touches
// nothing where that finds a reason to stop ([`Report::stops`]).
//
// The records outside git that name the moved tasks are renamed in a copy ([`records`]), which `make specs-move PUT=1` puts in their place
// as it moves the branches (`lane/specs_move.rs` of the `lane` crate). [`undo`] is the way back.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::sha256;
use l7r_gate_core::split_doc::BAR;
use l7r_os::plan_text::{blocks, task_sections};
use l7r_os::tempdir::TempDir;
use l7r_queue::builder_queue::policy::held::{named_in, Crates};
use l7r_records::features::archive::{plan_parts, series::Series, tasks_parts};
use l7r_records::features::lookup::{self, At, Folder, Which};
use l7r_records::features::numbered::{self, Kind};
use l7r_records::features::task_turned::{lists, turned, Listed};
use l7r_records::features::tasks::{done_text, id_key, line_id};
use l7r_records::features::{moved, review_record, shelf, state, task_file, task_view, work_type};
use l7r_text::names::STANDALONE;
use serde_json::{json, Value};

use super::{block_sha, held, is_of, number, queue_entries, Settings, MAP};
use crate::tick::repo_root;
use crate::{now_secs, reply, utc_text, write_file, Reply};

pub mod records;
mod refs;
mod types;
pub mod undo;

use refs::{Gone, Refs};

const USAGE: &str =
    "usage: make specs-move [DRY=1 | UNDO=1 | QUIET=1 | PUT=1] [TYPES=<file of `<feature> T<n><tab><types>` lines>]\n";

// THE GENERAL FEATURES (the plan's list, 498 T12): the follow-ups of the lane and the task procedures, each with its successors.
const GENERAL: [&str; 2] = ["lane-builder-followups", "task-procedures-by-kind"];

// Whether the feature named `name` is one of [`GENERAL`]: `477-lane-builder-followups`, `489-lane-builder-followups-2`.
fn general(name: &str) -> bool {
    let slug = name.split_once('-').map_or("", |(_, slug)| slug);
    let slug = slug.trim_end_matches(|c: char| c.is_ascii_digit());
    GENERAL.contains(&slug.strip_suffix('-').unwrap_or(slug))
}

// What a move did, and what it found.
#[derive(Debug, Default)]
struct Report {
    // the open features and the closed ones, as they stand after it
    features: [usize; 2],
    // how many features there were
    stood: usize,
    // the open tasks before, `494 T12`
    before: Vec<String>,
    // how many stand as standalone tasks, and as files in their features
    after: [usize; 2],
    // the general features' tasks that a tree or a hand-in holds
    held: Vec<String>,
    refs: Refs,
    stops: Vec<String>,
}

impl Report {
    fn said(&self, dry: bool) -> String {
        let (stood, before) = (self.stood, self.before.len());
        let mut out = format!("specs-move: {stood} features and {before} open tasks before\n");
        // a move that stopped counted nothing after it
        if self.stops.is_empty() {
            let ([open, closed], [alone, own]) = (self.features, self.after);
            let _ = writeln!(
                out,
                "specs-move: {} features after: {open} open, {closed} closed",
                open + closed
            );
            let _ = writeln!(
                out,
                "specs-move: {} open tasks after: {alone} standalone, {own} in their features",
                alone + own
            );
        }
        let _ = writeln!(
            out,
            "specs-move: references by path made numbers in {} files",
            self.refs.written
        );
        for task in &self.held {
            let _ = writeln!(out, "specs-move: {task} stays in its feature, held by a builder's tree or a waiting hand-in: once it is let go, make task-move F=<its feature> TO=standalone");
        }
        for line in &self.refs.broken {
            let _ = writeln!(
                out,
                "specs-move: no such file, before the move either: {line}"
            );
        }
        for line in &self.stops {
            let _ = writeln!(out, "specs-move: STOPS IT: {line}");
        }
        out + match (self.stops.is_empty(), dry) {
            (false, _) => "specs-move: refused\n",
            (true, true) => "specs-move: a dry run, nothing written\n",
            (true, false) => "specs-move: done, staged and not committed: commit it, then make specs-move PUT=1\n",
        }
    }
}

// `git <args>` in `root`: its stdout.
fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = std::process::Command::new("git");
    let out = l7r_os::spawn::output(cmd.arg("-C").arg(root).args(args));
    let out = out.map_err(|e| format!("git {}: {e}", args[0]))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    Err(format!("git {}: {}", args.join(" "), why.trim()))
}

// The files git tracks under `root`.
fn tracked(root: &Path) -> Result<BTreeSet<String>, String> {
    let all = git(root, &["ls-files", "-z"])?;
    let paths = all.split('\0').filter(|p| !p.is_empty());
    Ok(paths.map(str::to_owned).collect())
}

// Takes the empty folders out of `specs/` in the tree at `root`, which holds no change. Git keeps no folder, so a tree brought back from a move
// thrown away or undone still has the `tasks/` and `plan/` that the move emptied, and each reads as a feature that stands.
fn empties_out(root: &Path) -> Result<(), String> {
    git(root, &["clean", "-fdq", "--", "specs"]).map(drop)
}

fn at<T>(path: &Path, done: std::io::Result<T>) -> Result<T, String> {
    done.map_err(|e| format!("{}: {e}", path.display()))
}

// What the turning of each feature reads beside the feature.
struct Turning<'a> {
    // whether two features hold a number
    shared: &'a dyn Fn(&str) -> bool,
    crates: Crates,
    // the types given by hand, by `494 T12`
    given: BTreeMap<String, String>,
}

impl Turning<'_> {
    fn numbered(&self, text: &str) -> String {
        numbered::text(text, Kind::Markdown, self.shared, &|_, _| false)
    }

    // The type of the task `named` (`494 T12`), whose box line is `line`: given by hand, else by its signs.
    fn work_type(&self, named: &str, line: &str, stops: &mut Vec<String>) -> String {
        let given = self.given.get(named).cloned();
        let said = given.unwrap_or_else(|| work_type::of(line));
        if said.is_empty() {
            stops.push(format!("{named} has no type: no sign of docs/process/question-lists/types.md fits its line, so give it in TYPES=<file>, `{named}<tab><types>`"));
        }
        said
    }
}

// What a queue entry says that a task's header has a field for: its waits as whole ids, and its files.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Said {
    waits: Vec<String>,
    files: Vec<String>,
}

// The queue entry `line` of the feature numbered `number` without what its tasks' headers take, and that; its place, its kind and its note
// stay, and so does a wait in no task's form.
fn unfielded(line: &str, number: &str) -> (String, Said) {
    let (head, note) = line.split_at(line.find(" note=").unwrap_or(line.len()));
    let (mut said, mut words) = (Said::default(), Vec::new());
    for word in head.split(' ') {
        if let Some(files) = word.strip_prefix("files=") {
            let files = files.split(',').filter(|f| !matches!(*f, "" | "-"));
            said.files.extend(files.map(str::to_owned));
            words.push("files=-".to_owned());
        } else if let Some(waits) = word.strip_prefix("waits=") {
            let mut left = Vec::new();
            for wait in waits.split(',') {
                let (f, id) = wait.split_once(':').unwrap_or((number, wait));
                let whole = format!("F{f}.{id}");
                match [wait.to_owned(), whole]
                    .into_iter()
                    .find(|w| lookup::is_task_id(w))
                {
                    Some(id) => said.waits.push(id),
                    None => left.push(wait),
                }
            }
            if !left.is_empty() {
                words.push(format!("waits={}", left.join(",")));
            }
        } else {
            words.push(word.to_owned());
        }
    }
    (words.join(" ") + note, said)
}

// The queue of the feature at `d` left with its places ([`unfielded`]), and what each task's header takes of it, by the ids' keys.
fn unqueued(d: &Path) -> Result<BTreeMap<String, Said>, String> {
    let path = d.join("queue.txt");
    let was = std::fs::read_to_string(&path).unwrap_or_default();
    let (mut now, mut out) = (was.clone(), BTreeMap::new());
    for (line, tasks) in queue_entries(d) {
        let (left, said) = unfielded(&line, &number(d));
        now = now.replacen(&line, &left, 1);
        out.extend(tasks.iter().map(|t| (id_key(t), said.clone())));
    }
    if now != was {
        write_file(&path, now.as_bytes())?;
    }
    Ok(out)
}

// The parts of the lists of the feature at `d` removed: a part's name opens with a digit, a task's own file's with a letter.
fn unparted(d: &Path) -> Result<(), String> {
    for folder in [tasks_parts::DIR, plan_parts::DIR] {
        let files = std::fs::read_dir(d.join(folder)).into_iter().flatten();
        for part in files.flatten() {
            let name = part.file_name();
            if name
                .to_string_lossy()
                .starts_with(|c: char| c.is_ascii_digit())
            {
                at(&part.path(), std::fs::remove_file(part.path()))?;
            }
        }
    }
    Ok(())
}

// The open feature `d`'s lists taken apart: each task's line and plan section as its file, what is no task put back in `tasks.md` and
// `plan.md`, the parts removed, its queue entries left with their places, and each review under the digest its text has now.
fn turn(d: &Path, with: &Turning, stops: &mut Vec<String>) -> Result<(), String> {
    let was = plan_parts::full(d);
    let plan = Series {
        head: None,
        ..plan_parts::SERIES
    };
    let raw = tasks_parts::full(d);
    let found = lists(&with.numbered(&raw), &with.numbered(&plan.full(d)), &[]);
    let own = task_view::of_dir(d);
    let done = done_text(d).unwrap_or_default();
    let mut ids: Vec<String> = found.tasks.iter().map(|t| t.id.clone()).collect();
    ids.extend(own.iter().map(|f| task_view::own_id(f).to_owned()));
    ids.extend(done.lines().filter_map(line_id).map(str::to_owned));
    let queued = unqueued(d)?;
    unparted(d)?;
    // each line as it was, whose paths and tags its signs and the overlap rule read
    let line_of = |l| Some((id_key(line_id(l)?), l));
    let lines: BTreeMap<String, &str> = raw.lines().filter_map(line_of).collect();
    for task in &found.tasks {
        let key = id_key(&task.id);
        if ids.iter().filter(|id| id_key(id) == key).count() > 1 {
            stops.push(format!(
                "{} {} is held twice, by two boxes, or by one and its own file or the archive",
                number(d),
                task.id
            ));
            continue;
        }
        let line = lines.get(&key).copied().unwrap_or_default();
        filed(d, (task, line, queued.get(&key)), &ids, with, stops)?;
    }
    labeled(d, &own, with, stops)?;
    for (file, rest) in [
        ("tasks.md", &found.tasks_rest),
        (plan_parts::PLAN, &found.plan_rest),
    ] {
        if d.join(file).exists() {
            write_file(&d.join(file), rest.as_bytes())?;
        }
    }
    if d.join(plan_parts::PLAN).exists() {
        plan_parts::write(d)?;
    }
    reviewed(d, &was)
}

// Each open one of `own`, the tasks of `d` that are files already, with its references numbers and its type.
fn labeled(
    d: &Path,
    own: &[task_file::Listed],
    with: &Turning,
    stops: &mut Vec<String>,
) -> Result<(), String> {
    for file in own.iter().filter(|f| f.open) {
        let path = task_view::on_disk(d, file);
        let text = with.numbered(&at(&path, std::fs::read_to_string(&path))?);
        write_file(&path, text.as_bytes())?;
        // read by its form: a list has it as malformed until it has a type
        let task = task_file::read(file.id(), &text);
        if task.as_ref().is_ok_and(|t| t.work_type.is_none()) {
            let id = task_view::own_id(file);
            let named = if lookup::is_home_dir(d) {
                id.to_owned()
            } else {
                format!("{} {id}", number(d))
            };
            let line = task_view::line(&task_file::Listed {
                task,
                ..file.clone()
            });
            let work = with.work_type(&named, &line, stops);
            task_view::set_field(&path, task_file::TYPE, &work)?;
        }
    }
    Ok(())
}

// One task of the feature at `d` written as its file: `task` as the lists have it, its box line as it was, and what its queue entry said.
fn filed(
    d: &Path,
    (task, line, queued): (&Listed, &str, Option<&Said>),
    ids: &[String],
    with: &Turning,
    stops: &mut Vec<String>,
) -> Result<(), String> {
    let num = number(d);
    let mut file = turned(&num, task, ids);
    let said = queued.cloned().unwrap_or_default();
    for paths in [&named_in(line, &with.crates), &said.files] {
        let paths = paths.iter().map(|p| with.numbered(p));
        // a list of features cut short in the prose (`specs/492-, 493- and 494-`) leaves a word that names no file
        let paths: Vec<String> = paths
            .filter(|p| !(p.starts_with("specs/") && p.ends_with('-')))
            .collect();
        file.list("touches", &paths);
    }
    file.list("waits-on", &said.waits);
    let mut dir = d.join(tasks_parts::DIR);
    if file.open {
        let work = with.work_type(&format!("{num} {}", task.id), line, stops);
        file.list("type", &[work]);
    } else {
        dir = dir.join("closed");
        // a box ticked by hand may have its verify line elsewhere in the list, or none, and a closed file with neither field reads as open
        let is_closed = |key| !file.field(key).is_empty();
        if !is_closed(task_view::VERIFY) && !is_closed(task_view::WITHDRAWN) {
            let withdrawn = file.field("title").starts_with("Withdrawn");
            let key = [task_view::VERIFY, task_view::WITHDRAWN][usize::from(withdrawn)];
            let why = "closed before the move of specs/, its line saying no more than its title";
            file.fields.push((key.to_owned(), why.to_owned()));
        }
    }
    let (name, text) = (format!("F{num}.{}.md", task.id), file.written());
    if let Err(faults) = task_file::read(&name, &text) {
        stops.push(format!(
            "{num} {} makes no task's file: {}",
            task.id,
            faults.join("; ")
        ));
    }
    if text.len() > BAR {
        stops.push(format!("{num} {} makes a file of {} bytes, past the {BAR}-byte bar, which the landing refuses: shorten its section, or put part of it in a file of its own", task.id, text.len()));
    }
    at(&dir, std::fs::create_dir_all(&dir))?;
    write_file(&dir.join(name), text.as_bytes())
}

// The review record of `d`, whose plan was `was`: each section's and each block's review that was of the old text is of the new, and one
// that was not keeps its digest, and so stays stale.
fn reviewed(d: &Path, was: &str) -> Result<(), String> {
    let Some(before) = review_record::value(d) else {
        return Ok(());
    };
    let mut rec = before.clone();
    let now = plan_parts::full(d);
    let of = |plan: &str| -> BTreeMap<String, String> {
        let all = blocks(plan).into_iter();
        all.map(|(key, body, _)| (key, body)).collect()
    };
    let hex = |text: &str| sha256::hex(text.as_bytes());
    let mut again = |kind: &str, field: &str, old, new, sha: fn(&str) -> String| {
        let (old, new): (BTreeMap<String, String>, BTreeMap<String, String>) = (old, new);
        let all = rec.get_mut(kind).and_then(Value::as_object_mut);
        for (key, entry) in all.into_iter().flatten() {
            if let (Some(old), Some(new)) = (old.get(key), new.get(key)) {
                if is_of(entry[field].as_str().unwrap_or_default(), old, sha) {
                    entry[field] = json!(sha(new));
                }
            }
        }
    };
    let (old, new) = (task_sections(was), task_sections(&now));
    again("tasks", "section_sha256", old, new, hex);
    again("blocks", "sha256", of(was), of(&now), block_sha);
    review_record::store(d, &before, &rec)
}

// The ids of the open tasks of the feature at `d`, as its lists and its tasks' own files have them.
fn open_ids(d: &Path) -> Vec<String> {
    let lines = tasks_parts::full(d);
    let boxes = lines.lines().filter(|l| l.starts_with("- [ ] "));
    let own = task_view::of_dir(d);
    let own = own.iter().filter(|f| f.open).map(task_view::own_id);
    let all = boxes.filter_map(line_id).chain(own);
    all.map(str::to_owned).collect()
}

// Where a move looks for what is held, and whose records it renames: git common directories, none where there is none.
#[derive(Debug, Clone, Copy)]
struct Pools<'a> {
    // the pool whose trees and hand-ins hold tasks
    holds: Option<&'a Path>,
    // the one whose run list, holds and repairs name them: a copy ([`records`])
    named: Option<&'a Path>,
}

// The move of the tree at `root`, staged; `given` the types given by hand.
//
// # Errors
// A file that cannot be read or written, or git that fails.
fn run(root: &Path, pools: Pools, given: &str) -> Result<Report, String> {
    let mut report = Report::default();
    empties_out(root)?;
    let homes = lookup::features(At::Tree(root), Which::All)?;
    if homes.iter().any(|h| h.folder.is_some()) {
        let why = "a feature stands in specs/open/ or specs/closed/ already: the move is made once";
        report.stops.push(why.to_owned());
        return Ok(report);
    }
    let given = match types::given(given) {
        Ok(given) => given.into_iter().collect(),
        Err(why) => {
            report.stops.push(why);
            return Ok(report);
        }
    };
    let before = tracked(root)?;
    let mut numbers: BTreeMap<String, usize> = BTreeMap::new();
    for home in &homes {
        *numbers.entry(number(Path::new(&home.name))).or_default() += 1;
    }
    let shared = |n: &str| numbers.get(n).is_some_and(|times| *times > 1);
    let mut open: Vec<PathBuf> = Vec::new();
    for home in &homes {
        let from = root.join(&home.path);
        let folder = match state(&from)?.as_str() {
            "closed" => Folder::Closed,
            _ => Folder::Open,
        };
        let to = root.join(format!("specs/{}/features/{}", folder.name(), home.name));
        at(&to, std::fs::create_dir_all(to.parent().unwrap_or(root)))?;
        at(&to, std::fs::rename(&from, &to))?;
        if folder == Folder::Open {
            open.push(to);
        }
    }
    report.stood = homes.len();
    let with = Turning {
        shared: &shared,
        crates: Crates::read(root),
        given,
    };
    for d in &open {
        let num = number(d);
        let ids = open_ids(d).into_iter();
        report.before.extend(ids.map(|id| format!("{num} {id}")));
        turn(d, &with, &mut report.stops)?;
    }
    // the standalone tasks filed before the move
    let home = root.join(lookup::home(At::Tree(root), lookup::Kind::Standalone)?);
    labeled(&home, &task_view::of_dir(&home), &with, &mut report.stops)?;
    git(root, &["add", "-A", "--", "specs"])?;
    if report.stops.is_empty() {
        alone(root, &open, pools, &mut report)?;
        git(root, &["add", "-A", "--", "specs"])?;
    }
    let after = tracked(root)?;
    let both = (&before, &after);
    refs::all(
        root,
        both,
        &is_turned,
        &shared,
        &gone(both),
        &mut report.refs,
    )?;
    git(root, &["add", "-A"])?;
    let lost = report.refs.lost.iter();
    let lost = lost.map(|l| format!("its file was there before the move and is not after: {l}"));
    report.stops.extend(lost.collect::<Vec<_>>());
    let grown = report.refs.grown.iter();
    let grown = grown.map(|g| format!("a reference in its new form takes it past the {BAR}-byte bar, which the landing refuses: shorten {g}"));
    report.stops.extend(grown.collect::<Vec<_>>());
    if report.stops.is_empty() {
        counted(root, &mut report)?;
    }
    Ok(report)
}

// Whether the references of the file at `path` are numbers already: an open feature's lists and every task's file ([`turn`]).
fn is_turned(path: &str) -> bool {
    path.contains("/standalone-tasks/")
        || lookup::read(path).is_some_and(|r| {
            r.folder == Some(Folder::Open)
                && (["tasks.md", "plan.md"].contains(&r.file)
                    || r.file.starts_with("tasks/")
                    || r.file.starts_with("plan/"))
        })
}

// Each part of a feature's lists that stood `before` and does not `after`, by its old path, with its list's.
fn gone((before, after): (&BTreeSet<String>, &BTreeSet<String>)) -> Gone {
    let mut out = Gone::new();
    for path in before {
        let Some(read) = lookup::read(path) else {
            continue;
        };
        let Some((dir, name)) = read.file.split_once('/') else {
            continue;
        };
        let part = [tasks_parts::DIR, plan_parts::DIR].contains(&dir)
            && name.starts_with(|c: char| c.is_ascii_digit());
        let feature = read.unit.name();
        let stands = ["open", "closed"]
            .iter()
            .any(|f| after.contains(&format!("specs/{f}/features/{feature}/{}", read.file)));
        if part && !stands {
            out.insert(path.clone(), format!("specs/{feature}/{dir}.md"));
        }
    }
    out
}

// The open tasks of the general features among `open` made standalone tasks, but the held ones; a feature that this leaves closed goes to
// the closed ones.
fn alone(root: &Path, open: &[PathBuf], pools: Pools, report: &mut Report) -> Result<(), String> {
    let home = root.join(lookup::home(At::Tree(root), lookup::Kind::Standalone)?);
    at(&home, std::fs::create_dir_all(&home))?;
    for d in open {
        let name = super::dir_name(d);
        if !general(&name) {
            continue;
        }
        let num = number(d);
        let stay = pools.holds.map_or_else(BTreeSet::new, |c| held(c, &num));
        let ids = open_ids(d).into_iter();
        let kept = ids.filter(|id| stay.contains(&id_key(id)));
        report.held.extend(kept.map(|id| format!("{num} {id}")));
        let repairs = l7r_queue::builder_queue::repairs::open;
        let settings = Settings {
            fill: usize::MAX,
            cap: usize::MAX,
            date: utc_text(now_secs())[..10].to_owned(),
            open_repairs: pools.holds.map_or_else(Vec::new, repairs),
            common: pools.named.map(Path::to_path_buf),
            stay,
            one: false,
            claim: &super::unclaimed,
        };
        super::run(root, d, std::slice::from_ref(&home), &settings)?;
        shelf::settle(
            root,
            [format!("specs/open/features/{name}/tasks.md").as_str()],
        )?;
    }
    Ok(())
}

// Each open task counted before the move looked for by its old reference, by the task map as it stands now: one file, open and well
// formed; and the features counted.
fn counted(root: &Path, report: &mut Report) -> Result<(), String> {
    let map = moved::read(root)?;
    let mut files: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut dirs = vec![(
        STANDALONE.to_owned(),
        root.join("specs/open/standalone-tasks"),
    )];
    for home in lookup::features(At::Tree(root), Which::All)? {
        let closed = home.folder == Some(Folder::Closed);
        report.features[usize::from(closed)] += 1;
        if !closed {
            dirs.push((number(Path::new(&home.name)), root.join(&home.path)));
        }
    }
    for (num, d) in dirs {
        for file in task_view::of_dir(&d).iter().filter(|f| f.open) {
            if let Err(faults) = &file.task {
                let why = faults.join("; ");
                report
                    .stops
                    .push(format!("{} is no task's file: {why}", file.path));
            }
            let key = (num.clone(), id_key(task_view::own_id(file)));
            *files.entry(key).or_default() += 1;
        }
    }
    for task in &report.before {
        let (num, id) = task.split_once(' ').unwrap_or((STANDALONE, task));
        let old = (num.to_owned(), id.to_owned());
        let (f, id) = moved::follow(&map, &old).unwrap_or(old);
        let own = f != STANDALONE;
        match files.get(&(f, id_key(&id))) {
            Some(1) => report.after[usize::from(own)] += 1,
            found => {
                let times = found.unwrap_or(&0);
                report.stops.push(format!(
                    "{task} is found {times} times after the move, by {MAP} and the files"
                ));
            }
        }
    }
    Ok(())
}

// The dry run of the move of `root`'s commit, in a clone thrown away after it.
fn dry(root: &Path, common: Option<&Path>, given: &str) -> Result<Report, String> {
    let dir = TempDir::new("l7r-specs-move");
    let to = dir.path().join("tree");
    let (from, there) = (root.to_string_lossy(), to.to_string_lossy());
    let head = git(root, &["rev-parse", "HEAD"])?;
    git(
        root,
        &["clone", "-q", "--shared", "--no-checkout", &from, &there],
    )?;
    git(&to, &["checkout", "-q", "--detach", head.trim()])?;
    let own = to.join(".git/records");
    if let Some(common) = common {
        records::copied(common, &own)?;
    }
    let pools = Pools {
        holds: common,
        named: common.map(|_| own.as_path()),
    };
    run(&to, pools, given)
}

// `l7r-gate specs-move [--dry-run] [--types <file>]` from `cwd`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (dry_run, given) = match words[..] {
        [] => (false, None),
        ["--dry-run"] => (true, None),
        ["--undo"] => return undo::cli(&repo_root(cwd)),
        ["--types", file] => (false, Some(file)),
        ["--dry-run", "--types", file] => (true, Some(file)),
        _ => return reply(String::new(), USAGE.to_owned(), 2),
    };
    let given = given.map(|f| cwd.join(f));
    let given = given.map_or(Ok(String::new()), |f| at(&f, std::fs::read_to_string(&f)));
    match given.and_then(|given| made(&repo_root(cwd), dry_run, &given)) {
        Ok((report, dry)) => {
            let code = i32::from(!report.stops.is_empty());
            reply(report.said(dry), String::new(), code)
        }
        Err(why) => reply(String::new(), format!("specs-move: {why}\n"), 2),
    }
}

// The run asked for, and whether what it gives is the dry run's report: the real one makes the dry run first.
fn made(root: &Path, dry_run: bool, given: &str) -> Result<(Report, bool), String> {
    let common = l7r_text::layout::common_dir(root);
    if !dry_run && !git(root, &["status", "--porcelain"])?.is_empty() {
        return Err("refused, nothing written - the tree holds changes that are not committed: commit them or take them out".to_owned());
    }
    let report = dry(root, common.as_deref(), given)?;
    if dry_run || !report.stops.is_empty() {
        return Ok((report, true));
    }
    let named = match &common {
        Some(common) => Some(records::laid(common)?),
        None => None,
    };
    let pools = Pools {
        holds: common.as_deref(),
        named: named.as_deref(),
    };
    let done = run(root, pools, given);
    let done = done.map_err(|why| format!("{why}\nspecs-move: STOPPED PART OF THE WAY, the tree half moved. It held no change before the move, so undo it with `git reset --hard` and `git clean -fd specs`, then run it again."))?;
    Ok((done, false))
}

#[cfg(test)]
mod tests;
