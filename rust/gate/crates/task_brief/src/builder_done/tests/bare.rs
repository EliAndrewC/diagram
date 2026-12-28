// A pool with no git: the common directory, the coordinator's tree and one builder's tree as plain directories, the registry, the
// pool's log and the lane's files read and written as in use, and the module's doors (`doors.rs`) answering from [`Says`], what git
// would say, with every act they are asked for kept in order ([`World::acts`]). A git word this world has no answer for panics, so a
// new call is given its answer here before it passes.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_core::Reply;
use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool::{self, Started, Tree};
use l7r_text::layout::Layout;
use serde_json::{json, Value};

use super::super::doors::Doors;
use super::super::{run_by, Done, Found, Words};
use crate::builder_tree::{self, NoPool, Pool};
use crate::world::{coordinator_entry, env, words};

// The commit a hand-in makes there.
pub const SHA: &str = "5ada5ada5ada5ada5ada5ada5ada5ada5ada5ada";
// The clone's HEAD.
pub const HEAD: &str = "4ead4ead4ead4ead4ead4ead4ead4ead4ead4ead";
// What a release says there, and the next dispatch.
pub const FREED: &str = "builder-tree: freed\n";
pub const NEXT: &str = "the next dispatch\n";

// What git and the pool's trees say. A field left at its default says nothing stands, waits or fails.
#[derive(Default)]
pub struct Says {
    // `git status --porcelain -z`, the Rust diff, the stray profile files and the agent files a commit adds.
    pub status: String,
    pub diff: String,
    pub strays: String,
    pub added: String,
    // Why git refuses the commit, cannot read its HEAD, cannot undo it, and cannot name the tree's git directory.
    pub commit: Option<String>,
    pub head: Option<String>,
    pub undo: Option<String>,
    pub git_dir: Option<String>,
    // The refs git will not write, each with its words.
    pub unkept: Vec<(String, String)>,
    // The done commits: the ref, the commit, its subject; and those the clone's HEAD lacks.
    pub dones: Vec<(String, String, String)>,
    pub uncarried: BTreeSet<String>,
    // Why an integrate repair's rest is not all applied, and the commit the tree's base stood at.
    pub unapplied: Option<String>,
    pub base_at: Option<String>,
    // A fix-up's merge owed in the tree, its batch's next fix-up moved on, and a turning back refused.
    pub owed: bool,
    pub moved_on: Option<String>,
    pub back: Option<String>,
    // The builder is one the lane's runner started.
    pub lane_agent: bool,
}

pub struct World {
    _dir: TempDir,
    pub common: PathBuf,
    pub coord: PathBuf,
    pub b1: PathBuf,
    pub says: Rc<RefCell<Says>>,
    acts: Rc<RefCell<Vec<String>>>,
}

// A pool whose tree `b1` is held by 9001's `tasks`.
pub fn world(tag: &str, tasks: &str) -> World {
    let dir = TempDir::new(tag);
    let (common, trees) = (dir.path().join(".git"), dir.path().join(".worktrees"));
    let (coord, b1) = (trees.join("coordinator"), trees.join("b1"));
    for d in [&coord, &b1, &common.join("worktrees/b1")] {
        std::fs::create_dir_all(d).unwrap();
    }
    let held = Tree {
        tree: b1.clone(),
        feature: "9001".to_owned(),
        tasks: tasks.split(',').map(str::to_owned).collect(),
        since: "2026-11-26T12:00:00Z".to_owned(),
    };
    builder_pool::write(&common, &[coordinator_entry(&coord), held]).unwrap();
    World {
        _dir: dir,
        common,
        coord,
        b1,
        says: Rc::default(),
        acts: Rc::default(),
    }
}

impl World {
    pub fn pool(&self) -> Pool {
        Pool {
            common: self.common.clone(),
            layout: Layout::from_common(&self.common),
            clone: self.coord.clone(),
            head: HEAD.to_owned(),
            top: self.b1.clone(),
        }
    }

    // `rel` written in the builder's tree and named by git's status under `xy`.
    pub fn change(&self, xy: &str, rel: &str, text: &str) {
        put(&self.b1, rel, text);
        self.says.borrow_mut().status += &format!("{xy} {rel}\0");
    }

    // `sha` kept at `refname`, its subject `subject`, not in the clone's HEAD.
    pub fn waits(&self, refname: &str, sha: &str, subject: &str) {
        self.carried(refname, sha, subject);
        self.says.borrow_mut().uncarried.insert(sha.to_owned());
    }

