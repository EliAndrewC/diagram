// A record on a scratch git repository, for the tests of the record's tools: the questions, a write-up and the pop-ups. A fixture
// that cannot be made panics, which fails the test that asked for it.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use crate::ci::fixtures::kept::Kept;

#[expect(
    clippy::must_use_candidate,
    reason = "a fixture runs git for what it does; most callers drop what it printed"
)]
pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = crate::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).unwrap();
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

pub fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

#[expect(
    clippy::must_use_candidate,
    reason = "a fixture commits for what it does; most callers drop the commit it names"
)]
pub fn commit(root: &Path, msg: &str) -> String {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", msg, "--allow-empty"]);
    git(root, &["rev-parse", "HEAD"])
}

// The map data's folder of `root` put where a revision from before its move holds it, and committed: the commit. A test of that time
// starts here, and [`move_map_data`] brings the folder back.
pub fn before_the_move(root: &Path) -> String {
    let old = root.join(old_name());
    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    std::fs::rename(root.join(l7r_text::map_data::DIR), old).unwrap();
    commit(root, "the map data where it was")
}

// The folder [`before_the_move`] put at its old place, moved to its own and committed: the commit.
pub fn move_map_data(root: &Path) -> String {
    std::fs::rename(root.join(old_name()), root.join(l7r_text::map_data::DIR)).unwrap();
    commit(root, "the map data moved")
}

fn old_name() -> String {
    l7r_text::map_data::other(l7r_text::map_data::DIR).unwrap()
}

pub const PAGE: &str = "research/questions/0094-trade.html";
pub const NOTES: &str = "research/questions/0094-trade.notes.html";
pub const DRAWING: &str = "research/questions/0094-trade.drawing.html";
pub const WELL: &str = "map-data/interactive/assets/modals/hamlet/well.md";

// A repository holding a small record, committed once and set as origin/main.
pub fn record(tag: &str) -> crate::checks::TempDir {
    let dir = crate::checks::scratch(tag);
    let _ = record_at(&dir);
    dir
}

// [`record`], at `root`: made by git once in a process, and written again at each call.
#[must_use]
pub fn record_at(root: &Path) -> PathBuf {
    static RECORD: LazyLock<Kept> = LazyLock::new(|| Kept::of("kept-record", make));
    RECORD.write(root);
    root.to_path_buf()
}

// [`record`], its commits, refs and index held in memory (`l7r_os::testkit::git`) and its files on disk: every `git` this thread asks
// of it from here on is answered from values, with no process.
pub fn held(tag: &str) -> crate::checks::TempDir {
    let dir = crate::checks::scratch(tag);
    let _ = held_at(&dir);
    dir
}

// [`held`], at `root`.
//
// # Panics
//
// Where a file cannot be written, which fails the test that asked for it.
#[must_use]
pub fn held_at(root: &Path) -> PathBuf {
    std::fs::create_dir_all(root).unwrap();
    git_held(root);
    fill(root);
    let base = commit(root, "base");
    git(root, &["update-ref", "refs/remotes/origin/main", &base]);
    root.to_path_buf()
}

// An empty repository held in memory at `root`, on `main`.
pub fn git_held(root: &Path) {
    l7r_os::testkit::git::run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
}

fn make(root: &Path) {
    git(root, &["init", "-q"]);
    // the identity is written into the config file and not by three `git config` runs: a git process costs 2-3 ms, and a test is
    // held to a tenth of a second
    let config = root.join(".git/config");
    let mut text = std::fs::read_to_string(&config).unwrap();
    text.push_str("[user]\n\temail = t@example.org\n\tname = t\n[commit]\n\tgpgsign = false\n[maintenance]\n\tauto = false\n");
    std::fs::write(&config, text).unwrap();
    fill(root);
    let base = commit(root, "base");
    // origin/main as a loose ref written by hand, which saves a git process: `update-ref` would write no more in a fresh repository
    // of git's default ref backend
    put(root, ".git/refs/remotes/origin/main", &format!("{base}\n"));
}

