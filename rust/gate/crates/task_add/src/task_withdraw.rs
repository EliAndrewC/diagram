// `l7r-gate task-withdraw <feature> <task(s)>` - `make task-withdraw F= T= WHY=`: the way out for a filed task that turned out a
// duplicate or no defect. A landing or a tick closes a box as work done, and such a task has at most an unfilled plan stub.
//
// WHAT IT WRITES, and commits none of it:
// - THE BOX TICKED, its line's text kept and ` Withdrawn YYYY-MM-DD: <why>` appended. A ticked box at column 0 is what every reader
//   of a closed task already takes, so no reader has a new mark to learn, and the word is a spec's own closing status
//   (`features::CLOSING`). It gets no `verify: DONE.` line, since nothing was verified.
// - ITS UNFILLED PLAN STUB REMOVED from plan.md, or from the rolled-over part holding it: the template `make task-add` wrote for
//   the id, with or without the performance checklist, byte for byte. A section that has been filled in, or one the plan review's record
//   holds a verdict for, is refused: that task was worked, and it closes by a landing.
// - WHO AND WHY, one `TaskWithdrawn` line a task in the feature's event log, through the hooks' writer (the tree, the session).
//
// REFUSED, with one reason for each task refused, all said together, and nothing written while one stands:
// - a task started in any tree (`make task-unstart` named), or held by a builder's pool tree with no start made (`make
//   builder-tree-release` named), since its builder may be at work on it;
// - one already ticked, or not filed;
// - one whose code the clone carries: a commit since `origin/main` whose subject opens with the feature's number and the task (`451
//   T359: ...`) and that changes more than records ([`code_commits`]), so that a filing or a move leaves the task withdrawable. A
//   builder that closes its own task as already built is refused only where `staging` lacks such a commit, or the newest leaves
//   the task open by its message ([`carried`]): the commit is then the evidence, and the box names it. A task moved from another
//   feature is asked under each id it had before too ([`moved::ids`]), since its code may have landed under the old one;
// - one with an open box under its line (a `research: physical` task's), since a ticked task holding one is never archived;
// - the feature's last open boxes, since the last tick runs the closing check and this does not.
//
// The id stays taken (`task-ids.txt`): a withdrawn id is never filed again. The filing lock (`task_add`'s) is held from the read to
// the write, so that a `make task-add` beside it loses nothing.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::escape::enough;
use l7r_event_log::guards::event_log_hooks::append_row_with;
use l7r_gate_plan::plan::template::without_stub;
use l7r_queue::builder_queue::policy::completes;
use l7r_records::features::archive::plan_parts;
use l7r_records::features::moved::{self, ids, Move};
use l7r_records::features::{gm_box_open, lookup::is_home_dir, marks, task_view, tasks as archive};
use l7r_text::builder_pool;
use l7r_text::names::STANDALONE;
use l7r_text::py_text::{is_standalone, strip};
use serde_json::{json, Value};

use crate::tick::text::task_line;
use crate::tick::{repo_root, spec_dir, Env, Raise};
use crate::{common_text, git, now_secs, raised, read_strict, reply, utc_text, write_file, Reply};

const USAGE: &str = "usage: make task-withdraw F=<feature> T=<task(s)> WHY=\"<two words or more: the task it duplicates, or why it is no defect>\"\n";

// What the refusals read, once for every task asked.
struct Read {
    root: PathBuf,
    name: String,
    number: String,
    tasks: String,
    done: String,
    plan: String,
    review: Value,
    marks: Vec<Value>,
    pool: Vec<builder_pool::Tree>,
    // The commits that carry code, newest first: those since `origin/main`, or for a builder's own closing the feature's own.
    commits: Vec<Commit>,
    // The task map's lines, by which a moved task's earlier ids are known.
    moves: Vec<Move>,
    // The builder's own pool tree, whose hold and start are the withdrawer's own (`make builder-done ALREADY_BUILT=`).
    own: Option<PathBuf>,
}

// Whether `tree` is the withdrawer's own tree, by path as given or as resolved.
fn is_own(own: Option<&Path>, tree: &Path) -> bool {
    // a path that does not resolve is compared as given alone
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    own.is_some_and(|o| o == tree || real(o).is_some_and(|r| real(tree) == Some(r)))
}

