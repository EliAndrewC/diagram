// The claims tools end to end on a scratch repository: each command through [`super::cli`], over the Rust units and the procedure
// sections.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};

const ORIGIN: &str = "refs/remotes/origin/main";

pub const LIB: &str = "// The probe.
//
// Research:
//     plumbing - NONE

// A gap.
//
// Research:
//     gap - research/questions/0001-gap.html: kept 12 ft
pub const GAP: f64 = 12.0;

// Research: reach - research/questions/0001-gap.html: within GAP
pub fn reach(x: f64) -> f64 {
    let y = 3.25; // a number
    x + GAP + y
}

impl Thing {
    // Research: method guess - GUESS: wider than the page, 40 ft
    pub fn m(&self) -> u32 {
        let s = \"77\";
        let a = [0; 5];
        a[1] + 42
    }
}

pub fn helper() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    fn t() -> f64 {
        8888.0
    }
}
";

pub const PAGE: &str = "<h2 id=\"gap\">The gap</h2>\n<p class=\"intro\">Why.</p>\n<p>The gap is 12 ft.</p>\n<p>A second block.</p>\n";
pub const BUILDINGS: &str = "# Buildings\n\n## Walls\n<!-- Research: walls - CONVENTION -->\n<!-- Research: wall height - research/questions/0001-gap.html: 12 ft -->\n\nWalls stand.\n\n- a list item\n  continued\n| a | table |\n|---|---|\n\n### Deep\n\nNo claim here.\n\n##### Too deep\n";

// A repository with a small Rust crate ([`LIB`]), a procedure document ([`BUILDINGS`]) and question pages ([`PAGE`] one of them),
// committed and set as origin/main; its root. Its commits, refs and index are held in memory (`l7r_os::testkit::git`) and its files on
// disk, so every `git` this thread asks of it is answered with no process.
pub fn fixture(tag: &str) -> l7r_os::tempdir::TempDir {
    fixture_with(tag, &|_| {})
}

// [`fixture`], `more` writing its own files into the tree before the one commit, which saves a test a commit of its own.
pub fn fixture_with(tag: &str, more: &dyn Fn(&Path)) -> l7r_os::tempdir::TempDir {
    let root = crate::checks::scratch(tag);
    l7r_gate_core::ci::fixtures::held(&root, &["-b", "main"]);
    unpacked_in_process();
    put(&root, "rust/phases/src/lib.rs", LIB);
    put(
        &root,
        "rust/parked/src/lib.rs",
        "// Research: parked - NONE\npub fn p() {}\n",
    );
    put(&root, "rust/gate/src/lib.rs", "pub fn g() {}\n");
    put(&root, "rust/phases/target/x.rs", "pub fn t() {}\n");
    put(&root, "map-data/buildings/drawing.md", BUILDINGS);
    put(&root, "research/questions/0001-gap.html", PAGE);
    put(
        &root,
        "research/questions/0002-other.drawing.html",
        "<h2 id=\"other\">Other</h2>\n<p>It is 40 ft, drawn.</p>\n",
    );
    more(&root);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["update-ref", ORIGIN, "HEAD"]);
    root
}

// The base tree's `git archive` and its `tar` ([`super::report::base_tree`]) answered on this thread with no process: the archive is its
// files as a JSON list of path and text, read from the repository in memory, and the unpacking writes them. `report::tests::e2e` runs
// the two programs.
fn unpacked_in_process() {
    l7r_os::spawn::answering(Some(std::rc::Rc::new(|cmd, _| {
        let words: Vec<&str> = cmd.get_args().filter_map(std::ffi::OsStr::to_str).collect();
        let stdout = match (cmd.get_program().to_str()?, words.as_slice()) {
            ("git", ["-C", root, "archive", "--format=tar", base, "--", paths @ ..]) => {
                let root = Path::new(root);
                let listed = [&["ls-tree", "-r", "--name-only", base, "--"], paths].concat();
                let names: Vec<String> = git(root, &listed).lines().map(str::to_owned).collect();
                let objects: Vec<String> = names.iter().map(|n| format!("{base}:{n}")).collect();
                let texts = crate::record::repo::cat_blobs(root, &objects);
                serde_json::to_vec(&names.iter().zip(texts).collect::<Vec<_>>()).unwrap()
            }
            ("tar", ["-xf", tar, "-C", into]) => {
                let files: Vec<(String, String)> =
                    serde_json::from_slice(&std::fs::read(tar).unwrap()).unwrap();
                for (name, text) in files {
                    put(Path::new(into), &name, &text);
                }
                Vec::new()
            }
            _ => return None,
        };
        Some(std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout,
            stderr: Vec::new(),
        })
    })));
}