// The record's files.
fn fill(root: &Path) {
    put(root, PAGE, "<h2 id=\"t\">Trade</h2>\n<p class=\"intro\">Why it is asked.</p>\n<p>A short way apart.<sup class=\"fn\" data-note=\"k\"></sup> More here.</p>\n<p>An unmarked claim.</p>\n");
    put(root, NOTES, "<ol>\n<li data-note=\"k\">\"a passage\" <a href=\"https://e.org/a\"><code>key-a</code></a></li>\n<li data-note=\"t\">\"the hedge\" \u{300c}\u{57a3}\u{6839}\u{300d} (translated)<span class=\"orig\" data-orig=\"o1\"></span></li>\n<li data-note=\"z\">no publicly readable source</li>\n</ol>\n");
    put(
        root,
        "research/questions/0094-trade.originals.html",
        "<ol><li data-orig=\"o1\">\u{300c}\u{57a3}\u{6839}\u{306e}\u{5916}\u{300d}</li></ol>\n",
    );
    put(
        root,
        DRAWING,
        "<h2>How drawn</h2>\n<p>Drawn as a line.<sup class=\"fn\" data-note=\"d\"></sup></p>\n",
    );
    put(
        root,
        "research/questions/0095-other.html",
        "<h2>Other</h2>\n<p class=\"intro\">Old intro.</p>\n<p>Body.</p>\n",
    );
    put(
        root,
        "research/sources/010-works-cited/00000/0001-key-a.html",
        "<p>Write-up A.</p>\n",
    );
    put(
        root,
        "research/sources/010-works-cited/README.md",
        "not a write-up\n",
    );
    // an engine module, the one `.py` that the claims walk of a scratch record reads
    put(root, "map-data/m.py", "ROUND_CAP = 12\n");
    // the kinds come from the registry: a kind is a key there with its modal file
    put(
        root,
        "map-data/interactive/assets/modals/hamlet/notice-board.md",
        "About: a notice board from its file\nEntry: research/questions/0095-other.html\n",
    );
    put(
        root,
        "map-data/interactive/assets/modals/hamlet/wood-shed.md",
        "Name: no About here\n",
    );
    put(root, WELL, "Name: Well\nAbout: A well in the yard.\n\nIt is deep.\nGuesses: - a guess\n  continued\n- another\nEntry: research/questions/0094-trade.html\nDepiction: Drawn round.\nDrawing: research/questions/0094-trade.drawing.html\n");
    put(
        root,
        "map-data/interactive/assets/modals/sheet/well.md",
        "Name: Sheet well\nAbout: A sheet's well.\nEntry: research/questions/0095-other.html\n",
    );
    put(
        root,
        "map-data/interactive/assets/modals/choice/bamboo--both.md",
        "Name: Bamboo\nAbout: Both kinds.\nDrawing: research/questions/0094-trade.drawing.html\n",
    );
    put(
        root,
        "map-data/interactive/assets/modals/choice/plain.md",
        "No tags at all.\n",
    );
}

// The working tree edited in every way the owed rules read.
pub fn edit_everything(root: &Path) {
    put(root, PAGE, "<h2 id=\"t\">Trade routes</h2>\n<p class=\"intro\">Why it is asked now.</p>\n<p>A short distance apart.<sup class=\"fn\" data-note=\"k\"></sup> More here.</p>\n<p>An unmarked claim, reworded.</p>\n<p><!-- c --></p>\n");
    put(root, NOTES, "<ol>\n<li data-note=\"k\">\"a passage\" <a href=\"https://e.org/b\"><code>key-a</code></a></li>\n<li data-note=\"t\">\"the hedges\" \u{300c}\u{57a3}\u{6839}\u{300d} (translated)<span class=\"orig\" data-orig=\"o1\"></span></li>\n<li data-note=\"z\">no publicly readable source, still</li>\n<li data-note=\"n\">\"new\" \u{300c}more\u{300d} <a href=\"https://e.org/n\"><code>key-b</code></a> \u{6728}(ki, \"tree\")</li>\n</ol>\n");
    put(root, DRAWING, "<h2>How drawn</h2>\n<p>Drawn as a line, thin.<sup class=\"fn\" data-note=\"d\"></sup></p>\n");
    put(
        root,
        "research/questions/0095-other.html",
        "<h2>Other</h2>\n<p>Body.</p>\n",
    );
    put(
        root,
        "research/sources/010-works-cited/00000/0001-key-a.html",
        "<p>Write-up A, revised.</p>\n",
    );
    put(
        root,
        "research/sources/040-uncited-works/20501-key-c.html",
        "<p>New.</p>\n",
    );
    put(root, "map-data/interactive/assets/modals/sheet/well.md", "Name: Sheet well\nAbout: A sheet's well, changed.\nEntry: research/questions/0095-other.html\n");
}
