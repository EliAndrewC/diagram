// The ground of the step's world (`lane_snapshot/src/run/tests/world.rs`) in this crate: the git in memory, with no `git` started. What
// the recipes of the tests' Makefiles do, which a real `make` would do with a `git` of its own, is done here in Rust, by the same
// files of the common directory. One `make` is started all the same: the gate of `stream.rs` that is read while it runs, whose recipe
// asks git nothing.
// PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started, TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few

use std::any::Any;
use std::fmt::Write as _;
use std::fs::{read_to_string, File};
use std::io::Write as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::now_stamp;
use karo_gate_core::ci::fixtures::{git, scratch};
use karo_gate_task_tree::told;
use karo_os::os_lock::{asked, LOCK_EX, LOCK_NB};
use karo_os::spawn::answering;
use karo_os::tempdir::TempDir;

// The world's directory, and the git it is answered by, which its drop puts back.
pub(super) fn ground(tag: &str) -> (TempDir, Box<dyn Any>) {
    let told = told::dir(&format!("{tag}-told"));
    // the kernel's own locks, which start nothing: a landing is asked whether its tree is held
    told.real_locks();
    let own = answering(None).unwrap();
    answering(Some(Rc::new(move |cmd: &Command, input: &str| {
        if cmd.get_program() != "make" {
            return own(cmd, input);
        }
        Make::of(cmd).answer()
    })));
    (scratch(tag), Box::new(told))
}

// One `make <target>` of a tree, and what it has printed.
struct Make<'a> {
    cmd: &'a Command,
    tree: &'a Path,
    common: PathBuf,
    out: String,
    err: String,
}

// A recipe's end: `Err` where a line of it failed, which ends it there.
type Ran = Result<(), ()>;

impl<'a> Make<'a> {
    fn of(cmd: &'a Command) -> Self {
        let tree = cmd.get_current_dir().unwrap();
        let common = git(
            tree,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        );
        Self {
            cmd,
            tree,
            common: common.into(),
            out: String::new(),
            err: String::new(),
        }
    }

    // What the Makefile does for the target asked: none where the gate is to run, to be read as it does (`stream.rs`). A target that no
    // test here meets stops the test.
    fn answer(mut self) -> Option<Output> {
        let target = self.cmd.get_args().nth(1).unwrap().to_string_lossy();
        let ran = match &*target {
            "done" if self.here("stream-red") && !self.holds("fixed.txt") => return None,
            "carry" => self.carry(),
            "land" => self.land(),
            "done" => self.done(),
            "lint-fix" => self.lint_fix(),
            "rust-recheck" => self.failing(!self.holds("lib/two/fixed.rs"), ""),
            "rust-test" => self.failing(self.here("host"), ""),
            // asked by the correctness tier what it would run, a target no Makefile of these tests holds
            "check-tier" => self.failing(true, ""),
            other => panic!("the world in memory has no `make {other}`"),
        };
        // a failed recipe is make's exit 2
        let code = if ran.is_ok() { 0 } else { 2 << 8 };
        Some(Output {
            status: ExitStatus::from_raw(code),
            stdout: self.out.into_bytes(),
            stderr: self.err.into_bytes(),
        })
    }

    // The value of the command's word `<key>=`, empty where it has none.
    fn word(&self, key: &str) -> String {
        let words = self.cmd.get_args().map(|a| a.to_string_lossy());
        let mut own =
            words.filter_map(|w| Some(w.strip_prefix(key)?.strip_prefix('=')?.to_owned()));
        own.next().unwrap_or_default()
    }

    // The value its environment is given for `key`, empty where it is given none.
    fn env(&self, key: &str) -> String {
        let own = self.cmd.get_envs().find(|(k, _)| *k == key);
        own.and_then(|(_, v)| v)
            .map_or_else(String::new, |v| v.to_string_lossy().into_owned())
    }

    // Whether the common directory holds `file`.
    fn here(&self, file: &str) -> bool {
        self.common.join(file).exists()
    }

    // Whether the tree holds `file`.
    fn holds(&self, file: &str) -> bool {
        self.tree.join(file).is_file()
    }

    // `line` added to the common directory's `file`.
    fn kept(&self, file: &str, line: &str) {
        let at = self.common.join(file);
        let mut to = File::options().create(true).append(true).open(at).unwrap();
        writeln!(to, "{line}").unwrap();
    }

    // The recipe ended with `said` printed, where `red`.
    fn failing(&mut self, red: bool, said: &str) -> Ran {
        if red {
            self.out.push_str(said);
            return Err(());
        }
        Ok(())
    }

    // `CARRY_LINES`, then a cherry-pick.
    fn carry(&mut self) -> Ran {
        let commit = self.word("COMMIT");
        if self.here(&format!("carry-refused-{commit}")) {
            let at = self.tree.display();
            self.err = format!("carry: refused - nothing carried; {at} holds unfinished work:\n");
            return Err(());
        }
        let mut pick = Command::new("git");
        pick.arg("-C").arg(self.tree).args(["cherry-pick", &commit]);
        let picked = karo_gate_core::spawn::output(&mut pick).unwrap();
        self.out = String::from_utf8(picked.stdout).unwrap();
        self.err = String::from_utf8(picked.stderr).unwrap();
        picked.status.success().then_some(()).ok_or(())
    }

