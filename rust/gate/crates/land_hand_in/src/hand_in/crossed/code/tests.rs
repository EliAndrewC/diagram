use super::{manifest, rust, Decl, Seen, Uses};

fn decls(text: &str) -> Vec<(String, Seen, String)> {
    let code = rust(text);
    let of = |d: Decl| (d.name, d.seen, d.words);
    code.decls.into_iter().map(of).collect()
}

fn one(name: &str, seen: Seen, words: &str) -> (String, Seen, String) {
    (name.to_owned(), seen, words.to_owned())
}

#[test]
fn a_declaration_is_its_words_to_its_body_a_type_s_with_it() {
    let text = "pub fn a(x: &str) -> [u8; 3] { b() }\npub(crate) async fn b() {}\nstruct C { d: u8 }\npub type E = u8;\nconst F: [u8; 2] = [1, 2];\nmod g;\nenum H { I { j: u8 }, K }\n";
    assert_eq!(
        decls(text),
        [
            one("C", Seen::Module, "struct C { d : u8"),
            one("E", Seen::All, "type E = u8"),
            one("F", Seen::Module, "const F : [ u8 ; ]"),
            one("H", Seen::Module, "enum H { I { j : u8 } , K"),
            one("a", Seen::All, "fn a ( x : & str ) - > [ u8 ; ]"),
            one("b", Seen::Crate, "fn b ( )"),
            one("g", Seen::Module, "mod g"),
        ]
    );
    // a tuple's and a call's parenthesis before a declaration is no `pub(..)`, a raw pointer's `const` none at all
    assert_eq!(
        decls("m!(x) fn a(p: *const u8);"),
        [one("a", Seen::Module, "fn a ( p : * const u8 )")]
    );
}

#[test]
fn a_re_export_declares_each_leaf_and_a_private_use_none() {
    assert_eq!(
        decls("pub use a::{b, c::d};\npub(super) use e as f;\nuse g::h;\n"),
        [
            one("b", Seen::All, "use"),
            one("d", Seen::All, "use"),
            one("f", Seen::Crate, "use"),
        ]
    );
}

// A change of a body, a comment or a value alone loses no declaration, nor does a removal exported again; a changed signature and a
// plain removal do.
#[test]
fn a_declaration_is_lost_where_it_is_gone_or_altered_and_not_exported_again() {
    let old =
        rust("pub fn a() { x() }\npub fn b() {}\npub fn c() {}\nconst D: u8 = 1;\npub fn e() {}\n");
    let new =
        rust("// n\npub fn a() { y() }\npub fn b(z: u8) {}\npub use f::c;\nconst D: u8 = 2;\n");
    let lost: Vec<&str> = old.lost(&new).iter().map(|d| d.name.as_str()).collect();
    assert_eq!(lost, ["b", "e"]);
}

#[test]
fn a_use_is_a_name_where_one_may_stand_and_a_binding_is_the_file_s_own() {
    let code = rust("fn a(p: u8, q: &mut T) { let v = b::c(p); v.m(1); v.f; for i in 0..3 {} k.map(|w| w); A | B; }");
    let of = |w: &str| code.uses.get(w).copied().unwrap_or_default();
    let plain = |plain| Uses { plain, method: 0 };
    assert_eq!(of("c"), plain(1));
    assert_eq!(of("T"), plain(1));
    assert_eq!(of("B"), plain(1));
    assert_eq!(
        of("m"),
        Uses {
            plain: 0,
            method: 1
        }
    );
    // a field read is no use, a number no word
    assert_eq!(of("f"), plain(0));
    for own in ["a", "p", "q", "v", "i", "w"] {
        assert!(code.own.contains(own), "{own}");
    }
    assert!(!code.own.contains("T") && !code.own.contains("B"));
}

// Words in literals are not the code's, an escaped or raw quote ends none early, a lifetime is no opening quote.
#[test]
fn literals_hold_no_names() {
    let text = r##"fn a<'x>(s: &'x str) { b("c \" d", r#"e " f"#, br"g", '"', '\'', '\\', h) }"##;
    let words: Vec<String> = rust(text).words.into_iter().collect();
    assert_eq!(words, ["a", "b", "fn", "h", "s", "str"]);
    // a source cut short is read as it stands
    let words: Vec<String> = rust("a \"b").words.into_iter().collect();
    assert_eq!(words, ["a"]);
    let words: Vec<String> = rust("a '\\").words.into_iter().collect();
    assert_eq!(words, ["a"]);
}

#[test]
fn a_method_takes_self() {
    let method = |text: &str| rust(text).decls.pop_first().unwrap().method();
    assert!(method("fn a(&mut self, b: u8)") && method("fn a<T>(self)"));
    assert!(!method("fn a(b: u8)") && !method("fn a()") && !method("struct A(u8);"));
}

#[test]
fn a_manifest_declares_its_dependencies() {
    let text = "[package]\nname = \"x\"\n[dependencies]\na-b = { path = \"../a\" }\n\n[lints]\nworkspace = true\n";
    let decls: Vec<Decl> = manifest(text).decls.into_iter().collect();
    let words = "a-b = { path = \"../a\" }".to_owned();
    let name = "a_b".to_owned();
    let seen = Seen::Crate;
    assert_eq!(decls, [Decl { name, seen, words }]);
}
