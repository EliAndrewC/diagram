// A Rust file's code: what a comment-only edit leaves the same, and what it does not.

use super::{code_text, compiled, compiled_in, interface_text, modules, View};

#[test]
fn plain_comments_go_and_doc_comments_stay() {
    let text = "//! crate doc\n// a plain line\nfn f() {} // trailing\n/// item doc\n//// four slashes are plain\nfn g() {}\n";
    assert_eq!(
        code_text(text),
        "//! crate doc\nfn f() {}\n/// item doc\nfn g() {}\n"
    );
    // a blank line of its own stays, and the last line needs no newline
    assert_eq!(
        code_text("fn f() {}\n\nfn g() {}"),
        "fn f() {}\n\nfn g() {}"
    );
}

#[test]
fn a_comment_only_edit_leaves_the_code_the_same() {
    let before = "fn f() {\n    let x = 1; // one\n    x\n}\n";
    let after =
        "// added above\nfn f() {\n    // a new line\n    let x = 1; // one, reworded\n    x\n}\n";
    assert_eq!(code_text(before), code_text(after));
    assert_ne!(
        code_text(before),
        code_text("fn f() {\n    let x = 2;\n    x\n}\n")
    );
    assert_ne!(
        code_text(before),
        code_text("fn f() {\n\n    let x = 1;\n    x\n}\n")
    );
}

#[test]
fn block_comments_nest_and_doc_blocks_stay() {
    assert_eq!(
        code_text("a /* one /* two */ still */ b\n/* line one\nline two */\nc\n"),
        "a  b\nc\n"
    );
    assert_eq!(
        code_text("/** doc */ x\n/*! inner */ y\n/**/ z\n/*** plain */ w\n"),
        "/** doc */ x\n/*! inner */ y\n z\n w\n"
    );
    // an unclosed block runs to the end
    assert_eq!(code_text("a /* open"), "a");
}

#[test]
fn a_comment_marker_inside_a_literal_is_no_comment() {
    let text = "let s = \"a // b \\\" /* c\";\nlet r = r#\"x \" // y\"#;\nlet b = br\"// z\";\nlet q = '\"'; let e = '\\''; let l: &'a str = s; // gone\n";
    assert_eq!(
        code_text(text),
        "let s = \"a // b \\\" /* c\";\nlet r = r#\"x \" // y\"#;\nlet b = br\"// z\";\nlet q = '\"'; let e = '\\''; let l: &'a str = s;\n"
    );
    // a name ending in r, or a b or c inside a name, opens no raw string
    assert_eq!(
        code_text("bar \"s\" // x\nxbr\"q\"\n"),
        "bar \"s\"\nxbr\"q\"\n"
    );
    assert_eq!(code_text("cr\"// c string\"\n"), "cr\"// c string\"\n");
    assert_eq!(code_text("r#type // raw name\n"), "r#type\n");
    assert_eq!(code_text("let c = '/'; // slash\n"), "let c = '/';\n");
}

#[test]
fn an_unclosed_literal_runs_to_the_end() {
    assert_eq!(code_text("\"open // still"), "\"open // still");
    assert_eq!(code_text("r#\"open // still"), "r#\"open // still");
    assert_eq!(code_text("'\\u{4e00"), "'\\u{4e00");
    assert_eq!(code_text("\"\\"), "\"\\");
}

