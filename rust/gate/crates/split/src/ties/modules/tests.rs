use karo_os::tempdir::TempDir;

use super::{below, Modules};
use crate::sides::Lists;
use crate::source::Source;

const LISTS: &str = r#"{
  "factory": ["tools/"],
  "map project": ["cakes/", "tools/oven/src/icing.rs", "tools/oven/src/icing/"]
}"#;

// What each file of `files`, a path with its text, is built on: each tie's file, line, and the file it leads to.
fn ties(files: &[(&str, &str)]) -> Vec<String> {
    let tree = TempDir::new("split-modules");
    for (path, text) in files {
        let at = tree.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let tracked: Vec<String> = files.iter().map(|f| f.0.to_owned()).collect();
    let mut modules = Modules::of(Source::Tree(tree.path().to_owned()), &tracked);
    let lists = Lists::of(LISTS, "[]").unwrap();
    let mut out = Vec::new();
    for path in &tracked {
        for (line, built) in modules.ties(path, &lists, None, &|_| true) {
            let on = built.on.iter();
            out.extend(on.map(|(to, _)| format!("{path}:{line} {to}")));
        }
    }
    out.sort();
    out
}

const OVEN: (&str, &str) = (
    "tools/oven/Cargo.toml",
    "[package]\nname = \"the-oven\"\n[lib]\nname = \"oven\"\n",
);

// Would catch a module of the other side missed where its own crate names it: declared, brought in, named in full, by `self` and `super`,
// from a module written out in the file, or below the module.
#[test]
fn a_module_of_the_other_side_in_the_same_crate_is_a_tie() {
    let found = ties(&[
        OVEN,
        ("tools/oven/src/lib.rs", "mod icing;\nmod heat;\nmod tin;\n"),
        ("tools/oven/src/icing.rs", "pub mod white;\npub fn spread() {}\nuse crate::heat::up;\n"),
        ("tools/oven/src/icing/white.rs", "pub struct Sugar;\n"),
        (
            "tools/oven/src/heat.rs",
            "use crate::{icing::white::Sugar, tin};\nfn up() { super::icing::spread(); crate::icing::spread() }\nmod t { fn f() { super::super::icing::gone(); self::f() } }\nstd::fs::read;\n",
        ),
        ("tools/oven/src/tin.rs", "use crate::heat::Sugar;\n"),
    ]);
    let wanted = [
        "tools/oven/src/heat.rs:1 tools/oven/src/icing/white.rs",
        "tools/oven/src/heat.rs:2 tools/oven/src/icing.rs",
        "tools/oven/src/heat.rs:3 tools/oven/src/icing.rs",
        "tools/oven/src/icing.rs:3 tools/oven/src/heat.rs",
        "tools/oven/src/lib.rs:1 tools/oven/src/icing.rs",
        "tools/oven/src/tin.rs:1 tools/oven/src/icing/white.rs",
    ];
    assert_eq!(found, wanted);
}

// Would catch a tie lost behind another crate's re-export, one given to a module that only shares its path with one of the other side, and
// one told twice, by a `Cargo.toml` and by the code, or by neither.
#[test]
fn a_module_is_found_through_another_crate_and_its_re_exports() {
    let found = ties(&[
        OVEN,
        (
            "tools/oven/src/lib.rs",
            "pub mod icing;\npub mod all {\n pub use crate::icing::*;\n pub fn own() {}\n}\n",
        ),
        ("tools/oven/src/icing.rs", "pub fn spread() {}\n"),
        (
            "tools/pan/Cargo.toml",
            "[package]\nname = \"the-pan\"\n[dependencies]\nplum = { path = \"../../cakes/plum\" }\n",
        ),
        (
            "tools/pan/src/main.rs",
            "use oven::all;\nall::spread();\nall::own();\nplum::stone();\n",
        ),
        ("tools/pot/Cargo.toml", "[package]\nname = \"pot\"\n"),
        ("tools/pot/src/lib.rs", "fn f() { plum::stone() }\n"),
        ("cakes/plum/Cargo.toml", "[package]\nname = \"plum\"\n[dependencies]\noven = { path = \"../../tools/oven\" }\n"),
        (
            "cakes/plum/src/lib.rs",
            "pub fn stone() {}\nuse oven::all::own;\npub mod pit;\n",
        ),
        ("cakes/plum/src/pit/mod.rs", ""),
    ]);
    let wanted = [
        "tools/oven/src/lib.rs:1 tools/oven/src/icing.rs",
        "tools/oven/src/lib.rs:3 tools/oven/src/icing.rs",
        "tools/pan/src/main.rs:2 tools/oven/src/icing.rs",
        "tools/pot/src/lib.rs:1 cakes/plum/src/lib.rs",
    ];
    assert_eq!(found, wanted);
}

// Would catch two `use`s that name each other followed without end, a file that a `#[path]` places lost, and a file no crate declares unread.
#[test]
fn a_file_is_read_wherever_it_stands_and_a_ring_of_uses_ends() {
    let found = ties(&[
        OVEN,
        (
            "tools/oven/src/lib.rs",
            "mod a;\nmod b;\nmod icing;\n#[path = \"../far.rs\"]\nmod far;\nuse self::lost::x;\nuse lost::x as lost;\n",
        ),
        ("tools/oven/src/a.rs", "pub use super::b::*;\nuse super::b::gone;\n"),
        ("tools/oven/src/b.rs", "pub use super::a::*;\nuse super::super::a::gone;\n"),
        ("tools/oven/src/icing.rs", ""),
        ("tools/oven/far.rs", "use super::icing;\n"),
        ("tools/oven/tests/whole.rs", "use oven::icing;\n"),
        ("tools/loose.rs", "use oven::icing;\n"),
        ("LICENSE.rs", "use oven::icing;\n"),
    ]);
    let wanted = [
        "tools/loose.rs:1 tools/oven/src/icing.rs",
        "tools/oven/far.rs:1 tools/oven/src/icing.rs",
        "tools/oven/src/lib.rs:3 tools/oven/src/icing.rs",
        "tools/oven/tests/whole.rs:1 tools/oven/src/icing.rs",
    ];
    let of_factory: Vec<_> = found.iter().filter(|t| t.starts_with("tools/")).collect();
    assert_eq!(of_factory, wanted.iter().collect::<Vec<_>>());
}

#[test]
fn a_path_is_followed_from_its_folder() {
    assert_eq!(below("a/b", "../c/./d.rs"), "a/c/d.rs");
}
