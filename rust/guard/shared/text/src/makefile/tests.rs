use std::path::PathBuf;

use super::{copy, files, holds, piece, text, text_by, top_of};

fn tree(files: &[(&str, &str)]) -> PathBuf {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("karo-text-makefile-{}-{n}", std::process::id()));
    std::fs::create_dir_all(root.join("scripts/make")).unwrap();
    for (path, body) in files {
        std::fs::write(root.join(path), body).unwrap();
    }
    root
}

const SPLIT: &str = "A = 1\ninclude $(MAKE_PARTS)a.mk\ninclude $(MAKE_PARTS)b.mk\nz:\n";

// Catches a reader that sees the root file alone, a piece out of make's order, and a piece with no last newline run into the next.
#[test]
fn a_target_in_a_piece_is_read_where_its_include_line_stands() {
    let root = tree(&[
        ("Makefile", SPLIT),
        ("scripts/make/a.mk", "a:\n\t@true"),
        ("scripts/make/b.mk", "b:\n"),
    ]);
    assert_eq!(text(&root).unwrap(), "A = 1\na:\n\t@true\nb:\nz:\n");
    assert_eq!(
        files(&root),
        ["Makefile", "scripts/make/a.mk", "scripts/make/b.mk"]
    );
    let to = tree(&[]);
    copy(&root, &to);
    assert_eq!(text(&to).unwrap(), text(&root).unwrap());
    for t in [root, to] {
        std::fs::remove_dir_all(t).unwrap();
    }
}

// Catches a missing piece read as an empty one, which would hide its targets.
#[test]
fn a_missing_piece_is_an_error_that_names_it() {
    let root = tree(&[("Makefile", SPLIT)]);
    let why = text(&root).unwrap_err().to_string();
    assert!(why.contains("scripts/make/a.mk"), "{why}");
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(files(&root), ["Makefile"]);
}

// Catches a project's own targets missed: they stand a file further in, and a project with no tools of its own names the tools' Makefile alone.
#[test]
fn a_project_s_own_pieces_are_read_through_its_project_mk() {
    let own = ("scripts/make/project.mk", "include $(PROJECT_PARTS)m.mk\n");
    let maps = ("scripts/make/m.mk", "map:\n");
    let one = "include $(PROJECT_PARTS)project.mk\ninclude $(MAKE_PARTS)a.mk\n";
    let whole = tree(&[("Makefile", one), own, maps, ("scripts/make/a.mk", "a:\n")]);
    assert_eq!(text(&whole).unwrap(), "map:\na:\n");
    assert_eq!(
        files(&whole),
        [
            "Makefile",
            "scripts/make/project.mk",
            "scripts/make/a.mk",
            "scripts/make/m.mk"
        ]
    );
    let apart = tree(&[
        ("Makefile", "TOOLS_AT := /t\ninclude $(TOOLS_AT)/Makefile\n"),
        own,
        maps,
    ]);
    assert_eq!(text(&apart).unwrap(), "TOOLS_AT := /t\nmap:\n");
    for t in [whole, apart] {
        std::fs::remove_dir_all(t).unwrap();
    }
}

#[test]
fn a_revision_from_before_the_split_reads_as_it_stands() {
    let old = "include other.mk\na:\n";
    let read = |path: &str| (path == "Makefile").then(|| old.to_owned()).ok_or(());
    assert_eq!(text_by(read), Ok(old.to_owned()));
}

#[test]
fn the_makefile_is_the_root_file_and_its_pieces_alone() {
    assert!(holds("Makefile") && holds("scripts/make/gate.mk"));
    for path in [
        "specs/x/Makefile",
        "scripts/make/CLAUDE.md",
        "scripts/make/x/y.mk",
        "scripts/gates/x.mk",
    ] {
        assert!(!holds(path) && !piece(path), "{path}");
    }
}

#[test]
fn the_top_is_the_tree_a_makefile_or_piece_stands_in() {
    for (path, top) in [
        ("/r/Makefile", Some("/r")),
        ("/Makefile", Some("/")),
        ("/r/scripts/make/gate.mk", Some("/r")),
        ("/r/scripts/make/CLAUDE.md", None),
        ("/r/myscripts/make/gate.mk", None),
        ("/r/other/gate.mk", None),
        ("Makefile", None),
    ] {
        assert_eq!(top_of(path), top, "{path}");
    }
}
