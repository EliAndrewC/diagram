// The command lines, read as argparse reads them.

use super::{given_root, parse, Spec};

fn specs() -> [Spec; 5] {
    [
        Spec::value("--root"),
        Spec::value("--result"),
        Spec::value("--reason"),
        Spec::flag("--slugs"),
        Spec::pair("--between"),
    ]
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn flags_values_and_pairs_are_read() {
    let p = parse(
        &args(&[
            "--root",
            "a",
            "--root=b",
            "--sl",
            "--between",
            "x",
            "y",
            "--result",
            "-1",
            "--reason",
            "- two words",
        ]),
        &specs(),
    )
    .unwrap();
    assert_eq!(p.text("--root", "."), "b");
    assert_eq!(p.all("--root"), ["a", "b"]);
    assert_eq!(p.text("--missing", "d"), "d");
    assert!(p.on("--slugs") && !p.on("--other"));
    assert_eq!(p.pair("--between"), Some(("x", "y")));
    assert_eq!(p.pair("--nope"), None);
    assert_eq!(p.text("--result", ""), "-1");
    assert_eq!(p.text("--reason", ""), "- two words");
}

#[test]
fn what_argparse_refuses_is_refused() {
    for bad in [
        &["stray"][..],
        &["-x"],
        &["--bogus"],
        &["--re", "x"],
        &["--root"],
        &["--root", "--slugs"],
        &["--root", "-z"],
        &["--slugs=1"],
        &["--between", "a"],
        &["--between=a"],
        &["--between", "a", "--slugs"],
    ] {
        assert!(parse(&args(bad), &specs()).is_err(), "{bad:?}");
    }
    assert!(parse(&args(&["--root", "-"]), &specs()).is_ok());
}

// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
// Catches a mistyped root read as a place that holds nothing, and a root refused that is there.
#[test]
fn a_root_that_is_no_directory_is_refused() {
    let dir = karo_os::tempdir::TempDir::new("args-given-root");
    let real = std::fs::canonicalize(&*dir).unwrap();
    assert_eq!(given_root(&dir.to_string_lossy()).unwrap(), real);
    let here = std::fs::canonicalize(".").unwrap();
    assert_eq!(given_root("").unwrap(), here);
    let file = dir.join("a-file");
    std::fs::write(&file, "x").unwrap();
    let file = file.to_string_lossy();
    for (given, why) in [
        (
            "/nonexistent/at/all",
            "FileNotFoundError: [Errno 2] No such file or directory",
        ),
        (&*file, "NotADirectoryError: [Errno 20] Not a directory"),
    ] {
        let said = given_root(given).unwrap_err();
        assert_eq!((said.code, said.stdout.as_str()), (1, ""));
        assert_eq!(said.stderr, format!("{why}: PosixPath('{given}')\n"));
    }
}
