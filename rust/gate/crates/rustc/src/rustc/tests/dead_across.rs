// A PUB FN CALLED ONLY FROM ANOTHER FAMILY IS NOT DEAD (494 T55, `dead.rs`'s `counted_dirs`): `rust/guard/shared`'s
// `lane_log::ref_name`, called in the gate's crates alone, was read dead while the uses were counted over its own family; batch
// lane-603's gate was red on it.

use std::collections::BTreeMap;

use super::super::{crates, dead::counted_dirs, dead_public, verdict_key, Reads};
use crate::checks::scratch;

// Four families: `low` (two functions), `top` built on it by path and calling one, `upper` built on `top`, and `other`, which names the second but does not
// build on `low`.
fn four_families() -> (l7r_base::tempdir::TempDir, std::path::PathBuf) {
    let root = scratch("rustc-dead-across");
    let make = |dir: &str, manifest: &str, lib: &str| {
        std::fs::create_dir_all(root.join(format!("rust/{dir}/src"))).unwrap();
        std::fs::write(root.join(format!("rust/{dir}/Cargo.toml")), manifest).unwrap();
        std::fs::write(root.join(format!("rust/{dir}/src/lib.rs")), lib).unwrap();
    };
    make(
        "low",
        "[package]\nname = \"low\"\n",
        "pub fn called_above() {}\npub fn named_elsewhere() {}\n",
    );
    make(
        "top",
        "[package]\nname = \"top\"\n[dependencies]\nlow = { path = \"../low\" }\n",
        "fn f() { low::called_above(); }\n",
    );
    make(
        "upper",
        "[package]\nname = \"upper\"\n[dependencies]\ntop = { path = \"../top\" }\n",
        "fn h() {}\n",
    );
    make(
        "other",
        "[package]\nname = \"other\"\n",
        "fn g() { named_elsewhere(); }\n",
    );
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    let low = root.join("rust/low/Cargo.toml");
    (root, low)
}

#[test]
fn a_function_called_only_by_a_family_built_on_its_crate_is_not_dead() {
    let (root, low) = four_families();
    // the call in `top` counts, and `upper`, built on `low` through `top`, is read too; the name in `other`, which does not build on `low`, does not
    assert_eq!(dead_public(&root, &low), ["named_elsewhere"]);
    let all = crates(&root, &[]);
    assert_eq!(
        counted_dirs(&root, &low, &all),
        [
            root.join("rust/low"),
            root.join("rust/top"),
            root.join("rust/upper")
        ]
    );
    // the dead key moves with a file of a family built on the crate, and not with one of a family that is not
    let ids = |top: &str, other: &str| -> BTreeMap<String, String> {
        [
            ("rust/low/src/lib.rs", "1"),
            ("rust/top/src/lib.rs", top),
            ("rust/other/src/lib.rs", other),
        ]
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
    };
    let key = |i: &BTreeMap<String, String>| {
        verdict_key(&root, &low, "dead", Reads::Source, &all, i, "c")
    };
    assert_ne!(key(&ids("2", "3")), key(&ids("4", "3")));
    assert_eq!(key(&ids("2", "3")), key(&ids("2", "5")));
}
