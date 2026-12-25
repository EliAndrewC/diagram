// The programs of the runner's tests, answered with none started: the fixture's side ([`super::SIDE`]), its setup ([`super::SETUP_HEAD`]), the
// build's `true` and the `cat` of an extra. A test of the runner is about what it does with a side's outputs, and starting that side cost
// most of its time. Every other command, and every command under a root that holds a file `real`, is started; the `e2e` module below runs
// each of these both ways and holds them alike.

use std::path::Path;

use crate::run::StepOut;

fn said(exit: i32, stdout: &str, stderr: &str) -> StepOut {
    StepOut {
        exit,
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
    }
}

// What `argv` run in `cwd` under `env` gives, its files written; none where it is to be started.
pub(crate) fn given(argv: &[String], cwd: &Path, env: &[(String, String)]) -> Option<StepOut> {
    let var = |name: &str| {
        env.iter()
            .find(|(k, _)| k == name)
            .map_or("", |(_, v)| v.as_str())
    };
    let root = Path::new(var("ROOTDIR"));
    if root.join("real").exists() {
        return None;
    }
    let words: Vec<&str> = argv.iter().map(String::as_str).collect();
    match words.strip_prefix(&["env"]).unwrap_or(&words) {
        ["true"] => Some(said(0, "", "")),
        // one it cannot read is `cat`'s own to refuse
        ["cat", path] => Some(said(0, &std::fs::read_to_string(path).ok()?, "")),
        ["sh", "-c", script] => {
            let out = script.strip_prefix(super::SETUP_HEAD)?;
            let (out, _) = out.split_once(super::SETUP_NEXT)?;
            Some(setup(Path::new(out), root, &var))
        }
        ["sh", side, mode, rest @ ..] if Path::new(side).parent() == Some(root) => {
            let there = var("SIDE_NAME") == "new" && root.join("new-differs").exists();
            Some(step(mode, rest, cwd, there, &var))
        }
        _ => None,
    }
}

// [`super::SETUP_HEAD`], its `out` directory given: the world's files, and the second run's failure where the case asks one.
fn setup<'a>(out: &Path, root: &Path, var: &impl Fn(&str) -> &'a str) -> StepOut {
    if !var("FAILSETUP").is_empty() {
        return said(1, "", "");
    }
    // the runner's own world may be one no file can be made in, which the shell says and exits 1 for
    let made = std::fs::create_dir_all(out)
        .and_then(|()| std::fs::write(out.join("seed.txt"), "seed\n"))
        .and_then(|()| std::fs::write(out.parent().unwrap().join("status"), "st\n"));
    let flaky = !var("FLAKY").is_empty() && var("DIFF_RUN_SIDE") == "old";
    let again = flaky && root.join("flaky").exists();
    if flaky {
        std::fs::write(root.join("flaky"), "").unwrap();
    }
    said(i32::from(made.is_err() || again), "", "")
}

// One mode of [`super::SIDE`], line for line.
fn step<'a>(
    mode: &str,
    rest: &[&str],
    cwd: &Path,
    there: bool,
    var: &impl Fn(&str) -> &'a str,
) -> StepOut {
    let d = if there { " there" } else { "" };
    let put = |rel: &str, bytes: &[u8]| {
        let path = cwd.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    };
    match mode {
        "hello" => {
            let stamp = if var("SIDE_NAME") == "new" {
                "20261117T020202Z"
            } else {
                "20261117T010101Z"
            };
            let (name, world) = (rest[0], var("DIFF_RUN_WORLD"));
            put(
                "out/made.txt",
                format!("made {name} {stamp} in {world}\n").as_bytes(),
            );
            return said(0, &format!("hello{d} {name}\n"), "");
        }
        "noisy" => put(
            "out/noise.txt",
            format!("{:?}\n", std::time::SystemTime::now()).as_bytes(),
        ),
        "fail" => return said(3, "", &format!("no such thing{d}\n")),
        "rm" => std::fs::remove_file(cwd.join("out/seed.txt")).unwrap(),
        "bin" => put("out/bin.dat", b"\xff\xfe"),
        "big" => {
            let lines: Vec<String> = (1..=3000).map(|n| format!("{n}\n")).collect();
            put("out/big.txt", lines.concat().as_bytes());
        }
        "two" => {
            put("out/a1/f", b"one\n");
            put("out/a2/f", b"two\n");
        }
        "link" => {
            std::fs::create_dir_all(cwd.join("out")).unwrap();
            std::os::unix::fs::symlink("target", cwd.join("out/link")).unwrap();
        }
        "log" => {
            let log = std::fs::read_to_string(cwd.join("server.log")).unwrap_or_default();
            put("server.log", (log + "b\na\n").as_bytes());
            put("status", b"s\n");
        }
        "lines" => return said(0, "z\ny\nx\n", ""),
        "code" => return said(if there { 5 } else { 0 }, "", ""),
        _ => panic!("the fixture's side has no mode {mode}"),
    }
    said(0, "", "")
}

// The stand-ins against the programs they stand for, which only starting those programs can show.
mod e2e {
    use serde_json::{json, Value};

    use super::super::{hello, outputs, reruns, Fx};

    // A run of `v`, its new side differing, through real programs or their stand-ins: each kept result's steps and files, and each case's
    // differences, noise, errors and reruns.
    fn told(v: &Value, flags: &[&str], real: bool) -> Value {
        let fx = Fx::new();
        fx.write("new-differs", "");
        if real {
            fx.write("real", "");
        }
        let (_, first) = fx.run(v, flags);
        let mut results: Vec<Value> = std::fs::read_dir(fx.root().join("cases.diff-run/results"))
            .unwrap()
            .flatten()
            .map(|e| std::fs::read_to_string(e.path()).unwrap())
            .map(|t| serde_json::from_str::<Value>(&t).unwrap())
            .map(|v| json!([v["case"], v["result"]["steps"], v["result"]["files"]]))
            .collect();
        results.sort_by_key(Value::to_string);
        let rows: Vec<Value> = first["cases"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| json!([c["name"], c["diffs"], c["noise"], c["errors"]]))
            .collect();
        let text = json!([results, rows, reruns(&first)]).to_string();
        json!(text.replace(&fx.root().display().to_string(), "<root>"))
    }

    #[test]
    fn a_stand_in_gives_what_its_program_gives() {
        // every mode, in one run of each side; what a second run alone shows is asked of one small case
        let modes = outputs(&[
            hello("one", None),
            json!({"name": "broken", "steps": [["{CMD}", "lines"]], "env": {"FAILSETUP": "1"}}),
        ]);
        assert_eq!(told(&modes, &[], false), told(&modes, &[], true));
        let flaky = Fx::base(&json!([
            {"name": "flaky", "steps": [["{CMD}", "noisy"]], "env": {"FLAKY": "1"}, "files": ["out/seed.txt"]}
        ]));
        let twice = &["--twice"];
        assert_eq!(told(&flaky, twice, false), told(&flaky, twice, true));
    }
}
