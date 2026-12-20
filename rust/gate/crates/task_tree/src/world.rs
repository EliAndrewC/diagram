// The pool suite's worlds (476 T48 moved them here past the 1,000-line bar): the fixture's clone with its guard wrapper, the same in
// the develop branch layout every case of the suite stands in, and the readers of its registry and common directory.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::write_executable;

use crate::builder_tree::Env;
use crate::tests::{repo, root_of};

#[must_use]
pub fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

#[must_use]
pub fn env(dir: &Path) -> Env {
    Env {
        cache: dir.join("cache"),
        cap: 2,
        builders: 3,
        lights: 0,
        now: "2026-11-26T12:00:00Z".to_owned(),
        lock_tries: 1,
        discard: String::new(),
        reason: String::new(),
        guard_secs: "5".to_owned(),
        prewarm: true,
        // a release's pre-warm (468 T240) is its own tests', `prewarm_idle.rs`: the others count the handouts' pre-warms
        prewarm_idle: false,
        sampler: Vec::new(),
        lane_tree: String::new(),
        apply: Vec::new(),
        // phase 1's base: these worlds have no origin (461 T22's tests set it)
        origin: false,
        staged: false,
        develop: false,
        land: Vec::new(),
        knobs: String::new(),
        sched: String::new(),
        built: String::new(),
        waits: String::new(),
        repair_hand: String::new(),
        lane_agent: false,
        session: String::new(),
        config: dir.join("config"),
        holder_ok: String::new(),
        close_out: false,
        release_ok: String::new(),
        tools: dir.join("tools"),
        cgroup: dir.join("cgroup"),
        proc: dir.join("proc"),
    }
}

// The guard wrapper of [`world`]: asked to build, it leaves `<tree>.guard-built` beside the tree it runs from.
const GUARD_WRAPPER: &str = "#!/bin/sh\n[ \"$L7R_GUARD_PRINT_FRESH\" = 1 ] && [ \"$L7R_GUARD_BUILD_SECS\" = 5 ] && tree=$(cd \"$(dirname \"$0\")/../..\" && pwd) && touch \"$tree.guard-built\"\n";

// The gate wrapper of `warm_world`: it notes its words in `<tree>.prewarm` beside the tree it runs from.
#[cfg(test)]
pub(crate) const GATE_WRAPPER: &str = "#!/bin/sh\ntree=$(cd \"$(dirname \"$0\")/../..\" && pwd) && echo \"$@ in $(pwd)\" >> \"$tree.prewarm\"\n";

// The fixture's clone with a guard wrapper committed, which leaves `<tree>.guard-built` beside the tree it runs from.
pub fn world(tag: &str) -> (l7r_base::tempdir::TempDir, PathBuf) {
    let dir = repo(tag);
    let root = root_of(&dir);
    std::fs::create_dir_all(root.join("scripts/hooks")).unwrap();
    write_executable(&root.join("scripts/hooks/l7r-guard.sh"), GUARD_WRAPPER);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the guard wrapper"]);
    (dir, root)
}

// [`world`] in the develop branch layout (476 T48, step 11 unit R-T23): the coordinator's tree `<checkout>/.worktrees/coordinator`
// made on `main` and named in the registry, the checkout detached, `.worktrees/` kept out of its status. Answers the coordinator's
// tree, where a case commits, lands and asks as it did in today's clone; a pool tree is `.worktrees/<role>` beside it.
pub fn layout_world(tag: &str) -> (l7r_base::tempdir::TempDir, PathBuf) {
    let (dir, checkout) = world(tag);
    (dir, into_layout(&checkout))
}

// Moves a suite's own fixture checkout, its work committed on `main`, into the develop branch layout as [`layout_world`] does
// (476 T86) and answers the coordinator's tree.
#[must_use]
pub fn into_layout(checkout: &Path) -> PathBuf {
    put(checkout, ".git/info/exclude", ".worktrees/\n");
    git(checkout, &["checkout", "-q", "--detach"]);
    let coordinator = checkout.join(".worktrees").join("coordinator");
    git(
        checkout,
        &[
            "worktree",
            "add",
            "-q",
            &coordinator.to_string_lossy(),
            "main",
        ],
    );
    builder_pool::write(&checkout.join(".git"), &[coordinator_entry(&coordinator)]).unwrap();
    coordinator
}

