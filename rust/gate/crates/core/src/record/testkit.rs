// A record on a scratch git repository, for the tests of the record's tools: the questions, a write-up and the pop-ups. A fixture
// that cannot be made panics, which fails the test that asked for it.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use crate::ci::fixtures::kept::Kept;
use crate::ci::fixtures::{commit_all, git, held as held_in_memory, put};

// The map data's folder of `root` put where a revision from before its move holds it, and committed: the commit. A test of that time
// starts here, and [`move_map_data`] brings the folder back.
pub fn before_the_move(root: &Path) -> String {
    let old = root.join(old_name());
    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    std::fs::rename(root.join("map-data"), old).unwrap();
    commit_all(root, "the map data where it was")
}

// The folder [`before_the_move`] put at its old place, moved to its own and committed: the commit.
pub fn move_map_data(root: &Path) -> String {
    std::fs::rename(root.join(old_name()), root.join("map-data")).unwrap();
    commit_all(root, "the map data moved")
}

fn old_name() -> String {
    karo_text::data_dir::other("map-data").unwrap()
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

// [`record`], its commits, refs and index held in memory (`karo_os::testkit::git`) and its files on disk: every `git` this thread asks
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
    held_in_memory(root, &["-b", "main"]);
    fill(root);
    let base = commit_all(root, "base");
    git(root, &["update-ref", "refs/remotes/origin/main", &base]);
    root.to_path_buf()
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
    let base = commit_all(root, "base");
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

#[cfg(test)]
mod tests {
    use super::{commit_all, edit_everything, held_in_memory, put, record};
    use crate::record::repo::{cat_blobs, git_show};

    #[test]
    fn a_record_s_edits_are_written() {
        let root = record("kit-record");
        edit_everything(&root);
        let new = root.join("research/sources/040-uncited-works/20501-key-c.html");
        assert!(std::fs::read_to_string(new).unwrap().contains("New."));
    }

    // A file of the project's data folder is read at a commit from before its move and at one after it, by either name. Catches a base that
    // reads as empty once the folder has moved, so that every pop-up looks new.
    #[test]
    fn a_data_file_is_read_on_both_sides_of_its_folder_s_move() {
        karo_project::testkit::shop();
        let root = crate::checks::scratch("repo-ledgers");
        held_in_memory(&root, &[]);
        let [now, old, page] = ["ledgers/a.md", "old/ledgers/a.md", "research/b.html"];
        put(&root, old, "a shelf\n");
        put(&root, page, "Trade\n");
        let before = commit_all(&root, "before the move");
        std::fs::rename(root.join("old/ledgers"), root.join("ledgers")).unwrap();
        let after = commit_all(&root, "the ledgers moved");
        for (rev, path) in [(&before, old), (&before, now), (&after, now), (&after, old)] {
            let got = git_show(&root, rev, path);
            assert_eq!(got.as_deref(), Some("a shelf\n"), "{rev} {path}");
        }
        let asked = [
            format!("{after}:{now}"),
            format!("{after}:ledgers/none.md"),
            format!("{after}:{page}"),
            format!("{before}:{now}"),
        ];
        let read = cat_blobs(&root, &asked);
        assert_eq!(read, ["a shelf\n", "", "Trade\n", "a shelf\n"]);
    }
}
