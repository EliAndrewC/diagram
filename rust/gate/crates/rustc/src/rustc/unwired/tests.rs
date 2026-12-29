use std::path::Path;

use karo_os::tempdir::TempDir;

use super::{literal, of, plain, strayed};

// The files `of` finds in a crate of `files`, each a path and its text, by their paths in the crate.
fn found(files: &[(&str, &str)]) -> Vec<String> {
    let dir = TempDir::new("unwired");
    for (path, text) in files {
        let at = dir.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    of(&dir.path().join("a/Cargo.toml"))
        .iter()
        .map(|f| {
            let short = f.strip_prefix(plain(dir.path())).unwrap();
            short.display().to_string()
        })
        .collect()
}

// Catches S2340's fault let through (a tests file whose module has no line for it), a child of an unnamed file taken for named, and a
// name in a comment, a string or another module's folder taken for a `mod` line.
// Asserts COVERAGE_FLOOR_FULL.every_file_named.
#[test]
fn a_file_no_mod_line_names_is_found_and_so_is_what_only_it_names() {
    let lib = "mod files;\n// mod said;\nconst S: &str = \"mod said;\";\n/* mod said; */\n";
    let got = found(&[
        ("a/src/lib.rs", lib),
        ("a/src/files.rs", "fn f() {}\n"),
        ("a/src/files/tests.rs", "mod deep;\n"),
        ("a/src/files/tests/deep.rs", ""),
        ("a/src/said.rs", ""),
        ("a/src/files/files.rs", ""),
        ("a/src/notes.txt", ""),
    ]);
    assert_eq!(
        got,
        [
            "a/src/files/files.rs",
            "a/src/files/tests/deep.rs",
            "a/src/files/tests.rs",
            "a/src/said.rs"
        ]
    );
}

// Catches a compiled file refused: each form in which a crate names one, its inline modules' folders among them.
// Asserts COVERAGE_FLOOR_FULL.every_file_named.
#[test]
fn every_form_that_names_a_file_passes() {
    let lib = "#[cfg(test)]\npub(crate) mod plain;\nmod r#type;\nmod folder;\nmod inline {\n    fn f() { if true {} }\n    mod within;\n    \
               #[path = \"beside.rs\"]\n    mod other;\n}\nmod after;\n#[cfg_attr(unix, path = \"unix.rs\")]\nmod os;\n#[path = \"there\"]\nmod \
               moved {\n    mod child;\n}\n// \u{2019}\ninclude!(\"part.rs\");\ninclude! { \"braced.rs\" }\nconst D: &str = \
               include_str!(\"data.rs\");\nconst C: &str = include!(concat!(\"x\"));\nfn g(p: &mut P) { p.path = \"no.rs\"; }\nmod last;\n}\nmod gone;\n";
    let got = found(&[
        (
            "a/Cargo.toml",
            "[[bin]]\nname = \"x\"\npath = \"src/tool.rs\"\n",
        ),
        ("a/src/lib.rs", lib),
        ("a/src/plain.rs", "#[path = \"plain_tests.rs\"]\nmod tests;\nmod inner {\n    mod leaf;\n    #[path = \"up.rs\"]\n    mod up;\n}\n"),
        ("a/src/plain_tests.rs", "mod near;\n"),
        ("a/src/near.rs", ""),
        ("a/src/plain/inner/leaf.rs", ""),
        ("a/src/plain/inner/up.rs", ""),
        ("a/src/type.rs", ""),
        ("a/src/folder/mod.rs", "mod sub;\n"),
        ("a/src/folder/sub.rs", ""),
        ("a/src/inline/within.rs", ""),
        ("a/src/inline/beside.rs", ""),
        ("a/src/after.rs", ""),
        ("a/src/unix.rs", ""),
        ("a/src/os.rs", ""),
        ("a/src/there/child.rs", ""),
        ("a/src/part.rs", ""),
        ("a/src/braced.rs", ""),
        ("a/src/data.rs", ""),
        ("a/src/last.rs", ""),
        ("a/src/main.rs", "mod run;\n"),
        ("a/src/run.rs", ""),
        ("a/src/tool.rs", ""),
        ("a/src/bin/one.rs", ""),
        ("a/src/bin/two/main.rs", "mod part;\n"),
        ("a/src/bin/two/part.rs", ""),
    ]);
    assert_eq!(got, [""; 0]);
}

// Catches a file that comes back into the crate through another's folder refused, as `lane_batch` names its own tests from within
// `lane_snapshot`'s, and a file that names itself walked for ever.
// Asserts COVERAGE_FLOOR_FULL.every_file_named.
#[test]
fn a_path_through_another_crate_s_folder_is_followed() {
    let tests = "#[path = \"../../b/src/run\"]\nmod run {\n    #[path = \"../../../a/src/tests/held.rs\"]\n    mod held;\n}\n";
    let got = found(&[
        (
            "a/src/lib.rs",
            "mod tests;\n#[path = \"lib.rs\"]\nmod again;\n",
        ),
        ("a/src/tests.rs", tests),
        ("a/src/tests/held.rs", ""),
        ("b/src/run/x.rs", ""),
    ]);
    assert_eq!(got, [""; 0]);
}

// Catches a `..` kept in a path, by which a named file is taken for an unnamed one, and an include of words put together read as a path.
// Asserts COVERAGE_FLOOR_FULL.every_file_named.
#[test]
fn a_path_is_worked_out_by_its_words_and_a_literal_is_read_where_one_opens() {
    assert_eq!(plain(Path::new("/a/./b/../c")), Path::new("/a/c"));
    assert_eq!(literal(" \"x.rs\")"), Some("x.rs"));
    assert_eq!(literal("concat!(\"x\")"), None);
}

// Catches a file under a `#[path]` named by where it stands, one no `#[path]` leads to given as strayed, and a file that names itself
// walked without end.
// Asserts COVERAGE_FLOOR_FULL.every_file_named.
#[test]
fn what_a_path_leads_to_is_named_as_the_compiler_names_it() {
    let dir = TempDir::new("unwired-strayed");
    let src = plain(dir.path()).join("src");
    std::fs::create_dir_all(src.join("bin")).unwrap();
    for (file, text) in [
        (
            "w_tests.rs",
            "mod kid;\n#[path = \"w_tests.rs\"]\nmod again;\n",
        ),
        ("kid.rs", ""),
        ("w/near.rs", ""),
        ("w/in/x.rs", ""),
    ] {
        let at = src.join(file);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let text = "mod near;\n#[path = \"w_tests.rs\"]\nmod tests;\nmod r#in {\n    #[path = \"x.rs\"]\n    mod y;\n}\n";
    let of = |file: &str, module: &str, text: &str| -> Vec<(String, String)> {
        strayed(&src.join(file), text, module)
            .into_iter()
            .map(|(f, m)| (f.strip_prefix(&src).unwrap().display().to_string(), m))
            .collect()
    };
    let said = |f: &str, m: &str| (f.to_owned(), m.to_owned());
    assert_eq!(
        of("w.rs", "w", text),
        [
            said("w_tests.rs", "w::tests"),
            said("kid.rs", "w::tests::kid"),
            said("w/in/x.rs", "w::in::y"),
        ]
    );
    // a program of `src/bin/` is a root, and a source with no `#[path]` leads nowhere
    let up = "mod a {\n    #[path = \"../../kid.rs\"]\n    mod b;\n}\n";
    std::fs::create_dir_all(src.join("bin/a")).unwrap();
    assert_eq!(of("bin/t.rs", "", up), [said("kid.rs", "a::b")]);
    assert_eq!(of("w.rs", "w", "mod near;\n"), []);
}
