// PROCESS: `LANE_HOLD_RELEASED`
//
// `clone-sync-hooks` (features 129, 168, 204, 212, 385; ported from `scripts/hooks/clone-sync-hooks.sh`, feature 449 T013): EVERY
// SESSION WORKS IN ITS OWN CLONE, ON A CURRENT BASE. On a prompt the session's clone is synced with main (or, mid-task, only the
// mirror refreshed); an edit into a clone is refused where the clone is not this session's, is forbidden by name, is another live
// session's, or is behind main and could not be fast-forwarded - and a clean clone behind main is fast-forwarded first. A dirty
// clone's make run is told it is behind main. The refusals' words are the shell's; the reasons stand in its comments, kept in git
// history.
//
// Plan T013's decisions: (a) git and the tools it asks stay theirs, asked by path; (b) the session's facts are read in-process;
// (c) `resolve` stays in the shell script, needing no binary; (d) the prompt's lines are plain stdout, as the shell printed them.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use serde_json::Value;

use crate::protocol::{Answer, Event, Guard};
use l7r_base::layout::{Layout, Shape};
use l7r_base::log;
use l7r_base::make::targets;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_base::tool::{ask, ask_gate_built, ask_started, within, Said};

#[cfg(test)]
use claims::GITS;
use claims::{forbidden, live_claim, misrouted, text};

// The guard.
// The tools it takes: an edit, for the routing and the stale base, and a Bash call, for the behind-main notice. The shell was wired
// for the edits alone (`.claude/settings.json` since 2026-08-25), so the notice the GM asked for on 2026-09-05 - and its suite
// tests - never reached a session; the Bash call is added here as the defect's fix (constitution XIV, T013).
pub const GUARD: Guard = Guard {
    name: "clone-sync-hooks",
    // SessionStart: a compaction forgets the mid-task notice said in one line (451 T170, `once::forget`)
    events: &["PreToolUse", "UserPromptSubmit", "SessionStart"],
    matcher: "Edit|Write|NotebookEdit|Bash",
    decide,
};

// The name a merge's run is recorded under in the `usage_log` (`scripts/tool-registry.json`).
const USAGE_LOG_TOOL: &str = "clone-sync-merge";

// The make targets that run tests, whose clone a behind-main notice is for. Each is a target of the Makefile (a test holds it): pytest's
// (`test`, `test-file`, `test-full`, `durations`, `soak`) left with it, and the names no target bore any more with them (feature 449 T213).
const BEHIND_TEST_TARGETS: [&str; 9] = [
    "quick",
    "done",
    "verify",
    "hooks-test",
    "idle-tests",
    "cohort",
    "parts-sweep",
    "page-check",
    "rust-test",
];

static ENGINE_PATH: LazyLock<Regex> = LazyLock::new(|| {
    // a pool map's spec (`.spec.json`, `.compound.json`) or its hand-drawn sheet (`.svg`): its `.gen.py` left with feature 449 T221
    l7r_base::regex::build(r"^(l7r/.*\.py|pool/.*\.(json|svg))$")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// What one decision reads: the event, the session, the mirror, the tree's tools and the interpreter they run under.
pub(crate) struct Ctx<'a> {
    pub event: &'a Event,
    pub session: &'a Session,
    pub main: PathBuf,
    pub tree: PathBuf,
    // `L7R_SOLO`: the hook's own test suite's answer, or the GM's override.
    pub solo_forced: Option<String>,
}

impl Ctx<'_> {
    fn input(&self, k: &str) -> &str {
        field(&self.event.input, k)
    }

    fn tool_input(&self, k: &str) -> &str {
        self.event
            .input
            .get("tool_input")
            .map_or("", |t| field(t, k))
    }

    fn mapdir(&self) -> PathBuf {
        self.main.join(".clones/.session-clones")
    }

    fn block(&self, rule: &str, detail: &Path) {
        log::fire(
            "clone-sync",
            "blocked",
            &detail.to_string_lossy(),
            rule,
            &self.event.input,
            self.session,
        );
    }

    fn permit(&self, rule: &str, detail: &Path) {
        log::fire(
            "clone-sync",
            "permitted",
            &detail.to_string_lossy(),
            rule,
            &self.event.input,
            self.session,
        );
    }

    // A make run, or a running gate's lock, in `clone` (`l7r-gate own-make` and `lock held`).
    fn running(&self, clone: &Path) -> bool {
        self.making(clone) || locked(clone)
    }

    // A make run in `clone` (`l7r-gate own-make`), asked of this tree's launcher through the shared gate asker (451 T500), by the
    // binary there is and never a build (477 T180, `ask_gate_built`: a stale gate rebuilt here ran the prompt past its 60 s timeout).
    // GUARD_EDIT_OK: 477 T180 - fixing a guard: its own-make and lock-held queries build no gate inside the hook, nothing loosened
    fn making(&self, clone: &Path) -> bool {
        let gate = self.tree.join("scripts/gates/l7r-gate.sh");
        ask_gate_built(clone, &gate, &["own-make", ""]).ok()
    }
}

