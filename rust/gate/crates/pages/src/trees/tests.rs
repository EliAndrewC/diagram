// The research queues' trees: each queue in a tree of its own, taken and given back by its runner's mark, no more at once than the knob
// says, over real repositories and a fake process table.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put, scratch};
use l7r_text::builder_pool::{write, Tree, COORDINATOR};

use super::{idle_cli, next, take_cli, World};

mod claims;
mod stops;

struct Site {
    dir: l7r_os::tempdir::TempDir,
    main: PathBuf,
}

impl Site {
    // A checkout of the develop branch layout at one commit, `staging` there, its coordinator's directory registered.
    fn new(tag: &str) -> Self {
        let dir = scratch(tag);
        let main = std::fs::canonicalize(&*dir).unwrap().join("repo");
        put(&main, "page.html", "one\n");
        put(&main, ".gitignore", ".worktrees/\n");
        // held in memory, the files on disk
        l7r_os::testkit::git::run(&main.to_string_lossy(), &["init", "-q"]);
        git(&main, &["add", "-A"]);
        git(&main, &["commit", "-qm", "base"]);
        git(&main, &["branch", "staging"]);
        let coordinator = Tree {
            tree: main.join(".worktrees").join(COORDINATOR),
            feature: String::new(),
            tasks: vec![COORDINATOR.to_owned()],
            since: String::new(),
        };
        write(&main.join(".git"), &[coordinator]).unwrap();
        Self { dir, main }
    }

    fn tree(&self, name: &str) -> PathBuf {
        self.main.join(".worktrees").join(name)
    }

    // The tree taken for `briefs` of no task, or the refusal; then what stderr says.
    fn take(&self, briefs: &[&str]) -> (Result<String, i32>, String) {
        self.asks(&[&["--tasks", "none: a test of the trees"][..], briefs].concat())
    }

    // A session `sid` that ran in `name`: its transcript.
    fn ran_in(&self, name: &str, sid: &str) {
        let project = self.tree(name).to_string_lossy().replace(['/', '.'], "-");
        put(
            &self.dir,
            &format!(".claude/projects/{project}/{sid}.jsonl"),
            "",
        );
    }

    // The answer to `args`.
    fn asks(&self, args: &[&str]) -> (Result<String, i32>, String) {
        let briefs: Vec<String> = args.iter().map(|b| (*b).to_owned()).collect();
        let r = take_cli(&self.world(), &briefs);
        let name = r.stdout.trim_end().rsplit('/').next().unwrap_or_default();
        let got = if r.code == 0 {
            Ok(name.to_owned())
        } else {
            Err(r.code)
        };
        (got, r.stderr)
    }

    fn world(&self) -> World<'_> {
        World {
            cwd: &self.main,
            proc: &self.dir,
            home: &self.dir,
        }
    }

    // A queue running in `name`: its runner's mark, and its process as `/proc` shows it. Ended by [`Site::ended`].
    fn runs(&self, name: &str, pid: u32) {
        let mark = l7r_gate_core::page_queue::marker(&self.tree(name));
        std::fs::write(mark, format!("{pid} /run-{pid}.log\n")).unwrap();
        put(
            &self.dir,
            &format!("{pid}/cmdline"),
            &format!("gate\0/run-{pid}.log\0"),
        );
    }

    fn ended(&self, pid: u32) {
        std::fs::remove_dir_all(self.dir.join(pid.to_string())).unwrap();
    }

    fn record(&self, count: &str) {
        put(
            &self.tree(COORDINATOR),
            "docs/settings/switches.json",
            &format!(r#"{{"research-trees": {{"state": "{count}"}}}}"#),
        );
    }
}

fn commit(tree: &Path, text: &str) {
    put(tree, "page.html", text);
    git(tree, &["commit", "-qam", "a page"]);
}

fn head(tree: &Path) -> String {
    super::git(tree, &["rev-parse", "HEAD"]).unwrap()
}