// Every change of the tree committed, and that commit made `origin/main`.
pub fn commit_as_origin(root: &Path, msg: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", msg, "--allow-empty"]);
    git(root, &["update-ref", ORIGIN, "HEAD"]);
}

// `l7r-gate claims --root <root> args...`.
pub fn claims(root: &Path, args: &[&str]) -> crate::Reply {
    let mut all = vec!["--root".to_owned(), root.to_string_lossy().into_owned()];
    all.extend(args.iter().map(|a| (*a).to_owned()));
    super::cli(&all)
}

// Every claim of the fixture recorded IN-STEP through a bundle and its reply; the bundle's directory.
pub fn record_all(root: &Path) -> PathBuf {
    let out = root.join("b-all");
    let got = claims(root, &["bundle", "--owed", "--out", &out.to_string_lossy()]);
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    let units: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("units.json")).unwrap()).unwrap();
    let lines: Vec<String> = units
        .as_object()
        .unwrap()
        .keys()
        .map(|k| format!("VERDICT {k} IN-STEP - fine [§1]"))
        .collect();
    let reply = root.join("reply-all.txt");
    std::fs::write(&reply, lines.join("\n")).unwrap();
    let got = claims(
        root,
        &[
            "record",
            "--bundle",
            &out.to_string_lossy(),
            "--reply",
            &reply.to_string_lossy(),
        ],
    );
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    out
}

#[test]
fn the_command_line_is_read_as_argparse_reads_it() {
    let root = fixture("claims-cli");
    let r = root.to_string_lossy().into_owned();
    for (args, why) in [
        (vec![], "the following arguments are required: cmd"),
        (vec!["--root"], "argument --root: expected one argument"),
        (vec!["--bogus"], "unrecognized arguments: --bogus"),
        (vec!["nope"], "invalid choice: 'nope'"),
        (
            vec!["--ro", &r, "record", "--bundle", "x"],
            "the following arguments are required: --reply",
        ),
        (vec!["bundle", "--nope"], "unrecognized arguments: --nope"),
        (vec!["report", "--kind", "pages"], "invalid choice: 'pages'"),
        (
            vec!["bundle", "--old", "SLOW_RULE"],
            "argument --old: the process claims' alone",
        ),
        (
            vec!["bundle", "--ident", "SLOW_RULE"],
            "argument --ident: the process claims' alone",
        ),
    ] {
        let got = super::cli(&args.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>());
        assert_eq!((got.code, got.stdout.as_str()), (2, ""), "{args:?}");
        assert!(got.stderr.contains(why), "{}", got.stderr);
    }
    let got = super::cli(&["--root=".to_owned() + &r, "triage-owed".to_owned()]);
    assert_eq!((got.code, got.stdout.as_str()), (0, "0\n"));
    let got = super::tunables_cli(&["--bogus".to_owned()]);
    assert_eq!(got.code, 2);
    assert_eq!(super::read_paths().len(), 8);
}

// Catches a mistyped root answered as a tree that owes no claim, holds no tunable and has no backlog.
#[test]
fn a_root_that_is_not_there_is_refused_and_not_read_as_clean() {
    let gone = Path::new("/nonexistent/at/all");
    let at = ["--root".to_owned(), gone.to_string_lossy().into_owned()];
    for said in [
        claims(gone, &["owed"]),
        super::tunables_cli(&at),
        super::backlog::backlog_cli(&at),
    ] {
        assert_eq!((said.code, said.stdout.as_str()), (1, ""));
        assert!(said.stderr.contains("PosixPath('/nonexistent/at/all')"));
    }
}

