use super::{tokens, Paths};
use crate::sides::{Lists, Side};

const LISTS: &str = r#"{
  "factory": ["tools/", "GUIDE.md"],
  "map project": ["cakes/", "tools/icing/"]
}"#;
const FILES: [&str; 9] = [
    "tools/a.rs",
    "tools/tests.rs",
    "tools/icing/white.rs",
    "tools/icing/tests.rs",
    "cakes/plum/stones.rs",
    "GUIDE.md",
    "cakes/GUIDE.md",
    "LICENSE.txt",
    "other/LICENSE.txt",
];

// Would catch a folder named without its last `/` missed, a file named by its last parts missed, prose taken for a path, and a name that
// files of both sides share taken for one of them.
#[test]
fn a_name_has_the_side_of_what_it_names() {
    let lists = Lists::of(LISTS, "[]").unwrap();
    let tracked = FILES.map(str::to_owned);
    let mut paths = Paths::of(&tracked, &lists);
    let (factory, cakes) = (Some(Side::Factory), Some(Side::MapProject));
    let table = [
        ("tools/a.rs", factory),
        ("tools/icing", cakes),
        ("tools/icing/", cakes),
        ("cakes/", cakes),
        ("cakes/plum/gone.rs", cakes),
        ("cakes/pear", None),
        ("../cakes/plum", cakes),
        ("/cakes/plum/stones.rs", cakes),
        ("/home/bakery/cakes/plum", cakes),
        ("white.rs", cakes),
        ("icing/white.rs", cakes),
        ("a.rs", factory),
        ("tests.rs", None),
        ("LICENSE.txt", None),
        ("self.side", None),
        ("and/or", None),
        ("GUIDE.md", None),
        ("/GUIDE.md", None),
        ("cakes/GUIDE.md", cakes),
        ("/cakes", None),
        ("plum/", None),
    ];
    for (name, side) in table {
        assert_eq!(paths.side(name), side, "{name}");
        assert_eq!(paths.side(name), side, "{name}, asked again");
    }
}

#[test]
fn a_name_ends_where_a_placeholder_or_a_mark_breaks_it_off() {
    let line = "see `cakes/{name}.html`, cakes/*/x.rs:12 and white.rs. Or ... no/yes, plum";
    let told: Vec<&str> = tokens(line).iter().map(|t| &line[t.0..t.1]).collect();
    let wanted = ["cakes/", ".html", "cakes/", "/x.rs", "white.rs", "no/yes"];
    assert_eq!(told, wanted);
}
