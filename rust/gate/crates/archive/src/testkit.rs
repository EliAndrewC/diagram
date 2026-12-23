// The tests' world: a repository that holds the research crate's test record under `research/`, an archive with a local bare repository
// for its remote (never GitHub), the GM's downloads in `<d>/gm`, and a browser that answers from tables. The repository is laid out as
// the coordinator's tree of a main checkout is, at `<d>/m/.worktrees/c`, so that the archive's home is found at `<d>/m/.tooling` with no
// variable set.
//
// A test may take a tenth of a second, and much of this file is as it is to spare git runs.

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

// Turns off git's upkeep: git starts `git maintenance run --auto` after each commit, which took 2.5 ms of a 6 ms commit, and a test's
// archive never grows to need it.
const QUIET: &str = "[gc]\n\tauto = 0\n[maintenance]\n\tauto = false\n";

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

// Copies every file under `from` to the same place under `to`.
fn copy_objects(from: &Path, to: &Path) {
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let (src, dest) = (entry.path(), to.join(entry.file_name()));
        if src.is_dir() {
            std::fs::create_dir_all(&dest).unwrap();
            copy_objects(&src, &dest);
        } else {
            std::fs::copy(&src, &dest).unwrap();
        }
    }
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
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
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
    // The working copy is left as `git clone` leaves one: `origin` is the remote, `main` tracks `origin/main`, and the committer is set.
    // But it is made by `git init`, a config written here, a commit, and a push done by hand. That is four git runs, where cloning a
    // seed, pushing it and cloning again takes twelve, about 65 ms. `Archive::ensure`'s own tests do clone.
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
        git(
            dir.path(),
            &[
                "init",
                "-q",
                "--bare",
                "-b",
                "main",
                remote.to_str().unwrap(),
            ],
        );
        git(
            dir.path(),
            &["init", "-q", "-b", "main", wc.to_str().unwrap()],
        );
        let config = wc.join(".git/config");
        let text = std::fs::read_to_string(&config).unwrap();
        let text = format!(
            "{text}[remote \"origin\"]\n\turl = {}\n\tfetch = +refs/heads/*:refs/remotes/origin/*\n[branch \"main\"]\n\tremote = origin\n\
             \tmerge = refs/heads/main\n[user]\n\tname = diagram source archive\n\temail = noreply@anthropic.com\n{QUIET}",
            remote.display()
        );
        std::fs::write(&config, text).unwrap();
        std::fs::write(wc.join("README"), "seed\n").unwrap();
        git(&wc, &["add", "-A"]);
        git(&wc, &["commit", "-q", "-m", "seed"]);
        // the push of the seed, done by hand: its objects copied to the remote and both refs written. A real push takes 15 ms, and the
        // tests of pushing do their own
        copy_objects(&wc.join(".git/objects"), &remote.join("objects"));
        let head = std::fs::read_to_string(wc.join(".git/refs/heads/main")).unwrap();
        std::fs::write(remote.join("refs/heads/main"), &head).unwrap();
        let tracking = wc.join(".git/refs/remotes/origin");
        std::fs::create_dir_all(&tracking).unwrap();
        std::fs::write(tracking.join("main"), &head).unwrap();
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

    #[must_use]
    pub fn research(&self) -> PathBuf {
        self.root.join("research")
    }

    // The archive's commit subjects, newest first.
    pub fn subjects(&self) -> Vec<String> {
        git(&self.home.join("source-archive"), &["log", "--format=%s"])
            .lines()
            .map(str::to_owned)
            .collect()
    }
}
