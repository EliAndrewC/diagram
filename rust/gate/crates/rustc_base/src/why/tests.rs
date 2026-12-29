// What a compile's line says of each crate it compiled (`why.rs`): cargo's log as cargo 1.87 writes it, and a build directory made by
// hand. The real cargo's log is read in `rustc`'s `tests.rs`, `the_real_cargo_tests_a_real_crate`.

use std::path::Path;
use std::time::{Duration, SystemTime};

use karo_gate_core::checks::scratch;
use serde_json::{json, Value};

use super::{ask, of_file, taken, units, ASK, SERVED};

fn log(package: &str, mode: &str, state: &str, words: &str) -> String {
    let head = format!("   0.1s  INFO prepare_target{{force=false package_id={package} v0.1.0 (/w/{package}) target=\"{package}\"}}: cargo::core::compiler::fingerprint: ");
    format!("{head}fingerprint {state} for {package} v0.1.0 (/w/{package})/{mode}/TargetInner {{ .. }}\n{head}    {words}\n")
}

// Asserts GATE_TIME_ATTRIBUTED.units_named.
// Catches a log line left in a red build's words, a word of cargo's taken with them, and a reason read wrong.
#[test]
fn cargo_s_log_is_taken_out_of_its_words_and_each_reason_said() {
    let dirty = |words: &str| log("a", "Build", "dirty", &format!("dirty: {words}"));
    let missing = log("b", "Test", "error", "err: failed to read `/t/x`");
    let causes = "\nCaused by:\n    No such file or directory (os error 2)\n";
    let stderr = [
        "warning: x\n".to_owned(),
        missing,
        causes.to_owned(),
        "error: y\n\n    kept\n".to_owned(),
        dirty("FsStatusOutdated(StaleDepFingerprint { name: \"karo_base\" })"),
        dirty("FsStatusOutdated(StaleDependency { name: \"karo_os\", dep_mtime: 2, max_mtime: 1 })"),
        dirty("FsStatusOutdated(StaleItem(ChangedFile { reference: \"/t/dep\", stale: \"/w/a/src/lib.rs\", stale_mtime: 1 }))"),
        dirty("FsStatusOutdated(StaleItem(MissingFile(\"/w/a/old.rs\")))"),
        dirty("RustflagsChanged { old: [], new: [] }"),
        log("c", "RunCustomBuild", "dirty", "dirty: RustflagsChanged { old: [] }"),
        log("d", "Check { test: true }", "dirty", "dirty: Forced"),
        log("d", "Build", "dirty", "stale: a line that is no reason"),
    ]
    .concat();
    let (stdout, words) = taken("plain".to_owned(), &stderr);
    assert_eq!(words, "warning: x\nerror: y\n\n    kept\n");
    let (plain, rest) = stdout.split_once('\n').unwrap();
    assert_eq!(plain, "plain");
    let said: Vec<Value> = units(rest);
    let whys: Vec<(&str, &str, &str)> = said
        .iter()
        .map(|u| {
            assert_eq!(u["made"], false);
            let word = |k: &str| u[k].as_str().unwrap();
            (word("crate"), word("kind"), word("why"))
        })
        .collect();
    assert_eq!(
        whys,
        [
            ("b", "test", "none"),
            ("a", "", "dep karo_base"),
            ("a", "", "dep karo_os"),
            ("a", "", "file /w/a/src/lib.rs"),
            ("a", "", "gone /w/a/old.rs"),
            ("a", "", "RustflagsChanged"),
            ("d", "test", "Forced"),
        ]
    );
    // a run with no log is as it was
    let quiet = taken("out".to_owned(), "err\n");
    assert_eq!(quiet, ("out".to_owned(), "err\n".to_owned()));
}

