// THE RESEARCH THAT COULD RUN AND DOES NOT. The research sessions' places are the setting `research-trees`, counted beside the builders'.
// Research was once started by hand alone, so a place stood empty until the GM saw it (2026-12-24). [`look`] is the one reading of what
// a free place would take: the start the runner asks for ([`start`]) and the watchdog's alarm ([`crate::idle`]) read it.
//
// What a place takes, in this order:
//
// - a pages tree with nobody in it that holds work `staging` lacks, commits or changed files (`l7r_gate_pages::trees::filed`): the
//   work is nearly done, and nothing else would finish it;
// - an open research task: the names of `make prioritize`, then each reply on an issue, then the rest in the policy's order
//   (`policy::rank`). It is one whose line on `staging`, or the line that its own file stands for ([`tasks`]), carries `[kind: docs/map]`, that no hold names, whose waits are met ([`waits`],
//   and the queue's own `readings::waits_on`), and that nobody has taken ([`taken`]). Work on the drawings or the engine carries another
//   kind, so it is never offered here.
//
// Under designated work (`make designate`) only its tasks, and the trees that hold them, are taken.
//
// While the research switch reads `deferred`, a task that searches the internet for new sources is passed over as any held one is
// (`pool_hold::category`); work on the record goes on. Nothing is looked for under a pause of the pool or with every place filled.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use karo_lane::pool_hold;
use karo_maps_shared::page_queue::occupied;
use karo_queue::builder_queue::{light::RESEARCH, policy, readings};
use karo_records::features::lookup::{features, task_file, At, Which};
use karo_records::features::task_view;
use karo_text::layout::Layout;
use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;
use l7r_gate_pages::trees;

// The brief of a research session, from the coordinator's tree's top.
pub const BRIEF: &str = "docs/instructions/research-any.md";
// Where the open tasks are read: a filing lands there first.
const STAGING: &str = "refs/heads/staging";

// What a free research place would take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Work {
    // The pages tree of unfiled work.
    Unfiled(PathBuf),
    // The open task, `507 T09`.
    Task(String),
}

// The places and what waits for them, best first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    pub live: usize,
    pub count: usize,
    pub work: Vec<Work>,
    // The open task that waits on the first of them.
    pub waiter: Option<String>,
}

// What the free places of the clone of `common` would take now, by the processes under `proc` (`/proc`); none where no place is free, no
// work waits, or the pool is paused.
#[must_use]
pub fn look(common: &Path, proc: &Path) -> Option<Look> {
    if pool_hold::paused(common).is_some() {
        return None;
    }
    let count = karo_lane::tiers::research_trees(common);
    let made = trees::made(&Layout::from_common(common));
    let (busy, idle): (Vec<PathBuf>, Vec<PathBuf>) =
        made.into_iter().partition(|t| occupied(t, proc));
    if busy.len() >= count {
        return None;
    }
    let mut unfiled: Vec<PathBuf> = idle.into_iter().filter(|t| !trees::filed(t)).collect();
    let at_work: Vec<String> = busy.iter().chain(&unfiled).map(|t| name(t)).collect();
    let live = busy.len();
    let mut tasks = open(common, &taken(common, &at_work));
    // under designated work a place takes its tasks alone, and the trees whose task is one; a tree whose task cannot be told is left
    if let Some(set) = policy::designated::standing(&karo_gate_lane_base::git::pool_tree(common)) {
        tasks.retain(|t| set.passed(std::slice::from_ref(t)).is_none());
        let claims = karo_lane::tasks_taken::read(common, trees::TAKEN);
        let claims: Vec<_> = claims
            .lines()
            .filter_map(karo_lane::tasks_taken::claimed)
            .collect();
        unfiled.retain(|tree| {
            let of = |(task, at): &(String, &str)| {
                let last = set.passed(std::slice::from_ref(task)) == Some(policy::designated::LAST);
                *at == name(tree) && set.inside.contains(task) && !last
            };
            claims.iter().any(of)
        });
    }
    let work: Vec<Work> = unfiled
        .into_iter()
        .map(Work::Unfiled)
        .chain(tasks.into_iter().map(Work::Task))
        .collect();
    let waiter = waited(common, work.first()?);
    Some(Look {
        live,
        count,
        work,
        waiter,
    })
}

