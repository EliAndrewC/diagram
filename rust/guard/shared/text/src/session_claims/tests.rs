use super::*;
use karo_os::tempdir::TempDir;

fn put(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

// Catches a session alive at the move whose claim, written at the old place, is lost, and an old claim answering over a newer one.
#[test]
fn a_claim_written_before_the_move_is_found_after_it_until_the_next_write() {
    let d = TempDir::new("session-claims");
    let main = d.path();
    assert_eq!(file(main, "s"), dir(main).join("s"), "none at either place");
    assert!(files(main).is_empty());
    put(&main.join(OLD_DIR).join("s"), "/old");
    put(&main.join(OLD_DIR).join("t"), "/t");
    assert_eq!(std::fs::read_to_string(file(main, "s")).unwrap(), "/old");
    put(&dir(main).join("s"), "/new");
    assert_eq!(std::fs::read_to_string(file(main, "s")).unwrap(), "/new");
    let mut all = files(main);
    all.sort();
    assert_eq!(all, [main.join(OLD_DIR).join("t"), dir(main).join("s")]);
}

// Catches the shell reader, which runs where no binary does, left at a path the map has moved from.
#[test]
fn the_shell_reader_spells_the_same_places() {
    let at = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../scripts/hooks/lib/failed-open-log.sh");
    let sh = std::fs::read_to_string(at).unwrap();
    for d in [DIR, OLD_DIR] {
        assert!(sh.contains(&format!("claim=$main/{d}/$sid")), "{d}");
    }
}