#[test]
fn a_failure_is_the_traceback_with_its_exit() {
    let root = fixture("claims-fail");
    put(&root, "docs/generated/claims-index.json", "[not json");
    let got = claims(&root, &["owed"]);
    assert_eq!(got.code, 1);
    assert!(got.stderr.starts_with("Traceback (most recent call last):"),);
    put(&root, "docs/generated/claims-index.json", "[1]");
    assert!(claims(&root, &["owed"]).stderr.contains("not an object"));
    let got = super::tunables_cli(&["--root".to_owned(), root.to_string_lossy().into_owned()]);
    assert_eq!(got.code, 0);
    put(&root, "rust/phases/src/bad.rs", "");
    std::fs::write(root.join("rust/phases/src/bad.rs"), [0xffu8, 0xfe]).unwrap();
    let got = super::tunables_cli(&["--root".to_owned(), root.to_string_lossy().into_owned()]);
    assert_eq!(got.code, 1);
    assert!(got.stderr.starts_with("Traceback"));
}

#[test]
fn the_arbiter_reads_the_rows_and_the_index() {
    let root = fixture("claims-rows");
    put(
        &root,
        "docs/generated/claims-index.json",
        "{\"rust/phases/src/lib.rs::Thing.m#method guess\": {\"verdict\": \"IN-STEP\"}}\n",
    );
    let (rows, index) = super::rows_and_index(&root).unwrap();
    assert_eq!(
        rows["rust/phases/src/lib.rs::Thing.m#method guess"]["backing"],
        "GUESS"
    );
    assert_eq!(
        index["rust/phases/src/lib.rs::Thing.m#method guess"]["verdict"],
        "IN-STEP"
    );
    assert!(rows["rust/phases/src/lib.rs::GAP#gap"]["line"]
        .as_str()
        .unwrap()
        .starts_with("gap - "));
    put(&root, "docs/generated/claims-index.json", "{");
    assert!(super::rows_and_index(&root).is_err());
    assert_eq!(
        super::stdin_git(&root, &["hash-object", "--stdin"], "x\n").map(|s| s.len()),
        Some(41)
    );
    assert!(super::stdin_git(&root, &["rev-parse", "--verify", "no-such-rev"], "").is_none());
}

#[test]
fn the_inline_audit_runs_from_the_command_line() {
    let root = fixture("claims-cli-inline");
    let r = root.to_string_lossy().into_owned();
    let got = super::tunables_cli(&[
        "--root".to_owned(),
        r.clone(),
        "--inline".to_owned(),
        "--count".to_owned(),
    ]);
    assert!(got
        .stdout
        .starts_with("tunables --inline: 3 number(s) in 1 file(s)"));
    // a `.py` file under the map code is not read, and its numbers are not counted
    put(&root, "map-data/tools/pack_audit/x.py", "4.5\n");
    let got = super::tunables_cli(&["--root".to_owned(), r, "--inline".to_owned()]);
    assert_eq!(got.code, 0);
    assert!(!got.stdout.contains("x.py"));
}

// What a landing asks of the claims tools in process: the split of the findings it answers for from the rest, and the live flight marks.
#[test]
fn the_land_asks_in_process() {
    let root = fixture("claims-in-process");
    assert_eq!(
        super::scope_split(
            &root,
            "  DRIFTED        rust/phases/src/lib.rs::GAP#x - y\n",
            &["rust/phases/src/lib.rs".to_owned()],
            &[]
        )
        .unwrap()
        .0,
        vec!["DRIFTED        rust/phases/src/lib.rs::GAP#x - y"]
    );
    assert_eq!(super::flight_live(&root), Ok(Vec::new()));
}