// Whether a commit subject names the task as its own: its head, before the first colon, opens with the feature's number and holds
// the task as a word (`451 T359: ...`, `451 T299 T282: ...`), or with a standalone task's id alone (`S12: ...`). A subject that only
// mentions the id further on does not.
fn names(subject: &str, number: &str, task: &str) -> bool {
    let head = subject.split(':').next().unwrap_or_default();
    let mut words = head.split(|c: char| !c.is_ascii_alphanumeric());
    let first = words.next();
    (is_standalone(task) && first == Some(task))
        || (first == Some(number) && words.any(|w| w == task))
}

// A commit's sha and subject.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Commit {
    sha: String,
    subject: String,
}

// The commits that carry code, from `git log --format=%x01%H %s --name-only`. A commit that changes only paths under `specs/` or
// `docs/process/audits/` and the review ledger's files is a filing, a move or a record, whatever task its subject names; one that
// lists no path, as a merge, carries none either.
fn code_commits(log: &str) -> Vec<Commit> {
    let record = |p: &str| {
        p.starts_with("specs/")
            || p.starts_with("docs/process/audits/")
            || l7r_records::ledger::folder::is_ledger(p)
    };
    log.split('\u{1}')
        .filter_map(|commit| {
            let mut lines = commit.lines();
            let (sha, subject) = lines.next()?.split_once(' ')?;
            lines.any(|p| !p.is_empty() && !record(p)).then(|| Commit {
                sha: sha.to_owned(),
                subject: subject.to_owned(),
            })
        })
        .collect()
}

// The patterns of `git log --grep` that find the subjects [`names`] may take for the task `t` of feature `n`.
fn patterns((n, t): (String, String)) -> Vec<String> {
    let mut all = vec![format!("--grep=^{n}[^0-9].*{t}")];
    if n == STANDALONE {
        all.push(format!("--grep=^{t}[^0-9]"));
    }
    all
}

// The shas, newest first, of the commits that carry `task`'s code under any of its [`moved::ids`], none where it has none, or why they
// refuse its closing. A withdrawal is refused by any. A builder closing its own task as already built (`Read::own`) is refused by one `staging` does not
// hold, and where the newest leaves the task open by its message (`Leaves open:`, [`completes::ticked`]), since that box waits on
// its rest.
fn carried(read: &Read, task: &str) -> Result<Vec<String>, String> {
    let Read { root, number, .. } = read;
    let ids = ids(&read.moves, number, task);
    // each commit with the id its subject names, by which its message is read too
    let code: Vec<(&Commit, &(String, String))> = read
        .commits
        .iter()
        .filter_map(|c| {
            let id = ids.iter().find(|(n, t)| names(&c.subject, n, t))?;
            Some((c, id))
        })
        .collect();
    let staged = |c: &Commit| {
        let ask = ["merge-base", "--is-ancestor", &c.sha, "refs/heads/staging"];
        read.own.is_some() && git(root, &ask).0 == Some(0)
    };
    if let Some((Commit { subject, .. }, _)) = code.iter().find(|(c, _)| !staged(c)) {
        return Err(format!("{task}'s code is carried in the clone (the commit \"{subject}\", since {}): a task with code closes by a landing - make land F={number} T={task}", l7r_os::work_base::word(l7r_os::work_base::of(root))));
    }
    if let Some((Commit { sha, subject }, (n, t))) = code.first() {
        let message = git(root, &["log", "-1", "--format=%B", sha]).1;
        let message = String::from_utf8_lossy(&message);
        if completes::ticked(n, std::slice::from_ref(t), &message).is_empty() {
            return Err(format!("{task} is left open by its own commit {} \"{subject}\" (its `Leaves open:` or `Completes:` line): it closes with what is left of it - build that and hand it in: make builder-done T={task} F={number} MSG=\"<subject>\"; where nothing is left, its tick is the session's (make tick): report it", short(sha)));
        }
    }
    Ok(code.iter().map(|(c, _)| c.sha.clone()).collect())
}

// A sha as a box names it.
fn short(sha: &str) -> &str {
    sha.get(..10).unwrap_or(sha)
}

// `why` with each of `shas` it does not name already (by eight characters or more) named after it.
fn naming(why: &str, shas: &[String]) -> String {
    let unnamed: Vec<&str> = shas
        .iter()
        .filter(|s| !why.contains(s.get(..8).unwrap_or(s)))
        .map(|s| short(s))
        .collect();
    if unnamed.is_empty() {
        why.to_owned()
    } else {
        format!("{why} (its code: {})", unnamed.join(", "))
    }
}