#[test]
fn each_queue_at_once_takes_a_tree_of_its_own_up_to_the_count() {
    let s = Site::new("trees-count");
    let (got, said) = s.take(&["a.md"]);
    assert_eq!(got.as_deref(), Ok("pages"), "{said}");
    assert!(said.contains("made ") && said.ends_with("pages, a further research tree\n"));
    s.runs("pages", 1);
    assert_eq!(s.take(&[]).0.as_deref(), Ok("pages2"));
    s.runs("pages2", 2);
    assert_eq!(s.take(&[]).0.as_deref(), Ok("pages3"));
    s.runs("pages3", 3);
    // the count reached: refused, each queue named; a runner gone, however it went, has given its tree back
    let (got, said) = s.take(&[]);
    assert_eq!(got, Err(2));
    assert!(said.contains("3 research queue(s) run at once"), "{said}");
    assert!(said.contains("pages2 (pid 2, its run log /run-2.log); "));
    s.ended(2);
    assert_eq!(s.take(&[]), (Ok("pages2".to_owned()), String::new()));
    // a count lowered under the queues running starts no other
    s.record("2");
    assert_eq!(s.take(&[]).0, Err(2));
    // the idle ones, for the filing by hand
    let idle = idle_cli(&s.world());
    assert_eq!(idle.stdout, format!("{}\n", s.tree("pages2").display()));
    assert_eq!(idle.stderr.lines().count(), 2, "{}", idle.stderr);
    s.runs("pages2", 2);
    assert_eq!(idle_cli(&s.world()).code, 2);
}

// The tree the lane's runner names for a task: an idle one whose work is filed, else one not made yet within the count, else none.
#[test]
fn the_next_tree_is_an_idle_filed_one_then_one_not_made_yet() {
    let s = Site::new("trees-next");
    let layout = l7r_text::layout::Layout::of(&s.main).unwrap();
    let named = || next(&layout, 2, &s.dir);
    assert_eq!(named(), Some(s.tree("pages")));
    let _ = s.take(&[]);
    assert_eq!(named(), Some(s.tree("pages")));
    commit(&s.tree("pages"), "a session's\n");
    assert_eq!(named(), Some(s.tree("pages2")));
    s.record("2");
    let _ = s.take(&[]);
    s.runs("pages2", 1);
    assert_eq!(named(), None);
}

#[test]
fn a_tree_taken_starts_from_staging_and_one_with_unfiled_work_is_the_last_choice() {
    let s = Site::new("trees-staging");
    s.record("2");
    let _ = s.take(&[]);
    let pages = s.tree("pages");
    commit(&s.main, "two\n");
    git(&s.main, &["branch", "-f", "staging", "HEAD"]);
    assert_eq!(s.take(&[]), (Ok("pages".to_owned()), String::new()));
    assert_eq!(head(&pages), head(&s.main));
    // work not on staging: a fresh tree is made before that one is taken, and it is taken once no other is left
    commit(&pages, "a session's\n");
    assert_eq!(s.take(&[]).0.as_deref(), Ok("pages2"));
    s.runs("pages2", 2);
    let (got, said) = s.take(&[]);
    assert_eq!(got.as_deref(), Ok("pages"));
    assert!(said.contains("still holds work its last queue left unfiled"));
    assert_ne!(head(&pages), head(&s.main));
    // a changed file not committed is work too
    s.ended(2);
    put(&s.tree("pages2"), "page.html", "mid-session\n");
    assert!(s.take(&[]).1.contains("still holds work"));
}

#[test]
fn a_tree_git_cannot_bring_to_staging_is_taken_as_it_stands_and_said() {
    let s = Site::new("trees-in-the-way");
    let _ = s.take(&[]);
    put(&s.tree("pages"), "new.html", "a draft\n");
    put(&s.main, "new.html", "the page\n");
    git(&s.main, &["add", "new.html"]);
    git(&s.main, &["commit", "-qm", "new"]);
    git(&s.main, &["branch", "-f", "staging", "HEAD"]);
    let (got, said) = s.take(&[]);
    assert_eq!(got.as_deref(), Ok("pages"));
    let stays = said.contains("stays at its own commit, behind staging");
    assert!(stays, "{said}");
}