// Asserts GATE_TIME_ATTRIBUTED.units_named.
// Only a call that reads cargo's messages asks: a run of tests would hand the variable to what they start.
#[test]
fn only_a_call_that_reads_cargo_s_messages_asks_why() {
    let asked = |arg: &str| {
        let mut env = std::collections::BTreeMap::new();
        ask(&["test".to_owned(), arg.to_owned()], &mut env);
        env.contains_key(ASK.0)
    };
    assert!(asked("--message-format=json"));
    assert!(asked("--message-format=json-render-diagnostics"));
    assert!(!asked("--quiet"));
}

// A fingerprint at `target`: begun, then written `secs` later, of these settings.
fn print(target: &Path, name: &str, kind: &str, secs: u64, settings: &Value) {
    let dir = target.join("debug/.fingerprint").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{kind}.json")), settings.to_string()).unwrap();
    let begun = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    for (file, at) in [
        ("invoked.timestamp", begun),
        (kind, begun + Duration::from_secs(secs)),
    ] {
        let f = std::fs::File::create(dir.join(file)).unwrap();
        f.set_modified(at).unwrap();
    }
}

fn artifact(dir: &Path, name: &str, file: &Path, test: bool) -> String {
    let v = json!({
        "reason": "compiler-artifact", "fresh": false,
        "package_id": format!("path+file://{}#0.1.0", dir.display()),
        "manifest_path": dir.join("Cargo.toml"),
        "target": {"name": name, "kind": ["lib"]},
        "profile": {"opt_level": "0", "test": test},
        "features": ["testkit"], "filenames": [file],
    });
    format!("{v}\n")
}

// Asserts GATE_TIME_ATTRIBUTED.units_named.
// Catches a unit whose time, content or neighbors are read from another unit.
#[test]
fn a_unit_says_its_time_its_content_and_what_stands_beside_it() {
    let root = scratch("why-units");
    let (dir, target) = (root.join("a"), root.join("t"));
    std::fs::create_dir_all(dir.join("inner")).unwrap();
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("Cargo.toml"), "a").unwrap();
    std::fs::write(dir.join("src/lib.rs"), "one").unwrap();
    let hash = |c: char| c.to_string().repeat(16);
    let lib = target.join(format!("debug/deps/liba-{}.rlib", hash('1')));
    let text = artifact(&dir, "a", &lib, false)
        + &json!({"reason": "karo-why", "package": "a", "target": "a", "test": false, "why": "none"})
            .to_string();
    let one = || units(&text).remove(0);
    // no build directory: what cargo's message says alone
    let bare = one();
    assert_eq!(
        (&bare["why"], &bare["kind"]),
        (&json!("none"), &json!("lib"))
    );
    assert!(bare.get("secs").is_none() && bare.get("unit").is_none());
    let settings = |features: &str, profile: u32| json!({"features": features, "profile": profile});
    print(
        &target,
        &format!("a-{}", hash('1')),
        "lib-a",
        7,
        &settings("[testkit]", 1),
    );
    let alone = one();
    assert_eq!(alone["secs"], 7.0);
    assert_eq!(alone["unit"], hash('1'));
    assert_eq!(alone["kind"], "lib-a");
    assert_eq!(alone["profile"], "opt 0");
    assert_eq!(alone["features"], json!(["testkit"]));
    assert_eq!(alone["why"], "none");
    // of the builds beside it the nearest is named; another crate's and another kind's are not looked at
    print(
        &target,
        &format!("a-{}", hash('2')),
        "test-lib-a",
        1,
        &settings("[testkit]", 1),
    );
    print(
        &target,
        &format!("b-{}", hash('3')),
        "lib-a",
        1,
        &settings("[testkit]", 1),
    );
    print(
        &target,
        &format!("a-{}", hash('4')),
        "lib-a",
        1,
        &settings("[]", 2),
    );
    assert_eq!(one()["why"], "none: features, profile");
    print(
        &target,
        &format!("a-{}", hash('5')),
        "lib-a",
        1,
        &settings("[]", 1),
    );
    assert_eq!(one()["why"], "none: features");
    print(
        &target,
        &format!("a-{}", hash('6')),
        "lib-a",
        1,
        &settings("[testkit]", 1),
    );
    assert_eq!(one()["why"], "none: same");
    std::fs::write(
        target.join(format!("debug/.fingerprint/a-{}/lib-a.json", hash('1'))),
        "",
    )
    .unwrap();
    assert_eq!(one()["why"], "none");
    // the content is the crate's own files': one more inside a crate that stands in it changes nothing
    std::fs::write(dir.join("inner/Cargo.toml"), "x").unwrap();
    assert_eq!(one()["content"], bare["content"]);
    std::fs::write(dir.join("src/lib.rs"), "two").unwrap();
    assert_ne!(one()["content"], bare["content"]);
    // a program put where it is used has no hash in its name: the newest build of it is its
    print(
        &target,
        &format!("a-{}", hash('7')),
        "bin-tool",
        2,
        &settings("", 1),
    );
    print(
        &target,
        &format!("a-{}", hash('8')),
        "bin-tool",
        3,
        &settings("", 1),
    );
    let bin = units(&artifact(&dir, "tool", &target.join("debug/tool"), false)).remove(0);
    assert_eq!(
        (&bin["unit"], &bin["secs"]),
        (&json!(hash('8')), &json!(3.0))
    );
    assert!(bin.get("why").is_none());
    // an outside crate, named in its id, has no content
    let outside = artifact(&dir, "a", &lib, false)
        .replace("path+file", "registry+https")
        .replace("#0.1.0", "#serde@1.0");
    let outside = units(&outside).remove(0);
    assert_eq!(outside["crate"], "serde");
    assert!(outside.get("content").is_none());
}

