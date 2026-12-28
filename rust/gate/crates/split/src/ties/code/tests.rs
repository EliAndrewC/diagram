use super::{names, read, Module};

fn paths(module: &Module) -> Vec<String> {
    module.paths.iter().map(|p| names(p).join("::")).collect()
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

// Would catch a path read inside a comment, a string or a character, a path left out after one, and a place told of the wrong line.
#[test]
fn a_path_is_read_with_its_place_and_none_inside_a_literal_or_a_comment() {
    let text = r###"// a::b
/* a::c
a::d */ let x = "a::e \" a::f"; let y = r"a::g"; r#"a::h "x" "#; r##"a::i"# "##;
let c: &'a str = '"'; let d = '\''; let e = '\\';
    oven::hot::<A>(b"a::j", dough::Flat); lone; <A as B>::go()
"###;
    let modules = read(text);
    assert_eq!(modules.len(), 1);
    assert_eq!(paths(&modules[0]), ["oven::hot", "dough::Flat"]);
    let last = &modules[0].paths[1][1];
    let line = text.lines().nth(4).unwrap();
    assert_eq!((last.line, &line[last.from..last.to]), (5, "Flat"));
}

// Would catch a name of a nested list given the wrong path, a new name dropped, and a list that never ends read without end.
#[test]
fn a_use_brings_in_each_name_by_its_whole_path() {
    let text = "pub(crate) use a::{b, c::{self, d as e}, f::*,};\nuse g;\nuse ::h::i;\nuse j::{k";
    let module = read(text).remove(0);
    let brought: Vec<(&str, String)> = module
        .brought
        .iter()
        .map(|(name, to)| (name.as_str(), to.join("::")))
        .collect();
    let to = |name, path: &str| (name, path.to_owned());
    let wanted = [
        to("b", "a::b"),
        to("c", "a::c"),
        to("e", "a::c::d"),
        to("g", "g"),
        to("i", "h::i"),
        to("k", "j::k"),
    ];
    assert_eq!(brought, wanted);
    assert_eq!(module.all_of, [words(&["a", "f"])]);
    let written = ["a::b", "a::c", "a::c::d", "a::f", "g", "h::i", "j::k"];
    assert_eq!(paths(&module), written);
    assert_eq!(paths(&read("use ;\na::b")[0]), ["a::b"]);
}

// Would catch an item of a function or a type taken for the module's, a module written out in the file mixed with it, and a variable called
// `path` taken for a module's file.
#[test]
fn a_module_holds_what_it_declares_and_the_items_of_its_own() {
    let text = "mod oven;\n#[path = \"far/pan.rs\"]\nmod pan;\nconst fn heat() { path = \"x\"; const IN: u8 = 1; }\nmod shelf;\nmod inner {\n struct Tin;\n mod deep { static mut LOW: u8 = 1; }\n}\nenum Cake { Plum }\nmod 1";
    let modules = read(text);
    let own = &modules[0];
    let declared: Vec<(&str, Option<&str>)> = own
        .declared
        .iter()
        .map(|(name, file)| (name.as_str(), file.as_deref()))
        .collect();
    let wanted = [("oven", None), ("pan", Some("far/pan.rs")), ("shelf", None)];
    assert_eq!(declared, wanted);
    assert_eq!(own.items, ["Cake", "heat"].map(str::to_owned).into());
    assert_eq!(paths(own), ["oven", "pan", "shelf"]);
    assert_eq!(modules[1].inside, ["inner"]);
    assert_eq!(modules[1].items, ["Tin".to_owned()].into());
    assert_eq!(modules[2].inside, ["inner", "deep"]);
    assert_eq!(modules[2].items, ["LOW".to_owned()].into());
}

// Would catch a step limit on the pattern, past which what follows a very long comment is not read.
#[test]
fn a_path_after_a_very_long_comment_is_read() {
    let text = format!("/*{}*/ oven::hot();", "a".repeat(1_100_000));
    assert_eq!(paths(&read(&text)[0]), ["oven::hot"]);
}

// Would catch a scan that asks again after an error of the engine, here its stack's limit, and so never ends.
#[test]
fn a_reading_ends_at_a_literal_too_long_for_the_engine() {
    let text = format!("oven::hot(); \"{}\"", "a".repeat(1_100_000));
    assert_eq!(paths(&read(&text)[0]), ["oven::hot"]);
}
