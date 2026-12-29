// `karo-gate land` on scratch repositories: a clone with a bare origin, every tool the landing runs a stub that logs its call and
// answers from files a test writes, and the in-process questions answered by [`Fake`]. The tick and the first pass's tick check are
// the task gate's own, in process: each test's tasks are real, and so are their refusals.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use karo_gate_core::ci::fixtures::{git, put, scratch};
use karo_gate_core::write_executable;
pub use karo_gate_land_base::testkit::{coordinator, has, hook, layout};
use karo_os::tempdir::TempDir;

mod held;

pub use held::{given, held, logged, over_origin};

use super::inproc::Inproc;
use super::Land;
use crate::Reply;

// Every stub: logs `<name> <args>` to `$STUB_DIR/log`, answers from `$STUB_DIR/<key>.{out,err,rcs,rc,sh}` (the key: the line, every
// character but `[A-Za-z0-9._=-]` an underscore). Run as `python`, its name is the script's, or the module's after `-m`; as `ruff`
// with no `.out` it echoes its input. The shell's builtins alone, no process of its own: a landing's test calls ten or more stubs,
// and with `basename`, `cat` and the like each call took several times as long. `emit` passes a file through as `cat` does, its
// last line's newline or its lack kept.
const STUB: &str = r#"#!/bin/sh
emit() { while IFS= read -r l; do printf '%s\n' "$l"; done; printf '%s' "$l"; }
name=${0##*/}
if [ "$name" = python ]; then
  if [ "$1" = -m ]; then name="$2"; shift 2; else name=${1##*/}; shift; fi
fi
if [ $# -gt 0 ]; then line="$name $*"; else line="$name"; fi
printf '%s\n' "$line" >> "$STUB_DIR/log"
key= rest=$line
while [ -n "$rest" ]; do
  c=${rest%"${rest#?}"}; rest=${rest#?}
  case $c in [A-Za-z0-9._=-]) key=$key$c;; *) key=${key}_;; esac
done
f="$STUB_DIR/$key"
[ -f "$f.sh" ] && . "$f.sh"
if [ "$name" = ruff ] && [ ! -f "$f.out" ] && [ ! -f "$f.rc" ]; then emit; exit 0; fi
[ -f "$f.out" ] && emit < "$f.out"
[ -f "$f.err" ] && emit < "$f.err" >&2
if [ -f "$f.rcs" ]; then
  { IFS= read -r rc; left=; while IFS= read -r l; do left="$left$l
"; done; } < "$f.rcs"
  printf '%s' "$left$l" > "$f.rcs"; exit "${rc:-0}"
fi
if [ -f "$f.rc" ]; then read -r rc < "$f.rc"; exit "$rc"; fi
exit 0
"#;

// The stub's key of a call line.
#[must_use]
pub fn key(line: &str) -> String {
    line.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "._=-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect()
}

// The in-process answers a test hands the landing, and what it asked.
#[derive(Default)]
pub struct Answers {
    // Whether the project's program for the work budget's standing fails.
    pub budget_fails: RefCell<bool>,
    // Whether the one that names the engine's files fails.
    pub engine_fails: RefCell<bool>,
    // `claims <verb>` -> its reply's (code, stdout).
    pub claims: RefCell<HashMap<String, (i32, String)>>,
    // `ledger-owed`: the reply of a listing (no `--write...`).
    pub ledger: RefCell<String>,
    // listings answered in turn before `ledger`, the first pass's first
    pub ledger_seq: RefCell<Vec<String>>,
    pub holding: RefCell<String>,
    // `--holding <dir>` answered by the directory's name before `holding`
    pub holding_by: RefCell<HashMap<String, String>>,
    pub flight: RefCell<Vec<String>>,
    pub flight_fails: RefCell<bool>,
    // Whether the project's claims program cannot start.
    pub claims_gone: RefCell<bool>,
    pub own: RefCell<Vec<String>>,
    pub asked: RefCell<Vec<String>>,
    // The `--delta-base=` each in-process claims call was given.
    pub bases: RefCell<Vec<String>>,
    // A path the ledger write dirties, as a real write would.
    pub ledger_writes: RefCell<Option<PathBuf>>,
    // The rows each write appends to the `--ledger` directory it was given, one entry a write in order, as a real write would
    // (`rows_filed.rs`).
    pub ledger_in_dir: RefCell<Vec<String>>,
    // Run at each write, before it writes: what moves meanwhile, as `staging` moved under the filing.
    pub on_write: RefCell<Option<Box<dyn Fn()>>>,
}

pub struct Fake(pub Rc<Answers>);

fn reply(code: i32, stdout: &str) -> Reply {
    Reply {
        stdout: stdout.to_owned(),
        stderr: String::new(),
        code,
    }
}

// The project's `claims-carry` in the fixtures: the row and its task's file written, and said; nothing for the key `silent`.
fn carried(input: &str) -> String {
    let of: serde_json::Value = serde_json::from_str(input).unwrap();
    if of["keys"][0] == "silent" {
        return String::new();
    }
    let dir = Path::new(of["dir"].as_str().unwrap());
    let name = dir.file_name().unwrap().to_string_lossy();
    let feature = name.split('-').next().unwrap();
    // the next id over the feature's open tasks
    let open = karo_records::features::task_view::open_tasks(dir);
    let ids = open.lines().filter_map(|l| l.strip_prefix("- [ ] T"));
    let ids = ids.filter_map(|l| l.split(' ').next()?.parse::<u32>().ok());
    let n = ids.max().unwrap_or(0) + 1;
    let task =
        format!("---\nid: F{feature}.T{n:02}\ntitle: Carried by the stand-in\ntype: Lane\n---\n");
    put(dir, &format!("tasks/F{feature}.T{n:02}.md"), &task);
    let row = serde_json::json!({"task": format!("T{n:02}"), "keys": of["keys"]});
    let row = karo_text::pyjson::dumps(&row, None, false);
    put(dir, super::carry_filed::CARRIED, &format!("{row}\n"));
    "claims-carry: filed".to_owned()
}

impl Inproc for Fake {
    fn claims(&self, args: &[String], _root: &Path) -> Result<Reply, String> {
        if *self.0.claims_gone.borrow() {
            return Err("it could not be started".to_owned());
        }
        // the base the landing gives its in-process claims, kept apart from what it asked
        let (bases, args): (Vec<&String>, Vec<&String>) =
            args.iter().partition(|a| a.starts_with("--delta-base="));
        let given = bases.iter().map(|b| &b["--delta-base=".len()..]);
        self.0.bases.borrow_mut().extend(given.map(str::to_owned));
        let args: Vec<String> = args.into_iter().cloned().collect();
        let verb = args.get(2).cloned().unwrap_or_default();
        self.0
            .asked
            .borrow_mut()
            .push(format!("claims {}", args[2..].join(" ")));
        let (code, out) = self
            .0
            .claims
            .borrow()
            .get(&verb)
            .cloned()
            .unwrap_or((0, String::new()));
        Ok(reply(code, &out))
    }

    fn ledger(&self, args: &[String], _root: &Path) -> Reply {
        self.0
            .asked
            .borrow_mut()
            .push(format!("ledger {}", args.join(" ")));
        if args[0].starts_with("--write") {
            if let Some(f) = self.0.on_write.borrow().as_ref() {
                f();
            }
            if let Some(p) = self.0.ledger_writes.borrow().as_ref() {
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(p, "| a | b |\n").unwrap();
            }
            append(args, &mut self.0.ledger_in_dir.borrow_mut());
            return reply(0, "");
        }
        let mut seq = self.0.ledger_seq.borrow_mut();
        if !seq.is_empty() {
            return reply(0, &seq.remove(0));
        }
        reply(0, &self.0.ledger.borrow())
    }

    fn holding(&self, dir: &str, ticks: &str, _root: &Path) -> Reply {
        self.0
            .asked
            .borrow_mut()
            .push(format!("holding {dir} [{ticks}]"));
        let name = dir.rsplit('/').next().unwrap_or_default();
        if let Some(said) = self.0.holding_by.borrow().get(name) {
            return reply(i32::from(said == "fails"), said);
        }
        reply(0, &self.0.holding.borrow())
    }

    // the claims in flight and open, a carry filed, the files the fixtures' project counts as engine code, and what it says of its budget
    fn told(&self, _root: &Path, name: &str, input: &str) -> Result<String, String> {
        match name {
            "claims-in-flight" if *self.0.flight_fails.borrow() => {
                return Err("a flight mark that is no JSON".to_owned());
            }
            "claims-in-flight" => return Ok(self.0.flight.borrow().join("\n")),
            "open-claims" => {
                self.0.asked.borrow_mut().push(format!("open {input}"));
                return Ok(self.0.own.borrow().join("\n"));
            }
            "claims-carry" => return Ok(carried(input)),
            _ => {}
        }
        if name == "work-budget-view" {
            let fails = *self.0.budget_fails.borrow();
            let said = Ok("work budget: its standing".to_owned());
            return if fails {
                Err("no JSON".to_owned())
            } else {
                said
            };
        }
        if *self.0.engine_fails.borrow() {
            return Err("no such file".to_owned());
        }
        let engine = |f: &&str| {
            f.ends_with(".rs")
                || f.ends_with(".py")
                || (f.starts_with("pool/") && f.ends_with(".json"))
        };
        Ok(input.lines().filter(engine).collect::<Vec<_>>().join("\n"))
    }
}

// A landing on a scratch clone.
pub struct Fx {
    pub dir: TempDir,
    pub root: PathBuf,
    pub stub: PathBuf,
    pub answers: Rc<Answers>,
    pub land: Land,
}

impl Fx {
    // The stub's answer to `line`: `kind` is `out`, `err`, `rc`, `rcs` or `sh`.
    pub fn answer(&self, line: &str, kind: &str, text: &str) {
        std::fs::write(self.stub.join(format!("{}.{kind}", key(line))), text).unwrap();
    }

    // Every call the stubs logged.
    pub fn log(&self) -> String {
        std::fs::read_to_string(self.stub.join("log")).unwrap_or_default()
    }

    // What the landing printed: (stdout, stderr).
    pub fn said(&self) -> (String, String) {
        self.land.said.as_ref().unwrap().borrow().clone()
    }

    // The subjects of the commits since the fixture's first.
    pub fn subjects(&self) -> String {
        git(&self.root, &["log", "--format=%s", "origin/main..HEAD"])
    }

    // A file committed here, not on origin/main: the delta.
    pub fn in_delta(&self, rel: &str, text: &str) {
        put(&self.root, rel, text);
        git(&self.root, &["add", "-A"]);
        git(&self.root, &["commit", "-qm", rel]);
    }
}

// The first pass's call of the push's table, as the stub logs it.
pub fn push_call(fx: &Fx) -> String {
    format!(
        "{} push-checks {} --every --skip gate-stamp selftest --skip gate-stamp --skip ledger-owed",
        tool("gates/karo-gate.sh"),
        fx.root.display()
    )
}

// The feature's report committed, and `after` done once the first pass has asked everything (its last call's stub).
pub fn after_first_pass(fx: &Fx, after: impl Fn() + 'static) {
    fx.in_delta("specs/open/features/449-x/report.md", "# r\n");
    fx.acts(&push_call(fx), after);
}

// A tool of the stub tree as its stub logs it: its file name.
#[must_use]
pub fn tool(rel: &str) -> String {
    rel.rsplit('/').next().unwrap_or_default().to_owned()
}

// The feature every fixture lands.
pub const PLAN: &str = "# Plan\n\nThe fixture's plan, reviewed CLEAR.\n";
pub const PLAN_SHA: &str = "8c79c7a920ecbecd5310903d3d791bb5aa08b592d49e976db64a1860cf4334bb";
// Its open tasks, each a file of its own, and how the readers list them ([`listed`]).
pub const OPEN: [&str; 2] = ["T1 one", "T2 two"];
pub const TASKS: &str = "- [ ] T1 [touches: none] one\n      research: rendering\n- [ ] T2 [touches: none] two\n      research: rendering\n";

// The open tasks of the feature whose directory is `home` in the tree `root`, as every reader lists them.
#[must_use]
pub fn listed(root: &Path, home: &str) -> String {
    karo_records::features::tasks::open_text(&root.join(home)).unwrap()
}

// The stub tools every landing runs, each a hard link to the one stub `install` wrote: its name is the link's (`${0##*/}`).
const TOOLS: &[&str] = &[
    "tree/scripts/gates/karo-gate.sh",
    "tree/scripts/gates/entry-gate.sh",
    "tree/scripts/gates/claims-gate.sh",
    "tree/scripts/gates/review-gate.sh",
    "tree/scripts/gates/plan-gate.sh",
    "tree/scripts/sync-with-main.sh",
    "bin/python",
    "bin/make",
];

// The guard census of these tests, never the live one: a landing's tick checks write `plan-gate` rows, which would otherwise go
// from a fixture into `~/.claude/guard-log`. One directory for the process, set before the fixture is built, so every test whose
// landing asks the tick's checks writes there (the plan and task crates' `quiet_census`).
pub fn quiet_census() -> PathBuf {
    karo_os::log::quiet();
    karo_os::log::dir()
}

// The files every fixture starts from, written once a test binary: the clone's, feature 449's tasks among them, and the stub
// tree. No repository yet, which [`template`] or [`held`] makes. Under `make rust-test` it lives in the run's own temporary directory,
// removed whole with it (`beside_binary`).
fn files() -> &'static Path {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        quiet_census();
        let dir = karo_os::tempdir::beside_binary("land-files");
        let root = dir.join("repo");
        karo_gate_core::ci::fixtures::tasks(&root, "specs/open/features/449-x", &OPEN);
        put(&root, "specs/open/features/449-x/plan.md", PLAN);
        put(
            &root,
            ".tooling/logs/review-ledger/2026-11.md",
            "| ledger |\n",
        );
        // the builder's review tier, the process these tests are written for
        karo_os::testkit::knobs::write(&root, "{\"review-tier\": {\"state\": \"builder\"}}\n");
        // a Makefile and its make-targets page current; `the_first_pass_commits_no_record_of_its_own` makes it stale
        put(
            &root,
            "Makefile",
            "x:   ## [tests] the fixture's target\n\techo x\n",
        );
        assert_eq!(karo_gate_cohort::make_docs::write(&root).code, 0);
        std::fs::create_dir_all(dir.join("stub")).unwrap();
        for &tool in TOOLS {
            std::fs::create_dir_all(dir.join(tool).parent().unwrap()).unwrap();
        }
        write_executable(&dir.join(TOOLS[0]), STUB);
        for tool in &TOOLS[1..] {
            std::fs::hard_link(dir.join(TOOLS[0]), dir.join(tool)).unwrap();
        }
        dir
    })
}