// A running gate's lock in `clone` (`l7r-gate lock held`), asked of the clone's own launcher by the binary there is (477 T180).
fn locked(clone: &Path) -> bool {
    let lock = clone.join("scripts/gates/l7r-gate.sh");
    lock.is_file() && {
        let gitdir = git(clone, &["rev-parse", "--absolute-git-dir"]).out;
        ask_gate_built(Path::new("/"), &lock, &["lock", "held", &gitdir]).ok()
    }
}

// `git -C dir args`.
fn git(dir: &Path, args: &[&str]) -> Said {
    #[cfg(test)]
    GITS.with(|g| {
        g.borrow_mut()
            .push(args.first().copied().unwrap_or_default().to_owned());
    });
    let d = dir.to_string_lossy();
    let all: Vec<&str> = ["-C", d.as_ref()]
        .into_iter()
        .chain(args.iter().copied())
        .collect();
    ask(Path::new("/"), "git", &all, "")
}

// The clone has uncommitted work.
fn dirty(clone: &Path) -> bool {
    let s = git(clone, &["status", "--porcelain"]);
    s.ok() && !s.out.is_empty()
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let tree = std::env::var("L7R_GUARD_TREE").map_or_else(
        |_| std::env::current_dir().unwrap_or_default(),
        PathBuf::from,
    );
    judge(&Ctx {
        event,
        session,
        main: session.main().to_path_buf(),
        tree,
        solo_forced: std::env::var("L7R_SOLO").ok(),
    })
}

pub(crate) fn judge(cx: &Ctx) -> Vec<Answer> {
    if cx.event.name == "SessionStart" {
        if let Some(clone) = claimed(cx) {
            l7r_base::once::forget(said(cx, &clone).as_deref(), cx.input("source"));
        }
        return Vec::new();
    }
    // GUARD_EDIT_OK: feature 468 T78 - a session the lane's runner started (its environment marker) is no session of the clone:
    // its prompt takes none of the lane's lines, the coordinator's, and syncs nothing (`l7r_lane::lane_wake::agent`)
    if cx.event.name == "UserPromptSubmit" && l7r_lane::lane_wake::agent::started() {
        return Vec::new();
    }
    if cx.event.name == "UserPromptSubmit" {
        let lines = prompt(cx);
        return if lines.is_empty() {
            Vec::new()
        } else {
            vec![Answer::Print(lines.join("\n"))]
        };
    }
    pretool(cx)
}

// One line of context for a dirty clone's test run behind main, or None (`behind_main_notice`).
fn behind_main(cx: &Ctx, clone: &Path) -> Option<String> {
    let cmd = cx.tool_input("command");
    // GUARD_EDIT_OK: 477 T452 - fixing a guard: the staged coordinator's tree, whose sync takes no main, is told nothing of main
    if cx.event.tool() != "Bash"
        || staged(cx)
        || cmd.is_empty()
        || !targets(cmd)
            .iter()
            .any(|t| BEHIND_TEST_TARGETS.contains(&t.as_str()))
    {
        return None;
    }
    let refd = git(&cx.main, &["rev-parse", "--verify", "-q", "origin/main"]);
    if !refd.ok()
        || refd.out.is_empty()
        || git(clone, &["merge-base", "--is-ancestor", &refd.out, "HEAD"]).ok()
    {
        return None;
    }
    let range = format!("HEAD..{}", refd.out);
    let n = Some(git(clone, &["rev-list", "--count", &range]).out)
        .filter(|n| !n.is_empty() && n != "0")
        .unwrap_or_else(|| "new".to_owned());
    let eng = git(clone, &["diff", "--name-only", &range])
        .out
        .lines()
        .filter(|l| ENGINE_PATH.is_match(l).unwrap_or(false))
        .count();
    let why = if eng > 0 {
        format!("{eng} changed file(s) are ENGINE paths, so the gate result you are building toward will be re-keyed and `make done` will have to run again anyway")
    } else {
        "no changed file is an engine path, so your gate result still stands - this is a cheap merge whenever you want it".to_owned()
    };
    Some(format!(
        "BEHIND MAIN (notice, not a block): main has {n} commit(s) this clone does not have, and {why}. Your tree is dirty, so nothing was \
merged - mid-task work is sacred and a merge mid-diagnosis would change the code under test underneath you. PULL IT IN AS SOON AS IT IS \
APPROPRIATE: when you are not reproducing or bisecting something, run `cd {} && scripts/sync-with-main.sh sync-in`, resolve any \
conflicts, and carry on. Not urgent, not ignorable.",
        clone.display()
    ))
}

