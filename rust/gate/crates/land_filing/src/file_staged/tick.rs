// The tick filed onto `staging`: `make tick`, which is `l7r-gate land --tick`. Where `hand-in-base` is `staged`, in the coordinator's tree,
// it runs the tick (`l7r_gate_task_tick::tick`), commits what the tick wrote ([`TICKED`] and the archive's writes, [`archive::WRITTEN`]) as
// one commit, and files that commit by ref as `make file-staged COMMITTED=1` does ([`super::filing`]), never pushing main. So a ticked box
// reaches the branch the queue reads without anyone having to remember a second command. `--archive <feature>`, the tick's archive step
// alone, is filed the same way.
//
// In a builder's pool tree it is refused before anything is ticked, naming the hand-in: a builder's tick is its hand-in's.
//
// It is the tick alone, nothing committed or filed, at any other `hand-in-base`; for `--land-check` and `--resolve`, which print JSON and
// write no tracked file; for `--landing`, the form of a tick made by a landing, which is never filed from here; and for a command line too
// short to name a task, which the tick answers with its usage.
//
// A tick that leaves its feature nothing open but tasks that only look something up makes those standalone (`task_add::lookups`), at every
// `hand-in-base`; where the tick is filed, its one commit takes what that move wrote ([`Moving`]).
// PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_reviews::reviews::clone_kept;
use l7r_gate_task_add::task_add::lookups::Letting;
use l7r_gate_task_tick::tick::{self, Env};
use l7r_records::features::archive;
use l7r_text::builder_pool::{self, Base};
use l7r_text::names::QUEUE_FILE;

use lookups::Moving;

use super::{common_dir, git, ground, lines, must, said, Door};

mod lookups;
mod report;

// The tick's forms that are never filed from here: the one for a landing, and two that write no file, its first pass's question and the
// resolve.
const PLAIN: [&str; 3] = ["--landing", "--land-check", "--resolve"];

// The archive step alone (`--archive <feature>`), filed as a tick is.
const ARCHIVE: &str = "--archive";

// The files of a feature directory the tick writes, beside the archive's ([`archive::WRITTEN`]).
const TICKED: [&str; 7] = [
    "tasks.md",
    "tasks",
    "plan.md",
    "plan",
    QUEUE_FILE,
    "report.md",
    "report",
];

// `l7r-gate land --tick <feature> <task> [<note>] [--note-from-env] [--boxes]` from `cwd`, the process's environment read.
#[must_use]
pub fn cli(words: &[String], cwd: &Path) -> Reply {
    let _watch = super::steps::watch();
    tick_with(words, cwd, &|k| std::env::var(k).ok())
}

// [`cli`] with `env` what the environment says.
#[must_use]
pub fn tick_with(words: &[String], cwd: &Path, env: Env) -> Reply {
    match run(words, cwd, env) {
        Ok(reply) => reply,
        Err(why) => said(String::new(), format!("tick: {why}\n"), 1),
    }
}

fn run(words: &[String], cwd: &Path, env: Env) -> Result<Reply, String> {
    if words.iter().any(|w| PLAIN.contains(&w.as_str())) {
        return Ok(tick::cli_with(words, cwd, env));
    }
    let args: Vec<&str> = words
        .iter()
        .map(String::as_str)
        .filter(|w| !w.starts_with("--"))
        .collect();
    let archive = words.first().is_some_and(|w| w == ARCHIVE);
    if args.len() < if archive { 1 } else { 2 } {
        return Ok(tick::cli_with(words, cwd, env));
    }
    let root = tick::repo_root(cwd);
    let common = common_dir(&root)?;
    let (feature, task) = (
        args.first().copied().unwrap_or_default(),
        args.get(1).copied().unwrap_or_default(),
    );
    if let Some(why) = pool_tree(&root, &common, feature, task) {
        return Ok(said(String::new(), format!("{why}\n"), 2));
    }
    let letting = Letting { tree: &root, env };
    if l7r_lane_facts::knobs::hand_in_base(&common) != Ok(Base::Staged) {
        return report::beside(&root, (feature, task), &letting, &|| {
            tick::cli_letting(words, cwd, env, Some(&letting))
        });
    }
    if let Some(why) = ground(&root, Door::Clone)? {
        return Ok(said(
            String::new(),
            format!(
                "tick: refused - nothing ticked, as make file-staged would file nothing: {why}\n"
            ),
            2,
        ));
    }
    // no feature directory: nothing to file, and the tick's own refusal says so
    let Some(dir) = tick::spec_dir(&root, feature) else {
        return Ok(tick::cli_with(words, cwd, env));
    };
    // the box alone: its archive move is the filing's, on the commit `staging` takes
    let at_filing = |k: &str| {
        if k == tick::ARCHIVED_AT_FILING {
            Some("1".to_owned())
        } else {
            env(k)
        }
    };
    let moving = Moving::new(Letting { tree: &root, env });
    let ticked = report::beside(&root, (feature, task), &letting, &|| {
        tick::cli_letting(words, cwd, &at_filing, Some(&moving))
    })?;
    if ticked.code != 0 {
        return Ok(ticked);
    }
    let note = env("TICK_NOTE")
        .filter(|_| words.iter().any(|w| w == "--note-from-env"))
        .or_else(|| args.get(2).map(|n| (*n).to_owned()))
        .unwrap_or_default();
    let msg = if archive {
        format!("{feature} ticked tasks archived (tick --archive)")
    } else {
        subject(feature, task, &note)
    };
    let filed = filed(&root, &dir, &moving.wrote(), &msg)?;
    Ok(said(
        ticked.stdout + &filed.stdout,
        ticked.stderr + &filed.stderr,
        filed.code,
    ))
}

// PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
// The refusal of a tick in a builder's pool tree (none elsewhere): its tick is its hand-in's.
fn pool_tree(root: &Path, common: &Path, feature: &str, task: &str) -> Option<String> {
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    let here = real(root)?;
    builder_pool::read(common)
        .iter()
        .any(|t| real(&t.tree).as_ref() == Some(&here))
        .then(|| format!(
            "tick: refused - nothing ticked: {} is a builder's pool tree, and a builder's tick is its hand-in's (486 T03, plan D2): \
             make builder-done T={task} F={feature} MSG=\"<subject>\" commits the work and its ticked box onto staging together",
            root.display()
        ))
}

// The tick commit's subject: the task and the first line of what was verified, cut at 100 characters.
fn subject(feature: &str, task: &str, note: &str) -> String {
    let first: String = note
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(100)
        .collect();
    format!("{feature} {task} ticked (make tick): {first}")
        .trim_end_matches([' ', ':'])
        .to_owned()
}

// Whether `at` is a file, or a directory holding anything: git takes no path of an empty one, as `tasks/` is once its last lookup went.
fn stands(at: &Path) -> bool {
    at.is_file() || std::fs::read_dir(at).is_ok_and(|mut inside| inside.next().is_some())
}

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time
// What the tick wrote in `dir`, and the paths `moved` a move with it wrote, committed on HEAD as `msg` and that commit filed onto `staging` by ref, under the tree's commit lock;
// a change the commit does not take left as it stands, named.
fn filed(root: &Path, dir: &Path, moved: &[String], msg: &str) -> Result<Reply, String> {
    let _lock = l7r_gate_reviews::reviews::clone_lock::held(
        root,
        "make tick",
        l7r_gate_reviews::reviews::clone_lock::WAIT,
    )?;
    let tracked = git(dir, &["ls-files", "--"])?.1;
    let paths: Vec<&str> = TICKED
        .iter()
        .chain(archive::WRITTEN.iter())
        .copied()
        .filter(|p| {
            stands(&dir.join(p))
                || tracked
                    .lines()
                    .any(|l| l == *p || l.starts_with(&format!("{p}/")))
        })
        .collect();
    let mut add = vec!["add", "-A", "--"];
    add.extend(&paths);
    must(dir, &add)?;
    // a file the move took away is out of the index already
    let stand = moved.iter().filter(|p| root.join(p).exists());
    let mut add = vec!["add", "--"];
    add.extend(stand.map(String::as_str));
    if add.len() > 2 {
        must(root, &add)?;
    }
    let staged = git(root, &["diff", "--cached", "--quiet"])?.0 != 0;
    if staged {
        must(root, &["commit", "-q", "-m", msg])?;
    }
    let kept = staged.then(|| clone_kept::keep(root, "HEAD")).flatten();
    let left = lines(&git(root, &["diff", "HEAD", "--no-renames", "--name-only"])?.1);
    let mut reply = super::super::process_refs::filed(root, || {
        super::kept_commits::filing(root, staged, None)
    })?;
    if !left.is_empty() {
        let _ = writeln!(
            reply.stdout,
            "tick: left uncommitted, not the tick's own: {}",
            left.join("; ")
        );
    }
    if reply.code != 0 && kept.is_some_and(|k| !clone_kept::stands(root, &k)) {
        reply.code = 0;
        reply.stderr.push_str(
            "tick: the stop above is another commit's - the tick itself is filed onto staging\n",
        );
    }
    if reply.code != 0 {
        reply.stderr.push_str("tick: the box is ticked and committed in this tree, not yet on staging - make file-staged COMMITTED=1 files it once the stop above is answered\n");
    }
    Ok(reply)
}