// Asserts GATE_TIME_ATTRIBUTED.units_named.
// Catches a tool build's file, its messages and its log in one, read for its messages alone, and a build run twice losing the first run's.
#[test]
fn a_file_of_messages_and_log_together_gives_the_units_of_both() {
    let lib = Path::new("/nowhere/t/tool/deps/liba.rlib");
    let one = artifact(Path::new("/nowhere/a"), "a", lib, false);
    let forced = log("a", "Build", "dirty", "dirty: Forced");
    let left = log("b", "Build", "dirty", "dirty: RustflagsChanged { old: [] }");
    let got = of_file(&[&*one, &forced, &one, &left].concat());
    let whys: Vec<(&Value, &Value)> = got.iter().map(|u| (&u["crate"], &u["why"])).collect();
    assert_eq!(
        whys,
        [
            (&json!("a"), &json!("Forced")),
            (&json!("a"), &Value::Null),
            (&json!("b"), &json!("RustflagsChanged")),
        ]
    );
    assert_eq!(of_file("not cargo's\n"), Vec::<Value>::new());
}

// Asserts GATE_TIME_ATTRIBUTED.units_named.
// Catches a crate served by the shared cache read as compiled (33 crates and 181 s of one run, 2026-12-26), and one compiled later without the
// cache read as served by the mark of the build before.
#[test]
fn a_unit_the_shared_cache_served_says_so_and_an_older_mark_does_not() {
    let root = scratch("why-served");
    let (dir, target) = (root.join("a"), root.join("t"));
    std::fs::create_dir_all(&dir).unwrap();
    let hash = "1".repeat(16);
    let lib = target.join(format!("debug/deps/liba-{hash}.rlib"));
    let text = artifact(&dir, "a", &lib, false);
    let name = format!("a-{hash}");
    print(&target, &name, "lib-a", 7, &json!({}));
    let served = || units(&text).remove(0).get("served").cloned();
    assert_eq!(served(), None);
    let mark = target.join("debug/.fingerprint").join(name).join(SERVED);
    let mark = std::fs::File::create(mark).unwrap();
    let begun = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    for (at, want) in [
        (begun, Some(json!(true))),
        (begun - Duration::from_secs(1), None),
    ] {
        mark.set_modified(at).unwrap();
        assert_eq!(served(), want);
    }
}