fn pretool(cx: &Ctx) -> Vec<Answer> {
    let sid = cx.input("session_id");
    if cx.event.input.to_string().contains("make") && cx.event.tool() == "Bash" {
        // `home`, never `.git` as a directory alone (451 T441, 463 T012): a pool tree is no session's, the coordinator's tree is
        if let Some(clone) = claimed(cx).filter(|c| home(c) && dirty(c)) {
            return behind_main(cx, &clone)
                .map(|n| vec![Answer::Notice(n)])
                .unwrap_or_default();
        }
        return Vec::new();
    }
    let Some((clone, registry)) = routed(cx, cx.tool_input("file_path")) else {
        return Vec::new(); // not a clone file - this hook has no opinion
    };
    if let Some(refused) = (!registry).then(|| parked(cx, &clone)).flatten() {
        return vec![refused];
    }
    let claim = || {
        if !sid.is_empty() {
            let _ = std::fs::create_dir_all(cx.mapdir());
            let _ = std::fs::write(cx.mapdir().join(sid), clone.to_string_lossy().as_bytes());
        }
    };
    // the sessions directory listed at most once a decision, and only when asked (451 T386: `Sessions`' WHY)
    let sessions = std::cell::OnceCell::new();
    // GUARD_EDIT_OK: 477 T324 - fixing a slow guard: the coordinator's tree, current and claimed by no other live session, passes
    // as it passed before, its `git status` unasked
    // WHY (477 T324): where the tree holds its bases and no other live session claims it, a dirty tree and a clean one get the same
    // answer - claimed, let through - so `git status` (0.04-0.38 s on the coordinator's 24,906 files, 477 T300's probe, load 30-50)
    // is asked only where its answer counts. The registry's tree alone: a clone's misrouting reads the session's name, read only
    // for a clean clone (451 T384).
    let base = registry.then(|| stale(cx, &clone, true));
    if matches!(base, Some(None)) && live_claim(cx, &clone, sid, &sessions).is_none() {
        claim();
        return Vec::new();
    }
    if dirty(&clone) {
        claim();
        return Vec::new();
    }
    // the session's name only here, where `misrouted` judges by it (451 T384): a dirty clone's edit, let through above, read the
    // whole transcript for it where no `/rename` stood (643 ms a call on 294 MB, measured 2026-11-27)
    // the registry's coordinator tree is no name's (463 T78, D3): `Session::canonical` answers `.clones/<name>`, so it is not read there
    let canon = if registry {
        None
    } else {
        cx.session.canonical()
    };
    if let Some(refused) = misrouted(cx, &clone, canon.as_deref(), sid, &sessions) {
        return vec![refused];
    }
    claim();
    let base = base.unwrap_or_else(|| stale(cx, &clone, registry));
    behind(cx, &clone, base)
}

// The tree an edit of `fp` lands in where this guard judges it, and whether the layout's registry named it: the registry's
// coordinator tree in the develop branch layout (463 T78, D3), else today's `<main>/.clones/<name>` - None for an edit in neither,
// or of a tree's root itself.
//
// WHY (463 T78): the routing matched `<main>/.clones/<name>/` alone, so an edit in the new layout's coordinator tree
// (`<main>/.worktrees/coordinator`, its `.git` a file) was passed with no opinion - no claim, and no stale-base fast-forward.
fn routed(cx: &Ctx, fp: &str) -> Option<(PathBuf, bool)> {
    let coordinator = Layout::of(&cx.main)
        .filter(|l| l.shape() == Shape::Layout)
        .map(|l| l.coordinator());
    if let Some(c) = coordinator.filter(|c| {
        Path::new(fp)
            .strip_prefix(c)
            .is_ok_and(|r| !r.as_os_str().is_empty())
    }) {
        return Some((c, true));
    }
    let prefix = format!("{}/.clones/", cx.main.display());
    let rest = fp.strip_prefix(&prefix).filter(|r| {
        r.split_once('/')
            .is_some_and(|(_, after)| !after.is_empty())
    })?;
    let clone = cx
        .main
        .join(".clones")
        .join(rest.split('/').next().unwrap_or(""));
    // `.is_dir()` on purpose (451 T441): an edit in a pool tree, a linked worktree whose `.git` is a file, must not claim that tree
    // as the session's clone
    clone.join(".git").is_dir().then_some((clone, false))
}

// The edit refused where the cutover marked its clone parked-pending (463 T121, the plan's unit M3b): the marker
// [`l7r_base::layout::PARKED_PENDING`] in the clone's `.git` (463 T118), its JSON naming the coordinator's tree and the time.
// Before the dirty test and every other: a parked clone's work, dirty or clean and whoever's, belongs in the coordinator's tree now,
// and the restore (`make layout-restore STEP=cutover`, 463 T119) removes the marker. A marker that does not parse still refuses,
// naming the tree by the registry's entry.
// GUARD_EDIT_OK: feature 463 T121 - adding an operation: an edit in a clone the cutover marked parked-pending is refused
fn parked(cx: &Ctx, clone: &Path) -> Option<Answer> {
    let marker = clone.join(".git").join(l7r_base::layout::PARKED_PENDING);
    let mark: Value =
        serde_json::from_str(&std::fs::read_to_string(marker).ok()?).unwrap_or_default();
    let (coord, since) = (text(&mark, "coordinator"), text(&mark, "since"));
    cx.block("parked-clone", clone);
    let at = Some(since)
        .filter(|s| !s.is_empty())
        .map(|s| format!(" at {s}"))
        .unwrap_or_default();
    // a marker naming no tree points at the registry the coordinator's tree is read from (463 T129: message-check's FIDELITY)
    let work = if coord.is_empty() {
        let registry = cx.main.join(".git").join(l7r_base::builder_pool::FILE);
        format!(
            "the coordinator's tree, the `coordinator` entry of {}",
            registry.display()
        )
    } else {
        format!("{coord}, not here")
    };
    Some(Answer::Refuse(format!(
        "BLOCKED: {} is PARKED - parked by `make layout-move STEP=cutover`{at}. \
Work in {work}. `make layout-restore STEP=cutover` unparks it.",
        clone.display()
    )))
}

