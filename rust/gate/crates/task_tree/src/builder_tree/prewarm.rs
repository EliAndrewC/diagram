// The pre-warm, started: the crates that moved since a tree's build cache was last warm are built in the background, at a handout
// while the builder reads and at a release while the freed tree is idle.
//
// A handout's pre-warm ends at its builder's first run of the checks, often before it has built much. So a release starts one
// too, counting from the commit the tree's cache was last warm for (`prewarm-built`) to the commit the tree was parked at. Its
// log is `prewarm-idle.log`, apart from a handout's, and its line on the pool's log is `prewarm-idle`. It keeps out of the
// builders' way:
//
// - It has no memory check of its own: its compiles, as every build's, are bounded by the build slots' fixed `-j`.
// - By the pre-warm's own rule (`rustc/prewarm.rs`) it starts a crate only while a build slot is free and a second is spare
//   beside it, and never waits in the slots' queue. So a builder's compile waits at most for the one crate in flight.
// - It yields to the next builder. The handout brings the tree to its start, and a pre-warm whose tree's HEAD moved ends before
//   its next build, the one in flight finished, since a build cut short can leave the crate unable to link. At the same commit it
//   goes on building what the builder needs, until the builder's first run ends it. The handout's own pre-warm waits its turn on
//   the tree's lock for as long as a pre-warm lasts, then counts from the commit the idle one advanced to, leaving out what that
//   one kept warm.
//
// A tree left holding work not in the clone's HEAD is not pre-warmed, since the build would be of that work; nor is one gone from
// disk. `L7R_PREWARM_IDLE=0` (or `L7R_PREWARM=0`) starts none at a release, and neither does the pool's pause.

use std::fmt::Write as _;
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

use l7r_queue::builder_queue::repairs;

use super::start::BATCH;
use super::{
    git, note, text, tree_git_dir, Env, Pool, BASE, BUILT, BUILT_FROM, PREWARM_COVER,
    PREWARM_REPAIR,
};

// A handout's pre-warm's log, under the tree's own git directory.
const LOG: &str = "prewarm.log";
// A release's, beside it.
const IDLE_LOG: &str = "prewarm-idle.log";

// Whose pre-warm: a handout's, where a fix-up's warms the coverage builds too, or a release's.
pub enum By {
    Handout { fixup: Option<Fixup> },
    Release,
}

// A fix-up's pre-warm: the name its log is kept by, and the gate's red crates, whose coverage builds it asks first.
pub(super) struct Fixup {
    id: String,
    red: Vec<String>,
    // Whether an open entry names it: the pre-warm reads that entry again for the reds its gate finds later.
    entry: bool,
}

// A fix-up's pre-warm, from the open repair entry of the lane handed out at the batch's ref `at`: the entry's id names its log,
// and the crates of its red units (`Repair::crates`) are asked first. Where no open entry names the batch, the batch's own id
// names the log and there are no red crates.
pub(super) fn kept_by(p: &Pool, at: &str) -> Fixup {
    repairs::open(&p.common)
        .into_iter()
        .find(|r| r.at == at)
        .map_or_else(
            || Fixup {
                id: at.trim_start_matches(BATCH).replace('/', "-"),
                red: Vec::new(),
                entry: false,
            },
            |r| Fixup {
                red: r.crates(),
                id: r.id,
                entry: true,
            },
        )
}

// Whether the pre-warm's `git diff` says that nothing a build reads moved. A diff that did not start says nothing of the kind:
// read as an empty answer, it would have the tree's cache written down as warm for a head it never built.
pub(super) fn moved_none(diff: &std::io::Result<std::process::Output>) -> bool {
    diff.as_ref().is_ok_and(|o| text(&o.stdout).is_empty())
}

// A pre-warm's log, new: the last run's log is renamed `<log>.1` before a new one is made, never cut. An earlier pre-warm of the
// tree may still hold it open. If the file were truncated, it would lose that run's lines and gain a hole, since the run writes
// on at its old offset; a renamed file is still written whole.
fn fresh(log: &Path) -> std::io::Result<std::fs::File> {
    let mut aside = log.as_os_str().to_owned();
    aside.push(".1");
    match std::fs::rename(log, aside) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    std::fs::File::create(log)
}

// The pre-warm at a release (the module's doc): the freed `tree`, at the commit its release parked it at, pre-warmed from the
// commit its cache was last warm for. What was said, empty where the pre-warm is off or nothing is known to count from.
pub fn idle(p: &Pool, tree: &Path, env: &Env) -> String {
    let read = |dir: &Path, name: &str| {
        Some(
            std::fs::read_to_string(dir.join(name))
                .unwrap_or_default()
                .trim()
                .to_owned(),
        )
        .filter(|k| !k.is_empty())
    };
    // the commit its cache was last warm for, else its last handout's; none kept, or no HEAD git can name, is nothing to count from
    let warm = tree_git_dir(tree)
        .ok()
        .and_then(|dir| read(&dir, BUILT).or_else(|| read(&dir, BASE)));
    let on = env.prewarm && env.prewarm_idle;
    // none under the pool's pause: the run is stopped, perhaps for work on the machine itself, and an idle tree's build is no
    // builder's need
    if let Some(z) = on.then(|| l7r_lane::pool_hold::paused(&p.common)).flatten() {
        return format!(
            "builder-tree: not pre-warmed while it is idle - the pool is paused ({}); make pool-resume, and the next handout warms it\n",
            z.reason
        );
    }
    let (true, Some(base), (Some(0), head)) = (on, warm, git(tree, &["rev-parse", "HEAD"])) else {
        return String::new();
    };
    start(p, tree, (&base, &text(&head)), &By::Release, env)
}