// The last part of a tree's path.
#[must_use]
pub fn name(tree: &Path) -> String {
    let name = tree.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

// The tasks taken by the record (`karo_lane::tasks_taken`) whose tree is one of `at_work`: a session stands there, or its work is not on `staging`
// yet. One taken in a tree since emptied and filed is free again where its box is still open. One session may take several, so every line
// of a tree stands until the tree is given further work.
fn taken(common: &Path, at_work: &[String]) -> BTreeSet<String> {
    karo_lane::tasks_taken::read(common, trees::TAKEN)
        .lines()
        .filter_map(karo_lane::tasks_taken::claimed)
        .filter(|(_, tree)| at_work.iter().any(|t| t == tree))
        .map(|(task, _)| task)
        .collect()
}

// Each feature's open boxes in its lists on `staging`, its parts' in their files' order, by the name of its directory.
fn boxes(clone: &Path) -> BTreeMap<String, String> {
    let args = ["grep", "-E", r"^- \[ \] ", STAGING, "--"];
    let files = [
        "specs/open/features/*/tasks.md",
        "specs/open/features/*/tasks/*.md",
    ];
    let lines =
        karo_gate_lane_base::git::git(clone, &[&args[..], &files].concat()).unwrap_or_default();
    let mut features: BTreeMap<String, String> = BTreeMap::new();
    for l in lines.lines() {
        let at = l
            .split_once("specs/open/features/")
            .and_then(|(_, at)| at.split_once('/'));
        if let Some((dir, (_, line))) = at.and_then(|(d, rest)| Some((d, rest.split_once(':')?))) {
            let text = features.entry(dir.to_owned()).or_default();
            text.push_str(line);
            text.push('\n');
        }
    }
    features
}

// The folder of the standalone tasks, which no listing of the features holds.
const HOME: &str = "standalone-tasks";

// [`boxes`] with the open tasks that have a file of their own, each as the line it stands for: the features' and the standalone ones, the
// way the builders' ranking reads them (`task_view`).
fn tasks(clone: &Path) -> BTreeMap<String, String> {
    let mut all = boxes(clone);
    let open = features(At::Rev(clone, STAGING), Which::Open).unwrap_or_default();
    let mut names: Vec<&str> = open.iter().map(|f| f.name.as_str()).collect();
    names.push(HOME);
    let files = task_view::of_names(clone, STAGING, &names);
    for (name, own) in names.into_iter().zip(files) {
        let lines = task_view::lines(&own, true);
        all.entry(name.to_owned()).or_default().push_str(&lines);
    }
    all
}

// The open task that waits on `task` (`507 T02`), as a brief's `Blocks:` line names it: the first task file on `staging` whose `waits-on:`
// field has it, else the first open box of its own feature whose words wait on it. None where nobody waits.
#[must_use]
pub fn waiter(common: &Path, task: &str) -> Option<String> {
    let clone = karo_gate_lane_base::git::pool_tree(common);
    let (key, id) = task.split_once(' ')?;
    let word = if key == STANDALONE {
        id.to_owned()
    } else {
        format!("F{key}.{id}")
    };
    let field = format!(r"^waits-on:(.*[ ,])?{}([ ,]|$)", word.replace('.', r"\."));
    let args = ["grep", "-lE", &field, STAGING, "--", "specs/open"];
    let files = karo_gate_lane_base::git::git(&clone, &args).unwrap_or_default();
    let named = files.lines().find_map(|l| {
        let file = l.rsplit('/').next()?.strip_suffix(".md")?;
        task_file(file)
            .map(|(feature, id)| format!("{feature} {id}"))
            .or_else(|| is_standalone(file).then(|| format!("{STANDALONE} {file}")))
    });
    named.or_else(|| {
        let of_key = |(dir, _): &(String, String)| karo_text::names::key_of(dir) == key;
        let (dir, text) = boxes(&clone).into_iter().find(of_key)?;
        let all = readings::open_boxes(&text);
        // its own box alone, so that a wait on another task is not read as one on it
        let own: Vec<_> = all.iter().filter(|(o, _)| o == id).cloned().collect();
        let mut lands = readings::Lands::new();
        let mut on = |(o, title): &(String, String)| {
            let reading = readings::waits_on(&clone, &dir, &own, (o, title), &mut lands);
            let said = reading.ok().flatten().unwrap_or_default();
            waits((o, title), &own) || said.split(", ").any(|w| w == id)
        };
        let (first, _) = all.iter().find(|b| b.0 != id && on(b))?;
        Some(format!("{key} {first}"))
    })
}

// The open task that waits on `work`: on its task, or on one of those claimed for the tree that holds it unfiled.
#[must_use]
pub fn waited(common: &Path, work: &Work) -> Option<String> {
    match work {
        Work::Task(t) => waiter(common, t),
        Work::Unfiled(tree) => karo_lane::tasks_taken::read(common, trees::TAKEN)
            .lines()
            .filter_map(karo_lane::tasks_taken::claimed)
            .filter(|(_, at)| *at == name(tree))
            .find_map(|(task, _)| waiter(common, &task)),
    }
}

// The open research tasks that can start and are not `taken`, by name, in the policy's order.
fn open(common: &Path, taken: &BTreeSet<String>) -> Vec<String> {
    let clone = karo_gate_lane_base::git::pool_tree(common);
    let holds = pool_hold::read(common);
    let labels = policy::labels_of(&clone).0;
    let mut lands = readings::Lands::new();
    let mut work = Vec::new();
    let mut replies = BTreeSet::new();
    for (dir, text) in tasks(&clone) {
        let dir = dir.as_str();
        let boxes = readings::open_boxes(&text);
        let spec = karo_records::features::spec_dir::dir(&clone, dir);
        let closed = karo_records::features::closed_by_status(&spec).unwrap_or(false);
        if closed || readings::holds::held(&clone, dir).is_some() {
            continue;
        }
        let key = karo_text::names::key_of(dir);
        for (k, (id, title)) in boxes.iter().enumerate() {
            let name = format!("{key} {id}");
            if !research(title)
                || taken.contains(&name)
                || pool_hold::holding(&holds, &name).is_some()
                || waits((id, title), &boxes)
                || !matches!(
                    readings::waits_on(&clone, dir, &boxes, (id, title), &mut lands),
                    Ok(None)
                )
            {
                continue;
            }
            if reply(title) {
                replies.insert(name);
            }
            work.push(policy::Work {
                key: key.clone(),
                tasks: vec![id.clone()],
                source: policy::Source::Unlisted(k),
                command: String::new(),
                perf: false,
                bugfix: policy::bugfix(title),
                blocking: policy::ranks_blocking(title),
                detection: policy::detection(title),
                labels: labels.carried(title),
                next: None, // `policy::rank` says it, by the labels' weights
                measurement: policy::measurement(title),
                benefit: None,
                worth: policy::run::worth_of(&clone, &key, id, title, false),
            });
        }
    }
    let mut ranked = policy::rank(&policy::read(&clone).policy, work, &[], "");
    let first = pool_hold::run::standing_priority(common);
    policy::run::prioritized(&mut ranked, &first);
    // a stable sort, so the priority's names stay ahead of the replies
    ranked.sort_by_key(|r| {
        let name = r.work.name();
        !(first.contains(&name) || replies.contains(&name))
    });
    ranked.into_iter().map(|r| r.work.name()).collect()
}

// Whether a task's `title` says it is research: its kind tag ([`RESEARCH`]).
fn research(title: &str) -> bool {
    matches!(karo_os::change_kind::of(title), Some(Ok(t)) if t.written() == RESEARCH)
}

// Whether a task's `title` is the reply on a GitHub issue, in the words every research feature's line has for it.
fn reply(title: &str) -> bool {
    title.contains("The reply on diagram#")
}

// The words of `text`, each run of letters and digits.
fn words(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect()
}

// The queue a task's `title` runs, `queue B` followed by `:` or `,`; none for a line that only speaks of one.
fn queue(title: &str) -> Option<&str> {
    title.split("queue ").skip(1).find_map(|rest| {
        let name = rest.split([':', ',']).next()?;
        (name.len() == 1 && rest.len() > 1).then_some(name)
    })
}

// Whether the task `id`, its line `title`, waits on an open one of `boxes`, by the words research lines are written in, which the queue's
// reading does not take: in a clause that opens `after` or `once`, up to its end (`:`, `;`, `.` or a bracket), each task named (`after T03
// and T06`), each queue (`after queues A and B land`), and every queue where they are counted (`once all three queues have landed`). A
// task or a queue of another feature is no box of this one's.
fn waits((id, title): (&str, &str), boxes: &[(String, String)]) -> bool {
    // the queue a line runs is said ahead of its own waits
    let of_queue = |q: Option<&str>| {
        boxes
            .iter()
            .any(|(o, t)| o != id && queue(t).is_some_and(|x| q.is_none_or(|q| q == x)))
    };
    let open = |t: &str| t != id && boxes.iter().any(|(o, _)| o == t);
    let foreign = |w: &str| w.len() == 3 && w.bytes().all(|b| b.is_ascii_digit());
    ["after ", "once ", "Once "].iter().any(|opens| {
        title.split(opens).skip(1).any(|rest| {
            let clause = rest.split([':', ';', '.', '(']).next().unwrap_or(rest);
            let w = words(clause);
            let task = |i: usize| open(w[i]) && !(i > 0 && foreign(w[i - 1]));
            if (0..w.len()).any(task) {
                return true;
            }
            let Some(at) = w.iter().position(|x| x.starts_with("queue")) else {
                return false;
            };
            if w[..at].iter().any(|x| foreign(x)) {
                return false;
            }
            let named: Vec<&str> = w[at + 1..]
                .iter()
                .copied()
                .take_while(|x| x.len() == 1 || *x == "and")
                .filter(|x| x.len() == 1)
                .collect();
            if named.is_empty() {
                return w[at] == "queues" && of_queue(None);
            }
            named.iter().any(|q| of_queue(Some(q)))
        })
    })
}

pub mod start;

#[cfg(test)]
pub(crate) mod tests;