// Whether `task`'s plan section carries a review verdict.
fn reviewed(read: &Read, task: &str) -> bool {
    read.review["tasks"].get(task).is_some()
}

// Whether `task`'s plan section is more than its unfilled stub.
fn filled(read: &Read, task: &str) -> bool {
    without_stub(&read.plan, task).is_err()
}

fn hit(p: &fancy_regex::Regex, l: &str) -> bool {
    p.is_match(l).unwrap_or(false)
}

// Whether `task`'s box is ticked: no open one in the open tasks' text `tasks`, and a ticked one there or in the archive's, `done`.
fn is_ticked(tasks: &str, done: &str, task: &str) -> bool {
    let has = |state: &str| {
        let line = task_line(state, task);
        tasks.lines().any(|l| hit(&line, l))
    };
    !has(" ") && (has("[xX]") || archive::archived(done, task))
}

// Whether `feature`'s `task` is ticked in `cwd`'s repository, the feature open or closed. False where a file cannot be read or no
// single feature is named so: the closing's own refusal says that.
#[must_use]
pub fn already_ticked(cwd: &Path, feature: &str, task: &str) -> bool {
    spec_dir(&repo_root(cwd), feature).is_some_and(|d| {
        let open = crate::open_tasks::whole(&d).unwrap_or_default();
        let done = archive::done_text(&d).unwrap_or_default();
        is_ticked(&open, &done, task)
    })
}

// Why `task` is not withdrawn, or none.
fn refusal(read: &Read, task: &str) -> Option<String> {
    let Read { name, number, .. } = read;
    let open = task_line(" ", task);
    let lines: Vec<&str> = read.tasks.lines().collect();
    let Some(at) = lines.iter().position(|l| hit(&open, l)) else {
        if is_ticked(&read.tasks, &read.done, task) {
            return Some(format!("{task} is already ticked"));
        }
        return Some(format!("{task} is no open task of {name}/tasks.md"));
    };
    let boxed = lines[at + 1..]
        .iter()
        .take_while(|l| !l.starts_with("- [") && !l.starts_with('#'))
        .any(|l| l.contains("- [ ]"));
    if boxed {
        return Some(format!("{task} holds an open box under its line (a `research: physical` task's): a ticked task with one open is never archived - close it by hand"));
    }
    let own = read.own.as_deref();
    let started = read.marks.iter().find(|m| {
        m["feature"].as_str() == Some(name)
            && marks::tasks_of(m).iter().any(|t| t == task)
            && !is_own(own, Path::new(m["tree"].as_str().unwrap_or_default()))
    });
    if let Some(mark) = started {
        let tree = mark["tree"].as_str().unwrap_or_default();
        let lead = mark["task"].as_str().unwrap_or(task);
        return Some(format!("{task} is started in {tree} (make task-start): unstart it there first - make -C {tree} task-unstart F={number} T={lead}"));
    }
    // a builder's pool tree held for it, whatever start was made there or not: the registry keys a feature by its number, and a
    // hold naming no feature is any feature's, as the pool itself reads one
    let pooled = read.pool.iter().find(|t| {
        t.tasks.iter().any(|held| held == task)
            && (t.feature.is_empty() || t.feature == *number)
            && !is_own(own, &t.tree)
    });
    if let Some(tree) = pooled {
        return Some(format!("{task} is held by a builder's pool tree ({}, held for {} since {}): its builder may be working it - free the tree first: make builder-tree-release T={task} F={number}", tree.tree.display(), tree.holder(), tree.since));
    }
    if let Err(why) = carried(read, task) {
        return Some(why);
    }
    if reviewed(read, task) {
        return Some(format!("{task}'s plan section carries a review verdict: a reviewed task is no withdrawal but a landing - make land F={number} T={task}"));
    }
    if filled(read, task) {
        return Some(format!("{task}'s plan section has been filled in ({name}/plan.md): it is no withdrawal but a landing - make land F={number} T={task} - or empty the section back to its template first"));
    }
    None
}

// The tasks' text with `task`'s open box ticked and the withdrawal appended to its line.
fn ticked(tasks: &str, task: &str, date: &str, why: &str) -> String {
    let open = task_line(" ", task);
    tasks
        .split_inclusive('\n')
        .map(|l| {
            if open.is_match(l).unwrap_or(false) {
                let text = l.trim_end_matches('\n');
                format!("- [x]{} Withdrawn {date}: {why}\n", &text["- [ ]".len()..])
            } else {
                l.to_owned()
            }
        })
        .collect()
}

