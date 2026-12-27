// The bundles on scratch trees: every refusal of a MODE BUDGET derivation, each reading of a MODE AUDIT, and the errors of each.

use std::path::Path;
use std::time::{Duration, SystemTime};

use l7r_gate_core::checks::scratch;

use super::{cli, dumps_py, glob, loads, nonfinite, num, py_re, rglob};

pub(super) const PH: &str = "specs/x/phases";

// A derivation every check passes.
pub(super) const BASE: &str = "# Derivation - the grid stage

## Contract
- Reads: the field outline
- Writes: the ink
- Keeps: the rules of the record

## The count, factor by factor
| factor | scope | value | reason | worst case |
|---|---|---|---|---|
| items | per item | 10 at 20, 20 at 40, 40 at 80 | the things placed | the same |
| the grid's cells | over the run | 5 | each cell examined | 5 |

## Cheaper algorithms considered
- sweep: not used, nothing is ordered
- grid or spatial index: used - the grid
- priority queue: not used
- incremental update: not used
- memoizing what a scan does not change: not used

## Indexes
- the grid: cells of 64 ft; densest 4, from a smallest side of 128 ft

## Totals
- at 20: 10 + 5 = 15
- at 40: 20 + 5 = 25
- at 80: 40 + 5 = 45
";

pub(super) fn put(root: &Path, rel: &str, data: &[u8]) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, data).unwrap();
}

const RUN: &str = r#"{"meta": {}, "rows": [{"seed": 4, "households": 20, "stages": {"hem": {"total": 5, "ops": {"call@fill_out": 2, "write@field_ink": 1, "candidate@Obstacles.blocked": 3, "plain": 1}}, "sink": {"total": 1, "ops": {}}}}, {"seed": 4, "households": 40, "stages": {"hem": {"total": 9, "ops": {"call@fill_out": 4}}, "top": {"total": 1}, "water": {"total": 1, "ops": null}, "field": {"total": 1, "ops": {"call@broken": 1}}}}], "summary": {"stages": {"hem": {"per": {"40": {"ops": 1}}}, "sink": {"per": {}}}}}"#;

// A tree with an engine of each kind: the Python hamlet stages, a seed module whose calls the audit follows, the Rust phases, runs, a
// budget table, the pool's manifests and a call-chain report.
pub(super) fn tree(root: &Path) {
    let files: &[(&str, &str)] = &[
        ("map-data/__init__.py", "from .geom import area as area\n"),
        ("map-data/geom.py", "AREA_UNIT = 1\nclass Shape:\n    edge_count = 4\n    def area(self): pass\ndef area(x):\n    return x\ndef fill_out(): pass\nK = Knob(\"grid_size\", [\"small\", \"big_one\"])\n"),
        ("map-data/util.py", "def helper(): pass\nfrom .geom import fill_out as reexported\n"),
        ("map-data/shapes/__init__.py", "from .make import make\n"),
        ("map-data/shapes/make.py", "def make(): pass\n"),
        ("map-data/shapes/deep/__init__.py", ""),
        ("map-data/shapes/deep/inner.py", "def deep_fn(): pass\n"),
        ("map-data/labels/__init__.py", ""),
        (
            "map-data/labels/placer.py",
            "from l7r.diagram.geom import area, Shape\nfrom l7r.diagram import util as u2\nfrom .. import shapes\nimport l7r.diagram.util as u\nfrom l7r.diagram.util import reexported\nfrom l7r.diagram.shapes import deep_fn\nfrom ......x import y\nCOUNTER = \"write@field_ink\"\nclass Placer:\n    def run(self, s):\n        area(1)\n        u.helper()\n        u2.helper()\n        shapes.make()\n        self.mixin_method()\n        s.other_mixin()\n        self.run()\n        reexported()\n        deep_fn()\n        [].append(1)\n",
        ),
        (
            "map-data/labels/broken_seed.py",
            "COUNTER = \"call@broken\"\nfrom l7r.diagram.geom import nowhere\nimport l7r.diagram.util as uu\nimport l7r.diagram.util\nfrom l7r.diagram.missingmod import q\nfrom l7r.diagram.cyc_a import loop\nfrom l7r.diagram.shapes import absent\nnowhere()\nuu.gone()\nq()\nloop()\nabsent()\n",
        ),
        ("map-data/cyc_a.py", "from l7r.diagram.cyc_b import loop\n"),
        ("map-data/cyc_b.py", "from l7r.diagram.cyc_a import loop\n"),
        ("map-data/labels/bad.py", "def (:\n"),
        ("map-data/settlement/__init__.py", ""),
        ("map-data/settlement/mixins.py", "class M:\n    def mixin_method(self): pass\n    def other_mixin(self): pass\n"),
        ("map-data/hamletgen/__init__.py", ""),
        ("map-data/hamletgen/top.py", "def stage_top(s):\n    pass\n"),
        ("map-data/hamletgen/water/__init__.py", ""),
        ("map-data/hamletgen/water/plan.py", "def stage_water(s):\n    pass\n"),
        ("map-data/hamletgen/water/other.py", "x = 1\n"),
        ("rust/phases/src/lib.rs", "pub mod hem;\n"),
        ("rust/phases/src/hem.rs", "pub fn stage_hem() { crate::course::drawn(); crate::water::flow(); crate::nothing::x(); }\nfn blocked() {}\n"),
        ("rust/phases/src/course.rs", "pub fn drawn() {}\n"),
        ("rust/phases/src/water/mod.rs", "pub fn flow() {}\n"),
        ("rust/phases/src/sink.rs", "mod stage;\n"),
        ("rust/phases/src/sink/stage.rs", "pub(crate) fn stage_sink() { crate::course::drawn(); }\n"),
        ("rust/phases/src/sink/brook.rs", "fn brook() {}\n"),
        ("rust/phases/src/field/mod.rs", "    fn stage_field() {}\n"),
        ("rust/target/debug/gen.rs", "fn stage_target() {}\nfn fill_out() {}\n"),
        ("docs/process/work-budget-rubric.md", "# rubric\r\nS1-S11\n"),
        ("rust/gate/crates/trials/work-budget.json", "{\"program\": {}, \"stages\": {\"hem\": {\"status\": \"budgeted\", \"per_thing\": 1.5, \"note\": \"caf\u{e9}\"}, \"grid\": {}}}"),
        (".tooling/logs/work-budget/20261101T000000Z-a.json", "{}"),
        (".tooling/logs/work-budget/20261102T000000Z-b.json", RUN),
        ("pool/hamlets/one/one.json", "{\"manifest_key\": {\"nested_key\": [{\"listed_key\": 1}]}}"),
        ("pool/hamlets/one/bad.json", "{"),
        ("pool/hamlets/stray.json", "{\"stray_key\": 1}"),
        ("tests/fixtures/budget.json", "{\"per_thing\": 3}"),
        (".git/l7r-records/perf-log/20261102T000000Z-fanout-old.txt", "old\n"),
        (".git/l7r-records/perf-log/notes.txt", "x\n"),
        (".git/l7r-records/perf-log/20261103T000000Z-fanout-adhoc.txt", "hem: the chains\n  a -> b\nsink: other\nzz\n"),
    ];
    for (rel, text) in files {
        put(root, rel, text.as_bytes());
    }
    put(root, "pool/hamlets/one/bytes.json", b"\xff{}");
    let past = SystemTime::now() - Duration::from_secs(1000);
    for p in rglob(root, "") {
        if p.is_file() {
            let _ = std::fs::File::options()
                .append(true)
                .open(&p)
                .and_then(|f| f.set_modified(past));
        }
    }
    let report = std::fs::File::options()
        .append(true)
        .open(root.join(".git/l7r-records/perf-log/20261103T000000Z-fanout-adhoc.txt"))
        .unwrap();
    // no reading depends on the report's time; it is set ahead only so that [`stale`] makes a real change
    report
        .set_modified(SystemTime::now() + Duration::from_secs(3600))
        .unwrap();
    rekey(root);
}

