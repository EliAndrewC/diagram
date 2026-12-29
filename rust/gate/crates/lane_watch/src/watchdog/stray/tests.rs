// Old code still run, and tools built for nobody. The first test is the case the finding was written for, with real scripts and
// real processes: `develop` has taken a tool builder out, and an old script in a parked tree still starts it. The
// rest are on a stand-in `/proc`.

use std::io::BufRead as _;
use std::process::{Child, Command, Stdio};

use karo_gate_core::ci::fixtures::{git, git_at, put};
use karo_gate_task_tree::told::{self, Told};
use karo_text::builder_pool::{self, Tree};

use super::super::stamp;
use super::*;

const HOUR: f64 = 3600.0;
const BOUNDS: Bounds = Bounds {
    behind_s: BEHIND_S,
    builds: BUILDS_N,
    again_s: HOUR,
};

// The launcher of three days ago: it starts the tool builder, as `tool-source.sh staging` was started, under its folder's lock.
const OLD_LAUNCHER: &str = "#!/bin/bash\n\
    flock -n \"$1/staging/lock\" bash \"${0%/gates/*}/hooks/lib/tool-source.sh\" staging \"$1\"\n:\n";
// The builder: three binaries, a line of the asks' log for each, its own pid and its parent's said; then it stays until its input
// is closed.
const OLD_BUILDER: &str = "#!/bin/bash\n\
    for b in karo-guard karo-gate karo-rust; do\n\
    : > \"$2/staging/target/tool/$b\"\n\
    printf '%s\\t%s\\t%s\\tk\\tbuilt\\tlane-start\\t-\\t-\\n' \"$(date -u +%FT%TZ)\" \"$2/staging/src\" \"$b\" >> \"$2/store/asks.log\"\n\
    done\n\
    echo \"$$ $PPID\"\nread -r _\n";

struct World {
    dir: Told,
    common: PathBuf,
    land: PathBuf,
    now: f64,
}

// A checkout whose `develop` moved on a day ago from the commit that its lane's tree stands at, taking the builder out. The
// coordinator's tree holds the switches, and the shared tools' folder has the removed builder's beside its own.
fn world(tag: &str) -> World {
    let dir = told::dir(tag);
    let now = crate::hold::now();
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    dir.mirrored(&repo);
    put(&repo, "scripts/gates/karo-gate.sh", OLD_LAUNCHER);
    put(&repo, "scripts/hooks/lib/tool-source.sh", OLD_BUILDER);
    git(&repo, &["add", "-A"]);
    let days = |n: f64| format!("@{:.0} +0000", now - n * 24.0 * HOUR);
    git_at(&repo, &days(3.0), &["commit", "-qm", "the builder"]);
    let trees = repo.join(".worktrees");
    let land = trees.join("land");
    let at = land.display().to_string();
    git(&repo, &["worktree", "add", "-q", "--detach", &at]);
    git(&repo, &["checkout", "-q", "-b", "develop"]);
    put(&repo, "scripts/gates/karo-gate.sh", "#!/bin/bash\n:\n");
    git_at(&repo, &days(1.0), &["commit", "-qam", "taken out"]);
    let held = |role: &str, by: &str| Tree {
        tree: trees.join(role),
        feature: String::new(),
        tasks: vec![by.to_owned()],
        since: String::new(),
    };
    let common = repo.join(".git");
    let pool = [
        held("land", builder_pool::LANE),
        held("coordinator", builder_pool::COORDINATOR),
    ];
    builder_pool::write(&common, &pool).unwrap();
    for d in [
        "src",
        "store",
        "side/src",
        "side/target",
        "projects/map/src",
        "projects/map/old/src",
        "projects/map/target",
        "staging/src",
        "staging/target/tool",
    ] {
        std::fs::create_dir_all(dir.path().join("tools").join(d)).unwrap();
    }
    std::fs::create_dir_all(dir.path().join("proc")).unwrap();
    World {
        dir,
        common,
        land,
        now,
    }
}

impl World {
    fn tools(&self) -> PathBuf {
        self.dir.path().join("tools")
    }

    fn proc(&self) -> PathBuf {
        self.dir.path().join("proc")
    }

    fn found(&self, log: &[Value], now: f64) -> Vec<Finding> {
        let at = (&*self.common, &*self.proc(), &*self.tools());
        found(at, &mut Seen::default(), &|_| log.to_vec(), now, &BOUNDS)
    }

    fn validation(&self, to: &str) {
        let by = karo_lane::tiers::By {
            why: "t",
            who: "t",
            utc: "2026-12-24T00:00:00Z",
        };
        let home = karo_lane_facts::knobs::clone_of(&self.common);
        karo_lane::tiers::set(&home, karo_lane::tiers::VALIDATION, to, by).unwrap();
    }

