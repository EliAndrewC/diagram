use karo_gate_core::checks::scratch;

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
        "[dev-dependencies]\nmid = { path = \"../mid\" }\n[package.metadata.karo]\nreads = [\"scripts/\"]\n",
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

// The crates a manifest names by path, straight or through another, in the list's order; a path to no crate, one written another way
// than [`relative`] writes it and a crate's own name are none. Would catch a crate missed whose directory lies above, below or beside.
#[test]
fn a_crate_is_built_from_those_its_manifest_names_by_path() {
    let root = scratch("built-from");
    let write = |dir: &str, text: &str| {
        std::fs::create_dir_all(root.join(dir)).unwrap();
        std::fs::write(root.join(dir).join("Cargo.toml"), text).unwrap();
        root.join(dir).join("Cargo.toml")
    };
    let all = [
        write("rust/gate", "[dependencies]\na = { path = \"crates/a\" }\n[dev-dependencies]\ng = { path = \"../guard\" }\n"),
        write("rust/gate/crates/a", "[package]\nname = \"b\"\n[dependencies]\nc = { path = \"../c\" }\ngone = { path = \"../gone\" }\n[dev-dependencies]\na = { path = \".\" }\n"),
        write("rust/gate/crates/b", "x = \"./../a\"\n"),
        write("rust/gate/crates/c", "up = { path = \"../a\" }\nroot = { path = \"../..\" }\n"),
        write("rust/guard", ""),
    ];
    let of = |found: Vec<&PathBuf>| -> Vec<usize> {
        let at = |m: &PathBuf| all.iter().position(|a| a == m).unwrap();
        found.into_iter().map(at).collect()
    };
    let each: Vec<Vec<usize>> = all.iter().map(|m| of(depended(&root, m, &all))).collect();
    assert_eq!(
        each,
        [vec![1, 4, 3], vec![3, 0, 4], vec![], vec![0, 1, 4], vec![]]
    );
    let straight = |i: usize, dev| of(built_from(&root, &all[i], &all, dev).iter().collect());
    assert_eq!(
        (straight(0, true), straight(0, false)),
        (vec![1, 4], vec![1])
    );
    assert_eq!(
        (straight(1, true), straight(3, true)),
        (vec![3], vec![0, 1])
    );
}