// Writes who and why, a line a task, in the feature's event log (the hooks' writer gives each its time and the session's id). It
// gives the words the last line of the output ends with: where they were written, "" where no log could be made, or, where git
// could not name the tree, that nothing was written.
fn record(root: &Path, name: &str, tasks: &[(String, String)], env: Env) -> String {
    let top = match crate::toplevel_or_dot(root) {
        Ok(top) => top,
        Err(e) => return format!("; not recorded in the event log - {e}"),
    };
    let mut log = None;
    for (t, why) in tasks {
        let row = json!({"ev": "TaskWithdrawn", "src": "task-withdraw", "task": t, "why": why, "tree": top.to_string_lossy()});
        let row = row.as_object().cloned().unwrap_or_default();
        log = append_row_with(root, Some(name), row, env).or(log);
    }
    log.map_or_else(String::new, |p| format!("; recorded in {}", p.display()))
}

// Every start mark under `common` but those of trees that no longer exist: such a mark is no start, and the `make -C` a refusal
// names for it could not run.
fn started(common: &Path) -> Vec<Value> {
    let all = marks::all(common);
    all.into_iter()
        .filter(|m| !marks::gone(common, m))
        .collect()
}

// What a withdrawal of `tasks` in feature directory `d` of the repository at `root` reads. `own` is the tree whose own hold and start are
// passed over.
fn read_of(root: &Path, d: &Path, tasks: &[String], own: Option<&Path>) -> Raise<Read> {
    let name = d
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let number = name.split('-').next().unwrap_or_default().to_owned();
    let plan_path = d.join("plan.md");
    let common = PathBuf::from(common_text(root)?);
    // the whole plan, its rolled-over parts too, so that a filled section in a part refuses as one in plan.md does
    let plan = if plan_path.is_file() {
        read_strict(&plan_path)?;
        plan_parts::full(d)
    } else {
        String::new()
    };
    // A withdrawal asks the commits not on `develop` yet (`l7r_os::work_base`). A builder closing its own task asks every one naming
    // it in the history, by each id it has had, since a commit is what the task was built by whether or not `develop` has it already. A
    // map that cannot be read moves nothing, as its every reader takes it.
    let moves = moved::read(root).unwrap_or_default();
    let subjects: Vec<String> = tasks
        .iter()
        .flat_map(|t| ids(&moves, &number, t))
        .flat_map(patterns)
        .collect();
    let unlanded = format!("{}..HEAD", l7r_os::work_base::of(root));
    let mut log = vec!["log", "--format=%x01%H %s", "--name-only"];
    if own.is_some() {
        log.extend(subjects.iter().map(String::as_str));
    } else {
        log.push(&unlanded);
    }
    Ok(Read {
        // the whole open tasks, where such a box is ticked
        tasks: crate::open_tasks::whole(d)?,
        done: archive::done_text(d)?,
        review: l7r_records::features::review_record::value(d).unwrap_or(Value::Null),
        marks: started(&common),
        pool: builder_pool::read(&common),
        root: root.to_path_buf(),
        commits: code_commits(&String::from_utf8_lossy(&git(root, &log).1)),
        moves,
        plan,
        name,
        number,
        own: own.map(Path::to_path_buf),
    })
}

