use super::*;

// What a crate's tests rest on, one file at a time: a build that leaves one out would let a red stand over its mend.
#[test]
fn a_crate_rests_on_its_own_files_those_it_is_built_from_its_reads_and_what_it_compiles_in() {
    let root = std::env::temp_dir().join(format!("s2081-rests-{}", std::process::id()));
    let put = |p: &str, text: &str| {
        let at = root.join(p);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    let krate = |n: &str, more: &str| {
        put(
            &format!("rust/{n}/Cargo.toml"),
            &format!("[package]\nname = \"{n}\"\n{more}"),
        );
    };
    krate("low", "");
    krate("mid", "[dependencies]\nlow = { path = \"../low\" }\n");
    krate(
        "top",
        "[dev-dependencies]\nmid = { path = \"../mid\" }\n[package.metadata.l7r]\nreads = [\"scripts/\"]\n",
    );
    krate("top/inner", "");
    krate("other", "");
    put(
        "rust/low/src/lib.rs",
        "const T: &str = include_str!(\n    \"../../../docs/table.txt\"\n);\n",
    );
    let rests = |p: &str| rests_on(&root, "rust/top", &["README.md", p]);
    for p in [
        "rust/top/src/lib.rs",
        "rust/mid/src/a.rs",
        "rust/low/src/lib.rs",
        "rust/Cargo.lock",
        "scripts/a.sh",
        "docs/table.txt",
    ] {
        assert!(rests(p), "{p}");
    }
    // a crate inside its directory is another's, and so is a crate it is not built from
    for p in [
        "rust/top/inner/src/lib.rs",
        "rust/other/src/lib.rs",
        "docs/other.txt",
        "specs/a.md",
    ] {
        assert!(!rests(p), "{p}");
    }
    assert!(!rests_on(&root, "rust/top", &[]));
    // a crate that is gone rests on whatever moved
    assert!(rests_on(&root, "rust/gone", &[]));
    let _ = std::fs::remove_dir_all(&root);
}