// The fixture on git itself built once a test binary, since the git calls that make it are about a third of a short landing test's
// time: [`files`], the clone a repository, and its bare origin. The origin is the clone's objects and refs copied, as a
// local `clone --bare` lays them out, and `origin/main` its first commit; the remote is named per copy ([`fx`]), its path being the
// copy's.
fn template() -> &'static Path {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let dir = laid("land-template");
        let root = dir.join("repo");
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "start"]);
        let git_dir = root.join(".git");
        let origin = dir.join("origin.git");
        copy_tree(&git_dir.join("objects"), &origin.join("objects"));
        copy_tree(&git_dir.join("refs"), &origin.join("refs"));
        put(&origin, "HEAD", "ref: refs/heads/main\n");
        put(
            &origin,
            "config",
            "[core]\n\trepositoryformatversion = 0\n\tfilemode = true\n\tbare = true\n",
        );
        let head = std::fs::read_to_string(git_dir.join("refs/heads/main")).unwrap();
        put(&git_dir, "refs/remotes/origin/main", &head);
        dir
    })
}

// [`template`] as it stands before its first commit, with no origin: no git is started for it.
fn uncommitted() -> &'static Path {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| laid("land-uncommitted"))
}

// [`files`] in a directory `name` of its own, the clone a repository with nothing committed.
fn laid(name: &str) -> PathBuf {
    let dir = karo_os::tempdir::beside_binary(name);
    copy_tree(files(), &dir);
    let root = dir.join("repo");
    // the repository as `git init -b main` lays out what git reads of it - its HEAD, its object and ref directories and its
    // config - written without the process; the committer and the signing in the config itself, with no `git config` process;
    // and no automatic maintenance, which each commit and fetch otherwise starts as a `git maintenance run --auto` process of
    // its own
    for sub in ["objects", "refs/heads", "refs/tags"] {
        std::fs::create_dir_all(root.join(".git").join(sub)).unwrap();
    }
    put(&root, ".git/HEAD", "ref: refs/heads/main\n");
    put(
        &root,
        ".git/config",
        "[core]\n\trepositoryformatversion = 0\n\tfilemode = true\n\tbare = false\n\tlogallrefupdates = true\n\
         [user]\n\temail = t@t\n\tname = t\n[commit]\n\tgpgsign = false\n[maintenance]\n\tauto = false\n",
    );
    reviewed(&root);
    dir
}