// A private body goes; a body another crate can reach stays.
#[test]
fn an_interface_keeps_what_another_crate_can_see() {
    let text = "/// doc\npub fn f(x: u8) -> u8 {\n    x + 1 // why\n}\nstruct S { f: fn(u8) -> u8 }\npub const fn c() -> u8 { 1 }\npub async fn a() { b() }\npub fn i() -> impl Copy { 1 }\nfn m() { impl S {} }\nfn n() { macro_rules! q { () => {} } }\nmacro_rules! r { () => { fn g() { 2 } } }\ntrait T { fn d(); fn e() { 3 } }\nconst K: &str = \"fn z() { }\";\nlet q = '{';\n";
    assert_eq!(
        interface_text(text),
        "/// doc\npub fn f(x: u8) -> u8 {}\nstruct S { f: fn(u8) -> u8 }\npub const fn c() -> u8 { 1 }\npub async fn a() { b() }\npub fn i() -> impl Copy { 1 }\nfn m() { impl S {} }\nfn n() { macro_rules! q { () => {} } }\nmacro_rules! r { () => { fn g() { 2 } } }\ntrait T { fn d(); fn e() {} }\nconst K: &str = \"fn z() { }\";\nlet q = '{';\n"
    );
    // a body-only edit leaves the interface the same; a signature edit does not
    assert_eq!(
        interface_text("pub fn f() { 1 }"),
        interface_text("pub fn f() { 2 }")
    );
    assert_ne!(
        interface_text("pub fn f() { 1 }"),
        interface_text("pub fn f(x: u8) { 1 }")
    );
    // a body with a char or a string holding a brace still closes where it does
    assert_eq!(
        interface_text("fn f() { let c = '}'; let s = \"}\"; let r = r\"{\"; }\nfn g() {}"),
        "fn f() {}\nfn g() {}"
    );
}

// A text the lexer cannot read to its end keeps all its code.
#[test]
fn an_unclosed_text_keeps_its_code() {
    for text in [
        "fn f() { open",
        "fn f(",
        "macro_rules! m { open",
        "macro_rules! m",
    ] {
        assert_eq!(interface_text(text), code_text(text), "{text}");
    }
}

// The module files a file loads, tagged: a test module's, a plain one's, a `#[path]` one's, beside a root or under the file's own name;
// one inside an inline module from that module's directory; nothing for one a `cfg_attr` stands on, or a word in a comment or a string.
#[test]
fn a_file_s_module_declarations_are_read_and_tagged() {
    let text = "//! mod in_doc;\n#![allow(dead_code)]\n// mod commented;\n/* mod blocked; */\nconst S: &str = \"mod quoted;\";\nconst C: char = '{';\nlet r#type = 1;\npub(crate) mod plain;\n#[cfg(test)]\nmod tests;\n#[cfg( test )]\n#[path = \"../x_tests.rs\"]\nmod pathed;\n#[path = \"y.rs\"]\nmod other;\n#[cfg_attr(test, path = \"z.rs\")]\nmod ambiguous;\n#[cfg(test)]\nmod inline {\n    mod nested;\n}\n#[cfg(test)]\nfn f() {}\nmod after;\n";
    assert_eq!(
        modules("rust/a/src/lib.rs", text),
        [
            "m:rust/a/src/plain.rs",
            "m:rust/a/src/plain/mod.rs",
            "t:rust/a/src/tests.rs",
            "t:rust/a/src/tests/mod.rs",
            "T:rust/a/x_tests.rs",
            "M:rust/a/src/y.rs",
            "t:rust/a/src/inline/nested.rs",
            "t:rust/a/src/inline/nested/mod.rs",
            "m:rust/a/src/after.rs",
            "m:rust/a/src/after/mod.rs",
        ]
    );
    // beside any other file its modules sit under its own name; a binary of src/bin is a root
    assert_eq!(
        modules("rust/a/src/x.rs", "#[cfg(test)]\nmod tests;\n"),
        ["t:rust/a/src/x/tests.rs", "t:rust/a/src/x/tests/mod.rs"]
    );
    assert_eq!(
        modules("rust/a/src/bin/tool.rs", "mod part;\n"),
        ["m:rust/a/src/bin/part.rs", "m:rust/a/src/bin/part/mod.rs"]
    );
    // a `#` that opens no attribute, a `mod` with no name, and an attribute left open
    assert!(modules(
        "rust/a/src/lib.rs",
        "macro_rules! m { ($($t:tt)#*) => {} }\nmod ;\n#[cfg(test)"
    )
    .is_empty());
    // the kept line carries them and reads them back
    let naming = [
        "#[cfg(test)]\nmod tests;\n// undocumented_",
        "unsafe_blocks\n",
    ]
    .concat();
    for (text, names) in [("#[cfg(test)]\nmod tests;\n", false), (&naming, true)] {
        let view = View::of("rust/a/src/lib.rs", text);
        assert_eq!(view.names_a_comment_lint(), names);
        let line = view.line("rust/a/src/lib.rs 1");
        assert_eq!(
            View::parse(line.trim_end()),
            Some(("rust/a/src/lib.rs 1".to_owned(), view))
        );
    }
}

