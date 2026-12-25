// The tests' world: a repository that holds the research crate's test record under `research/`, an archive with a local bare repository
// for its remote (never GitHub), the GM's downloads in `<d>/gm`, and a browser that answers from tables. The repository is laid out as
// the coordinator's tree of a main checkout is, at `<d>/m/.worktrees/c`, so that the archive's home is found at `<d>/m/.tooling` with no
// variable set.
//
// No git runs for it: its repositories are held in memory.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::tempdir::TempDir;

use crate::fetch::{Client, Fetched};
use crate::store::Archive;

// A minimal PDF whose text `pdftotext` reads as `Hello PDF`.
pub const PDF: &[u8] = b"%PDF-1.4\n1 0 obj <</Type/Catalog/Pages 2 0 R>> endobj\n2 0 obj <</Type/Pages/Kids[3 0 R]/Count 1>> endobj\n\
3 0 obj <</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>> endobj\n\
4 0 obj <</Length 41>> stream\nBT /F1 12 Tf 20 100 Td (Hello PDF) Tj ET\nendstream endobj\n\
5 0 obj <</Type/Font/Subtype/Type1/BaseFont/Helvetica>> endobj\ntrailer <</Root 1 0 R>>\n%%EOF\n";

// A browser that answers from tables: a [`Fetched`] for each request, where a URL in no table is dead, and what each render shows.
#[derive(Default)]
pub struct Fake {
    pub gets: HashMap<String, Fetched>,
    pub renders: HashMap<String, (String, String)>,
    pub asked: Vec<String>,
}

impl Fake {
    pub fn serve(&mut self, url: &str, status: i64, content_type: &str, body: &[u8]) {
        self.gets.insert(
            url.to_owned(),
            Fetched {
                url: url.to_owned(),
                status: Some(status),
                final_url: url.to_owned(),
                content_type: content_type.to_owned(),
                body: body.to_vec(),
                ..Fetched::default()
            },
        );
    }
}

impl Client for Fake {
    fn get(&mut self, url: &str) -> Fetched {
        self.asked.push(format!("get {url}"));
        self.gets
            .get(url)
            .cloned()
            .unwrap_or_else(|| Fetched::failed(url, "APIRequestContext.get: connect ECONNREFUSED"))
    }

    fn render(&mut self, url: &str) -> (String, String) {
        self.asked.push(format!("render {url}"));
        self.renders.get(url).cloned().unwrap_or_default()
    }
}

// A browser's start, as the lanes take it.
type Start = dyn Fn(&Path) -> crate::Result<Box<dyn Client>> + Sync;

// Makes `tree` the coordinator's tree of the main checkout `m`, as the layout resolver reads one: its `.git` is a file that names
// `<m>/.git/worktrees/<name>`, the `commondir` there names `<m>/.git`, and the registry in that names the tree as the coordinator's.
// These files are written by hand and not by `git worktree add`, which would cost time: no test uses the tree as a repository.
fn tree_of(m: &Path, tree: &Path) {
    let name = tree.file_name().unwrap();
    let own = m.join(".git/worktrees").join(name);
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
    let entry = l7r_base::builder_pool::Tree {
        tree: tree.to_path_buf(),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&m.join(".git"), &[entry]).unwrap();
}

// The output of `git` in `dir`.
//
// # Panics
// git fails.
#[cfg_attr(
    not(test),
    expect(
        clippy::must_use_candidate,
        reason = "its output read where a test wants it, its run where it does not"
    )
)]
pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = l7r_base::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).unwrap();
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

pub struct World {
    pub dir: TempDir,
    pub root: PathBuf,
    pub home: PathBuf,
    pub remote: PathBuf,
    pub gm: PathBuf,
}

impl World {
    // A new world, its working copy tracking a bare remote with one commit.
    //
    // Both repositories are held in memory (`l7r_base::testkit::git`), their files on disk, so no git runs. A lane, which is a thread of
    // its own, is given them by the browser's start ([`World::joined`]).
    //
    // # Panics
    // The world cannot be made.
    #[must_use]
    pub fn new(tag: &str) -> Self {
        let dir = TempDir::new(&format!("archive-{tag}"));
        let root = dir.path().join("m/.worktrees/c");
        for (rel, text) in l7r_gate_research::fixture::FILES {
            l7r_gate_research::fixture::put(&root.join("research"), rel, text);
        }
        tree_of(&dir.path().join("m"), &root);
        let home = dir.path().join("m/.tooling");
        let remote = dir.path().join("remote.git");
        let wc = home.join("source-archive");
        for (at, how) in [(&remote, "--bare"), (&wc, "-q")] {
            std::fs::create_dir_all(at).unwrap();
            let made = l7r_base::testkit::git::run(
                &at.to_string_lossy(),
                &["init", "-q", how, "-b", "main"],
            );
            assert_eq!(made.code, 0);
        }
        std::fs::write(wc.join("README"), "seed\n").unwrap();
        for step in [
            &["config", "user.name", "diagram source archive"][..],
            &["config", "user.email", "noreply@anthropic.com"],
            &["remote", "add", "origin", remote.to_str().unwrap()],
            &["add", "-A"],
            &["commit", "-q", "-m", "seed"],
            &["push", "-q", "origin", "HEAD:main"],
        ] {
            git(&wc, step);
        }
        let gm = dir.path().join("gm");
        std::fs::create_dir_all(&gm).unwrap();
        Self {
            dir,
            root,
            home,
            remote,
            gm,
        }
    }

    // The store over this world's working copy, remote and GM's folder, with the process's environment.
    #[must_use]
    pub fn store(&self) -> Archive {
        let mut a = Archive::new(&self.home, None);
        a.remote = self.remote.to_string_lossy().into_owned();
        a.gm.clone_from(&self.gm);
        a
    }

    // `start` as a lane's thread calls it first: the thread is given this one's repositories, then the browser starts.
    pub fn joined<'a>(
        &self,
        start: &'a Start,
    ) -> impl Fn(&Path) -> crate::Result<Box<dyn Client>> + Sync + 'a {
        let share = l7r_base::testkit::git::sharing();
        move |root| {
            share();
            start(root)
        }
    }

    #[must_use]
    pub fn research(&self) -> PathBuf {
        self.root.join("research")
    }

    // The repository's whole tree committed, in a repository made at the first call; the commit's id.
    pub fn commit(&self, said: &str) -> String {
        if !self.root.join(".git").is_dir() {
            std::fs::remove_file(self.root.join(".git")).unwrap();
            let at = self.root.to_string_lossy();
            let made = l7r_base::testkit::git::run(&at, &["init", "-q", "-b", "main"]);
            assert_eq!(made.code, 0);
            git(&self.root, &["config", "user.name", "a run"]);
            git(&self.root, &["config", "user.email", "run@example.org"]);
        }
        git(&self.root, &["add", "-A"]);
        git(&self.root, &["commit", "-q", "-m", said]);
        git(&self.root, &["rev-parse", "HEAD"]).trim().to_owned()
    }

    // The archive's commit subjects, newest first.
    pub fn subjects(&self) -> Vec<String> {
        git(&self.home.join("source-archive"), &["log", "--format=%s"])
            .lines()
            .map(str::to_owned)
            .collect()
    }
}