// A clean clone behind its base: refused where the mirror carries a stray commit, told where a make runs, fast-forwarded where it
// can be. The base is main's HEAD, and for the registry's coordinator tree (`registry`) `develop`'s tip as well, once it holds main -
// under the staged tiers `develop`'s tip alone (477 T452, [`staged`]).
//
// WHY `develop` there (463 T100): in the develop branch layout the coordinator's tree tracks `develop` - the tools build from it,
// its builders start there (464 T62) and its filings go onto `staging`, which `develop` is promoted from - so a tree holding main
// but not `develop`'s tip edits a stale `tasks.md`, and main alone is almost never ahead of it (measured 2026-12-02: the clone at
// `staging`'s tip, `develop` and `origin/main` both its ancestors). Its sync-in takes `develop` there, so the rule refuses only
// what the sync could not mend. Today's clone keeps main alone: its sync-in takes main, never `develop`.
fn behind(cx: &Ctx, clone: &Path, base: Option<(&'static str, String)>) -> Vec<Answer> {
    let Some((b, tip)) = base else {
        return Vec::new();
    };
    let holds = |tip: &str| git(clone, &["merge-base", "--is-ancestor", tip, "HEAD"]).ok();
    let m = cx.main.display();
    if b == "main"
        && git(&cx.main, &["rev-parse", "--verify", "-q", "origin/main"]).ok()
        && !git(
            &cx.main,
            &["merge-base", "--is-ancestor", &tip, "origin/main"],
        )
        .ok()
    {
        cx.block("stray-mirror-commit", &cx.main);
        let last = git(&cx.main, &["log", "-1", "--format=%h %s"]).out;
        return vec![Answer::Refuse(format!(
            "BLOCKED: the mirror {m} is carrying a commit GitHub main does not have ({last}), so this clone cannot be judged against it - and \
`sync-in` will NOT fix it: it reports success.\n\
That is a STRAY COMMIT in main's tree, almost always a bare `cd /diagram` that leaked into the next command (docs/process/worktrees.md, \
'Name the tree in the command').\n\
It belongs to whoever made it. Do NOT reset it unless it is yours. Find that session \
(ListAgents / SendMessage); the recovery that loses nothing is: format-patch or copy the content into THAT session's clone and commit it \
there, check `git -C {m} status --porcelain` for untracked files a reset would destroy, then `git -C {m} reset --hard origin/main`."
        ))];
    }
    let c = clone.display();
    if cx.running(clone) {
        cx.permit("behind-under-a-make", clone);
        return vec![Answer::Notice(format!(
            "clone-sync: {c} is behind {b}, but a make runs in it - nothing is merged under a running gate or roll (feature 385 T30); the merge \
waits until it ends. Write nothing to the tree meanwhile."
        ))];
    }
    let sync = clone.join("scripts/sync-with-main.sh");
    // GUARD_EDIT_OK: feature 468 T245 - adding an operation: a merge the fast-forward's sync-in left unfinished is aborted
    let merging = mid_merge(clone);
    // GUARD_EDIT_OK: 477 T189 - a hook's run is marked as one (`--hook`: logged `hook`, its gate queries build nothing), nothing
    // refused is loosened
    if sync.is_file()
        && within(
            clone,
            "scripts/sync-with-main.sh",
            &["sync-in", "--hook"],
            Duration::from_secs(25),
        )
        && holds(&tip)
    {
        cx.permit("synced-in", clone);
        let _ = ask(
            Path::new("/"),
            &cx.tree
                .join("scripts/reviews/layout_carry.sh")
                .to_string_lossy(),
            &[&clone.to_string_lossy()],
            "",
        );
        return vec![Answer::Notice(format!(
            "clone-sync: {c} was a clean clone BEHIND {b}, so {b} was merged in (a fast-forward) before this edit. If the edit fails as \
stale, re-read the file and retry."
        ))];
    }
    cx.block("stale-head", clone);
    // GUARD_EDIT_OK: feature 468 T245 - the refusal unchanged; where its sync-in stopped mid-merge it names the aborted merge instead
    let next = unwind(cx, clone, merging)
        .unwrap_or_else(|| format!("Run: cd {c} && scripts/sync-with-main.sh sync-in"));
    vec![Answer::Refuse(format!(
        "BLOCKED: {c} is clean (a new work unit) but behind {b}, a stale base, and the automatic sync-in could not fast-forward it. {next}"
    ))]
}

// The base `clone` is behind and its tip ([`behind`]'s), or None where it holds them all or main has no HEAD.
//
// WHY ONE WALK FIRST (477 T324): the tips were asked one by one - main's HEAD, its ancestry, `develop`'s tip, its ancestry, four
// git calls (0.04-0.29 s a coordinator's Edit at load 30-50, 477 T300's probe) - where a tree almost always holds both. One
// `rev-list` of the tips not in HEAD answers that case; only a tree missing one asks which. `--ignore-missing` for the registry's
// tree alone, which shares main's objects, so a `develop` not made yet is passed over as before; a clone's own store missing main's
// commit must still read as behind.
// GUARD_EDIT_OK: 477 T324 - fixing a slow guard: the stale-base check asks one walk where the tree holds its bases, the same verdicts
fn stale(cx: &Ctx, clone: &Path, registry: bool) -> Option<(&'static str, String)> {
    // `--verify -q`: on a branch with no commit a bare `rev-parse HEAD` prints `HEAD` itself, so the check below never fired
    let develop = "refs/heads/develop";
    // GUARD_EDIT_OK: 477 T452 - fixing a guard: under the staged tiers the coordinator's tree is judged against develop alone, as
    // its sync-in takes develop alone - a stale base made of main's own commits was refused, and the sync could not mend it
    if registry && staged(cx) {
        let tip = git(&cx.main, &["rev-parse", "--verify", "-q", develop]).out;
        let holds = git(clone, &["merge-base", "--is-ancestor", &tip, "HEAD"]).ok();
        return (!tip.is_empty() && !holds).then_some(("develop", tip));
    }
    let head = git(&cx.main, &["rev-parse", "--verify", "-q", "HEAD"]).out;
    if head.is_empty() {
        return None;
    }
    let mut walk = vec!["rev-list", "-n1"];
    if registry {
        walk.extend(["--ignore-missing", develop]);
    }
    walk.extend([head.as_str(), "--not", "HEAD"]);
    let missing = git(clone, &walk);
    if missing.ok() && missing.out.is_empty() {
        return None;
    }
    let holds = |tip: &str| git(clone, &["merge-base", "--is-ancestor", tip, "HEAD"]).ok();
    if !holds(&head) {
        return Some(("main", head));
    }
    registry
        .then(|| git(&cx.main, &["rev-parse", "--verify", "-q", develop]).out)
        .filter(|d| !d.is_empty() && !holds(d))
        .map(|d| ("develop", d))
}

// Whether the session's tree is the develop branch layout's coordinator tree at the staged tiers (`hand-in-base` `staged`), whose
// sync-in takes `develop` and never GitHub main (`scripts/sync-with-main.sh`, `staged_coordinator`).
//
// WHY (477 T452): on 2026-12-13 the prompt's sync-in merged GitHub main into the coordinator's tree (7e997e81f6), giving it an
// archive `staging` did not hold: every later `make file-staged` stopped on 477's archive and the runner's handouts were refused for
// the tree's unfiled commits, until the session moved the tree back onto `staging`'s tip by hand. Under the tiers the tree files onto
// `staging` and takes `develop`; promotion's integrate brings main. A tree judged stale against main would be refused at every edit
// once its sync stopped taking main, so the guard and the sync answer the same question.
// GUARD_EDIT_OK: 477 T452 - fixing a guard: the staged tiers read for the coordinator's tree, so it is judged as its sync-in moves it
fn staged(cx: &Ctx) -> bool {
    Layout::of(&cx.main).is_some_and(|l| {
        l.shape() == Shape::Layout
            && l7r_lane::tiers::hand_in_base(l.common()) == Ok(l7r_base::builder_pool::Base::Staged)
    })
}

// A tool's output with the lines `sync-with-main.sh` marks as worth reading kept.
fn notes(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            l.starts_with("sync-with-main: NOTE") || l.starts_with("sync-with-main: WARNING")
        })
        .map(str::to_owned)
        .collect()
}