    // The real process `pid` among the ones this world shows.
    fn show(&self, pid: u32) {
        let at = self.proc().join(pid.to_string());
        std::os::unix::fs::symlink(format!("/proc/{pid}"), at).unwrap();
    }

    // A stand-in process, its parent, its words and where it stands.
    fn stand_in(&self, pid: u32, up: u32, words: &[&str], cwd: &Path) {
        let dir = self.proc().join(pid.to_string());
        put(&dir, "stat", &format!("{pid} (x) S {up} 0\n"));
        put(&dir, "cmdline", &(words.join("\0") + "\0"));
        std::os::unix::fs::symlink(cwd, dir.join("cwd")).unwrap();
    }

    // `n` binaries built for `tree` at `now`, asked by the make goal `goal`.
    fn built(&self, tree: &Path, n: usize, goal: &str) {
        let line = format!(
            "{}\t{}\tkaro-gate\tk\tbuilt\t{goal}\t-\t-\n",
            stamp(self.now),
            tree.display()
        );
        let log = self.tools().join("store/asks.log");
        let had = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(log, had + &line.repeat(n)).unwrap();
    }
}

// A process of the test's, ended by closing its input.
fn started(command: &mut Command) -> Child {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap()
}

fn ended(mut child: Child) {
    drop(child.stdin.take());
    child.wait().unwrap();
}

// A wake line of the watchdog's log at `t` that said `found`.
fn woke(t: f64, found: &[Finding]) -> Value {
    json!({"event": "wake", "t": t, "found": super::super::said(found)})
}

// THE CASE OF 2026-12-24. A supervisor was given the parked tree's launcher, and that launcher runs the builder that `develop` took
// out, whose folder gets binaries. Both are said, with the process, its launcher and the folder; not again within the hour, and
// again after it; and nothing is said once the tree is brought up to date and the hour's binaries are past.
// Asserts COORDINATOR_KEPT_AWAKE.stray_code_said.
#[test]
fn a_removed_builder_an_old_script_still_starts_is_said_until_its_tree_is_brought_up_to_date() {
    let w = world("stray-case");
    w.validation("off");
    let launcher = w.land.join("scripts/gates/karo-gate.sh");
    let supervisor = started(
        Command::new("bash")
            .args(["-c", "read -r _", "karo-gate", "lane", "--supervise"])
            .arg("check")
            .arg(&launcher)
            .arg(&w.common),
    );
    let mut gate = started(Command::new("bash").arg(&launcher).arg(w.tools()));
    let mut said = String::new();
    let out = gate.stdout.take().unwrap();
    std::io::BufReader::new(out).read_line(&mut said).unwrap();
    let pids: Vec<u32> = said
        .split_whitespace()
        .map(|p| p.parse().unwrap())
        .collect();
    let (builder, flock) = (pids[0], pids[1]);
    for pid in [supervisor.id(), gate.id(), flock, builder] {
        w.show(pid);
    }

    let now = crate::hold::now();
    let found = w.found(&[], now);
    let kinds: Vec<&str> = found.iter().map(|f| f.kind).collect();
    assert_eq!(kinds, [BEHIND, BUILDS]);
    let (old, stray) = (&found[0].line, &found[1].line);
    let (at, folder) = (launcher.display(), w.tools().join("staging"));
    let (given, gate_pid) = (supervisor.id(), gate.id());
    for part in [
        format!("pid {given} `bash -c read -r _ karo-gate lane --supervise check /"),
        format!("pid {gate_pid} `bash {at}"),
        format!(
            "from {}, the tree of validation, which is switched off",
            w.land.display()
        ),
    ] {
        assert!(old.contains(&part), "{part}\n{old}");
    }
    for part in [
        format!("3 binaries in the last hour under {}", folder.display()),
        format!("pid {flock} `flock -n {}/lock bash ", folder.display()),
        format!("started by pid {gate_pid} `bash {at}"),
    ] {
        assert!(stray.contains(&part), "{part}\n{stray}");
    }

    let log = [woke(now, &found)];
    assert!(w.found(&log, now + 60.0).is_empty());
    // the tree itself is said again an hour later; the binaries by then are past
    assert_eq!(w.found(&log, now + HOUR + 60.0)[0].kind, BEHIND);

    // brought up to date, its launcher builds nothing, whatever still runs from before
    git(&w.land, &["checkout", "-q", "--detach", "develop"]);
    let again = Command::new("bash").arg(&launcher).arg(w.tools()).status();
    assert!(again.unwrap().success());
    assert!(w.found(&[], now + HOUR + 60.0).is_empty());
    ended(gate);
    ended(supervisor);
}