// An inline module's own directory, its `#[path]`'s where one stands on it, as S2443's `whole_run` has it. Would catch its declarations
// read from the file's place, its `cfg(test)` lost, one under a `cfg_attr`, a function's block or a macro's taken for a module's.
#[test]
fn an_inline_module_s_declarations_are_read_from_its_own_directory() {
    let text = "#[path = \"../../b/src/run\"]\nmod whole {\n    #[path = \"../../../a/src/tests/held.rs\"]\n    mod ground;\n    mod tests;\n    #[cfg(test)]\n    mod deep {\n        mod far;\n    }\n}\nmod plain {\n    #[path = \"x.rs\"]\n    mod x;\n}\n#[cfg_attr(unix, path = \"u\")]\nmod maybe {\n    mod no;\n}\nfn f() { mod none; }\n}\nmod last;\n";
    assert_eq!(
        modules("k/a/src/tests.rs", text),
        [
            "M:k/a/src/tests/held.rs",
            "m:k/b/src/run/tests.rs",
            "m:k/b/src/run/tests/mod.rs",
            "t:k/b/src/run/deep/far.rs",
            "t:k/b/src/run/deep/far/mod.rs",
            "M:k/a/src/tests/plain/x.rs",
            "m:k/a/src/tests/last.rs",
            "m:k/a/src/tests/last/mod.rs",
        ]
    );
}

mod reach;

// Catches a comment, a blank line or an indent that would compile a crate again, and a change the compiler does see that would not.
#[test]
fn a_file_gives_the_compiler_its_code_its_docs_and_its_literals() {
    let of = |t: &str| compiled(t);
    let code = "/// doc\nfn f() {\n    g(\"a  // b\", 'x', r#\"\n\n/*\"#);\n}\n";
    for same in [
        "// top\n/// doc\nfn f() {\n\n  g(\"a  // b\", /* one\n two */ 'x', r#\"\n\n/*\"#); // end\n}",
        "//// four\n\n/// doc\nfn f() { g(\"a  // b\", 'x', r#\"\n\n/*\"#); }",
    ] {
        assert_eq!(of(code), of(same).as_str(), "{same}");
    }
    for other in [
        code.replace("/// doc", "/// docs"),
        code.replace("a  //", "a //"),
        code.replace("'x'", "'y'"),
        code.replace("\n\n/*", "\n/*"),
        code.replace("fn f", "/** block */ fn f"),
        code.replace("fn f", "fn g"),
    ] {
        assert_ne!(of(code), of(&other), "{other}");
    }
    assert_ne!(of("a/**/b"), of("ab"));
    assert_ne!(of("//! crate\na"), of("a"));
    for asks in ["line!()", "column!()", "Location::caller()"] {
        assert_ne!(of(asks), of(&format!("// moved\n{asks}")), "{asks}");
    }
}

// Catches a path built at compile time taken for none, and a macro only spoken of taken for one.
#[test]
fn a_path_no_plain_string_names_is_told_by_its_strings() {
    let of = |t: &str| compiled_in("rust/a/src/lib.rs", t);
    let named = vec!["rust/a/src/b.rs".to_owned()];
    assert_eq!(
        of("include_str!(\"b.rs\"); // include_str!(x)"),
        (named.clone(), Vec::new())
    );
    assert_eq!(
        of("f(\"include_str!(x)\", '\"'); my_include!(x); include!"),
        (Vec::new(), Vec::new())
    );
    let built = "include_bytes!(\"b.rs\"); include_str! (concat!(env!(\"D\"), \"/c\", $x, \".rs\")); include!($x)";
    let parts = vec![vec!["/c".to_owned(), ".rs".to_owned()], Vec::new()];
    assert_eq!(of(built), (named, parts));
}
