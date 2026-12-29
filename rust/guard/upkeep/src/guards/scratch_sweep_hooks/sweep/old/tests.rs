// A profile's old units, on a fixture of a library built three times and the crates built on it.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::plan;
use karo_os::tempdir::TempDir;

const HOUR: u64 = 3600;

// A unit of `package` built `hours` ago, of fingerprint `print`, with `features`, on the units of `deps`.
fn unit(
    p: &Path,
    (package, hash): (&str, &str),
    print: u64,
    hours: u64,
    deps: &[u64],
    features: &str,
) {
    let dir = p.join(format!(".fingerprint/{package}-{hash}"));
    for d in [&dir, &p.join("deps")] {
        std::fs::create_dir_all(d).unwrap();
    }
    let deps: Vec<_> = deps
        .iter()
        .map(|f| serde_json::json!([7, "x", false, f]))
        .collect();
    let said = serde_json::json!({"deps": deps, "features": features, "rustc": print});
    let named = dir.join(format!("lib-{package}"));
    std::fs::write(&named, format!("{:016x}", print.swap_bytes())).unwrap();
    std::fs::write(named.with_extension("json"), said.to_string()).unwrap();
    std::fs::write(p.join(format!("deps/lib{package}-{hash}.rlib")), "x").unwrap();
    let at = SystemTime::now() - Duration::from_secs(hours * HOUR);
    for f in [named.clone(), named.with_extension("json"), dir] {
        std::fs::File::open(f).unwrap().set_modified(at).unwrap();
    }
}

fn taken(p: &Path) -> Vec<Vec<String>> {
    let rel = |f: PathBuf| f.strip_prefix(p).unwrap().to_string_lossy().into_owned();
    let day = SystemTime::now() - Duration::from_secs(24 * HOUR);
    let units = plan(p, day, 1).into_iter();
    let mut out: Vec<Vec<String>> = units.map(|u| u.into_iter().map(rel).collect()).collect();
    out.sort();
    out
}

// Asserts DISK_SWEPT_BY_AGE.old_versions.
#[test]
fn a_unit_goes_once_a_later_build_of_the_same_stands_and_nothing_that_stays_was_built_on_it() {
    let p = TempDir::new("old-units");
    assert!(taken(&p).is_empty());
    // the only build of its crate, however old, and two builds of one crate with different features
    unit(&p, ("serde", "00000000000000a1"), 1, 900, &[], "[]");
    unit(&p, ("log", "00000000000000a2"), 2, 900, &[], "[]");
    unit(&p, ("log", "00000000000000a3"), 3, 10, &[], "[std]");
    assert!(taken(&p).is_empty());
    // a library built three times: the last stays, and so does the one within the day
    unit(&p, ("lib", "00000000000000b1"), 11, 90, &[1], "[]");
    unit(&p, ("lib", "00000000000000b2"), 12, 20, &[1], "[]");
    unit(&p, ("lib", "00000000000000b3"), 13, 2, &[1], "[]");
    std::fs::create_dir_all(p.join("build/lib-00000000000000b1")).unwrap();
    let first = [
        ".fingerprint/lib-00000000000000b1",
        "build/lib-00000000000000b1",
        "deps/liblib-00000000000000b1.rlib",
    ];
    assert_eq!(taken(&p), [first.map(str::to_owned).to_vec()]);
    // a crate whose last build was on the first keeps it
    unit(&p, ("app", "00000000000000c1"), 21, 80, &[11], "[]");
    assert!(taken(&p).is_empty());
    // built again on the last, its first build goes and the library's with it
    unit(&p, ("app", "00000000000000c2"), 22, 1, &[13], "[]");
    let gone: Vec<String> = taken(&p).into_iter().map(|u| u[0].clone()).collect();
    assert_eq!(gone, [".fingerprint/app-00000000000000c1", first[0]]);
}

// Asserts DISK_SWEPT_BY_AGE.old_versions.
#[test]
fn a_unit_whose_fingerprint_does_not_read_is_kept() {
    let p = TempDir::new("old-unread");
    for (hash, hours) in [("00000000000000a1", 90), ("00000000000000a2", 2)] {
        unit(&p, ("lib", hash), 1, hours, &[], "[]");
        let file = p.join(format!(".fingerprint/lib-{hash}/lib-lib.json"));
        let at = std::fs::metadata(&file).unwrap().modified().unwrap();
        std::fs::write(&file, "torn").unwrap();
        std::fs::File::open(&file)
            .unwrap()
            .set_modified(at)
            .unwrap();
    }
    assert!(taken(&p).is_empty());
}