// With validation on, the tree is judged by the hours alone: past the bound it is said, within it not, and never where git cannot
// say.
// Asserts COORDINATOR_KEPT_AWAKE.stray_code_said.
#[test]
fn a_tree_is_behind_once_develop_left_it_longer_ago_than_the_bound() {
    let w = world("stray-hours");
    let script = w.land.join("scripts/gates/karo-gate.sh");
    let script = script.to_str().unwrap();
    for pid in [40, 41, 42, 43] {
        w.stand_in(pid, 1, &["bash", script, "lane"], w.dir.path());
    }
    // a child of one of them is told by its parent
    w.stand_in(44, 40, &["bash", script], w.dir.path());
    let found = w.found(&[], w.now);
    assert_eq!(found.len(), 1);
    let line = &found[0].line;
    assert!(line.contains("which develop left 24 hours ago"), "{line}");
    let more = "whose starter has ended; and 1 more - from";
    assert!(line.contains(more), "{line}");
    assert_eq!(found[0].evidence["pids"], json!([40, 41, 42, 43, 44]));
    let early = w.now - 13.0 * HOUR;
    assert!(w.found(&[], early).is_empty());
    git(&w.land, &["update-ref", "-d", "refs/heads/develop"]);
    assert!(w.found(&[], w.now).is_empty());
}

// What is no fault: a tree a builder holds, one a session stands in, a session's own command, a process that only names a tree, one
// that has ended, and one that is no process.
// Asserts COORDINATOR_KEPT_AWAKE.stray_code_said.
#[test]
fn a_builder_s_tree_and_a_live_session_s_are_never_said() {
    let w = world("stray-owned");
    let script = w.land.join("scripts/gates/karo-gate.sh");
    let (script, tree) = (script.to_str().unwrap(), w.land.to_str().unwrap());
    let trees = w.land.parent().unwrap().to_str().unwrap();
    let away = w.dir.path();
    std::fs::create_dir_all(w.proc().join("self")).unwrap();
    std::fs::create_dir_all(w.proc().join("7")).unwrap();
    w.stand_in(30, 1, &["karo-gate", "page-session", "--work", tree], away);
    w.stand_in(31, 1, &["ls", trees], away);
    // a session elsewhere, and its command run by the tree's script
    w.stand_in(20, 1, &["/usr/bin/claude", "-p", script], away);
    w.stand_in(21, 20, &["bash", script], away);
    assert!(w.found(&[], w.now).is_empty());
    // the same command left behind by a session that is gone
    w.stand_in(22, 1, &["bash", script], away);
    assert_eq!(w.found(&[], w.now).len(), 1);
    w.stand_in(23, 1, &["claude"], &w.land.join("rust"));
    assert!(w.found(&[], w.now).is_empty());
    std::fs::remove_dir_all(w.proc().join("23")).unwrap();
    // a builder's tree as old, said until a builder holds it
    let b1 = w.land.with_file_name("b1");
    let at = b1.display().to_string();
    let repo = w.common.parent().unwrap();
    git(repo, &["worktree", "add", "-q", "--detach", &at, "main"]);
    let own = b1.join("scripts/gates/karo-gate.sh").display().to_string();
    w.stand_in(24, 1, &["bash", &own], away);
    let trees = || {
        let found = w.found(&[], w.now);
        let tree = |f: &Finding| f.evidence["tree"].as_str().unwrap().to_owned();
        found.iter().map(tree).collect::<Vec<_>>()
    };
    assert_eq!(trees(), [at.as_str(), tree]);
    let mut pool = builder_pool::read_all(&w.common);
    pool.push(Tree {
        tree: b1,
        feature: "523-x".to_owned(),
        tasks: vec!["T1".to_owned()],
        since: stamp(w.now),
    });
    builder_pool::write(&w.common, &pool).unwrap();
    assert_eq!(trees(), [tree]);
}