// The clone `root`'s plan reviewed CLEAR, so the tick's plan gate passes in process; the record's digest is the plan's sha256. The
// repository stands already, since the record is kept in its git directory.
fn reviewed(root: &Path) {
    let review =
        format!("{{\"plan_sha256\": \"{PLAN_SHA}\", \"verdict\": \"CLEAR\", \"decisions\": []}}\n");
    karo_records::features::testkit::review(&root.join("specs/open/features/449-x"), review);
}

// `from` copied to `to`: an executable hard-linked, never written, so no test's spawn can inherit it open for writing ("Text file
// busy"); every other file copied, as a test writes into its own.
fn copy_tree(from: &Path, to: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (src, dest) = (e.path(), to.join(e.file_name()));
        let meta = e.metadata().unwrap();
        if meta.is_dir() {
            copy_tree(&src, &dest);
        } else if meta.permissions().mode() & 0o111 != 0 {
            std::fs::hard_link(&src, &dest).unwrap();
        } else {
            std::fs::copy(&src, &dest).unwrap();
        }
    }
}

// A checkout of a bare origin holding `F449/tasks.md`, the registry naming it the coordinator's tree
// ([`coordinator`]), the stub tools, the landing with its output captured: a copy of [`template`], its remote named.
#[must_use]
pub fn fx(tag: &str) -> Fx {
    of_template(tag, template())
}

