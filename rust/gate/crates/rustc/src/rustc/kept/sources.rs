// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
// WHAT EACH SOURCE FILE HOLDS, READ ONCE (S2286). Every run asks two things of the tree's sources: which files they compile in as text
// (`same_code.rs`, as it ends) and the digest of each library's text (`given_back.rs`, as it begins). Each read all 4,857 of them, 47 MB,
// for 5 and up to 3.6 processor seconds of a run that compiled nothing, by an unoptimized build, and up to a minute by the clock on a
// busy machine (2026-12-28; the optimized build's share is not measured). So the answers are kept in the tree's own git directory by the file's
// stamp, and a run reads only the files whose stamp moved.
//
// THE STAMP is what git's own index goes by: the times of the file's writing and of its last change, its size and its inode. No command
// can set the time of the last change, so a file put back at an old time is read again. A file that changed within [`SETTLED`] of its
// reading is not kept, since a second write in the same tick of the file system's clock would leave the stamp as it was.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use karo_base::sha256;
use karo_text::layout;

use super::code::{compiled_in, stamp};

// The kept answers, in the tree's own git directory. Its first line is the hash of the code that reads a file: another's are not taken.
pub(in crate::rustc) const KEPT: &str = "source-texts";
// PROCESS: GUESS - far past the file system's tick, some milliseconds, and well under the time between two runs
const SETTLED: Duration = Duration::from_secs(1);

// What one file holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::rustc) struct Holds {
    // The digest of its bytes.
    pub(in crate::rustc) id: String,
    // The files a macro of it compiles in, where a plain string names them.
    pub(super) named: Vec<String>,
    // The strings of each path built at compile time; none for a path with no string of its own.
    pub(super) built: Vec<Vec<String>>,
}

impl Holds {
    fn of(path: &str, bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let macros = ["include!", "include_str!", "include_bytes!"];
        // what the three names share is looked for first: most texts hold none of it
        let any = path.ends_with(".rs")
            && text.contains("include")
            && macros.iter().any(|w| text.contains(w));
        let (named, built) = any.then(|| compiled_in(path, &text)).unwrap_or_default();
        Self {
            id: sha256::hex(bytes),
            named,
            built,
        }
    }
}

// The file's stamp, and whether it has stood long enough to be kept by it; none for a file that is not there.
fn stamped(path: &Path, settled: Duration) -> Option<(String, bool)> {
    let m = std::fs::metadata(path).ok()?;
    let changed = Duration::new(
        m.ctime().unsigned_abs(),
        u32::try_from(m.ctime_nsec()).unwrap_or(0),
    );
    let stood = SystemTime::now() >= UNIX_EPOCH + changed + settled;
    let wrote = (m.mtime(), m.mtime_nsec());
    let stamp = format!(
        "{}.{}.{}.{}.{}",
        wrote.0,
        wrote.1,
        changed.as_nanos(),
        m.size(),
        m.ino()
    );
    Some((stamp, stood))
}

// A kept line: `<stamp> <digest> <what it compiles in, as JSON, or ->`, a tab and the path.
fn parsed(line: &str) -> Option<(String, (String, Holds))> {
    let (said, path) = line.rsplit_once('\t')?;
    let mut words = said.splitn(3, ' ');
    let (stamp, id) = (words.next()?.to_owned(), words.next()?.to_owned());
    let (named, built) = match words.next()? {
        "-" => <(Vec<String>, Vec<Vec<String>>)>::default(),
        json => serde_json::from_str(json).ok()?,
    };
    Some((path.to_owned(), (stamp, Holds { id, named, built })))
}

// What each of `paths`, from the tree's `root`, holds; one that cannot be read is left out. The files whose stamp moved are read, and the
// answers kept beside those of the files not asked about, but for the ones that are gone.
pub(in crate::rustc) fn holds(root: &Path, paths: &[String]) -> BTreeMap<String, Holds> {
    holds_after(SETTLED, root, paths)
}

// [`holds`], a file kept once it has stood for `settled`.
fn holds_after(settled: Duration, root: &Path, paths: &[String]) -> BTreeMap<String, Holds> {
    let file = layout::own_git_dir(root).join(KEPT);
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let mut kept: BTreeMap<String, (String, Holds)> = text
        .split_once('\n')
        .filter(|(first, _)| *first == stamp())
        .map(|(_, rest)| rest.lines().filter_map(parsed).collect())
        .unwrap_or_default();
    let (mut found, mut moved) = (BTreeMap::new(), false);
    for path in paths {
        let at = root.join(path);
        // before the reading, so that an edit made meanwhile leaves a stamp that no longer holds
        let Some((stamp, stood)) = stamped(&at, settled) else {
            continue;
        };
        if let Some((_, holds)) = kept.get(path).filter(|(was, _)| *was == stamp) {
            found.insert(path.clone(), holds.clone());
            continue;
        }
        let holds = Holds::of(path, &std::fs::read(&at).unwrap_or_default());
        moved = true;
        kept.remove(path);
        if stood {
            kept.insert(path.clone(), (stamp, holds.clone()));
        }
        found.insert(path.clone(), holds);
    }
    if moved {
        kept.retain(|path, _| found.contains_key(path) || root.join(path).exists());
        keep(&file, &kept);
    }
    found
}