// The last `n` lines of `out`, as `tail -n` gives them.
fn tail(out: &str, n: usize) -> String {
    let lines: Vec<&str> = out.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

// The session's tree: the registry's coordinator tree where the main checkout's registry names one (the develop branch layout,
// 463 D3), else the clone this session's claim names, or None for a session with neither.
fn claimed(cx: &Ctx) -> Option<PathBuf> {
    let sid = cx.input("session_id");
    if sid.is_empty() {
        return None;
    }
    if let Some(l) = Layout::of(&cx.main).filter(|l| l.shape() == Shape::Layout) {
        return Some(l.coordinator());
    }
    std::fs::read_to_string(cx.mapdir().join(sid))
        .ok()
        .map(PathBuf::from)
}

// Whether `tree` is a session's own tree: the coordinator's tree of its layout (463 T012, D2) - today's clone, the common
// directory's parent, or the registry's coordinator entry - and never a linked pool tree. WHY (451 T441): a pool tree's `.git` is a
// file, and it must not be claimed as the session's clone; the test was `.git` as a directory, which the new layout's coordinator
// tree, its `.git` a file too, fails. Do not test `.git` as a directory for a session's tree again.
fn home(tree: &Path) -> bool {
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    Layout::of(tree).is_some_and(|l| real(&l.coordinator()) == real(tree))
}

// The git common directory of `tree` (the resolver's, never `<tree>/.git`, a file in a worktree); `<tree>/.git` where none resolves.
fn common(tree: &Path) -> PathBuf {
    Layout::of(tree).map_or_else(|| tree.join(".git"), |l| l.common().to_path_buf())
}

// The session's record of what was said once (`l7r_base::once`), in the tree's git common directory beside set-down's.
fn said(cx: &Ctx, clone: &Path) -> Option<PathBuf> {
    l7r_base::once::file(&common(clone), &cx.event.input)
}

// The lines the prompt mode says: the unnamed-session notice, the tracked-pointer notice, and the sync's outcome.
fn prompt(cx: &Ctx) -> Vec<String> {
    let sid = cx.input("session_id");
    if sid.is_empty() {
        return Vec::new();
    }
    let Some(clone) = claimed(cx) else {
        return unnamed(cx, sid);
    };
    // `home`, never `.git` as a directory alone (451 T441, 463 T012): a claim naming a pool tree is no session clone to sync
    if !home(&clone) {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let _ = settings::ensure(&clone);
    let notice = cx.mapdir().join(format!("{sid}.feature-json-notice"));
    // GUARD_EDIT_OK: feature 496 T18 - adding an operation: the pointer's new path asked for beside its old one, now a link to it
    let tracked = [".tooling/feature.json", ".specify/feature.json"]
        .into_iter()
        .find(|p| git(&clone, &["ls-files", "--error-unmatch", p]).ok());
    if let Some(pointer) = tracked.filter(|_| !notice.exists()) {
        // GUARD_EDIT_OK: feature 476 T12 - fixing a guard: the once-marker's directory made, as `unnamed` makes it: no claim makes
        // it in the develop branch layout, so the write failed and the notice was said at every prompt (found by its new-shape test)
        let _ = std::fs::create_dir_all(cx.mapdir());
        let _ = std::fs::write(&notice, "");
        lines.push(format!(
            "clone-sync: {pointer} is TRACKED again in {c} - it must stay gitignored. It OUTRANKS SPECIFY_FEATURE when spec-kit \
resolves FEATURE_DIR, so a peer session's copy silently redirects your spec-kit writes into THEIR specs/NNN-*/. Fix: cd {c} && git rm \
--cached {pointer} && git commit -m 'chore: untrack spec-kit active-feature pointer'   (docs/process/worktrees.md 'Concurrent \
sessions')",
            c = clone.display()
        ));
    }
    // GUARD_EDIT_OK: feature 461 T20 - adding an operation: the lane's unread owed lines (plan D9), taken once and the read mark
    // moved (`l7r_lane::lane_wake`, which `make lane-wait` reads too), before the only-session return: a coordinator whose builders
    // are subagents is the only session
    let git_dir = common(&clone);
    lines.extend(l7r_lane::lane_wake::take_unread(&git_dir));
    // GUARD_EDIT_OK: feature 461 T152 - adding an operation: a standing hold on the lane (`make lane-hold`) named in one line at
    // EVERY prompt of the coordinator until `make lane-release`, beside the lane's own lines and by their mechanism - at the prompt
    // because a Stop hook's plain output is not read by the model (461 T143's finding); a subagent's prompt is not the session's
    // GUARD_EDIT_OK: feature 468 T107 - the hold named once until another stands or it is released (was at every prompt; the GM
    // 2026-12-03: "make each say a thing once until it changes"): 33 hold lines, 13,663 bytes, 2026-12-02 12:35Z to 12-03 05:20Z
    if cx.input("agent_id").is_empty() {
        let standing = l7r_lane::lane_hold::standing(&git_dir, l7r_base::iso::now());
        let record = said(cx, &clone);
        let new = |s: &l7r_lane::lane_hold::Standing| {
            let h = &s.hold;
            let key = format!("{}\n{}\n{}", h.utc, h.who, h.reason);
            l7r_base::once::repeat(record.as_deref(), "lane-hold", &key, 0).is_none()
        };
        if standing.is_none() {
            l7r_base::once::clear(record.as_deref(), "lane-hold");
        }
        lines.extend(
            standing
                .filter(new)
                .map(|s| format!("lane: {}", s.line(&clone))),
        );
    }
    if solo::alone(
        cx.solo_forced.as_deref(),
        Path::new("/proc"),
        &PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".cache/l7r"),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64()),
        std::process::id(),
    ) && !mirror_behind(&cx.main, &clone)
    {
        return lines;
    }
    lines.extend(sync(cx, &clone));
    lines
}

