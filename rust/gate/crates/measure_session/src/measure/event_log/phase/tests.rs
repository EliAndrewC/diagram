// The shell's door to the Phase writer: each span a line in the one form, a bad span refused whole.

use karo_text::env::Rooted;
use serde_json::Value;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn lines(root: &std::path::Path) -> Vec<Value> {
    std::fs::read_dir(root.join(".git/karo-events"))
        .unwrap()
        .flatten()
        .flat_map(|f| {
            std::fs::read_to_string(f.path())
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .map(|l| serde_json::from_str(&l).unwrap())
        .collect()
}

#[test]
fn each_span_writes_its_phase_line() {
    let d = crate::checks::scratch("measure-phase-door");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    let words = [
        "--root",
        &root,
        "--src",
        "hooks",
        "--make",
        "done",
        "suite:10:12.5:0:test-a.sh",
        "suite:11:13:1",
    ];
    let r = super::cli(&args(&words), env.reader());
    assert_eq!((r.code, r.stderr.as_str()), (0, ""));
    let got = lines(&d);
    let steps: Vec<(&str, &str, &str, i64, &str, &str)> = got
        .iter()
        .map(|l| {
            (
                l["src"].as_str().unwrap(),
                l["step"].as_str().unwrap(),
                l["t0"].as_str().unwrap(),
                l["code"].as_i64().unwrap(),
                l["make"].as_str().unwrap(),
                l["name"].as_str().unwrap_or(""),
            )
        })
        .collect();
    let want = [
        (
            "hooks",
            "suite",
            "1970-01-01T00:00:10.000Z",
            0,
            "done",
            "test-a.sh",
        ),
        ("hooks", "suite", "1970-01-01T00:00:11.000Z", 1, "done", ""),
    ];
    assert_eq!(steps, want);
    let ends: Vec<&str> = got.iter().map(|l| l["t1"].as_str().unwrap()).collect();
    let want_ends = ["1970-01-01T00:00:12.500Z", "1970-01-01T00:00:13.000Z"];
    assert_eq!(ends, want_ends);
}

// A failed hook suite's span carries its kept log, relative to the common git directory, as the line's `log`.
#[test]
fn a_span_carries_its_kept_log() {
    let d = crate::checks::scratch("measure-phase-door-log");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    let words = [
        "--root",
        &root,
        "--src",
        "hooks",
        "--make",
        "done",
        "suite:10:12:1:state-sync.sh:karo-hooks-failed/20261126T182700Z-state-sync.sh-p7.log",
        "suite:11:13:0:test-a.sh",
    ];
    let r = super::cli(&args(&words), env.reader());
    assert_eq!(r.code, 0);
    let got: Vec<(String, Option<String>)> = lines(&d)
        .iter()
        .map(|l| (l["name"].to_string(), l.get("log").map(Value::to_string)))
        .collect();
    let log = "\"karo-hooks-failed/20261126T182700Z-state-sync.sh-p7.log\"";
    let want = [
        ("\"state-sync.sh\"".to_owned(), Some(log.to_owned())),
        ("\"test-a.sh\"".to_owned(), None),
    ];
    assert_eq!(got, want);
}

#[test]
fn a_span_it_cannot_read_writes_nothing() {
    let d = crate::checks::scratch("measure-phase-door-bad");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    for bad in [
        "suite:x:1:0",
        ":1:2:0",
        "suite:1:2",
        "suite:1:2:z",
        "suite:-1:2:0",
        "suite:1:inf:0",
    ] {
        let r = super::cli(
            &args(&["--root", &root, "--src", "hooks", bad]),
            env.reader(),
        );
        assert_eq!(r.code, 2, "{bad}");
    }
    let none = [
        super::cli(&args(&["--src", "hooks"]), env.reader()).code,
        super::cli(&args(&["--root", &root]), env.reader()).code,
    ];
    assert_eq!(none, [2, 2]);
    // no --make: the outermost make above the test, if any; the feature named
    let r = super::cli(
        &args(&[
            "--root",
            &root,
            "--src",
            "quick",
            "--feature",
            "999",
            "quick:1:2:0",
        ]),
        env.reader(),
    );
    assert_eq!(r.code, 0);
    let got = lines(&d);
    assert_eq!(got.len(), 1);
}

// `--task` names the task the lines are filed under, so that `closing-checks.sh`'s launch line stands under the same task as the call
// that made it, and the count of static runs reads the two together.
#[test]
fn a_named_task_is_the_lines_task() {
    let d = crate::checks::scratch("measure-phase-door-task");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    let words = [
        "--root",
        &root,
        "--src",
        "closing-checks",
        "--make",
        "closing-checks",
        "--task",
        "T7",
        "static-started:1:1:0",
    ];
    let r = super::cli(&args(&words), env.reader());
    assert_eq!((r.code, r.stderr.as_str()), (0, ""));
    let got: Vec<(String, String)> = lines(&d)
        .iter()
        .map(|l| (l["step"].to_string(), l["task"].to_string()))
        .collect();
    assert_eq!(
        got,
        [("\"static-started\"".to_owned(), "\"T7\"".to_owned())]
    );
}

// `--nested` marks each line `"nested": true`, for a step whose span another recorded step already holds; a line without it carries no
// such key.
#[test]
fn nested_marks_each_line() {
    let d = crate::checks::scratch("measure-phase-door-nested");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    let base = ["--root", &root, "--src", "rust", "--make", "rust-test"];
    let nested = [&base[..], &["--nested", "tool-build:1:2:0:karo-gate"]].concat();
    let plain = [&base[..], &["tool-build:3:4:0:karo-gate"]].concat();
    assert_eq!(super::cli(&args(&nested), env.reader()).code, 0);
    assert_eq!(super::cli(&args(&plain), env.reader()).code, 0);
    let mut got: Vec<(String, Value)> = lines(&d)
        .iter()
        .map(|l| (l["t0"].as_str().unwrap().to_owned(), l["nested"].clone()))
        .collect();
    got.sort_by(|a, b| a.0.cmp(&b.0));
    let want = [
        ("1970-01-01T00:00:01.000Z".to_owned(), Value::Bool(true)),
        ("1970-01-01T00:00:03.000Z".to_owned(), Value::Null),
    ];
    assert_eq!(got, want);
}

#[test]
fn findings_ride_on_each_span_of_the_call_and_on_none_without_them() {
    let d = crate::checks::scratch("measure-phase-findings");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    let words = [
        "--root",
        &root,
        "--src",
        "static",
        "--make",
        "done",
        "--finding",
        "rust-checks: lint FAILED on rust/x",
        "--finding",
        "--a line opening with dashes",
        "static:10:12:1:rust lint:karo-static-failed/a.log",
    ];
    let r = super::cli(&args(&words), env.reader());
    assert_eq!((r.code, r.stderr.as_str()), (0, ""));
    let got = lines(&d);
    assert_eq!(got.len(), 1);
    assert_eq!(
        got[0]["findings"],
        serde_json::json!([
            "rust-checks: lint FAILED on rust/x",
            "--a line opening with dashes"
        ])
    );
    assert_eq!(got[0]["log"], "karo-static-failed/a.log");
    assert_eq!(got[0]["name"], "rust lint");
    let g = crate::checks::scratch("measure-phase-no-findings");
    std::fs::create_dir_all(g.join(".git")).unwrap();
    let root = g.display().to_string();
    let r = super::cli(
        &args(&[
            "--root",
            &root,
            "--src",
            "static",
            "--make",
            "done",
            "static:10:12:0:rust dead:",
        ]),
        env.reader(),
    );
    assert_eq!(r.code, 0);
    assert!(lines(&g)[0].get("findings").is_none());
    // a --finding with no line after it is the usage
    let r = super::cli(
        &args(&["--root", &root, "--src", "static", "--finding"]),
        env.reader(),
    );
    assert_eq!(r.code, 2);
}

// `--wide` says on each line why a tool build was told to take a wide slot; a line without it carries no such key.
#[test]
fn wide_says_why_on_each_line() {
    let d = crate::checks::scratch("measure-phase-door-wide");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    let base = ["--root", &root, "--src", "rust", "--make", "x"];
    let why = [
        &base[..],
        &["tool-build:1:2:0:karo-gate", "--wide", "newer: a b"],
    ]
    .concat();
    let plain = [&base[..], &["tool-build:3:4:0:karo-gate"]].concat();
    assert_eq!(super::cli(&args(&why), env.reader()).code, 0);
    assert_eq!(super::cli(&args(&plain), env.reader()).code, 0);
    let mut got: Vec<Value> = lines(&d).iter().map(|l| l["wide"].clone()).collect();
    got.sort_by_key(Value::is_null);
    assert_eq!(got, [Value::from("newer: a b"), Value::Null]);
}

// A tool build's own line, the call's last, names the targets cargo compiled (its JSON's `compiler-artifact` lines not fresh, once each,
// a build script by its package's directory) and the most tokens its broker lent; the slot-wait line before it carries neither, nor does
// a call without them.
#[test]
fn the_build_line_names_what_cargo_compiled_and_the_tokens_lent() {
    let d = crate::checks::scratch("measure-phase-door-rebuilt");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let json = d.join("cargo.json");
    let artifact = |name: &str, kind: &str, manifest: &str, fresh: bool| {
        format!(
            r#"{{"reason":"compiler-artifact","manifest_path":"{manifest}","target":{{"kind":["{kind}"],"name":"{name}"}},"fresh":{fresh}}}"#
        )
    };
    let text = [
        artifact("karo_base", "lib", "/r/rust/base/Cargo.toml", true),
        artifact(
            "karo_gate_core",
            "lib",
            "/r/rust/gate/crates/core/Cargo.toml",
            false,
        ),
        artifact(
            "build-script-build",
            "custom-build",
            "/r/rust/guard/Cargo.toml",
            false,
        ),
        r#"{"reason":"build-script-executed","fresh":false}"#.to_owned(),
        "not json".to_owned(),
        artifact(
            "karo_gate_core",
            "lib",
            "/r/rust/gate/crates/core/Cargo.toml",
            false,
        ),
        artifact("karo-gate", "bin", "/r/rust/gate/Cargo.toml", false),
        r#"{"reason":"build-finished","success":true}"#.to_owned(),
    ]
    .join("\n");
    std::fs::write(&json, text).unwrap();
    let env = Rooted::with(".", &[]);
    let json = json.display().to_string();
    let base = ["--root", &root, "--src", "rust", "--make", "x"];
    let spans = ["slot-wait:1:2:0", "tool-build:2:3:0:karo-gate"];
    let with = [
        &base[..],
        &["--cargo-json", &json, "--tokens-lent", "5"],
        &spans[..],
    ]
    .concat();
    assert_eq!(super::cli(&args(&with), env.reader()).code, 0);
    let got = lines(&d);
    let wait = got.iter().find(|l| l["step"] == "slot-wait").unwrap();
    assert_eq!(
        (&wait["rebuilt"], &wait["tokens_lent"]),
        (&Value::Null, &Value::Null)
    );
    let built = got.iter().find(|l| l["step"] == "tool-build").unwrap();
    let want: Value = serde_json::json!(["karo_gate_core", "guard/build", "karo-gate"]);
    assert_eq!(
        (&built["rebuilt"], &built["tokens_lent"]),
        (&want, &Value::from(5))
    );
    // Asserts BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive.
    // the artifacts here name no file, so no drive is said; one that does says its own
    assert_eq!(built["drive"], Value::Null);
    let named = r#"{"reason":"compiler-artifact","filenames":["/h/l7r-cargo-target/b1/tool/x"]}"#;
    assert_eq!(super::drive(named).as_deref(), Some("laptop"));
}

// Catches a line whose processor seconds are another span's, and a count that does not fit the spans written as if it did.
// Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
#[test]
fn each_span_s_line_holds_its_own_processor_seconds() {
    let d = crate::checks::scratch("measure-phase-door-cpu");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    let base = ["--root", &root, "--src", "gate", "--make", "x", "--cpu"];
    let spans = ["run-start:1:2:0", "run-keep:3:4:0"];
    let ask = |cpu: &str| {
        super::cli(
            &args(&[&base[..], &[cpu], &spans[..]].concat()),
            env.reader(),
        )
    };
    for bad in ["0.3", "0.3,x", "0.3,-1", "0.3,inf", "1,2,3"] {
        assert_eq!(ask(bad).code, 2, "{bad}");
    }
    assert!(!d.join(".git/karo-events").exists());
    assert_eq!(ask("0.314,0.120").code, 0);
    let mut got: Vec<(String, String)> = lines(&d)
        .iter()
        .map(|l| (l["step"].to_string(), l["cpu"].to_string()))
        .collect();
    got.sort();
    let of = |step: &str, cpu: &str| (format!("{step:?}"), cpu.to_owned());
    assert_eq!(got, [of("run-keep", "0.12"), of("run-start", "0.31")]);
}

// Catches a tool build's line that names its crates and not why each was compiled, though its launcher handed over cargo's log.
#[test]
fn the_build_line_says_why_each_crate_was_compiled() {
    let d = crate::checks::scratch("measure-phase-door-units");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let json = d.join("cargo.json");
    let head = "  0.1s  INFO prepare_target{force=false package_id=a v0.1.0 (/w/a) target=\"a\"}: cargo::core::compiler::fingerprint: ";
    let text = [
        r#"{"reason":"compiler-artifact","package_id":"path+file:///w/a#0.1.0","target":{"kind":["lib"],"name":"a"},"profile":{"opt_level":"3","test":false},"features":[],"filenames":[],"fresh":false}"#.to_owned(),
        format!("{head}fingerprint dirty for a v0.1.0 (/w/a)/Build/TargetInner {{ .. }}"),
        format!("{head}    dirty: FsStatusOutdated(StaleDepFingerprint {{ name: \"b\" }})"),
    ]
    .join("\n");
    std::fs::write(&json, text).unwrap();
    let env = Rooted::with(".", &[]);
    let json = json.display().to_string();
    let words = [
        "--root",
        &root,
        "--src",
        "rust",
        "--make",
        "x",
        "--cargo-json",
        &json,
        "slot-wait:1:2:0",
        "tool-build:2:3:0:karo-gate",
    ];
    assert_eq!(super::cli(&args(&words), env.reader()).code, 0);
    let got = lines(&d);
    let of = |step: &str| got.iter().find(|l| l["step"] == step).unwrap();
    assert!(of("slot-wait").get("units").is_none());
    let built = of("tool-build");
    assert_eq!(built["rebuilt"], serde_json::json!(["a"]));
    let unit = &built["units"][0];
    assert_eq!(
        (&unit["crate"], &unit["why"], &unit["profile"]),
        (&"a".into(), &"dep b".into(), &"opt 3".into())
    );
}

// A JSON file that cannot be read writes no `rebuilt`, one with nothing compiled an empty list; a count that is not one is refused whole,
// nothing written.
#[test]
fn an_unread_file_writes_no_rebuilt_and_a_bad_count_is_refused() {
    let d = crate::checks::scratch("measure-phase-door-rebuilt-none");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    let base = ["--root", &root, "--src", "rust", "--make", "x"];
    let bad = [&base[..], &["--tokens-lent", "many", "tool-build:1:2:0"]].concat();
    assert_eq!(super::cli(&args(&bad), env.reader()).code, 2);
    assert!(!d.join(".git/karo-events").exists());
    let gone = [
        &base[..],
        &["--cargo-json", "/nonexistent/499-t55", "tool-build:1:2:0"],
    ]
    .concat();
    assert_eq!(super::cli(&args(&gone), env.reader()).code, 0);
    let empty = d.join("empty.json");
    std::fs::write(&empty, "").unwrap();
    let empty = empty.display().to_string();
    let none = [&base[..], &["--cargo-json", &empty, "tool-build:3:4:0"]].concat();
    assert_eq!(super::cli(&args(&none), env.reader()).code, 0);
    let mut got: Vec<Value> = lines(&d).iter().map(|l| l["rebuilt"].clone()).collect();
    got.sort_by_key(Value::is_null);
    assert_eq!(got, [serde_json::json!([]), Value::Null]);
}

// A build script whose manifest path names no directory is named `?/build`; a target with no name `?`.
#[test]
fn a_target_with_no_name_is_a_question_mark() {
    let text = r#"{"reason":"compiler-artifact","target":{"kind":["custom-build"]},"fresh":false}
{"reason":"compiler-artifact","target":{"kind":["lib"]},"fresh":false}"#;
    assert_eq!(super::rebuilt(text), ["?/build", "?"]);
}

// `--kept-why` names on the build's own line, the call's last, why no kept build ran in its place; the slot-wait line before it carries
// none.
#[test]
fn the_build_line_names_why_no_kept_build_ran() {
    let d = crate::checks::scratch("measure-phase-door-kept-why");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    let call = [
        "--root",
        &root,
        "--src",
        "rust",
        "--make",
        "x",
        "--kept-why",
        "own paths edited",
        "slot-wait:1:2:0",
        "tool-build:2:3:0:karo-rust",
    ];
    assert_eq!(super::cli(&args(&call), env.reader()).code, 0);
    let got = lines(&d);
    let why = |step: &str| got.iter().find(|l| l["step"] == step).unwrap()["kept_why"].clone();
    assert_eq!(
        (why("slot-wait"), why("tool-build")),
        (Value::Null, Value::from("own paths edited"))
    );
}

// `--line` goes on the wait's own line, wherever it stands in the call, and never on the build's; a word that is none writes nothing.
#[test]
fn the_wait_s_line_names_the_line_the_build_stood_in() {
    let d = crate::checks::scratch("measure-phase-door-line");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let root = d.display().to_string();
    let env = Rooted::with(".", &[]);
    let call = |line: &str| {
        let call = [
            "--root",
            &root,
            "--src",
            "rust",
            "--make",
            "x",
            "--line",
            line,
            "slot-wait:1:2:0",
            "tool-build:2:3:0:karo-rust",
        ];
        super::cli(&args(&call), env.reader()).code
    };
    assert_eq!(call("ordinary"), 2);
    let gate = "wait-gate-4-2-8-111-";
    assert_eq!(call(&format!("{gate},{gate},1000000,left")), 0);
    let got = lines(&d);
    assert_eq!(got.len(), 2);
    let of = |step: &str| got.iter().find(|l| l["step"] == step).unwrap();
    let wait = of("slot-wait");
    assert_eq!(
        (&wait["line"], &wait["places"], &wait["left_line"]),
        (&"gate".into(), &8.into(), &true.into())
    );
    assert!(of("tool-build").get("line").is_none());
}