// The registry's entry naming `tree` the coordinator's: the new layout's switch, kept by a case that writes the registry whole.
#[must_use]
pub fn coordinator_entry(tree: &Path) -> builder_pool::Tree {
    builder_pool::Tree {
        tree: tree.to_path_buf(),
        feature: String::new(),
        tasks: vec![builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    }
}

// The git common directory of the tree `root`, read from its files as the layout resolver reads it.
#[must_use]
pub fn common_of(root: &Path) -> PathBuf {
    l7r_base::layout::common_dir(root).unwrap()
}

#[must_use]
pub fn pool_of(root: &Path) -> Vec<builder_pool::Tree> {
    builder_pool::read(&common_of(root))
}

// The lane's repair `id` of 9001 `task`, ejected from lane-1 and owed, written into `root`'s lane files.
pub fn owe(root: &Path, id: &str, task: &str) {
    let lane = common_of(root).join("l7r-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let append = |file: &str, line: String| {
        let path = lane.join(file);
        let was = std::fs::read_to_string(&path).unwrap_or_default();
        std::fs::write(&path, format!("{was}{line}\n")).unwrap();
    };
    append("repairs.jsonl", format!("{{\"utc\": \"2026-12-02T05:28:21Z\", \"repair\": \"{id}\", \"feature\": \"9001-x\", \"tasks\": [\"{task}\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef0123456{}\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"rust/gate lint\"], \"attempt\": \"/c/.git/l7r-lane/attempts/lane-1-1.log\"}}", &id[1..]));
    append("lane.jsonl", format!("{{\"utc\": \"2026-12-02T05:28:21Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef0123456{}\", \"repair\": \"{id}\", \"why\": \"red\"}}", &id[1..]));
}

// The knob `lane-dispatch` at `runner` in `root`.
pub fn runner_knob(root: &Path) {
    l7r_lane::tiers::set(
        root,
        l7r_lane::tiers::LANE_DISPATCH,
        "runner",
        l7r_lane::tiers::By {
            why: "468 T219's test",
            who: "test",
            utc: "2026-12-05T12:00:00Z",
        },
    )
    .unwrap();
}

// One JSON line appended to `path`, its directory made.
pub fn append(path: &Path, line: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let was = std::fs::read_to_string(path).unwrap_or_default();
    std::fs::write(path, format!("{was}{line}\n")).unwrap();
}

// The gate binary's doors: main already taken, and the keep's `resolve` form leaving every unmerged path, exit 3.
#[must_use]
pub fn doors(dir: &Path) -> Vec<String> {
    doors_keeping(dir, "left=$(git diff --name-only --diff-filter=U); echo \"$left\"; echo \"keep: IN CONFLICT\" >&2; exit 3")
}

// [`doors`] with the keep's `resolve` form `keep`.
#[must_use]
pub fn doors_keeping(dir: &Path, keep: &str) -> Vec<String> {
    let script = dir.join("land-doors");
    write_executable(
        &script,
        &format!("#!/bin/sh\ncase \"$2\" in\n--keep) {keep};;\nesac\nexit 2\n"),
    );
    vec![script.to_string_lossy().into_owned(), "land".to_owned()]
}

// The no-commit carry's door: `git cherry-pick -n` of its last word, but a commit named in `<script>.fail` fails.
#[must_use]
pub fn apply(dir: &Path) -> Vec<String> {
    let script = dir.join("apply.sh");
    write_executable(
        &script,
        "#!/bin/sh\neval last=\\${$#}\n[ \"$last\" = \"$(cat \"$0.fail\" 2>/dev/null)\" ] && exit 1\nexec git cherry-pick -n \"$last\"\n",
    );
    vec![script.to_string_lossy().into_owned()]
}

#[must_use]
pub fn staged(dir: &Path) -> Env {
    Env {
        origin: true,
        staged: true,
        develop: true,
        prewarm: false,
        land: doors(dir),
        apply: apply(dir),
        ..env(dir)
    }
}

// Catches a wrapper that outlives its temporary directory leaving a `.guard-built` or a `.prewarm` in the directory it was started
// from (494 T82): its tree gone, it writes nothing there.
#[test]
fn a_wrapper_whose_tree_is_gone_writes_nothing() {
    let dir = l7r_base::tempdir::TempDir::new("wrapper-gone");
    for wrapper in [GUARD_WRAPPER, GATE_WRAPPER] {
        let out = std::process::Command::new("sh")
            .args(["-c", wrapper])
            .arg(dir.path().join("gone/scripts/hooks/wrapper.sh"))
            .env("L7R_GUARD_PRINT_FRESH", "1")
            .env("L7R_GUARD_BUILD_SECS", "5")
            .current_dir(dir.path())
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}