// Whether the clone knows of a main the mirror does not stand at - its `origin/main`, which a push from it moves, other than the
// mirror's HEAD. WHY (464 T106): the only session synced nothing at its prompt, on the premise that main moves only when it lands
// through `sync-with-main.sh done` (which refreshes the mirror); a push that ran no `mirror_refresh` (a `MAIN_PUSH_OK` hand push)
// left the mirror at 3488704400 for about 8 hours on 2026-11-29 while main moved three times. Two `rev-parse`s, no fetch.
// GUARD_EDIT_OK: feature 464 T106 - adding an operation: the only session's prompt refreshes a mirror behind its clone's origin/main
fn mirror_behind(main: &Path, clone: &Path) -> bool {
    let (m, o) = (
        git(main, &["rev-parse", "-q", "--verify", "HEAD"]),
        git(
            clone,
            &["rev-parse", "-q", "--verify", "refs/remotes/origin/main"],
        ),
    );
    m.ok() && o.ok() && m.out.trim() != o.out.trim()
}

// The notice for a session whose name gives no clone, said once a session.
fn unnamed(cx: &Ctx, sid: &str) -> Vec<String> {
    let notice = cx.mapdir().join(format!("{sid}.name-notice"));
    if notice.exists() {
        return Vec::new();
    }
    let _ = std::fs::create_dir_all(cx.mapdir());
    let _ = std::fs::write(&notice, "");
    match cx.session.canonical() {
        None => vec![format!(
            "clone-sync: this session's name does not resolve (no /rename record in its transcript and no entry for it under {}), so it has NO \
valid clone name. Read-only work is fine. If you are going to modify this repo, ask the GM to /rename the session NOW - before the recon, \
not after it.",
            cx.session.sessions_dir.display()
        )],
        Some(c) if forbidden(&c, &cx.main) => vec![format!(
            "clone-sync: this session resolves to the FORBIDDEN '.clones/{}' (unnamed, auto-derived, or named after a repository). Read-only \
work is fine. If you are going to modify this repo, ask the GM to /rename the session NOW - before the recon, not after it.",
            c.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
        )],
        Some(_) => Vec::new(),
    }
}

