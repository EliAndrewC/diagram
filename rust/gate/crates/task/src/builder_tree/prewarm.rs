// THE PRE-WARM, STARTED (451 T316; moved out of `builder_tree.rs` at the 1,000-line bar by 468 T240): a handout's, and since 468
// T240 a release's, while the freed tree is idle.
//
// A RELEASE PRE-WARMS THE IDLE TREE (468 T240): a handout's pre-warm ends at its builder's first run of the checks, and on
// 2026-12-05 the last handout pre-warm of each of b1, b2, b4, b5 and b6 built 0 to 1 of the 34 or 35 crates it was asked before a
// run took the build (each tree's `prewarm.log`; 468 T236's record: 12 of 27 fix-ups compiled while their pre-warm still ran). So
// a release starts one too, from the commit the tree's cache was last warm for (`prewarm-built`) at the commit it was parked at,
// its log `prewarm-idle.log` (a handout's `File::create` of `prewarm.log` cannot cut it, 468 T241), its pool-log line
// `prewarm-idle`. It passes what any build passes, and more:
// - NO MEMORY LINE (477 T631): it started only where the memory in use left a compile's room under the handout's line, retired
//   with that line - its compiles, as every build's, are bounded by the slots' fixed -j (477 T628).
// - THE BUILD SLOTS: the pre-warm's own rule (`rustc/prewarm.rs`) - a crate started only while a slot is free and a second spare
//   beside it, never a wait in the slots' queue - so it never makes a builder's compile wait but for the one crate in flight.
// - IT YIELDS TO THE NEXT BUILDER: the handout brings the tree to its start, and a pre-warm whose tree's HEAD moved ends before its
//   next build, the one in flight finished (a build is never cut, 451 T336); at the same commit it goes on building what the
//   builder needs until the builder's first run ends it. The handout's own pre-warm waits its turn on the tree's lock for as long
//   as a pre-warm lasts, then counts from the commit the idle one advanced to, leaving out what it kept warm (468 T237).
//
// A tree left holding work not in the clone's HEAD is not pre-warmed (the build would be of that work), nor one gone from disk.
// `L7R_PREWARM_IDLE=0` (or `L7R_PREWARM=0`) starts none at a release, and neither does the pool's pause (477 T751).

use std::fmt::Write as _;
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

use l7r_shared::builder_queue::repairs;

use super::start::BATCH;
use super::{
    git, note, text, tree_git_dir, Env, Pool, BASE, BUILT, BUILT_FROM, PREWARM_COVER,
    PREWARM_REPAIR,
};

// A handout's pre-warm's log, under the tree's own git directory.
const LOG: &str = "prewarm.log";
// A release's, beside it.
const IDLE_LOG: &str = "prewarm-idle.log";

// Whose pre-warm: a handout's - a fix-up's warming the coverage builds too (468 T229), `fixup` the name its log is kept by
// (468 T255) and the gate's red crates, whose coverage builds it asks first (468 T254) - or a release's.
pub(super) enum By {
    Handout { fixup: Option<Fixup> },
    Release,
}

// A fix-up's pre-warm: the name its log is kept by and the gate's red crates.
pub(super) struct Fixup {
    id: String,
    red: Vec<String>,
    // Whether an open entry names it: the pre-warm reads that entry again for the reds its gate finds later (468 T276).
    entry: bool,
}

// A fix-up's pre-warm, from the open repair entry of the lane handed out at the batch's ref `at`: its log kept by that entry's id
// (468 T255), `r267` - else the batch's own id, where no open entry names it - and its red units' crates (`Repair::crates`), whose
// coverage builds it asks first (468 T254) - none where no entry names it.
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

// Whether the pre-warm's `git diff` says nothing a build reads moved: a diff that did not start says nothing of the kind (462 T647:
// it read as an empty answer, and the tree's cache was written down as warm for a head it never built).
pub(super) fn moved_none(diff: &std::io::Result<std::process::Output>) -> bool {
    diff.as_ref().is_ok_and(|o| text(&o.stdout).is_empty())
}

// A PRE-WARM'S LOG, NEW (468 T241): the last run's log is set aside as `<log>.1` before a new one is made - never cut. A
// `File::create` truncated it while an earlier pre-warm of the tree still held it open and wrote at its old offset, so the log lost
// that run's lines and gained a hole (b3, 2026-12-05 18:37); a rename leaves the earlier run writing whole to the file set aside.
fn fresh(log: &Path) -> std::io::Result<std::fs::File> {
    let mut aside = log.as_os_str().to_owned();
    aside.push(".1");
    match std::fs::rename(log, aside) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    std::fs::File::create(log)
}

// THE PRE-WARM AT A RELEASE (468 T240, the module's note): the freed `tree`, at the commit its release parked it at, pre-warmed from
// the commit its cache was last warm for, under the memory line; what was said, empty where it is off or nothing is known to count
// from.
pub(super) fn idle(p: &Pool, tree: &Path, env: &Env) -> String {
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
    // 477 T751: NONE UNDER THE POOL'S PAUSE - the GM's run is stopped (a wind-down for a filesystem cutover, 2026-12-17: b3's
    // release after 477 T735 started one at 17:1xZ, killed by hand), and an idle tree's build is no builder's need
    if let Some(z) = on
        .then(|| l7r_shared::pool_hold::paused(&p.common))
        .flatten()
    {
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

// THE PRE-WARM, STARTED (451 T316): where the commits `base..head` moved a file a crate's build reads, the tree's own gate starts
// `rust prewarm --since <base>` in a process group of its own, its output to the tree's log for `by`, and is not waited for - the
// handout or release returns at once. The line said of it; nothing here fails either. A fix-up's (`cover`) starts whatever moved
// since `base`: its coverage builds count from their own base (468 T239).
pub(super) fn start(
    p: &Pool,
    tree: &Path,
    (base, head): (&str, &str),
    by: &By,
    env: &Env,
) -> String {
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
    // a fix-up's coverage builds count from their own base (468 T239), which no builder's pre-warm moves on: the pre-warm decides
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
    // a fix-up's log kept by its repair id (468 T255): `prewarm.log` is set aside at the next handout and cut at the one after, so
    // r267's (b1, 2026-12-06T01:46Z) was gone by 02:27Z and 468 T235 could not read whether its coverage builds were asked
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
            // its repair entry, read again as it goes: the gate's later reds asked next (468 T276)
            .args(
                fixup
                    .iter()
                    .filter(|f| f.entry)
                    .flat_map(|f| [PREWARM_REPAIR, f.id.as_str()]),
            )
            // the gate's red crates, their coverage builds asked first (468 T254)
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
            // the pool log's line says whether `--cover` was asked, and a fix-up's log by name (468 T255)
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
