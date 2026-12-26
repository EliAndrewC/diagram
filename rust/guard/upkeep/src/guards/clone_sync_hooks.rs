// PROCESS: `LANE_HOLD_RELEASED.named_at_prompt`
//
// `clone-sync-hooks`: every session works in its own tree, on a current base. An edit into a session's clean tree is refused where the
// tree is not this session's, is forbidden by name, is another live session's, or is behind its base and could not be
// fast-forwarded; a clean tree behind its base is fast-forwarded first. A tree with uncommitted work is mid-task: its edits pass, and
// a test run there is told where it is behind main. An edit in a parked clone is refused whatever its state. A prompt syncs nothing: it
// says the lane's lines and names a tracked active-feature pointer.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use fancy_regex::Regex;
use serde_json::Value;

use l7r_base::make::targets;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_os::tool::{ask, ask_gate_built, within, Said};
use l7r_text::layout::{Layout, Shape};
use l7r_text::session_claims;

#[cfg(test)]
use claims::GITS;
use claims::{forbidden, live_claim, misrouted, text};

// The guard.
// The tools it takes: an edit, for the routing and the stale base, and a Bash call, for the behind-main notice.
pub const GUARD: Guard = Guard {
    name: "clone-sync-hooks",
    // SessionStart: the tree's settings file is kept, and a compaction forgets what was said once (`once::forget`)
    events: &["PreToolUse", "UserPromptSubmit", "SessionStart"],
    matcher: "Edit|Write|NotebookEdit|Bash",
    decide,
};