    // `sha` kept at `refname`, the clone's HEAD holding it.
    pub fn carried(&self, refname: &str, sha: &str, subject: &str) {
        let done = (refname.to_owned(), sha.to_owned(), subject.to_owned());
        self.says.borrow_mut().dones.push(done);
    }

    // The registry's record that the tree started at `base`.
    pub fn started(&self, base: &str) {
        let at = Started {
            start: "develop".to_owned(),
            base: base.to_owned(),
        };
        builder_pool::set_started(&self.common, &self.b1, &at).unwrap();
    }

    // A line of the pool's log for the builder's tree under its hold `detail`, `more` its other fields.
    pub fn log(&self, event: &str, detail: &str, more: &Value) {
        let mut line = json!({"event": event, "tree": self.b1, "detail": detail});
        let fields = line.as_object_mut().unwrap();
        fields.extend(more.as_object().unwrap().clone());
        builder_tree::log_in(&self.common, &line);
    }

    // The lane's open repair r1 of `tasks`, ejecting `sha`.
    pub fn repair(&self, tasks: &[&str], sha: &str) {
        let lane = self.common.join("l7r-lane");
        let entry = json!({"utc": "2026-12-13T11:14:34Z", "repair": "r1", "feature": "9001-x", "tasks": tasks, "kind": "fix", "ejected": [sha], "batch": "check-1", "why": "red", "units": ["rust/x test"], "attempt": "/c/a.log"});
        let eject = json!({"utc": "2026-12-13T11:14:34Z", "event": "eject", "batch": "check-1", "change": sha, "repair": "r1", "why": "red"});
        put(&lane, "repairs.jsonl", &format!("{entry}\n"));
        put(&lane, "lane.jsonl", &format!("{eject}\n"));
    }

    // The pool's log's last line of `event`.
    pub fn last(&self, event: &str) -> Value {
        let log = std::fs::read_to_string(self.common.join("builder-pool.log")).unwrap_or_default();
        log.lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .rfind(|l| l["event"] == event)
            .unwrap_or_default()
    }

    // The acts asked since the last call, taken out.
    pub fn acts(&self) -> Vec<String> {
        self.acts.take()
    }

    pub fn found(&self, tasks: &str, msg: &str) -> Result<Found, Reply> {
        let args = words(&[tasks, "9001"]);
        super::super::found::found_by(&args, &self.b1, Words::plain(msg, ""), self.doors())
    }

    // `make builder-done T=<tasks> F=9001 MSG=<msg>`.
    pub fn done(&self, tasks: &str, msg: &str) -> Reply {
        self.run(&[tasks, "9001"], msg, "")
    }

    pub fn run(&self, args: &[&str], msg: &str, guard: &str) -> Reply {
        run_by(
            &words(args),
            &self.b1,
            Words::plain(msg, guard),
            self.doors(),
        )
    }

    // `said` a refusal holding `why`, nothing done: no act, no `done` line, the tree still held.
    pub fn refused(&self, said: &Reply, why: &str) {
        assert_eq!(
            (said.code, said.stdout.as_str()),
            (2, ""),
            "{}",
            said.stderr
        );
        assert!(said.stderr.contains(why), "{}", said.stderr);
        assert_eq!(self.acts(), Vec::<String>::new());
        assert_eq!(self.last("done"), Value::Null);
    }