// The mid-task state of a clone with uncommitted work, whose notices end with the step that finishes it.
const UNCOMMITTED: &str = "has uncommitted work (mid-task)";

// A merge in progress in `tree` (its `MERGE_HEAD`).
fn mid_merge(tree: &Path) -> bool {
    git(tree, &["rev-parse", "-q", "--verify", "MERGE_HEAD"]).ok()
}

// The merge an automatic sync-in began in `tree` and did not finish, aborted, and the one line that says so - the files that stopped
// it and who resolves them, opening `Its merge`; None where the sync-in left no merge of its own (`before`: one stood before it ran).
//
// WHY (468 T245): twice on 2026-12-05 the prompt's sync-in merged main into the coordinator's tree, stopped on the main-vs-develop
// conflict promotion's integrate repair was already resolving, and left `MERGE_HEAD` and conflicted files for the coordinator to abort
// by hand (`git merge --abort` under `CARRY_HERE_OK`). An automatic step never leaves a half merge: the tree goes back as it was.
// GUARD_EDIT_OK: feature 468 T245 - adding an operation: the hook aborts the merge its own sync-in left unfinished, nothing loosened
fn unwind(cx: &Ctx, tree: &Path, before: bool) -> Option<String> {
    if before || !mid_merge(tree) {
        return None;
    }
    let files = git(tree, &["diff", "--name-only", "--diff-filter=U"]).out;
    let files = files.lines().collect::<Vec<_>>().join(", ");
    // an abort that fails is said, never hidden: one array read, so both words stand on lines the run reaches
    let how = [
        "could NOT be aborted - run git merge --abort there",
        "was aborted",
    ][usize::from(git(tree, &["merge", "--abort"]).ok())];
    let t = tree.display();
    let owner = if Layout::of(&cx.main).is_some_and(|l| l.shape() == Shape::Layout) {
        "Promotion's integrate repair owns that conflict: resolve nothing here.".to_owned()
    } else {
        format!("Resolve it by hand: cd {t} && scripts/sync-with-main.sh sync-in")
    };
    Some(format!(
        "Its merge stopped on a conflict in {files} and {how}. {owner}"
    ))
}