// The six claims of the fixture's Rust and procedure units as [`record_all`] records them (their `date` the day's), written by hand: a
// test whose subject comes after the recording starts no bundle and no record for it, two commands that would be most of its time.
// [`the_recorded_rust_units_are_what_record_all_writes`] holds them to a run.
pub const RECORDED: &str = r#"{
"map-data/buildings/drawing.md::Walls#wall height": {"body": "ba7196821a227394", "claim": "wall height - gap: 12 ft", "code": "0fe5636fcc226192", "core": "5a446aed967da80f", "note": "fine", "pages": {"0001-gap.html": "d8de3199da52b188"}, "research": "b5b0435f6efbae7e", "rests": ["0001-gap.html:920c9aa4904322d0"], "section": "5a446aed967da80f", "verdict": "IN-STEP"},
"map-data/buildings/drawing.md::Walls#walls": {"body": "ba7196821a227394", "claim": "walls - CONVENTION", "code": "2e2e47bc6b29892d", "core": "5a446aed967da80f", "note": "fine", "pages": {}, "research": "", "section": "5a446aed967da80f", "verdict": "IN-STEP"},
"rust/phases/src/lib.rs::GAP#gap": {"body": "2441d6182c5ac3fb", "claim": "gap - gap: kept 12 ft", "code": "c012c9b9e4cb01c3", "core": "2397112476f581b8", "note": "fine", "pages": {"0001-gap.html": "d8de3199da52b188"}, "research": "b5b0435f6efbae7e", "rests": ["0001-gap.html:920c9aa4904322d0"], "verdict": "IN-STEP"},
"rust/phases/src/lib.rs::Thing.m#method guess": {"body": "349fea7f929680fe", "claim": "method guess - GUESS: wider than the page, 40 ft", "code": "4b53c14ed8720f5e", "core": "08b04300c56f01ee", "note": "fine", "pages": {}, "research": "", "verdict": "IN-STEP"},
"rust/phases/src/lib.rs::helper#plumbing": {"body": "c652902763db3643", "claim": "plumbing - NONE", "code": "0e22ead8f7212067", "core": "88d9634f1ba5eae9", "note": "fine", "pages": {}, "research": "", "verdict": "IN-STEP"},
"rust/phases/src/lib.rs::reach#reach": {"body": "d55170eb8b81e067", "claim": "reach - gap: within GAP", "code": "0b7dd99fe7ba3f86", "core": "6a39a13cbbb5eb5a", "note": "fine", "pages": {"0001-gap.html": "d8de3199da52b188"}, "reads": "cda22d6495590d0e", "research": "b5b0435f6efbae7e", "rests": ["0001-gap.html:920c9aa4904322d0"], "verdict": "IN-STEP"}
}"#;

// The page and section snapshots [`record_all`] keeps for [`RECORDED`] (`docs/generated/claims-pages.json`).
pub const RECORDED_PAGES: &str = r#"{"5a446aed967da80f": ["7d5a07ee41496c5d", "25080c5fca325e96", "9769715ae09a3066"], "d8de3199da52b188": ["920c9aa4904322d0", "3c34bf75e966571a"]}"#;

// The kept blob [`record_all`] writes into the common git directory: the fixture's question page, committed with it.
pub const RECORDED_BLOBS: &str =
    r#"{"d8de3199da52b188": "3b949ddad95e20557cee0f406ee7ff635fd4b75d"}"#;

// The Walls section's words as [`record_all`] keeps them in the repository (`.tooling/logs/claims-section-words.jsonl`), one line a
// block, sorted by digest.
pub const RECORDED_SECTION: &str = concat!(
    "{\"block\": \"25080c5fca325e96\", \"words\": \"- a list item continued\"}\n",
    "{\"block\": \"7d5a07ee41496c5d\", \"words\": \"Walls stand.\"}\n",
    "{\"block\": \"9769715ae09a3066\", \"words\": \"| a | table |\"}\n",
);

// What [`record_all`] leaves, written by hand: [`RECORDED`] and `units`, each dated today as the record dates them, and the
// snapshots - [`RECORDED_PAGES`] and `pages` - the kept blob and the section's kept words.
pub fn write_recorded(root: &Path, units: &str, pages: &str) {
    let today = crate::record::bundle::today();
    let mut index: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(RECORDED).unwrap();
    index
        .extend(serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(units).unwrap());
    for unit in index.values_mut() {
        unit["date"] = serde_json::json!(today);
    }
    let mut store: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(RECORDED_PAGES).unwrap();
    store
        .extend(serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(pages).unwrap());
    put(
        root,
        "docs/generated/claims-index.json",
        &serde_json::Value::Object(index).to_string(),
    );
    put(
        root,
        "docs/generated/claims-pages.json",
        &serde_json::Value::Object(store).to_string(),
    );
    put(root, ".git/claims-page-blobs.json", RECORDED_BLOBS);
    put(
        root,
        ".tooling/logs/claims-section-words.jsonl",
        RECORDED_SECTION,
    );
}