// Withdraws the tasks: what was printed, or the refusal.
fn withdraw(
    cwd: &Path,
    feature: &str,
    tasks: &[String],
    why: &str,
    env: Env,
    own: Option<&Path>,
) -> Raise<Result<String, Reply>> {
    let root = repo_root(cwd);
    let Some(d) =
        spec_dir(&root, feature).filter(|d| l7r_records::features::spec_dir::has_tasks(d))
    else {
        return Ok(Err(reply(
            String::new(),
            format!(
                "task-withdraw: no single feature {feature} with a tasks.md under {}\n",
                root.display()
            ),
            2,
        )));
    };
    let _held = match crate::task_add::lock(&root, &d, env) {
        Ok(held) => held,
        Err(refused) => return Ok(Err(refused)),
    };
    let read = read_of(&root, &d, tasks, own)?;
    let (name, number) = (&read.name, &read.number);
    let mut why_not: Vec<String> = tasks.iter().filter_map(|t| refusal(&read, t)).collect();
    if why_not.is_empty() && !is_home_dir(&d) && open_boxes(&read.tasks).count() <= tasks.len() {
        why_not.push(format!("{} would leave {name} no open box: the feature's last tick runs the closing check, which a withdrawal does not - close it with make tick F={number}", tasks.join(" ")));
    }
    if !why_not.is_empty() {
        return Ok(Err(reply(
            String::new(),
            format!(
                "task-withdraw: refused, nothing written (451 T359):\n  {}\n",
                why_not.join("\n  ")
            ),
            2,
        )));
    }
    // each task with why it is closed, the commits of its code named
    let tasks: Vec<(String, String)> = tasks
        .iter()
        .map(|t| {
            let shas = carried(&read, t).unwrap_or_default();
            (t.clone(), naming(why, &shas))
        })
        .collect();
    let date = &utc_text(now_secs())[..10];
    let mut text = read.tasks.clone();
    // each file a stub may stand in, plan.md and its rolled-over parts, with its text and whether a stub was taken from it
    let mut plans: Vec<(PathBuf, String, bool)> = plan_parts::files(&d)
        .into_iter()
        .filter(|p| p.is_file())
        .map(|p| read_strict(&p).map(|t| (p, t, false)))
        .collect::<Raise<_>>()?;
    let mut out = String::new();
    let rel = |p: &Path| p.strip_prefix(&root).unwrap_or(p).display().to_string();
    let mut holders: Vec<PathBuf> = Vec::new();
    let files = task_view::of_dir(&d);
    for (t, why) in &tasks {
        text = ticked(&text, t, date, why);
        let own = task_view::holding(&files, t).filter(|f| f.open);
        // a task that is a file of its own is closed as a tick closes it
        let held = own.map_or_else(
            || d.join(l7r_records::features::tasks::OPEN),
            |f| root.join(&f.path),
        );
        let mut said = String::new();
        for (path, plan, changed) in &mut plans {
            if let Ok(Some(left)) = without_stub(plan, t) {
                said = format!(", its unfilled plan stub removed from {}", rel(path));
                (*plan, *changed) = (left, true);
                break;
            }
        }
        let _ = writeln!(
            out,
            "task-withdraw: {name} {t} ticked `Withdrawn {date}: {why}` in {}{said}",
            rel(&held)
        );
        if !holders.contains(&held) {
            holders.push(held);
        }
    }
    crate::open_tasks::write(&d, crate::open_tasks::lists(&text))?;
    for (t, why) in &tasks {
        if let Some(file) = task_view::holding(&files, t).filter(|f| f.open) {
            let why = why.split_whitespace().collect::<Vec<_>>().join(" ");
            let said = format!("{date}: {why}");
            task_view::close(&d, file, &[(task_view::WITHDRAWN, &said)])?;
        }
    }
    let mut changed = holders.iter().map(|h| rel(h)).collect::<Vec<_>>().join(" ");
    for (path, plan, _) in plans.iter().filter(|p| p.2) {
        write_file(path, plan.as_bytes())?;
        let _ = write!(changed, " {}", rel(path));
    }
    let _ = plan_parts::tidy(&d);
    let recorded = record(&root, name, &tasks, env);
    let _ = writeln!(
        out,
        "task-withdraw: changed {changed} - nothing staged or committed{recorded}"
    );
    Ok(Ok(out))
}

// The open boxes of a tasks.md's `text` but the GM's review box, which is no task ([`gm_box_open`]).
// PROCESS: GM_REVIEW_AFTER_LANDING.box_follows_rows
fn open_boxes(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .filter(|l| l.starts_with("- [ ] ") && !gm_box_open(l))
}

// WHETHER `tasks` ARE THE LAST OPEN BOXES of `feature`'s tasks.md in `cwd`'s repository. A withdrawal refuses these, since the
// feature's last tick runs the closing check and a withdrawal does not, and `make builder-done ALREADY_BUILT=` ticks them in its
// place. False for the standalone tasks' home, which never
// closes, and where no single spec directory holds a tasks.md: the withdrawal's own refusal says so.
#[must_use]
pub fn last_boxes(cwd: &Path, feature: &str, tasks: &[String]) -> bool {
    spec_dir(&repo_root(cwd), feature)
        .filter(|d| !is_home_dir(d))
        .and_then(|d| crate::open_tasks::whole(&d).ok())
        .is_some_and(|text| every_open_named(&text, tasks))
}