// [`fx`] with nothing committed and no origin made, for a test that holds its git in memory and commits there: no git is started for it.
#[must_use]
pub fn fx_uncommitted(tag: &str) -> Fx {
    of_template(tag, uncommitted())
}

fn of_template(tag: &str, template: &Path) -> Fx {
    let dir = scratch(tag);
    copy_tree(template, &dir);
    let origin = dir.join("origin.git");
    let root = dir.join("repo");
    let config = root.join(".git/config");
    let text = std::fs::read_to_string(&config).unwrap();
    std::fs::write(
        &config,
        text + &format!(
            "[remote \"origin\"]\n\turl = {}\n\tfetch = +refs/heads/*:refs/remotes/origin/*\n[branch \"main\"]\n\tremote = origin\n\tmerge = refs/heads/main\n",
            origin.display()
        ),
    )
    .unwrap();
    landing(dir)
}

// The landing over the fixture's files in `dir`.
fn landing(dir: TempDir) -> Fx {
    let root = dir.join("repo");
    coordinator(&root);
    let stub = dir.join("stub");
    let scripts = dir.join("tree/scripts");
    let bin = dir.join("bin");
    let answers = Rc::new(Answers::default());
    let mut land = Land::new_in(&karo_text::env::Rooted::with(root.clone(), &[]), &scripts);
    land.make = bin.join("make").to_string_lossy().into_owned();
    land.said = Some(RefCell::default());
    // a clock that moves only when the wait sleeps: a wait that runs out does so after its two polls, never after 400 real ms
    land.clock = Rc::new(Stepped(std::cell::Cell::new(std::time::Instant::now())));
    land.claims_wait = Duration::from_millis(400);
    land.claims_poll = land.claims_wait / 2;
    land.cgroup = dir.join("cgroup");
    land.slots = dir.join("slots");
    land.meminfo = dir.join("meminfo");
    land.cpus = Some(16);
    land.boxes = false;
    land.arbiter_ok = false;
    // the make target a landing names in its phase lines: `make land`'s, whatever make runs the tests
    "land".clone_into(&mut land.make_target);
    land.inproc = Box::new(Fake(Rc::clone(&answers)));
    land.export("STUB_DIR", &stub.to_string_lossy());
    Fx {
        dir,
        root,
        stub,
        answers,
        land,
    }
}

// A clock that stands still but for the sleeps it is asked for.
pub struct Stepped(pub std::cell::Cell<std::time::Instant>);

impl super::Clock for Stepped {
    fn now(&self) -> std::time::Instant {
        self.0.get()
    }
    fn sleep(&self, d: Duration) {
        self.0.set(self.0.get() + d);
    }
}

pub const NOTE: &str = "checked";

// The next of `queued` (one entry a write, in order) appended to the month file of the `--ledger` directory `args` name; nothing
// where none is queued or no directory is named.
fn append(args: &[String], queued: &mut Vec<String>) {
    let at = args
        .iter()
        .position(|a| a == "--ledger")
        .map(|i| &args[i + 1]);
    if let Some(dir) = at.filter(|_| !queued.is_empty()) {
        let rows = queued.remove(0);
        let file = Path::new(dir).join("2026-12.md");
        std::fs::create_dir_all(dir).unwrap();
        let was = std::fs::read_to_string(&file).unwrap_or_default();
        std::fs::write(&file, format!("{was}{rows}")).unwrap();
    }
}