// The prompt's sync: mid-task only the mirror is refreshed; else the clone is synced with main.
fn sync(cx: &Ctx, clone: &Path) -> Vec<String> {
    let c = clone.display();
    let midtask = if dirty(clone) {
        UNCOMMITTED
    } else if cx.making(clone) {
        "has a make run going (a gate or a roll)"
    } else if locked(clone) {
        "holds a running gate's lock"
    } else {
        ""
    };
    if !midtask.is_empty() {
        return refresh_mirror(cx, clone, midtask);
    }
    // a sync: the mid-task notice, when it comes back, is said in full
    l7r_base::once::clear(said(cx, clone).as_deref(), GUARD.name);
    // GUARD_EDIT_OK: feature 468 T245 - adding an operation: a merge the sync-in left unfinished is aborted (`unwind`)
    let merging = mid_merge(clone);
    let ran = sync_script(clone, &["sync-in", "--background-render"], 2);
    if let Some(why) = unwind(cx, clone, merging) {
        return vec![format!(
            "clone-sync: the auto sync-in could not finish in {c}. {why}"
        )];
    }
    let text = match ran {
        Ok(text) => text,
        Err(why) => {
            return vec![format!(
                "clone-sync: auto sync-in FAILED in {c} - resolve before modifying the repo: {why}"
            )]
        }
    };
    // GUARD_EDIT_OK: 494 T45 - the notice names what the tree took: the staged coordinator's takes develop, never main (477 T452)
    let took = ["main", "develop"][usize::from(staged(cx))];
    let mut lines = vec![format!("clone-sync: auto-synced {c} with {took} (git)")];
    let root = clone.to_string_lossy();
    // the merge recorded as an automatic step, in process by the one writer, where `usage_log.py` was run by path (feature 449 T129)
    l7r_base::usage::record(clone, USAGE_LOG_TOOL, "step", "changed");
    let carried = ask(
        Path::new("/"),
        &cx.tree
            .join("scripts/reviews/layout_carry.sh")
            .to_string_lossy(),
        &[&root],
        "",
    );
    lines.extend(
        [carried.out, carried.err]
            .into_iter()
            .filter(|s| !s.is_empty()),
    );
    lines.extend(notes(&text));
    lines
}

// A tool's stdout and stderr together, as `2>&1` caught them.
fn both(out: &Said) -> String {
    [out.out.as_str(), out.err.as_str()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("\n")
}

// The clone's sync script run with `args`: what it said, or for a failure what the notice says after its colon - its last `keep`
// lines, or that it could not be STARTED and why.
//
// WHY (451 T268): a script the kernel refuses to run (missing, not executable, "Text file busy" - T263's forced red) said nothing, so
// the notice ended `FAILED: ` with no reason, the same words as a script that ran and failed silently. The two are different faults
// with different fixes (the file, against what the script does), so the notice names which, with the system's own reason.
fn sync_script(clone: &Path, args: &[&str], keep: usize) -> Result<String, String> {
    let script = "scripts/sync-with-main.sh";
    let out = ask_started(clone, script, args, "")
        .map_err(|why| format!("{script} could not be started ({why})"))?;
    let text = both(&out);
    if out.ok() {
        return Ok(text);
    }
    // a script that ran, failed and said nothing leaves the same empty tail: its exit is the one reason there is (-1: it gave no
    // exit code, as a script a signal ended does); a silent exit names its next step, the run by hand that shows its output (467 T51)
    Err(match (tail(&text, keep), out.code) {
        (said, _) if !said.is_empty() => said,
        (_, -1) => format!("{script} said nothing and gave no exit code (a signal ended it?) - run {script} by hand to see why"),
        (_, code) => format!("{script} exited {code} and said nothing - run {script} by hand to see why"),
    })
}

// Mid-task: the clone is left alone and only the mirror refreshed.
fn refresh_mirror(cx: &Ctx, clone: &Path, midtask: &str) -> Vec<String> {
    let c = clone.display();
    let ran = sync_script(
        clone,
        &["sync-in", "--mirror-only", "--background-render"],
        1,
    );
    let record = said(cx, clone);
    let text = match ran {
        Ok(text) => text,
        Err(why) => {
            l7r_base::once::clear(record.as_deref(), GUARD.name);
            // uncommitted work keeps the full notice's next step (467 T51)
            let finish = if midtask == UNCOMMITTED {
                ". Finish, then run scripts/sync-with-main.sh done"
            } else {
                ""
            };
            return vec![format!(
                "clone-sync: {c} {midtask} - clone merge skipped; mirror refresh FAILED: {why}{finish}"
            )];
        }
    };
    // AN UNCHANGED MID-TASK NOTICE IS SAID ONCE (451 T170): in full, then in one line until it changes, a sync or a failed refresh
    // comes between, or a compaction forgets it; the coordinator's 1,870 prompts each carried its 172 characters, measured
    // 2026-11-23 over its transcript (`/tmp/t170/rank.py`)
    let full = format!("clone-sync: {c} {midtask} - clone merge skipped; mirror refreshed. Finish, then run scripts/sync-with-main.sh done");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    // GUARD_EDIT_OK: feature 468 T107 - the unchanged notice's repeat says nothing (was one line on every prompt and task
    // notification; the GM 2026-12-03: "make each say a thing once until it changes")
    let repeat = l7r_base::once::repeat(record.as_deref(), GUARD.name, &full, now);
    let mut lines: Vec<String> = repeat.is_none().then_some(full).into_iter().collect();
    if git(
        clone,
        &[
            "ls-files",
            "--error-unmatch",
            ".claude/skills/diagram/Makefile",
        ],
    )
    .ok()
        && cx.tree.join("scripts/l7r/diagram/__init__.py").is_file()
    {
        lines.push("clone-sync: main moved the project to the repository root (feature 329) - this clone is still on the old layout. Commit, then sync in: the merge carries your edits to the new paths.".to_owned());
    }
    lines.extend(notes(&text));
    lines
}

mod claims;
mod settings;
pub(crate) mod solo;

#[cfg(test)]
mod tests;