// Makes the tree a git repository, if it is none, and keys its run on the code it holds now: the audit reads only a run of this code.
pub(super) fn rekey(root: &Path) {
    // `.git/HEAD` and not `.git`: the call-chain report written into the tree already made `.git/l7r-records/`
    if !root.join(".git/HEAD").exists() {
        let said = l7r_os::testkit::git::run(&root.to_string_lossy(), &["init", "-q"]);
        assert!(said.ok(), "{}", said.err);
    }
    let key = crate::measure::work_budget::code_key(root).unwrap();
    put(
        root,
        ".tooling/logs/work-budget/20261102T000000Z-b.json",
        RUN.replace(
            "\"meta\": {}",
            &format!("\"meta\": {{\"code\": \"{key}\"}}"),
        )
        .as_bytes(),
    );
}

// Makes the call-chain report older than every source, which the audit must not mind.
fn stale(root: &Path) {
    let report = std::fs::File::options()
        .append(true)
        .open(root.join(".git/l7r-records/perf-log/20261103T000000Z-fanout-adhoc.txt"))
        .unwrap();
    report
        .set_modified(SystemTime::now() - Duration::from_secs(5000))
        .unwrap();
}

pub(super) fn run(root: &Path, args: &[&str]) -> crate::Reply {
    let mut all: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    all.extend([
        "--root".to_owned(),
        root.to_string_lossy().into_owned(),
        "--out".to_owned(),
        root.join("out").to_string_lossy().into_owned(),
    ]);
    cli(&all, Path::new("/nowhere"))
}

fn budget(root: &Path, text: &str) -> crate::Reply {
    put(root, &format!("{PH}/grid.derivation.md"), text.as_bytes());
    run(
        root,
        &[
            "budget",
            "grid",
            "--derivation",
            &format!("{PH}/grid.derivation.md"),
        ],
    )
}

#[test]
fn a_python_pattern_matches_as_python_reads_it() {
    assert!(py_re(r"^a\sb$").is_match("a\x1cb").unwrap());
    assert!(!py_re(r"^a\Sb$").is_match("a\x1cb").unwrap());
    assert!(py_re(r"^[\s.]+$").is_match(" .\x1c").unwrap());
    assert!(py_re(r"^[]x]+$").is_match("]x").unwrap());
    assert!(py_re(r"^[^]x]+$").is_match("ab").unwrap());
    assert!(py_re(r"a\Z").is_match("ba").unwrap());
    assert!(!py_re(r"a\Z").is_match("a\n").unwrap());
    assert!(py_re(r"\d\.").is_match("1.").unwrap());
}

