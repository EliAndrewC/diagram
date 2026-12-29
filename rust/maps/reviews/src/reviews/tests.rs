// The worlds the tests of these modules stand in: the reviews' shared ones (`karo_gate_review_worlds`), and here a world's maps and sheets,
// drawn and current as the drawing cache tells it. They are read by `super::tests`.

use std::path::Path;

use serde_json::json;

pub(super) use karo_gate_review_worlds::*;

// A map folder: its manifest with these ink classes; in the live pool its spec too, which makes it a hamlet to the pool walk (a legacy
// folder with its manifest alone is a frozen exhibit). A live hamlet's elements are its Rust drawing's: `drawn` draws one.
pub(super) fn map(root: &Path, tree: &str, name: &str, classes: &[&str]) {
    if tree == "pool" {
        put(
            root,
            &format!("{tree}/hamlets/{name}/{name}.spec.json"),
            "{}",
        );
    }
    put(
        root,
        &format!("{tree}/hamlets/{name}/{name}.json"),
        &census(classes),
    );
}

fn census(classes: &[&str]) -> String {
    let census: serde_json::Map<String, serde_json::Value> = classes
        .iter()
        .map(|c| ((*c).to_owned(), json!(1)))
        .collect();
    json!({"ink_classes": census}).to_string()
}

// A live hamlet with its tracked manifest and the Rust driver's current drawing, both holding these classes.
pub(super) fn hamlet(root: &Path, name: &str, classes: &[&str]) {
    map(root, "pool", name, classes);
    drawn(root, name, classes);
}

// The Rust driver's drawing of the live hamlet `name` as the generation cache publishes it: its `.driver.json` holding these classes as
// its ink census, the entry's meta naming it and the stand-in engine the stub launcher names, so the drawing is current.
pub(super) fn drawn(root: &Path, name: &str, classes: &[&str]) {
    drawn_as(root, name, &census(classes));
}

// The driver's current drawing of `name` with this record (`drawn`'s, its text given).
pub(super) fn drawn_as(root: &Path, name: &str, record: &str) {
    put(
        root,
        &format!("pool/hamlets/{name}/{name}.driver.json"),
        record,
    );
    entry(
        root,
        "hamlets",
        name,
        "hamlet",
        ".spec.json",
        ".driver.json",
    );
}

// A generated compound, drawn and current: its program, its `.svg` tagging these kinds and the cache entry the building-map engine's
// stand-in names, as `drawn` does for a hamlet.
pub(super) fn compound(root: &Path, name: &str, kinds: &[&str]) {
    sheet(root, "pool", name, kinds);
    put(
        root,
        &format!("pool/compounds/{name}/{name}.compound.json"),
        "{}",
    );
    entry(
        root,
        "compounds",
        name,
        "building-maps",
        ".compound.json",
        ".svg",
    );
}

// Generated compound `name` drawn again as `svg`, and current: a change the code cannot tell is judged on the drawn marks.
pub(super) fn redraw(root: &Path, name: &str, svg: &str) {
    put(root, &format!("pool/compounds/{name}/{name}.svg"), svg);
    entry(
        root,
        "compounds",
        name,
        "building-maps",
        ".compound.json",
        ".svg",
    );
}

// The generation cache's entry for `pool/<tier>/<name>`, drawn by `engine` (the stand-in the stub launcher names) from its spec, with
// its one artifact, so the drawing is served as current.
fn entry(root: &Path, tier: &str, name: &str, engine: &str, spec: &str, artifact: &str) {
    use l7r_gate_pool::cache::{engine as eng, entry, stat, table, DIR, ENTRIES, TABLE};
    use std::os::unix::fs::MetadataExt as _;
    let dir = root.join("pool").join(tier).join(name);
    // the tree's own git directory, a linked worktree's too, as the stand-in launcher names it
    let bin = karo_text::layout::own_git_dir(root).join("engine.bin");
    std::fs::write(&bin, "a stand-in engine").unwrap();
    let spec = dir.join(format!("{name}{spec}"));
    let artifact = format!("{name}{artifact}");
    let md = std::fs::metadata(dir.join(&artifact)).unwrap();
    let meta = entry::Meta {
        engine: engine.to_owned(),
        engine_id: eng::identity(&bin).unwrap().0,
        skip_render: false,
        spec: entry::Record {
            path: spec.display().to_string(),
            stat: stat::stat(&spec),
            hashed: 0,
            digest: karo_base::sha256::hex(&std::fs::read(&spec).unwrap()),
        },
        artifacts: vec![entry::Artifact {
            name: artifact,
            size: md.size(),
            mtime: i128::from(md.mtime()) * 1_000_000_000 + i128::from(md.mtime_nsec()),
            ino: md.ino(),
        }],
        key: "k".to_owned(),
        reads: 0,
    };
    let at = root.join(DIR).join(ENTRIES).join(tier).join(name);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join(entry::META), meta.json()).unwrap();
    std::fs::write(root.join(DIR).join(TABLE), format!("{}\n", table::HEADER)).unwrap();
}

// A building sheet: its SVG tagging these kinds, in a tier the building types declaration declares, by which the pool walk tells a hand
// sheet.
pub(super) fn sheet(root: &Path, tree: &str, name: &str, kinds: &[&str]) {
    put(
        root,
        l7r_gate_pool::DECLARATION,
        r#"[{"tier": "compounds"}]"#,
    );
    let tags = kinds.iter().fold(String::new(), |mut t, k| {
        let _ = std::fmt::Write::write_fmt(&mut t, format_args!("<g data-kind=\"{k}\"/>"));
        t
    });
    put(
        root,
        &format!("{tree}/compounds/{name}/{name}.svg"),
        &format!("<svg>{tags}</svg>"),
    );
}

fn read(root: &Path, rel: &str) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(root.join(rel)).unwrap()).unwrap()
}

// The cache's entry of each drawing names the drawing as it stands, a redrawn one's too: a review reads a drawing whose entry is of
// another as not drawn.
#[test]
fn a_drawing_is_entered_as_it_stands() {
    use l7r_gate_pool::cache::{entry::META, DIR, ENTRIES};
    let r = bare("drawn");
    let size = |tier: &str, name: &str| {
        let meta = read(&r, &format!("{DIR}/{ENTRIES}/{tier}/{name}/{META}"));
        meta["artifacts"].to_string()
    };
    hamlet(&r, "a", &["well"]);
    let manifest = read(&r, "pool/hamlets/a/a.json");
    assert_eq!(manifest, json!({"ink_classes": {"well": 1}}));
    assert_eq!(read(&r, "pool/hamlets/a/a.driver.json"), manifest);
    let first = size("hamlets", "a");
    drawn_as(&r, "a", "{\"ink_classes\": {}}");
    assert_ne!(size("hamlets", "a"), first);
    // a folder outside the live pool is a frozen exhibit, with no spec
    map(&r, "legacy", "b", &[]);
    assert!(!r.join("legacy/hamlets/b/b.spec.json").exists());
    compound(&r, "c", &["hall"]);
    let svg = std::fs::read_to_string(r.join("pool/compounds/c/c.svg")).unwrap();
    assert_eq!(svg, "<svg><g data-kind=\"hall\"/></svg>");
    let first = size("compounds", "c");
    redraw(&r, "c", "<svg/>");
    assert_ne!(size("compounds", "c"), first);
}
