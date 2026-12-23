use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::{pages, KEPT};
use crate::attempts::UNCITED;
use l7r_base::tempdir::TempDir;

fn world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    crate::consulted::VARS.with(|v| v.borrow_mut().clear());
    let d = TempDir::new(tag);
    let root = d.join("c");
    let dir = root.join(UNCITED);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    (d, root, dir)
}

// `dir`'s last change moved `secs` back, as a directory left alone that long reads.
fn aged(dir: &Path, secs: u64) {
    let at = SystemTime::now() - Duration::from_secs(secs);
    std::fs::File::open(dir).unwrap().set_modified(at).unwrap();
}

fn urls(root: &Path) -> Vec<String> {
    pages(root)
        .unwrap()
        .into_iter()
        .flat_map(|(_, u)| u)
        .collect()
}

// 502 T40: a page is read when it is new or changed and never again; the directory's own stamp answers alone once it has settled.
#[test]
fn a_page_is_read_once_and_again_only_where_it_changed() {
    let (_d, root, dir) = world("uncited-kept");
    std::fs::write(dir.join("0100-a.html"), "<p>https://www.a.org/x/</p>\r\n").unwrap();
    std::fs::write(dir.join("notes.txt"), "https://no.org").unwrap();
    // just written: listed again at the next call, the unchanged page's row kept
    assert_eq!(urls(&root), ["a.org/x"]);
    let file = root.join(".git").join(KEPT);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("a.org/x", "kept.org")).unwrap();
    assert_eq!(urls(&root), ["kept.org"]);
    std::fs::write(dir.join("0101-b.html"), "https://b.org").unwrap();
    assert_eq!(urls(&root), ["kept.org", "b.org"]);
    // settled: the stamp alone answers, so a page rewritten in place waits for the directory's next change
    aged(&dir, 60);
    assert_eq!(urls(&root), ["kept.org", "b.org"]);
    std::fs::write(dir.join("0101-b.html"), "https://changed.org").unwrap();
    assert_eq!(urls(&root), ["kept.org", "b.org"]);
    std::fs::remove_file(dir.join("0100-a.html")).unwrap();
    assert_eq!(urls(&root), ["changed.org"]);
    // a list of another form is not read
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        text.replace("changed.org", "x.org")
            .replace("\"form\":1", "\"form\":0"),
    )
    .unwrap();
    assert_eq!(urls(&root), ["changed.org"]);
}

#[test]
fn a_page_that_cannot_be_read_is_an_error_and_no_directory_is_no_page() {
    let (_d, root, dir) = world("uncited-bad");
    std::fs::write(dir.join("0100-a.html"), b"\xff").unwrap();
    assert_eq!(pages(&root).unwrap_err().kind, "UnicodeDecodeError");
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(urls(&root), Vec::<String>::new());
}