#[test]
fn the_listings_are_sorted_as_pathlib_sorts_them() {
    let d = scratch("wbb-glob");
    for f in ["b.json", "a.json", "x.txt", "sub/c.json", ".json"] {
        put(&d, f, b"");
    }
    std::os::unix::fs::symlink(d.join("sub"), d.join("link")).unwrap();
    let names = |v: Vec<std::path::PathBuf>| {
        v.iter()
            .map(|p| p.strip_prefix(&*d).unwrap().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(glob(&d, "", ".json")), [".json", "a.json", "b.json"]);
    assert_eq!(names(glob(&d, "b", ".json")), ["b.json"]);
    assert_eq!(
        names(rglob(&d, ".json")),
        [".json", "a.json", "b.json", "sub/c.json"]
    );
    assert!(glob(&d.join("none"), "", "").is_empty());
}

#[test]
fn the_command_line_is_argparses() {
    let d = scratch("wbb-args");
    tree(&d);
    let code = |args: &[&str]| run(&d, args).code;
    assert_eq!(cli(&[], Path::new(".")).code, 2);
    assert_eq!(code(&["budget"]), 2);
    assert_eq!(code(&["nope", "grid"]), 2);
    assert_eq!(code(&["budget", "grid", "x"]), 2);
    assert_eq!(code(&["audit", "hem", "--bogus"]), 2);
    let empty = run(&d, &["audit", ""]);
    assert_eq!(
        (empty.code, empty.stderr.as_str()),
        (2, "work-budget-bundle: PHASE= is required\n")
    );
    let none = run(&d, &["budget", "grid"]);
    assert_eq!(
        (none.code, none.stderr.as_str()),
        (
            2,
            "work-budget-bundle: MODE=budget needs DERIVATION=<file>\n"
        )
    );
    let missing = run(&d, &["budget", "grid", "--derivation", "nope.md"]);
    assert_eq!(
        (missing.code, missing.stderr.as_str()),
        (2, "work-budget-bundle: no derivation at nope.md\n")
    );
}

#[test]
fn a_sound_derivation_is_bundled_with_its_earlier_verdicts() {
    let d = scratch("wbb-budget");
    tree(&d);
    put(
        &d,
        &format!("{PH}/grid.verdict-2.txt"),
        b"LOOSE - short\n(Also: one; two.)\n",
    );
    put(&d, &format!("{PH}/grid.verdict-.txt"), b"x");
    put(&d, "out/stale.txt", b"x");
    let answers = "\n## Earlier findings\n- verdict-2, finding 1: fixed - x\n- verdict-2, finding 2: disputed - y\n- verdict-2, finding 3: fixed - z\n";
    let raised = budget(&d, &(BASE.to_owned() + answers));
    // a verdict file with no number in its name is an error
    assert_eq!(raised.code, 1,);
    std::fs::remove_file(d.join(format!("{PH}/grid.verdict-.txt"))).unwrap();
    let got = budget(&d, &(BASE.to_owned() + answers));
    assert_eq!(
        (got.code, got.stdout.clone()),
        (0, format!("{}\n", d.join("out/MANIFEST.md").display()))
    );
    let out = d.join("out");
    assert!(!out.join("stale.txt").exists());
    assert_eq!(
        std::fs::read_to_string(out.join("rubric.md")).unwrap(),
        "# rubric\r\nS1-S11\n"
    );
    assert!(std::fs::read_to_string(out.join("contract.md"))
        .unwrap()
        .starts_with("## Contract\n- Reads"));
    assert!(out.join("grid.verdict-2.txt").is_file());
    assert!(std::fs::read_to_string(out.join("MANIFEST.md"))
        .unwrap()
        .starts_with("# work-budget MODE BUDGET - grid\n\nMODE BUDGET: judge"));
    // a derivation with CRLF line ends is bundled with plain ones
    put(&d, &format!("{PH}/grid.verdict-2.txt"), b"");
    let crlf = budget(&d, &BASE.replace('\n', "\r\n"));
    assert_eq!(crlf.code, 0, "{crlf:?}");
    assert_eq!(
        std::fs::read_to_string(out.join("derivation.md")).unwrap(),
        BASE
    );
}

#[test]
fn a_derivation_holding_todays_code_is_refused() {
    let d = scratch("wbb-forbidden");
    tree(&d);
    let refused = |add: &str| budget(&d, &(BASE.to_owned() + add));
    let fence = refused("```python\nx = 1\n```\n12 ops\nsee map-data/x.py\n");
    assert_eq!(fence.code, 1);
    assert_eq!(
        fence.stderr,
        "work-budget-bundle: REFUSED - a MODE BUDGET bundle holds no code and no counts of today's code:\n  a fenced block of Python - today's code: ````python`\n  a path under map-data/ - today's code: `map-data/x.py`\n  a figure tagged as a current count (calls or ops beside a number): `12 ops`\n"
    );
    let names =
        refused("it calls `fill_out` and Shape.area, `labels/placer`, AREA_UNIT, edge_count\n");
    assert!(names.stderr.contains(
        "today's code's names (5): AREA_UNIT, edge_count, fill_out, labels, placer - write"
    ),);
    let many = refused("`fill_out` `AREA_UNIT` `Shape` `COUNTER` `broken_seed` `deep_fn` `mixin_method` `other_mixin` `stage_top` `stage_water` `Placer` `cyc_a` `cyc_b` edge_count\n");
    assert!(
        many.stderr.contains("today's code's names (14): ")
            && many
                .stderr
                .contains("mixin_method, other_mixin ... - write"),
    );
    assert_eq!(refused("the `grid_size` knob, big_one, manifest_key, nested_key, listed_key, hem, stray_key, `placer.py.txt`\n").code, 0);
    put(
        &d,
        "rust/gate/crates/trials/work-budget.json",
        b"{\"stages\": [\"fill_out\"]}",
    );
    assert_eq!(refused("fill_out\n").code, 0);
    put(
        &d,
        "rust/gate/crates/trials/work-budget.json",
        b"{\"stages\": \"fill_out\"}",
    );
    assert_eq!(refused("fill_out\n").code, 1);
    for (table, code) in [
        ("{\"stages\": 5}", 1),
        ("[]", 1),
        ("{", 1),
        ("{\"program\": {}}", 0),
    ] {
        put(
            &d,
            "rust/gate/crates/trials/work-budget.json",
            table.as_bytes(),
        );
        assert_eq!(refused("").code, code, "{table}");
    }
    std::fs::remove_file(d.join("rust/gate/crates/trials/work-budget.json")).unwrap();
    assert_eq!(refused("fill_out\n").code, 1);
    put(&d, "pool/hamlets/one/dir.json/x", b"1");
    // a directory named `.json` among the manifests is an error
    assert_eq!(refused("").code, 1,);
    std::fs::remove_dir_all(d.join("pool/hamlets/one/dir.json")).unwrap();
    put(&d, "map-data/z.py", b"\xff");
    // so is a source that is not UTF-8
    assert_eq!(refused("").code, 1,);
}

// A derivation in plain words passes though the code happens to define the same words (`research/`, or `write`, a counter's name). A name
// only the code could have taught it - one with an underscore or a capital, or a `.`, `::` or `/` path into the code - is still refused.
#[test]
fn a_derivation_in_plain_words_passes_and_one_naming_the_code_is_refused() {
    let d = scratch("wbb-plain-words");
    tree(&d);
    put(
        &d,
        "map-data/record.py",
        "research = 1\nquestions = 2\ndef write(page): pass\ndef leader_score(): pass\nclass ObstacleIndex:\n    pass\n"
            .as_bytes(),
    );
    put(&d, "research/questions/q.html", b"");
    let words = budget(
        &d,
        &(BASE.to_owned()
            + "(`research/questions/0242-labels-on-maps-cartographic-label-placement.drawing.html`)\n\
               - `write`: one caption field written: center x, center y, anchor, angle, lines, leader.\n\
               Each assumption is labeled as in `research/` and names the rule it reads; the pages under `research/questions/` \
               hold the research, and the placer may write each caption once, `area` and `run` being plain words too.\n"),
    );
    assert_eq!(words.code, 0, "{words:?}");
    let named = budget(
        &d,
        &(BASE.to_owned()
            + "it ranks by `leader_score` over an ObstacleIndex, then `Shape.area`, `crate::labels::placer` and `Placer`\n"),
    );
    assert_eq!(named.code, 1);
    assert!(
        named.stderr.contains(
            "today's code's names (7): ObstacleIndex, Placer, Shape, area, labels, leader_score, placer - write"
        ),
    );
    let bare = budget(&d, &(BASE.to_owned() + "it ranks by leader_score\n"));
    assert!(bare
        .stderr
        .contains("today's code's names (1): leader_score - write"));
    // a path into the code is not a repository path: every one of its names counts
    let module = budget(&d, &(BASE.to_owned() + "see `labels/record`\n"));
    assert!(module
        .stderr
        .contains("today's code's names (2): labels, record - write"));
}

// A building-map derivation bundles in the pool sheets' form, and a stage of the roll's table cannot take that form to leave its
// households.
#[test]
fn a_building_maps_derivation_bundles_and_a_hamlet_stage_cannot_take_its_form() {
    let d = scratch("wbb-building-maps");
    tree(&d);
    let t198 = include_str!("derivation/sheets/T198-placer.md");
    let rel = "specs/x/derivations/T198-placer.md";
    put(&d, rel, t198.as_bytes());
    let got = run(&d, &["budget", "placer", "--derivation", rel]);
    assert_eq!(got.code, 0, "{got:?}");
    assert!(std::fs::read_to_string(d.join("out/contract.md"))
        .unwrap()
        .contains("- Sizes: pool sheets: county-magistracy-example"));
    let hamlet = budget(&d, t198);
    assert_eq!(hamlet.stderr, "work-budget-bundle: REFUSED - the derivation is short of the template's fields (.tooling/templates/derivation.md):\n  `Sizes:` pool sheets - `grid` is a hamlet stage of rust/gate/crates/trials/work-budget.json, sized by households\n");
}

#[test]
fn a_form_of_a_hamlet_stage_cannot_take_a_building_maps_form_and_with_no_table_any_stage_can() {
    let d = scratch("wbb-building-maps-form");
    tree(&d);
    let t198 = include_str!("derivation/sheets/T198-placer.md");
    // a form of a roll's stage is the roll's
    put(
        &d,
        &format!("{PH}/grid.wide.derivation.md"),
        t198.as_bytes(),
    );
    let form = run(
        &d,
        &[
            "budget",
            "grid.wide",
            "--derivation",
            &format!("{PH}/grid.wide.derivation.md"),
        ],
    );
    assert!(form.stderr.contains("`grid.wide` is a hamlet stage"));
    // no table: no stage is the roll's
    std::fs::remove_file(d.join("rust/gate/crates/trials/work-budget.json")).unwrap();
    assert_eq!(budget(&d, t198).code, 0);
}

#[test]
fn a_derivation_short_of_its_form_is_refused() {
    let d = scratch("wbb-form");
    tree(&d);
    let no_contract = budget(&d, &BASE.replace("## Contract", "## Agreement"));
    assert_eq!(no_contract.stderr, "work-budget-bundle: REFUSED - the derivation has no `## Contract` section (what the stage reads and writes)\n");
    let short = budget(&d, &BASE.replace("- Writes: the ink", "- Writes: <what>"));
    assert_eq!(
        short.stderr,
        "work-budget-bundle: REFUSED - the derivation is short of the template's fields (.tooling/templates/derivation.md):\n  `## Contract`: its `Writes:` line, filled\n"
    );
    let unanswered = {
        put(
            &d,
            &format!("{PH}/grid.verdict-1.txt"),
            b"LOOSE - the count is short\n",
        );
        budget(&d, BASE)
    };
    assert!(unanswered.stderr.contains("verdict-1, finding 1 unanswered - `- verdict-1, finding 1: fixed - <how>` or `disputed - <why>` (LOOSE - the count is short)"));
    put(&d, &format!("{PH}/grid.verdict-1.txt"), b"\xff");
    assert_eq!(budget(&d, BASE).code, 1);
    std::fs::remove_file(d.join(format!("{PH}/grid.verdict-1.txt"))).unwrap();
    // a power is an error, not a problem of the form
    assert_eq!(
        budget(&d, &BASE.replace("10 + 5 = 15", "10 ** 5 = 15")).code,
        1,
    );
    put(&d, &format!("{PH}/grid.derivation.md"), b"\xff");
    assert_eq!(
        run(
            &d,
            &[
                "budget",
                "grid",
                "--derivation",
                &format!("{PH}/grid.derivation.md")
            ]
        )
        .code,
        1
    );
    std::fs::remove_file(d.join("docs/process/work-budget-rubric.md")).unwrap();
    // no rubric to copy is an error
    assert_eq!(budget(&d, BASE).code, 1,);
}

#[test]
fn the_out_directory_is_replaced_and_a_file_there_fails() {
    let d = scratch("wbb-out");
    tree(&d);
    put(&d, "out", b"x");
    let got = budget(&d, BASE);
    assert_eq!(got.code, 1);
    assert!(got.stderr.starts_with("work-budget-bundle: OSError"));
    std::fs::remove_file(d.join("out")).unwrap();
    std::os::unix::fs::symlink(d.join("l7r"), d.join("out")).unwrap();
    assert_eq!(budget(&d, BASE).code, 1);
    // the default out directory, under the bundles' root, which is the test build's own
    put(&d, &format!("{PH}/grid.derivation.md"), BASE.as_bytes());
    let phase = format!("t134-{}", std::process::id());
    let all = [
        "budget".to_owned(),
        phase.clone(),
        "--derivation".to_owned(),
        format!("{PH}/grid.derivation.md"),
        "--root".to_owned(),
        d.to_string_lossy().into_owned(),
    ];
    let default = cli(&all, Path::new("."));
    assert_eq!(
        default.stdout,
        format!(
            "{}/work-budget-budget-{phase}/MANIFEST.md\n",
            l7r_gate_core::record::bundle::default_root().display()
        )
    );
    std::fs::remove_dir_all(
        l7r_gate_core::record::bundle::default_root().join(format!("work-budget-budget-{phase}")),
    )
    .unwrap();
}

#[test]
fn an_audit_bundles_the_stage_its_counters_and_its_calls() {
    let d = scratch("wbb-audit");
    tree(&d);
    let got = run(&d, &["audit", "hem"]);
    assert_eq!(got.code, 0, "{got:?}");
    let out = d.join("out");
    let manifest = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap();
    assert!(manifest.contains("(`/` as `__`): rust__phases__src__hem.rs, rust__phases__src__course.rs, rust__phases__src__water__mod.rs, "), "{manifest}");
    for name in [
        "map-data__labels__placer.py",
        "map-data__util.py",
        "map-data__shapes__make.py",
        "map-data__shapes__deep__inner.py",
        "map-data__settlement__mixins.py",
        "map-data__geom.py",
    ] {
        assert!(out.join("code").join(name).is_file(), "{name}: {manifest}");
    }
    // a build tree's source counts nothing
    assert!(!out.join("code/rust__target__debug__gen.rs").exists(),);
    let counts = std::fs::read_to_string(out.join("counts.json")).unwrap();
    assert!(counts.starts_with("{\n \"run\": \"20261102T000000Z-b.json\",\n \"summary\": {\n  \"per\": {\n   \"40\": {\n    \"ops\": 1"), "{counts}");
    assert_eq!(
        std::fs::read_to_string(out.join("chains.txt")).unwrap(),
        "from .git/l7r-records/perf-log/20261103T000000Z-fanout-adhoc.txt (history: nothing regenerates it, so it may describe an older engine)\n\nhem: the chains\n  a -> b\n"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("budget.json")).unwrap(),
        "{\n \"status\": \"budgeted\",\n \"per_thing\": 1.5,\n \"note\": \"caf\\u00e9\"\n}"
    );
    let with_budget = run(
        &d,
        &["audit", "hem", "--budget", "tests/fixtures/budget.json"],
    );
    assert_eq!(with_budget.code, 0);
    assert_eq!(
        std::fs::read_to_string(out.join("budget.json")).unwrap(),
        "{\n \"per_thing\": 3\n}"
    );
    // a form's stage is its stage's code, with its own counts and budget: no `stage_` function has the form's name
    let form = run(&d, &["audit", "hem.polder"]);
    assert_eq!(form.code, 0, "{form:?}");
    assert!(std::fs::read_to_string(out.join("MANIFEST.md"))
        .unwrap()
        .contains("MODE AUDIT - hem.polder\n"));
    assert!(out.join("code/rust__phases__src__hem.rs").is_file());
    assert_eq!(
        std::fs::read_to_string(out.join("budget.json")).unwrap(),
        "null"
    );
    // a stage the report has no section for, the Python stages in the package root and a subpackage, the module directory, a build tree
    assert_eq!(run(&d, &["audit", "target"]).code, 0);
    assert!(std::fs::read_to_string(out.join("chains.txt"))
        .unwrap()
        .contains("(the report has no section for target)"));
    for (phase, code) in [
        ("water", 0),
        ("top", 0),
        ("sink", 0),
        ("nosuch", 2),
        ("field", 2),
    ] {
        assert_eq!(run(&d, &["audit", phase]).code, code, "{phase}");
    }
    assert_eq!(
        run(&d, &["audit", "field"]).stderr,
        "work-budget-bundle: the stage's code calls what no module under map-data/ defines - the audit could not read it:\n  absent (from l7r.diagram.shapes, called in map-data/labels/broken_seed.py)\n  l7r.diagram.util.gone (called in map-data/labels/broken_seed.py)\n  loop (from l7r.diagram.cyc_a, called in map-data/labels/broken_seed.py)\n  nowhere (from l7r.diagram.geom, called in map-data/labels/broken_seed.py)\n  q (from l7r.diagram.missingmod, called in map-data/labels/broken_seed.py)\n"
    );
    assert_eq!(
        run(&d, &["audit", "nosuch"]).stderr,
        "work-budget-bundle: no `stage_nosuch` under rust or map-data/hamletgen\n"
    );
    std::fs::remove_file(d.join("rust/phases/src/sink.rs")).unwrap();
    rekey(&d);
    assert_eq!(run(&d, &["audit", "sink"]).code, 0);
    std::fs::remove_dir_all(d.join("map-data/hamletgen")).unwrap();
    // no hamlet package, no Python stage
    assert_eq!(run(&d, &["audit", "top"]).code, 2,);
}