#[test]
fn a_resumed_session_goes_back_to_the_tree_it_ran_in() {
    let s = Site::new("trees-resume");
    let _ = s.take(&[]);
    s.runs("pages", 1);
    let _ = s.take(&[]);
    s.ended(1);
    s.ran_in("pages2", "sid-9");
    let brief = "resume:sid-9:/b.md";
    assert_eq!(s.take(&["a.md", brief]).0.as_deref(), Ok("pages2"));
    // a session no tree holds is a queue like any other
    assert_eq!(s.take(&["resume:sid-0:/b.md"]).0.as_deref(), Ok("pages"));
    s.runs("pages2", 2);
    let (got, said) = s.take(&[brief]);
    assert_eq!(got, Err(2));
    assert!(said.contains("session sid-9 ran in "), "{said}");
}

#[test]
fn a_repository_with_no_staging_makes_its_tree_at_head_and_none_is_refused() {
    let s = Site::new("trees-no-staging");
    git(&s.main, &["update-ref", "-d", "refs/heads/staging"]);
    assert_eq!(s.take(&[]).0.as_deref(), Ok("pages"));
    assert_eq!(s.take(&[]), (Ok("pages".to_owned()), String::new()));
    let nowhere = World {
        cwd: Path::new("/"),
        proc: &s.dir,
        home: &s.dir,
    };
    let none = ["--tasks", "none: a test of the trees"].map(str::to_owned);
    assert!(take_cli(&nowhere, &none).stderr.contains("no git tree"));
    assert_eq!(idle_cli(&nowhere).code, 2);
}

// A start that names its tree gets that one, unfiled work and all, or is refused; and a tree where a session stands that no queue started
// is at work: never handed out, and counted.
#[test]
fn a_tree_named_is_the_one_taken_and_one_a_session_stands_in_is_at_work() {
    let s = Site::new("trees-named");
    s.record("2");
    assert_eq!(
        s.take(&["--tree", "pages2", "a.md"]).0.as_deref(),
        Ok("pages2")
    );
    commit(&s.tree("pages2"), "a session's\n");
    let _ = s.take(&["--tree", "pages"]);
    let (got, said) = s.take(&["--tree", "pages2"]);
    assert_eq!(got.as_deref(), Ok("pages2"));
    assert!(said.contains("still holds work"), "{said}");
    put(&s.dir, "7/comm", "claude\n");
    std::os::unix::fs::symlink(s.tree("pages2"), s.dir.join("7/cwd")).unwrap();
    let (got, said) = s.take(&["--tree", "pages2"]);
    assert_eq!(got, Err(2));
    assert!(said.contains("the pages tree it names"), "{said}");
    assert_eq!(s.take(&[]).0.as_deref(), Ok("pages"));
    s.runs("pages", 1);
    let (got, said) = s.take(&[]);
    assert_eq!(got, Err(2));
    assert!(said.contains("pages2 (a session stands in it)"), "{said}");
}

// Catches a session resumed past the count, its own tree idle, while every place is filled.
#[test]
fn a_resumed_session_is_held_to_the_count_too() {
    let s = Site::new("trees-resume-count");
    s.record("1");
    assert_eq!(s.take(&[]).0.as_deref(), Ok("pages"));
    s.ran_in("pages", "s-1");
    s.record("2");
    s.runs("pages", 1);
    assert_eq!(s.take(&[]).0.as_deref(), Ok("pages2"));
    s.ended(1);
    s.runs("pages2", 2);
    let resume = ["resume:s-1:a.md"];
    assert_eq!(s.take(&resume).0.as_deref(), Ok("pages"));
    s.record("1");
    let (got, said) = s.take(&resume);
    assert_eq!(got, Err(2), "{said}");
    assert!(said.contains("1 research queue(s) run at once"), "{said}");
}