// The four files [`write_recorded`] writes: three as parsed values, the section words as written.
fn recorded_files(root: &Path) -> Vec<serde_json::Value> {
    let mut files: Vec<serde_json::Value> = [
        "docs/generated/claims-index.json",
        "docs/generated/claims-pages.json",
        ".git/claims-page-blobs.json",
    ]
    .iter()
    .map(|f| serde_json::from_str(&std::fs::read_to_string(root.join(f)).unwrap()).unwrap())
    .collect();
    let words =
        std::fs::read_to_string(root.join(".tooling/logs/claims-section-words.jsonl")).unwrap();
    files.push(serde_json::json!(words));
    files
}

// [`write_recorded`] writes what a run of [`record_all`] writes: the hand-written state is pinned to the commands, so a change to what
// they record fails here rather than leaving the tests that start from it on a stale state.
#[test]
fn the_recorded_rust_units_are_what_record_all_writes() {
    let rust = fixture("claims-recorded-rust");
    record_all(&rust);
    let by_hand = fixture("claims-recorded-rust-hand");
    write_recorded(&by_hand, "{}", "{}");
    assert_eq!(recorded_files(&rust), recorded_files(&by_hand));
}

#[test]
fn the_claims_hints_warm_the_walk_s_patterns_alone_and_every_other_command_all_of_them() {
    let (walk, all) = (super::WALK.len(), super::WALK.len() + super::REST.len());
    for cmd in ["owed", "triage-owed"] {
        assert_eq!(super::warm_sets(cmd).len(), walk, "{cmd}");
    }
    for cmd in ["report", "bundle", "triage", "rekey", "gate"] {
        assert_eq!(super::warm_sets(cmd).len(), all, "{cmd}");
    }
}

// Catches a pattern added to a module that warms its own and left out of its `WARM`, and a module's `WARM` left out of both of the
// command's sets: the patterns warmed are as many as those modules' sources declare, so no number is kept here to follow a change.
#[test]
fn every_pattern_of_a_module_that_warms_its_own_is_warmed() {
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/claims");
    let declared: usize = std::fs::read_dir(modules)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file())
        .map(|path| std::fs::read_to_string(path).unwrap())
        .filter(|text| {
            text.lines().any(|line| {
                line.starts_with("pub(super) static WARM: [")
                    || line.starts_with("pub(super) static WARM: &[")
            })
        })
        .map(|text| text.matches(": LazyLock<Regex> =").count())
        .sum();
    let warmed: usize = super::warm_sets("report").iter().map(|s| s.len()).sum();
    // those of the crate below, whose own test holds each module's to its source
    let below = super::rust::WARM.len() + super::said::WARM.len() + super::triaged::WARM.len();
    assert_eq!(warmed, declared + below);
}

// The fixture's procedure document split as a document over the size bar is: a head keeping its path, its section in
// `buildings/part-1.md`, whose relative links gained the `../` its folder needs. Read whole it is [`BUILDINGS`] byte for byte.
pub fn split_buildings(root: &Path) {
    put(
        root,
        "map-data/buildings/drawing.md",
        "# Buildings\n\n## Parts\n\nThis file is split into 1 part (484 T36):\n\n- [part-1.md](buildings/part-1.md): Walls; Deep\n",
    );
    put(
        root,
        "map-data/buildings/drawing/part-1.md",
        &format!(
            "# Buildings - part 1 of 1\n\nPart 1 of [buildings.md](../buildings.md), which lists every part.\n\n{}",
            BUILDINGS.trim_start_matches("# Buildings\n\n")
        ),
    );
}