    // `make land`: what it was told, its first pass alone where asked for, else the reds it is given and the push.
    fn land(&mut self) -> Ran {
        // the files of `world.rs`'s Makefile that none of these tests writes: a test that does is stopped, not passed over
        let unmet = ["kill", "red", "refuse"].into_iter().find(|f| self.here(f));
        assert_eq!(unmet, None);
        self.kept("told", &self.env("KARO_LANE_ATTEMPT"));
        self.bad()?;
        if !self.env("KARO_LAND_FIRST_PASS").is_empty() {
            self.kept("first-passes", &self.word("T"));
            return self.refused();
        }
        self.gated("land")?;
        self.probed();
        self.refused()?;
        self.phases()?;
        if self.here("push-fail") {
            "land: the push failed (exit 1) - its ticks reverted\n".clone_into(&mut self.err);
            return Err(());
        }
        git(self.tree, &["push", "-q", "origin", "HEAD:main"]);
        Ok(())
    }

    // `make done`: refused once by the gate lock (`BUSY` of `placed.rs`), else its reds.
    fn done(&mut self) -> Ran {
        let busy = self.common.join("busy");
        if let Ok(said) = read_to_string(&busy) {
            std::fs::remove_file(busy).unwrap();
            return self.failing(true, &said);
        }
        self.bad()?;
        self.gated("done")
    }

    // `BAD` and `OWN` of `placed.rs`: a path the tree is red for, and the coverage of the fix-up's own file.
    fn bad(&mut self) -> Ran {
        let paths = read_to_string(self.common.join("bad")).unwrap_or_default();
        if let Some(p) = paths.split_whitespace().find(|p| self.holds(p)) {
            let said = format!("bad: {p}\nthread 'bad' panicked at gate/bad/src/lib.rs:1:1:\n");
            return self.failing(true, &said);
        }
        let own = ["mend.txt", "g.txt"].into_iter().find(|f| self.holds(f));
        let red = self.here("own") && self.holds("g.txt");
        let file = own.unwrap_or_default();
        self.failing(red, &format!("{file} - lines no test reaches: 3\n"))
    }

    // `TOLD` of `review.rs`, the `gap` of `fixup.rs` the same: what each gate was told, and its red till the fix-up's file stands.
    fn gated(&mut self, target: &str) -> Ran {
        let (attempt, across) = (self.env("KARO_LANE_ATTEMPT"), self.env("KARO_KEPT_ACROSS"));
        self.kept("gates", &format!("{target}|{attempt}|{across}"));
        let gap = read_to_string(self.common.join("gap"));
        let red = gap.is_ok() && !self.holds("fixed.txt");
        self.failing(red, &gap.unwrap_or_default())
    }

    // `PROBE_LINES`: whether the lane's tree's lock is held while the landing runs, and its holder's words.
    fn probed(&self) {
        if self.here("probe-lock") {
            let lock = self.common.join("land-alone.lock");
            let words = read_to_string(&lock).unwrap();
            let free = asked(&File::open(lock).unwrap(), LOCK_EX | LOCK_NB).unwrap();
            let state = if free { "free" } else { "held" };
            std::fs::write(self.common.join("probed"), format!("{state}\n{words}")).unwrap();
        }
    }

    // The refusal the tree itself holds, its text printed.
    fn refused(&mut self) -> Ran {
        let refusal = read_to_string(self.tree.join(super::unowned::PART));
        self.failing(refusal.is_ok(), &refusal.unwrap_or_default())
    }

    // `RED_LINES`: the line of each task's `phase-<task>` file written to the feature's event log, stamped now and in this tree.
    fn phases(&mut self) -> Ran {
        let mut lines = String::new();
        for t in self.word("T").split_whitespace() {
            if let Ok(line) = read_to_string(self.common.join(format!("phase-{t}"))) {
                let at = self.tree.to_string_lossy();
                let line = line.replace("@TREE@", &at);
                lines += &line.replace("@T@", &now_stamp(SystemTime::now()));
            }
        }
        if !lines.is_empty() {
            let file = format!("karo-events/{}.jsonl", self.env("SPECIFY_FEATURE"));
            std::fs::create_dir_all(self.common.join("karo-events")).unwrap();
            self.kept(&file, lines.trim_end());
        }
        self.failing(!lines.is_empty(), "")
    }

    // `make lint-fix` of `stream.rs`: a line added to the crate's `a.txt`.
    fn lint_fix(&self) -> Ran {
        let file = self.tree.join(self.word("CRATE")).join("a.txt");
        let mut text = read_to_string(&file).unwrap();
        writeln!(text, "linted").unwrap();
        std::fs::write(file, text).unwrap();
        Ok(())
    }
}