// The answers written whole beside the old and moved into their place. What cannot be written is read again.
fn keep(file: &Path, kept: &BTreeMap<String, (String, Holds)>) {
    let mut text = stamp() + "\n";
    for (path, (stamp, holds)) in kept.iter().filter(|(p, _)| !p.contains(['\n', '\t'])) {
        let compiles = if holds.named.is_empty() && holds.built.is_empty() {
            "-".to_owned()
        } else {
            serde_json::json!((&holds.named, &holds.built)).to_string()
        };
        let _ = writeln!(text, "{stamp} {} {compiles}\t{path}", holds.id);
    }
    let new = file.with_extension(format!("new-{}", std::process::id()));
    let _ = std::fs::write(&new, text).and_then(|()| std::fs::rename(&new, file));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::scratch;

    const NONE: Duration = Duration::ZERO;

    fn asked(root: &Path, settled: Duration, paths: &[&str]) -> BTreeMap<String, Holds> {
        let paths: Vec<String> = paths.iter().map(|p| (*p).to_owned()).collect();
        holds_after(settled, root, &paths)
    }

    // Catches every source read again at each run (S2286), an answer kept past an edit or an old time put back, and one kept that
    // another reader's code gave.
    // Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
    #[test]
    fn a_file_is_read_again_only_where_its_stamp_moved() {
        let root = scratch("source-texts");
        std::fs::create_dir_all(root.join(".git")).unwrap();
        let text = "const A: &str = include_str!(\"a b.txt\");\nconst B: &str = include_str!(concat!(\"x\", \"y\"));\n";
        std::fs::write(root.join("a.rs"), text).unwrap();
        std::fs::write(root.join("b.rs"), "// include nothing\n").unwrap();
        std::fs::write(root.join("c.txt"), "include!(\"d\")").unwrap();
        let all = ["a.rs", "b.rs", "c.txt", "gone.rs"];
        let first = asked(&root, NONE, &all);
        assert_eq!(first.keys().collect::<Vec<_>>(), ["a.rs", "b.rs", "c.txt"]);
        assert_eq!(first["a.rs"].named, ["a b.txt"]);
        assert_eq!(first["a.rs"].built, [["x", "y"]]);
        assert_eq!(first["a.rs"].id, sha256::hex(text.as_bytes()));
        assert!(first["b.rs"].named.is_empty() && first["c.txt"].named.is_empty());
        // the kept answers are what a second asking gives: here the list is made to say another digest
        let kept = root.join(".git").join(KEPT);
        let said = std::fs::read_to_string(&kept).unwrap();
        std::fs::write(&kept, said.replace(&first["b.rs"].id, "told")).unwrap();
        assert_eq!(asked(&root, NONE, &["b.rs"])["b.rs"].id, "told");
        assert_eq!(asked(&root, NONE, &all)["a.rs"], first["a.rs"]);
        // another text of the same size at the old time: the time of its last change tells
        let file = std::fs::File::options().write(true).open(root.join("b.rs"));
        let was = std::fs::metadata(root.join("b.rs")).unwrap().modified();
        std::fs::write(root.join("b.rs"), "// include NOTHING\n").unwrap();
        file.unwrap().set_modified(was.unwrap()).unwrap();
        let moved = asked(&root, NONE, &["b.rs"]);
        assert_eq!(moved["b.rs"].id, sha256::hex(b"// include NOTHING\n"));
        // one not asked about stays, one that is gone does not
        std::fs::remove_file(root.join("c.txt")).unwrap();
        std::fs::write(root.join("b.rs"), "").unwrap();
        asked(&root, NONE, &["b.rs"]);
        let said = std::fs::read_to_string(&kept).unwrap();
        assert!(said.contains("\ta.rs\n") && !said.contains("c.txt"));
        // a list of other code's is not read
        std::fs::write(
            &kept,
            said.replacen("views", "other", 1)
                .replace(&first["a.rs"].id, "told"),
        )
        .unwrap();
        assert_eq!(
            asked(&root, NONE, &["a.rs"]),
            BTreeMap::from([("a.rs".to_owned(), first["a.rs"].clone())])
        );
    }

    // Catches an answer kept for a file just written, whose next edit may leave the same stamp.
    // Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
    #[test]
    fn a_file_just_written_is_not_kept() {
        let root = scratch("source-texts-new");
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::write(root.join("a.rs"), "").unwrap();
        let hour = Duration::from_secs(3600);
        assert_eq!(asked(&root, hour, &["a.rs"]).len(), 1);
        let said = std::fs::read_to_string(root.join(".git").join(KEPT)).unwrap();
        assert_eq!(said.lines().count(), 1);
    }

    // Catches a list taken for whole where a run was stopped over it: its half beside the list is not read, and of a list that ends in
    // the midst of a line only the whole lines are.
    // Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
    #[test]
    fn a_list_cut_short_is_read_afresh() {
        let root = scratch("source-texts-cut");
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::write(root.join("a.rs"), "a").unwrap();
        std::fs::write(root.join("b.rs"), "b").unwrap();
        let whole = asked(&root, NONE, &["a.rs", "b.rs"]);
        let kept = root.join(".git").join(KEPT);
        let said = std::fs::read_to_string(&kept).unwrap();
        let half = said.replace(&whole["a.rs"].id, "told");
        std::fs::write(kept.with_extension("new-1"), half).unwrap();
        assert_eq!(asked(&root, NONE, &["a.rs", "b.rs"]), whole);
        std::fs::write(&kept, &said[..said.len() - 12]).unwrap();
        assert_eq!(asked(&root, NONE, &["a.rs", "b.rs"]), whole);
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), said);
    }
}