// Only a folder that nobody owns is said, and only from the bound's count on; with no process of its own alive, the make that
// asked last is named where the log has one.
// Asserts COORDINATOR_KEPT_AWAKE.stray_code_said.
#[test]
fn binaries_are_strays_only_where_nobody_owns_their_tree() {
    let w = world("stray-builds");
    let tools = w.tools();
    assert!(w.found(&[], w.now).is_empty());
    w.built(&tools.join("src"), 9, "-");
    // the case of 2026-12-25T08:11Z: three builds of the search and browser programs in 33 minutes, said as a stray's
    w.built(&tools.join("side/src"), 3, "-");
    // another project's own programs (S2833)
    w.built(&tools.join("projects/map/src"), 3, "-");
    w.built(&w.land, 9, "-");
    w.built(&w.dir.path().join("gone"), 9, "-");
    let staging = tools.join("staging/src");
    w.built(&staging, 2, "-");
    assert!(w.found(&[], w.now).is_empty());
    w.built(&staging, 1, "lane-start");
    let line = w.found(&[], w.now).remove(0).line;
    let asked = "no process of it lives now; the last was asked by make lane-start; find";
    assert!(line.contains(asked), "{line}");
    // nothing else under a project's place is its source
    for other in ["projects/map/target", "projects/map/old/src"] {
        w.built(&tools.join(other), 3, "-");
        let found = w.found(&[], w.now).remove(0);
        assert_eq!(found.evidence["tree"], json!(tools.join(other)));
        std::fs::remove_dir_all(tools.join(other)).unwrap();
    }
    // a tree with no target beside it is its own folder
    let bare = w.dir.path().join("bare/tree");
    std::fs::create_dir_all(&bare).unwrap();
    w.built(&bare, 3, "-");
    let found = w.found(&[], w.now);
    let line = &found[0].line;
    let shown = format!("under {}, no worktree's", bare.display());
    assert!(line.contains(&shown), "{line}");
    assert!(line.contains("no process of it lives now; find"), "{line}");
    assert!(w.found(&[woke(w.now, &found)], w.now).is_empty());
}

// The shared tools' own folders are those `tool-refresh.sh` checks its sources out into: one more, or a move, has to be told to `SOURCES`.
// Asserts COORDINATOR_KEPT_AWAKE.stray_code_said.
#[test]
fn the_shared_tools_are_built_from_the_folders_the_scripts_name() {
    let refresh = include_str!("../../../../../../../scripts/hooks/lib/tool-refresh.sh");
    // each checkout as the script sets it: `src="$TOOLS/src"`, and `src=$SIDE_AT/src`, where `tools_side_of` sets SIDE_AT
    let set: Vec<&str> = refresh
        .split_whitespace()
        .filter_map(|w| w.strip_prefix("src="))
        .collect();
    assert_eq!(set, ["\"$TOOLS/src\"", "$SIDE_AT/src"]);
    let places: Vec<&str> = refresh
        .split_whitespace()
        .filter_map(|w| w.strip_prefix("SIDE_AT=$TOOLS/"))
        .collect();
    assert_eq!(places, ["side", "projects/${SIDE_AT//\\//+}"]);
    assert_eq!((SOURCES, PROJECTS), (["src", "side/src"], "projects"));
    let home = |k: &str| (k == "HOME").then(|| "/h".to_owned());
    let named = |k: &str| (k == "KARO_TOOLS_DIR").then(|| "/t".to_owned());
    assert_eq!(tools(&home), Path::new("/h/.cache/l7r-tools"));
    assert_eq!(tools(&named), Path::new("/t"));
    assert_eq!(Bounds::of(&home, HOUR), Ok(BOUNDS));
    let bad = |k: &str| (k == BUILDS_KNOB).then(|| "few".to_owned());
    assert!(Bounds::of(&bad, HOUR).is_err());
}

// A process read twice as naming no tree is read no more while it lives, and its pid is read again once it has ended; one that names
// a tree, and a session, count at every check. A folder found is looked for among all.
// Asserts COORDINATOR_KEPT_AWAKE.stray_code_said.
#[test]
fn a_settled_process_is_not_read_again_until_its_pid_is_another_s() {
    let w = world("stray-seen");
    let script = w.land.join("scripts/gates/karo-gate.sh");
    let script = script.to_str().unwrap();
    let away = w.dir.path();
    let mut seen = Seen::default();
    let mut look = || {
        let at = (&*w.common, &*w.proc(), &*w.tools());
        found(at, &mut seen, &|_| Vec::new(), w.now, &BOUNDS)
    };
    let becomes = |words: &str| put(&w.proc().join("50"), "cmdline", words);
    w.stand_in(50, 1, &["bash"], away);
    assert!(look().is_empty());
    // its `exec` onto the script after one check is seen, and again at each check
    becomes(&format!("bash\0{script}\0"));
    assert_eq!((look().len(), look().len()), (1, 1));
    w.stand_in(51, 1, &["claude"], &w.land);
    assert!([look(), look(), look()].iter().all(Vec::is_empty));
    std::fs::remove_dir_all(w.proc().join("51")).unwrap();
    becomes("sleep\0");
    assert!([look(), look()].iter().all(Vec::is_empty));
    becomes(&format!("bash\0{script}\0"));
    assert!(look().is_empty());
    // a build folder found reads every process afresh
    w.built(&w.tools().join("staging/src"), 3, "-");
    let kinds: Vec<&str> = look().iter().map(|f| f.kind).collect();
    assert_eq!(kinds, [BEHIND, BUILDS]);
}