// Starts the pre-warm: where the commits `base..head` moved a file that a crate's build reads, the tree's own gate runs `rust
// prewarm --since <base>` in a process group of its own, its output to the tree's log for `by`. It is not waited for, so the
// handout or release returns at once. The line said of it is returned; nothing here fails either of them. A fix-up's (`cover`)
// starts whatever moved since `base`.
pub fn start(p: &Pool, tree: &Path, (base, head): (&str, &str), by: &By, env: &Env) -> String {
    if !env.prewarm {
        return "builder-tree: no pre-warm (L7R_PREWARM=0)\n".to_owned();
    }
    let fixup = match by {
        By::Handout { fixup } => fixup.as_ref(),
        By::Release => None,
    };
    let cover = fixup.is_some();
    let mut diff = vec!["diff", "--name-only", base, head, "--"];
    diff.extend(BUILT_FROM);
    // a fix-up's coverage builds count from a base of their own, which no builder's pre-warm moves on, so the pre-warm decides
    // what they need
    if !cover && moved_none(&crate::git_out(tree, &diff)) {
        // nothing a build reads moved between them: the cache warm for `base` is warm for `head`
        if let Ok(dir) = tree_git_dir(tree) {
            let _ = std::fs::write(dir.join(BUILT), format!("{head}\n"));
        }
        return format!(
            "builder-tree: nothing to pre-warm - no crate's build moved since the tree's cache was last warm ({})\n",
            base.get(..10).unwrap_or(base)
        );
    }
    // a fix-up's log is kept under its repair's id: `prewarm.log` is set aside at the tree's next handout and lost at the one
    // after, often before anyone reads whether the coverage builds were asked
    let kept = fixup.map(|f| format!("prewarm-{}.log", f.id));
    let (name, event) = match by {
        By::Handout { .. } => (kept.as_deref().unwrap_or(LOG), "prewarm"),
        By::Release => (IDLE_LOG, "prewarm-idle"),
    };
    // a git directory git cannot name is said as the start's own error, the same words (git named it for the diff above, so this is
    // the one failure no test can make)
    let log = tree_git_dir(tree).map(|dir| dir.join(name));
    let started = log.clone().map_err(std::io::Error::other).and_then(|log| {
        let out = fresh(&log)?;
        Command::new(tree.join("scripts/gates/l7r-gate.sh"))
            .args(["rust", "prewarm", "--since", base])
            .args(cover.then_some(PREWARM_COVER))
            // its repair entry, read again as it goes, so that the gate's later reds are asked next
            .args(
                fixup
                    .iter()
                    .filter(|f| f.entry)
                    .flat_map(|f| [PREWARM_REPAIR, f.id.as_str()]),
            )
            // the gate's red crates, their coverage builds asked first
            .args(fixup.iter().flat_map(|f| &f.red))
            .current_dir(tree)
            // the handout's own tree, target directory and make are not the pre-warm's: it builds in the tree it warms, as that
            // tree's checks will, and outlives the make that started it
            .env_remove("L7R_GATE_TREE")
            .env_remove("CARGO_TARGET_DIR")
            .env_remove("MAKEFLAGS")
            .env_remove("MFLAGS")
            .env_remove("MAKELEVEL")
            .stdin(Stdio::null())
            .stdout(out.try_clone()?)
            .stderr(out)
            .process_group(0)
            .spawn()
    });
    match started {
        Ok(child) => {
            // the pool log's line says whether `--cover` was asked, and names a fix-up's log
            let asked = kept.map_or_else(|| "no --cover".to_owned(), |k| format!("--cover, log {k}"));
            note(p, env, event, tree, &format!("since {base}, {asked}, pid {}", child.id()));
            let mut said = String::new();
            let short = base.get(..10).unwrap_or(base);
            let log = log.unwrap_or_default();
            let _ = match by {
                By::Handout { .. } => writeln!(
                    said,
                    "builder-tree: pre-warming it in the background - {} of the crates moved since its cache was last warm ({short}); log {} (L7R_PREWARM=0 for none)",
                    if cover { "the test and coverage builds" } else { "the test builds" },
                    log.display()
                ),
                By::Release => writeln!(
                    said,
                    "builder-tree: pre-warming it while it is idle - the test builds of the crates moved since its cache was last warm ({short}); log {}; the next builder's handout or run ends it once its build in flight is done (L7R_PREWARM_IDLE=0 for none)",
                    log.display()
                ),
            };
            said
        }
        Err(e) => format!("builder-tree: its pre-warm did not start ({e}) - the handout stands, and the builder's first run compiles what moved\n"),
    }
}