#[test]
fn a_bundle_that_cannot_be_written_fails() {
    use std::os::unix::fs::PermissionsExt;
    let d = scratch("wbb-readonly");
    tree(&d);
    put(&d, &format!("{PH}/grid.derivation.md"), BASE.as_bytes());
    std::fs::create_dir(d.join("ro")).unwrap();
    std::fs::set_permissions(d.join("ro"), std::fs::Permissions::from_mode(0o555)).unwrap();
    let all: Vec<String> = [
        "budget",
        "grid",
        "--derivation",
        &format!("{PH}/grid.derivation.md"),
        "--root",
        &d.to_string_lossy(),
        "--out",
        &d.join("ro/out").to_string_lossy(),
    ]
    .iter()
    .map(|a| (*a).to_owned())
    .collect();
    let got = cli(&all, Path::new("."));
    std::fs::set_permissions(d.join("ro"), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(got.code, 1);
    assert!(got.stderr.contains("ro/out: Permission denied"), "{got:?}");
}

#[test]
fn an_audit_reads_only_a_run_of_the_code_the_tree_holds() {
    let d = scratch("wbb-keyed");
    tree(&d);
    assert_eq!(run(&d, &["audit", "hem"]).code, 0);
    // a newer run of other code is passed over, as one from another clone's code
    put(
        &d,
        ".tooling/logs/work-budget/20261105T000000Z-rust-c.json",
        RUN.replace("\"meta\": {}", "\"meta\": {\"code\": \"other\"}")
            .as_bytes(),
    );
    assert_eq!(run(&d, &["audit", "hem"]).code, 0);
    assert!(std::fs::read_to_string(d.join("out/counts.json"))
        .unwrap()
        .contains("\"run\": \"20261102T000000Z-b.json\""));
    // the stage's code moves, so no run counted it: the bundle refuses, naming the newest run and the command that counts the code
    put(
        &d,
        "rust/phases/src/course.rs",
        b"pub fn drawn() { let _ = 1; }\n",
    );
    let stale = run(&d, &["audit", "hem"]);
    assert_eq!(stale.code, 2, "{stale:?}");
    assert_eq!(
        stale.stderr,
        "work-budget-bundle: no `make work-budget` run counted the code this tree holds (the newest, 20261105T000000Z-rust-c.json, \
         counted other code or carries no key) - run `make work-budget WRITE=1`, then the bundle again\n"
    );
    // a `.py` under the reads is counted by no run, so it moves no key
    rekey(&d);
    put(&d, "rust/phases/tools/x.py", b"x = 1\n");
    assert_eq!(run(&d, &["audit", "hem"]).code, 0);
    // a run that names the key but was counted on other code (its own key another) is passed over
    let key = crate::measure::work_budget::code_key(&d).unwrap();
    put(
        &d,
        ".tooling/logs/work-budget/20261105T000000Z-rust-c.json",
        RUN.replace(
            "\"meta\": {}",
            &format!("\"meta\": {{\"code\": \"other\", \"note\": \"{key}\"}}"),
        )
        .as_bytes(),
    );
    assert_eq!(run(&d, &["audit", "hem"]).code, 0);
    // a run with no key, as the older ones on record are, is no run of this code
    put(
        &d,
        ".tooling/logs/work-budget/20261102T000000Z-b.json",
        RUN.as_bytes(),
    );
    assert_eq!(run(&d, &["audit", "hem"]).code, 2);
    // a run that holds the key and does not parse is an error
    put(
        &d,
        ".tooling/logs/work-budget/20261106T000000Z-rust-d.json",
        format!("{{ {key}").as_bytes(),
    );
    assert_eq!(run(&d, &["audit", "hem"]).code, 1);
    // outside a repository no key is taken, and the audit fails saying so
    let bare = scratch("wbb-bare");
    tree(&bare);
    std::fs::remove_dir_all(bare.join(".git")).unwrap();
    let got = run(&bare, &["audit", "hem"]);
    assert_eq!(got.code, 1, "{got:?}");
}

#[test]
fn an_audit_reads_an_old_report_as_history_and_refuses_a_missing_run() {
    let d = scratch("wbb-stale");
    tree(&d);
    stale(&d);
    // an old report is no refusal, since nothing could regenerate it
    assert_eq!(run(&d, &["audit", "hem"]).code, 0);
    assert!(std::fs::read_to_string(d.join("out/chains.txt"))
        .unwrap()
        .contains("history"));
    std::fs::remove_dir_all(d.join(".git/l7r-records/perf-log")).unwrap();
    assert_eq!(run(&d, &["audit", "hem"]).code, 0);
    assert_eq!(
        std::fs::read_to_string(d.join("out/chains.txt")).unwrap(),
        "no call-chain report is kept for hem, and nothing writes one now (the Python engine's perf-fanout left with it): the counts by function in this bundle are the evidence\n"
    );
    std::fs::remove_dir_all(d.join(".tooling/logs/work-budget")).unwrap();
    assert_eq!(
        run(&d, &["audit", "hem"]).stderr,
        "work-budget-bundle: no `make work-budget` run is recorded - run it first\n"
    );
}

#[test]
fn an_audit_fails_where_the_python_raised() {
    audits_answer(
        "wbb-raise",
        &[
            (RECORD, "{", 1),
            (RECORD, "{\"rows\": 5, \"summary\": {\"stages\": {}}}", 1),
            (RECORD, "{\"rows\": {}, \"summary\": {\"stages\": {}}}", 0),
            (RECORD, "{\"rows\": [{\"households\": 1, \"stages\": {\"hem\": {}}}], \"summary\": {\"stages\": {}}}", 1),
            (RECORD, "{\"rows\": [{\"seed\": 1, \"households\": 1, \"stages\": {\"hem\": [1]}}], \"summary\": {\"stages\": {}}}", 1),
            (RECORD, "{\"rows\": [{\"seed\": 1, \"households\": 1, \"stages\": [\"hem\"]}], \"summary\": {\"stages\": {}}}", 1),
        ],
    );
}

#[test]
fn an_audit_fails_on_a_row_whose_operations_are_no_count() {
    audits_answer(
        "wbb-raise-rows",
        &[
            (RECORD, "{\"rows\": [{\"seed\": 1, \"households\": 2, \"stages\": {\"hem\": {\"seed\": 9, \"ops\": [\"call@make\", \"plain\"]}}}], \"summary\": {\"stages\": {\"hem\": null}}}", 0),
            (RECORD, "{\"rows\": [{\"seed\": 1, \"households\": 2, \"stages\": {\"hem\": {\"ops\": [5]}}}], \"summary\": {\"stages\": {}}}", 1),
            (RECORD, "{\"rows\": [{\"seed\": 1, \"households\": 2, \"stages\": {\"hem\": {\"ops\": 5}}}], \"summary\": {\"stages\": {}}}", 1),
        ],
    );
}

// The newest work-budget record, each malformed one of the tables below written there.
const RECORD: &str = ".tooling/logs/work-budget/20261109T000000Z-z.json";

// Runs the audit on a fresh tree for each (file, text, the audit's exit). The cases stand in several tests because all of them in one
// come close to the bar on a test's time, a tenth of a second.
fn audits_answer(tag: &str, table: &[(&str, &str, i32)]) {
    let d = scratch(tag);
    for (rel, text, code) in table {
        let _ = std::fs::remove_dir_all(&*d);
        tree(&d);
        // a malformed record is keyed on the tree's code, so that it is the run the audit reads; where a stage's source is changed, the
        // run is keyed again, so that the audit gets as far as the source
        let key = crate::measure::work_budget::code_key(&d).unwrap();
        let text = match (*rel == RECORD, text.strip_prefix('{')) {
            (true, Some(rest)) if rest.starts_with('"') => {
                format!("{{\"meta\": {{\"code\": \"{key}\"}}, {rest}")
            }
            (true, _) => format!("{text} {key}"),
            _ => (*text).to_owned(),
        };
        put(&d, rel, text.as_bytes());
        if rel.starts_with("rust/phases/") {
            rekey(&d);
        }
        assert_eq!(run(&d, &["audit", "hem"]).code, *code, "{rel}: {text}");
    }
}

#[test]
fn an_audit_fails_where_the_record_or_the_budgets_cannot_be_read() {
    audits_answer(
        "wbb-raise-sources",
        &[
            (RECORD, "{\"rows\": [{\"seed\": 1, \"households\": 2, \"stages\": {\"hem\": {\"ops\": 0}}}], \"summary\": {\"stages\": {}}}", 0),
            (RECORD, "{\"rows\": [{\"seed\": 1, \"households\": 2, \"stages\": {\"hem\": {\"ops\": \"\"}}}], \"summary\": {\"stages\": {}}}", 0),
            (RECORD, "{\"rows\": []}", 1),
            ("rust/gate/crates/trials/work-budget.json", "{}", 1),
            ("rust/gate/crates/trials/work-budget.json", "{", 1),
        ],
    );
}

#[test]
fn an_audit_answers_for_a_source_it_cannot_parse_or_follow() {
    audits_answer(
        "wbb-raise-code",
        &[
            ("rust/phases/src/z.rs", "\u{ff}", 0),
            (
                "map-data/labels/bad.py",
                "COUNTER = \"write@field_ink\"\ndef (:\n",
                1,
            ),
            ("map-data/settlement/bad.py", "def (:\n", 1),
            (
                "rust/phases/src/sink/stage.rs",
                "pub(crate) fn stage_sink() { crate::field::x(); crate::course::y(); }\n",
                0,
            ),
        ],
    );
}

#[test]
fn an_audit_fails_on_a_source_that_is_no_utf8_or_a_budget_or_rubric_it_cannot_read() {
    let d = scratch("wbb-raise-rest");
    tree(&d);
    put(&d, "rust/phases/src/z.rs", b"\xff");
    rekey(&d);
    // a Rust source that is no UTF-8
    assert_eq!(run(&d, &["audit", "hem"]).code, 1,);
    std::fs::remove_file(d.join("rust/phases/src/z.rs")).unwrap();
    rekey(&d);
    put(&d, "map-data/hamletgen/z.py", b"\xff");
    // a hamlet source that is no UTF-8
    assert_eq!(run(&d, &["audit", "top"]).code, 1,);
    std::fs::remove_file(d.join("map-data/hamletgen/z.py")).unwrap();
    assert_eq!(run(&d, &["audit", "hem", "--budget", "nope.json"]).code, 1);
    std::fs::remove_file(d.join("docs/process/work-budget-rubric.md")).unwrap();
    assert_eq!(run(&d, &["audit", "hem"]).code, 1);
    let table = d.join(l7r_text::settings_dir::WORK_BUDGET);
    let held = std::fs::read(&table).unwrap();
    std::fs::remove_dir_all(d.join("rust")).unwrap();
    put(&d, l7r_text::settings_dir::WORK_BUDGET, &held);
    std::fs::remove_dir_all(d.join("map-data/settlement")).unwrap();
    put(&d, "docs/process/work-budget-rubric.md", b"r");
    rekey(&d);
    assert_eq!(run(&d, &["audit", "top"]).code, 0);
}

#[test]
fn the_old_code_is_the_python_the_stage_reads() {
    let d = scratch("wbb-old");
    tree(&d);
    let got = run(&d, &["--sources", "hem"]);
    // the modules defining what the stage's counters name, its Rust among them
    assert_eq!(
        got.stdout,
        "[\"map-data/geom.py\", \"rust/phases/src/hem.rs\", \"map-data/labels/placer.py\"]\n"
    );
    assert_eq!(run(&d, &["--sources", "water"]).stdout, "[\"map-data/hamletgen/water/__init__.py\", \"map-data/hamletgen/water/other.py\", \"map-data/hamletgen/water/plan.py\"]\n");
    put(
        &d,
        ".tooling/logs/work-budget/20261109T000000Z-z.json",
        b"{\"rows\": [{\"x\": 1}]}",
    );
    assert_eq!(run(&d, &["--sources", "hem"]).code, 1);
    put(
        &d,
        ".tooling/logs/work-budget/20261109T000000Z-z.json",
        b"{\"rows\": 5}",
    );
    assert_eq!(run(&d, &["--sources", "hem"]).code, 1);
    put(
        &d,
        ".tooling/logs/work-budget/20261109T000000Z-z.json",
        b"{",
    );
    assert_eq!(run(&d, &["--sources", "hem"]).code, 1);
    std::fs::remove_dir_all(d.join(".tooling/logs/work-budget")).unwrap();
    assert_eq!(
        run(&d, &["--sources", "top"]).stdout,
        "[\"map-data/hamletgen/top.py\"]\n"
    );
}

#[test]
fn json_reads_and_writes_pythons_non_finite_numbers() {
    let v = loads(r#"{"a": Infinity, "b": [-Infinity, NaN], "s": "NaN \" Infinity", "n": 1.5}"#)
        .unwrap();
    assert_eq!(nonfinite(v["a"].as_str().unwrap()), Some(f64::INFINITY));
    assert_eq!(
        nonfinite(v["b"][0].as_str().unwrap()),
        Some(f64::NEG_INFINITY)
    );
    assert!(nonfinite(v["b"][1].as_str().unwrap()).unwrap().is_nan());
    assert_eq!(v["s"], "NaN \" Infinity");
    assert_eq!(nonfinite("plain"), None);
    assert_eq!(
        dumps_py(&v, None),
        r#"{"a": Infinity, "b": [-Infinity, NaN], "s": "NaN \" Infinity", "n": 1.5}"#
    );
    assert_eq!(dumps_py(&num(2.0), None), "2.0");
    assert_eq!(dumps_py(&num(f64::NAN), None), "NaN");
    assert_eq!(dumps_py(&num(f64::NEG_INFINITY), None), "-Infinity");
    assert!(loads("{\"a\": NaNx}").is_err());
    assert!(loads("{").is_err());
}