// The make targets that run tests, whose clone a behind-main notice is for. Each must be a target of the Makefile (a test holds it).
const BEHIND_TEST_TARGETS: &[&str] = &[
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
    // a pool map's spec (`.spec.json`, `.compound.json`) or its hand-drawn sheet (`.svg`), and no frozen map
    l7r_text::regex::build(r"^(map-data/.*\.py|pool/(?!legacy/).*\.(json|svg))$")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// What one decision reads: the event, the session, the main checkout, and the tree whose launcher it asks.
pub(crate) struct Ctx<'a> {
    pub event: &'a Event,
    pub session: &'a Session,
    pub main: PathBuf,
    pub tree: PathBuf,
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

    // where a claim is written; one is read through `session_claims::file`, which finds a claim made before the map moved
    fn mapdir(&self) -> PathBuf {
        session_claims::dir(&self.main)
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

    // A make run in `clone` (`l7r-gate own-make`), asked through this tree's launcher by the binary there is and never a build:
    // rebuilding a stale gate here would run the hook past its timeout.
    // PROCESS: SYNC_IN_LOCK_BOUNDED.hook_builds_no_gate
    fn making(&self, clone: &Path) -> bool {
        let gate = self.tree.join("scripts/gates/l7r-gate.sh");
        ask_gate_built(clone, &gate, &["own-make", ""]).ok()
    }
}

// A running gate's lock in `clone` (`l7r-gate lock held`), asked of the clone's own launcher, by the binary there is as above.
fn locked(clone: &Path) -> bool {
    let lock = clone.join("scripts/gates/l7r-gate.sh");
    lock.is_file() && {
        let gitdir = git(clone, &["rev-parse", "--absolute-git-dir"]).out;
        ask_gate_built(Path::new("/"), &lock, &["lock", "held", &gitdir]).ok()
    }
}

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

// Whether the clone has uncommitted work, an untracked file included.
fn dirty(clone: &Path) -> bool {
    let s = git(clone, &["status", "--porcelain"]);
    s.ok() && !s.out.is_empty()
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let tree = std::env::var("L7R_GUARD_TREE").map_or_else(
        |_| std::env::current_dir().unwrap_or_default(),
        l7r_base::kept_tree::files,
    );
    judge(&Ctx {
        event,
        session,
        main: session.main().to_path_buf(),
        tree,
    })
}

pub(crate) fn judge(cx: &Ctx) -> Vec<Answer> {
    if cx.event.name == "SessionStart" {
        if let Some(clone) = claimed(cx) {
            // here and not at a prompt: the exclusion takes effect at a session's start alone
            if home(&clone) {
                let _ = settings::ensure(&clone);
            }
            l7r_base::once::forget(said(cx, &clone).as_deref(), cx.input("source"));
        }
        return Vec::new();
    }
    // a session that the lane's runner or another session started is not the coordinator's: its prompt must take none of the lane's
    // lines, which the coordinator is to read (`l7r_lane::lane_wake::agent`)
    if cx.event.name == "UserPromptSubmit" && l7r_lane_facts::agent::headless_here() {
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

// One line of context for a dirty clone's test run behind main, or None.
fn behind_main(cx: &Ctx, clone: &Path) -> Option<String> {
    let cmd = cx.tool_input("command");
    // under the staged tiers the coordinator's tree takes no main at its sync, so it is told nothing of main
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
        // `home`, never `.git` as a directory: a pool tree is no session's, and the coordinator's tree's `.git` is a file as a pool
        // tree's is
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
            // written over with a truncate: the pages runner's `dispatcher` lists every claim (`pages/src/runner/work.rs`), and
            // would take a swap's second file for one
            let _ = std::fs::write(cx.mapdir().join(sid), clone.to_string_lossy().as_bytes());
        }
    };
    // the sessions directory is listed at most once a decision, and only when asked ([`claims::Sessions`])
    let sessions = std::cell::OnceCell::new();
    // Where the coordinator's tree holds its bases and no other live session claims it, a dirty tree and a clean one get the same
    // answer, so `git status`, slow on a tree this large, is asked only where its answer counts. For the coordinator's tree alone: an
    // edit in a clone may also be misrouted, which is judged by the session's name, read only for a clean clone.
    let base = registry.then(|| stale(cx, &clone, true));
    if matches!(base, Some(None)) && live_claim(cx, &clone, sid, &sessions).is_none() {
        claim();
        return Vec::new();
    }
    if dirty(&clone) {
        claim();
        return Vec::new();
    }
    // the session's name is read only here, where `misrouted` judges by it: without a `/rename` it takes reading the whole
    // transcript, which an edit in a dirty clone, let through above, must not pay. The coordinator's tree is routed by the registry
    // and never by a name, so none is read for it.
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
// coordinator tree in the develop branch layout, else `<main>/.clones/<name>`. None for an edit in neither, or of a tree's root itself.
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
    // `.is_dir()` on purpose: an edit in a pool tree, a linked worktree whose `.git` is a file, must not claim that tree as the
    // session's clone
    clone.join(".git").is_dir().then_some((clone, false))
}

// The edit refused where its clone is marked parked-pending: the move to the develop branch layout leaves the marker
// [`l7r_text::layout::PARKED_PENDING`] in the clone's `.git`, its JSON naming the coordinator's tree and the time. It is asked before
// the dirty test and every other, since a parked clone's work, dirty or clean and whoever's, belongs in the coordinator's tree;
// `make layout-restore STEP=cutover` removes the marker. A marker that does not parse still refuses, naming the registry that holds
// the tree.
fn parked(cx: &Ctx, clone: &Path) -> Option<Answer> {
    let marker = clone.join(".git").join(l7r_text::layout::PARKED_PENDING);
    let mark: Value =
        serde_json::from_str(&std::fs::read_to_string(marker).ok()?).unwrap_or_default();
    let (coord, since) = (text(&mark, "coordinator"), text(&mark, "since"));
    cx.block("parked-clone", clone);
    let at = Some(since)
        .filter(|s| !s.is_empty())
        .map(|s| format!(" at {s}"))
        .unwrap_or_default();
    // a marker naming no tree points at the registry the coordinator's tree is read from
    let work = if coord.is_empty() {
        let registry = cx.main.join(".git").join(l7r_text::builder_pool::FILE);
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

// The seconds an edit's automatic sync-in may take in all, a GUESS: past them it is ended and the edit refused as on a stale base. The
// script's own waits under `--hook`, `SYNC_FETCH_SECS` and `SYNC_HOOK_LOCK_WAIT`, must end inside it with room for the merge. One that
// does not end on the TERM it is sent then is killed half a second later (`l7r_os::tool::within`).
// PROCESS: SYNC_IN_LOCK_BOUNDED.stale_base_synced_first
const SYNC_BOUND_S: u64 = 25;

// A clean clone behind its base: refused where the mirror carries a stray commit, told where a make runs, fast-forwarded where it
// can be, and refused where it cannot. The base is [`stale`]'s: main's HEAD, and for the registry's coordinator tree `develop`'s tip as
// well, once it holds main - under the staged tiers `develop`'s tip alone ([`staged`]).
//
// `develop` there because in the develop branch layout the coordinator's tree tracks it: the tools are built from it and builders
// start on it, so a tree holding main but not `develop`'s tip edits a stale `tasks.md`, while main alone is almost never ahead of the
// tree. Its sync-in takes `develop`, so the rule asks nothing the sync could not mend. A clone's sync-in takes main alone, and so a
// clone is judged by main alone.
// PROCESS: SYNC_IN_LOCK_BOUNDED.stale_base_synced_first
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
    // read before the sync-in, so that only a merge the sync-in itself began is aborted
    let merging = mid_merge(clone);
    // `--hook`: the run is logged as a hook's, and its gate queries build nothing
    // PROCESS: SYNC_IN_LOCK_BOUNDED.hook_fetch_bounded
    if sync.is_file()
        && within(
            clone,
            "scripts/sync-with-main.sh",
            &["sync-in", "--hook"],
            Duration::from_secs(SYNC_BOUND_S),
        )
        && holds(&tip)
    {
        cx.permit("synced-in", clone);
        return vec![Answer::Notice(format!(
            "clone-sync: {c} was a clean clone BEHIND {b}, so {b} was merged in (a fast-forward) before this edit. If the edit fails as \
stale, re-read the file and retry."
        ))];
    }
    cx.block("stale-head", clone);
    // where the sync-in stopped mid-merge, the aborted merge is named in place of the command to run
    let next = unwind(cx, clone, merging)
        .unwrap_or_else(|| format!("Run: cd {c} && scripts/sync-with-main.sh sync-in"));
    vec![Answer::Refuse(format!(
        "BLOCKED: {c} is clean (a new work unit) but behind {b}, a stale base, and the automatic sync-in could not fast-forward it. {next}"
    ))]
}

// The base `clone` is behind and its tip ([`behind`]'s), or None where it holds them all, or where the first tip it is
// judged by does not exist (main's HEAD; under the staged tiers, `develop`'s).
//
// One `rev-list` of the tips not in HEAD comes first, because a tree almost always holds them all; only a tree missing one is asked
// which, a git call or more a tip. `--ignore-missing` is for the registry's tree alone, which shares main's objects, so that a
// `develop` not made yet is passed over; a clone's own store may lack main's commit, and that must read as behind.
fn stale(cx: &Ctx, clone: &Path, registry: bool) -> Option<(&'static str, String)> {
    // `--verify -q`: on a branch with no commit a bare `rev-parse HEAD` prints `HEAD` itself, and the check below would never fire
    let develop = "refs/heads/develop";
    // under the staged tiers the coordinator's sync-in takes `develop` alone, so the tree is judged against `develop` alone: one
    // refused for lacking main's own commits could not be mended by its sync
    if registry && staged(cx) {
        let tip = git(&cx.main, &["rev-parse", "--verify", "-q", develop]).out;
        let holds = git(clone, &["merge-base", "--is-ancestor", &tip, "HEAD"]).ok();
        return (!tip.is_empty() && !holds).then_some(("develop", tip));
    }
    // a detached main checkout still stands at `develop`, where the staged tiers put it: main is then what GitHub's was last read as,
    // and the tree's sync-in puts the checkout back on its branch
    // PROCESS: SYNC_IN_LOCK_BOUNDED.checkout_follows_develop
    // (its HEAD read as a file, which starts no git on every edit)
    let at = std::fs::read_to_string(cx.main.join(".git/HEAD")).unwrap_or_default();
    let detached = !at.is_empty() && !at.starts_with("ref:");
    let main = ["HEAD", "origin/main"][usize::from(detached)];
    let head = git(&cx.main, &["rev-parse", "--verify", "-q", main]).out;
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

// Whether the layout's coordinator tree is at the staged tiers (`hand-in-base` `staged`), where its sync-in takes `develop` and never
// GitHub main (`scripts/sync-with-main.sh`, `staged_coordinator`).
//
// There the tree files onto `staging`, and promotion's integrate step is what brings main in. Main merged straight into the tree
// would give it commits `staging` does not hold, and `make file-staged` and the lane's handouts then stop. A tree judged against a
// main its sync never takes would be refused at every edit, so the guard and the sync must answer this question alike.
// PROCESS: SYNC_IN_LOCK_BOUNDED.staged_tree_takes_develop
fn staged(cx: &Ctx) -> bool {
    Layout::of(&cx.main).is_some_and(|l| {
        l.shape() == Shape::Layout
            && l7r_lane_facts::knobs::hand_in_base(l.common())
                == Ok(l7r_text::builder_pool::Base::Staged)
    })
}

// The session's tree. In the develop branch layout it is the registry's coordinator tree, and only for the coordinator's session
// ([`stands_in`]); elsewhere it is the clone this session's claim names. None for any other session.
// PROCESS: `LANE_HOLD_RELEASED.named_at_prompt`
fn claimed(cx: &Ctx) -> Option<PathBuf> {
    let sid = cx.input("session_id");
    if sid.is_empty() {
        return None;
    }
    if let Some(l) = layout(cx) {
        let tree = l.coordinator();
        return stands_in(cx, &tree).then_some(tree);
    }
    std::fs::read_to_string(session_claims::file(&cx.main, sid))
        .ok()
        .map(PathBuf::from)
}

// The develop branch layout of the main checkout, where its registry names the coordinator's tree.
fn layout(cx: &Ctx) -> Option<Layout> {
    Layout::of(&cx.main).filter(|l| l.shape() == Shape::Layout)
}

// Whether the session stands in `tree` - its `cwd` there or under it - which in the layout makes it the coordinator's session: no
// record names that session's id, but the tree it stands in does. Without this, every session of the checkout, a builder in a pool tree
// included, would be told at its prompt of a lane hold that is not its to lift, and given the command that releases it.
fn stands_in(cx: &Ctx, tree: &Path) -> bool {
    let real = |p: &Path| p.canonicalize().ok();
    let cwd = real(Path::new(cx.input("cwd")));
    // an empty `cwd`, or a directory that is gone, stands nowhere
    cwd.zip(real(tree)).is_some_and(|(at, t)| at.starts_with(t))
}

// Whether `tree` is a session's own tree: the coordinator's tree of its layout - the registry's coordinator entry, or a session clone,
// the common directory's parent - and never a linked pool tree. Do not test for `.git` as a directory instead: it is a file in a pool
// tree and in the layout's coordinator tree alike.
fn home(tree: &Path) -> bool {
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    Layout::of(tree).is_some_and(|l| real(&l.coordinator()) == real(tree))
}

// The git common directory of `tree` (the resolver's, never `<tree>/.git`, a file in a worktree); `<tree>/.git` where none resolves.
fn common(tree: &Path) -> PathBuf {
    Layout::of(tree).map_or_else(|| tree.join(".git"), |l| l.common().to_path_buf())
}

// The session's record of what was said once (`l7r_base::once`), in the tree's git common directory.
fn said(cx: &Ctx, clone: &Path) -> Option<PathBuf> {
    l7r_base::once::file(&common(clone), &cx.event.input)
}

// The lines a prompt says: the unnamed-session notice, the tracked-pointer notice, the lane's unread lines and its standing hold. It
// syncs nothing, so that no prompt waits on a sync: the tree takes its base at an edit ([`behind`]), at `make file-staged` and at a
// sync-in by hand, and the main checkout moves at a push or a sync-in.
// PROCESS: SYNC_IN_LOCK_BOUNDED.prompt_syncs_nothing
fn prompt(cx: &Ctx) -> Vec<String> {
    let sid = cx.input("session_id");
    if sid.is_empty() {
        return Vec::new();
    }
    // another session of the layout's checkout is told nothing: its name gives no clone there, and the lane is not its to run
    let Some(clone) = claimed(cx) else {
        return if layout(cx).is_some() {
            Vec::new()
        } else {
            unnamed(cx, sid)
        };
    };
    // a claim naming a pool tree is no session's clone
    if !home(&clone) {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let notice = session_claims::file(&cx.main, &format!("{sid}.feature-json-notice"));
    let listed = git(&clone, &["ls-files", "--", ".tooling/feature.json"]).out;
    let tracked = listed.lines().next();
    if let Some(pointer) = tracked.filter(|_| !notice.exists()) {
        // no claim makes this directory in the develop branch layout, and without it the marker is not written and the notice is
        // said at every prompt
        let _ = std::fs::create_dir_all(cx.mapdir());
        let _ = std::fs::write(&notice, "");
        lines.push(format!(
            "clone-sync: {pointer} is TRACKED again in {c}, so a merge can bring a peer's copy, and a tool that reads it \
files your work under their feature. Fix: cd {c} && git rm --cached {pointer} && git commit -m 'chore: untrack the active-feature pointer'",
            c = clone.display()
        ));
    }
    // the lane's unread owed lines, each said once: taking them moves the read mark (`l7r_lane::lane_wake`), which `make lane-wait`
    // reads too
    let git_dir = common(&clone);
    lines.extend(l7r_lane::lane_wake::take_unread(&git_dir));
    // a standing hold on the lane (`make lane-hold`), named once until another stands or it is released: at the prompt because the
    // model does not read a Stop hook's plain output. A subagent's prompt is not the session's.
    // PROCESS: `LANE_HOLD_RELEASED.named_at_prompt`
    if cx.input("agent_id").is_empty() {
        lines.extend(hold_line(cx, &clone, &git_dir));
    }
    lines
}

// The standing hold's line where it is not yet said; the record of it is cleared where none stands. The hold is read first, and the
// lane's waiting hand-ins, which take parsing its whole log, only for a hold that is to be said.
fn hold_line(cx: &Ctx, clone: &Path, git_dir: &Path) -> Option<String> {
    let record = said(cx, clone);
    let Some(h) = l7r_lane::lane_hold::read(git_dir) else {
        l7r_base::once::clear(record.as_deref(), "lane-hold");
        return None;
    };
    let key = format!("{}\n{}\n{}", h.utc, h.who, h.reason);
    l7r_base::once::repeat(record.as_deref(), "lane-hold", &key, 0)
        .is_none()
        .then(|| l7r_lane::lane_wake::Reading::new(git_dir.to_path_buf()))
        .and_then(|r| {
            let s = l7r_lane::lane_hold::standing_in(&r, l7r_os::iso::now())?;
            Some(format!("lane: {}", s.line(clone)))
        })
}

// The notice for a session whose name gives no clone, said once a session.
fn unnamed(cx: &Ctx, sid: &str) -> Vec<String> {
    let notice = session_claims::file(&cx.main, &format!("{sid}.name-notice"));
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

// A merge in progress in `tree` (its `MERGE_HEAD`).
fn mid_merge(tree: &Path) -> bool {
    git(tree, &["rev-parse", "-q", "--verify", "MERGE_HEAD"]).ok()
}

// The merge an automatic sync-in began in `tree` and did not finish, aborted, and the one line that says so - the files that stopped
// it and who resolves them, opening `Its merge`. None where the sync-in left no merge of its own (`before`: one stood before it ran).
// An automatic step never leaves a half merge: someone would have to find the conflicted files and abort it by hand.
fn unwind(cx: &Ctx, tree: &Path, before: bool) -> Option<String> {
    if before || !mid_merge(tree) {
        return None;
    }
    let files = git(tree, &["diff", "--name-only", "--diff-filter=U"]).out;
    let files = files.lines().collect::<Vec<_>>().join(", ");
    // an abort that fails is said, never hidden; both wordings stand in one array and not in two branches, so that line
    // coverage needs no test whose abort fails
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

mod claims;
mod settings;

#[cfg(test)]
mod tests;