// Whether every open box of `text` but the GM's is one of `tasks`. The ids are compared, not the counts: one of `tasks` may have no box here,
// its box standing only in a lane batch's snapshot, and a count would then pass over a box still open.
fn every_open_named(text: &str, tasks: &[String]) -> bool {
    let named: Vec<String> = tasks.iter().map(|t| archive::id_key(t)).collect();
    open_boxes(text)
        .all(|l| archive::line_id(l).is_some_and(|id| named.contains(&archive::id_key(id))))
}

// `l7r-gate task-withdraw <feature> <task(s)>` from `cwd`, `why` what `TASK_WHY` says.
#[must_use]
pub fn cli(args: &[String], cwd: &Path, why: &str) -> Reply {
    cli_with(args, cwd, why, &|k| std::env::var(k).ok())
}

// [`cli`] with the environment's variables read through `env` (a closure in the tests).
pub(crate) fn cli_with(args: &[String], cwd: &Path, why: &str, env: Env) -> Reply {
    let why = strip(why);
    let tasks = args
        .get(1)
        .map(|t| crate::task_start::members(t))
        .unwrap_or_default();
    if args.len() != 2 || tasks.is_empty() {
        return reply(String::new(), USAGE.to_owned(), 2);
    }
    if !enough(why) {
        return reply(String::new(), format!("task-withdraw: WHY needs a REASON - two words and eight characters: the task it duplicates, or why it is no defect\n{USAGE}"), 2);
    }
    match withdraw(cwd, &args[0], &tasks, why, env, None) {
        Ok(Ok(out)) => reply(out, String::new(), 0),
        Ok(Err(refused)) => refused,
        Err(raise) => raised("task-withdraw", String::new(), "", &raise),
    }
}

// A task its builder closes as already built (`make builder-done ALREADY_BUILT=`), as `staging` holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    pub task: String,
    // The reason given, the commits of its code named after it.
    pub why: String,
    // Its plan section is filled in or reviewed while `staging` holds its code: a decision that landed with its box left open. It is
    // closed by a tick, which keeps the section and asks the plan gate of it, since a withdrawal is of a task that decided nothing.
    pub decided: bool,
}

// How each of `tasks` of `feature` closes from its builder's tree `own` with the reason `why`. A task whose commit refuses its
// closing ([`carried`]) is read as undecided with no commit named, and [`in_own_tree`] says the refusal.
//
// # Errors
// A file that could not be read. No single feature directory is none: the closing's own refusal says so.
pub fn built(own: &Path, feature: &str, tasks: &[String], why: &str) -> Result<Vec<Built>, String> {
    let plain = |t: &String| Built {
        task: t.clone(),
        why: why.to_owned(),
        decided: false,
    };
    let root = repo_root(own);
    let Some(d) =
        spec_dir(&root, feature).filter(|d| l7r_records::features::spec_dir::has_tasks(d))
    else {
        return Ok(tasks.iter().map(plain).collect());
    };
    let raise = |r: String| raised("task-withdraw", String::new(), "", &r).stderr;
    let read = read_of(&root, &d, tasks, Some(own)).map_err(raise)?;
    let one = |t: &String| {
        let shas = carried(&read, t).unwrap_or_default();
        Built {
            task: t.clone(),
            why: naming(why, &shas),
            decided: !shas.is_empty() && (reviewed(&read, t) || filled(&read, t)),
        }
    };
    Ok(tasks.iter().map(one).collect())
}

// THE WITHDRAWAL A BUILDER MAKES OF ITS OWN TASK (`make builder-done ALREADY_BUILT=`): the tasks withdrawn in the tree `own` as
// `make task-withdraw` withdraws them, except that a hold and a start of that same tree refuse nothing, since the hand-in releases
// and ends them after, and that a commit of the task's own that `staging` holds is what it was built by, named in the box
// ([`carried`]). Every other refusal stands. It gives what was printed.
//
// # Errors
// The refusal's text, nothing written, or a step that failed.
pub fn in_own_tree(
    own: &Path,
    feature: &str,
    tasks: &[String],
    why: &str,
) -> Result<String, String> {
    let env = |k: &str| std::env::var(k).ok();
    let raise = |r: String| raised("task-withdraw", String::new(), "", &r).stderr;
    withdraw(own, feature, tasks, strip(why), &env, Some(own))
        .map_err(raise)?
        .map_err(|refused| refused.stderr)
}

#[cfg(test)]
mod tests;