    pub fn doors(&self) -> Doors {
        let pool = self.pool();
        let at = env(&self.common);
        let git_dir = self.common.join("worktrees/b1");
        let (says, acts) = (|| self.says.clone(), || self.acts.clone());
        let act = |acts: Rc<RefCell<Vec<String>>>, a: String| acts.borrow_mut().push(a);
        let freed = |acts: Rc<RefCell<Vec<String>>>, what: &'static str| {
            move |tasks: &[String], feature: &str| {
                act(
                    acts.clone(),
                    format!("{what} {feature} {}", tasks.join(",")),
                );
                reply(FREED, 0)
            }
        };
        let (release, merge) = (freed(acts(), "release"), freed(acts(), "release-merge"));
        let (w, wa, e) = (says(), acts(), says());
        let (g, ga, gd, d, u, un, b, o, m, t, da) = (
            says(),
            acts(),
            says(),
            says(),
            says(),
            says(),
            says(),
            says(),
            says(),
            says(),
            acts(),
        );
        Doors {
            env: Box::new(move || {
                let mut at = at.clone();
                at.lane_agent = e.borrow().lane_agent;
                at
            }),
            git: Box::new(move |_, args| answer(&g.borrow(), &ga, args)),
            pool: Box::new(move |_| {
                Ok(Pool {
                    common: pool.common.clone(),
                    layout: Layout::from_common(&pool.common),
                    clone: pool.clone.clone(),
                    head: pool.head.clone(),
                    top: pool.top.clone(),
                })
            }),
            git_dir: Box::new(move |_| {
                gd.borrow().git_dir.clone().map_or(Ok(git_dir.clone()), Err)
            }),
            dones: Box::new(move |_| Ok(d.borrow().dones.iter().flat_map(done_of).collect())),
            uncarried: Box::new(move |_, _| u.borrow().uncarried.clone()),
            unapplied: Box::new(move |_, _| un.borrow().unapplied.clone()),
            base_at: Box::new(move |_, _| b.borrow().base_at.clone()),
            delete: Box::new(move |_, name, sha| act(da.clone(), format!("delete {name} {sha}"))),
            release: Box::new(move |_, (tasks, feature), _| release(tasks, feature)),
            release_merge: Box::new(move |_, _, (tasks, feature), _| merge(tasks, feature)),
            turn_back: Box::new(move |_, _, _| {
                t.borrow()
                    .back
                    .clone()
                    .map_or_else(|| Ok(reply(FREED, 0)), Err)
            }),
            wait: Box::new(move |_, (held, since), _| {
                act(wa.clone(), format!("wait {} {since}", held.holder()));
                let kept = |()| ("its work kept".to_owned(), reply(FREED, 0));
                w.borrow().back.clone().map_or(Ok(()), Err).map(kept)
            }),
            owed: Box::new(move |_| o.borrow().owed),
            moved_on: Box::new(move |_, _, _| {
                m.borrow().moved_on.as_ref().map(|why| reply(why, 2))
            }),
            next: Box::new(|_, _| NEXT.to_owned()),
            off_staging: Box::new(|_| "off staging\n".to_owned()),
        }
    }
}

fn reply(out: &str, code: i32) -> Reply {
    crate::reply(out.to_owned(), String::new(), code)
}

// A ref's done commit under each name the ref stands for, as `dones` reads it.
fn done_of((refname, sha, subject): &(String, String, String)) -> Vec<Done> {
    l7r_lane_facts::ref_names::names(refname)
        .into_iter()
        .map(|name| Done {
            name,
            refname: refname.clone(),
            sha: sha.clone(),
            key: format!("1\t{subject}"),
        })
        .collect()
}

// Git's answer to `args`, an act kept in `acts` with the message a commit was given.
fn answer(s: &Says, acts: &RefCell<Vec<String>>, args: &[&str]) -> (bool, String, String) {
    let yes = |out: &str| (true, out.to_owned(), String::new());
    let or = |why: &Option<String>, out: &str| {
        why.as_ref()
            .map_or_else(|| yes(out), |w| (false, String::new(), w.clone()))
    };
    match args[0] {
        "status" => return yes(&s.status),
        "diff" => return yes(&s.diff),
        "ls-files" => return yes(&s.strays),
        "diff-tree" => return yes(&s.added),
        "rev-parse" => return or(&s.head, &format!("{SHA}\n")),
        "add" | "commit" | "reset" | "update-ref" => {}
        other => panic!("a git word this world has no answer for: {other}"),
    }
    let message = args.iter().position(|a| *a == "-F").map(|i| args[i + 1]);
    acts.borrow_mut().push(message.map_or_else(
        || args.join(" "),
        |at| format!("commit {}", std::fs::read_to_string(Path::new(at)).unwrap()),
    ));
    match args {
        ["commit", ..] => or(&s.commit, ""),
        ["reset", "-q", "--soft", ..] => or(&s.undo, ""),
        ["update-ref", name, ..] => {
            let why = s.unkept.iter().find(|(n, _)| n == name);
            or(&why.map(|(_, why)| why.clone()), "")
        }
        _ => yes(""),
    }
}

// The world with no pool at all: the module's refusal where the directory is in no repository.
pub fn outside(w: &World) -> Reply {
    let doors = Doors {
        pool: Box::new(|_| Err(NoPool::NotARepo)),
        ..w.doors()
    };
    run_by(
        &words(&["T01", "9001"]),
        &w.common,
        Words::plain("m", ""),
        doors,
    )
}
