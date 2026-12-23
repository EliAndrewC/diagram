// THE GATE READ AS IT RUNS (feature 468 T18; the GM 2026-12-01: "we have to wait for everything to be finished before beginning
// work fixing lint errors"), end to end. What the lane decides beside a running gate is tested on numbers and lines held in memory
// (491 T07): `run/stream/step/tests.rs`, `stream/tests.rs`, `fixup/head/step/tests.rs`, `fixup/late/tests.rs`, `orphan/tests.rs`,
// `fixup/unbriefed/tests.rs` and `fixup/tests/wake.rs`; each test removed is a row of `specs/491-fast-tests/plan/
// map-runner-run.tsv`. The one kept is `e2e`'s, its stand-in gate and its builder's commits here.

use super::super::stream::{KNOB, WAKE_KNOB};
use super::*;

mod e2e;

// A crate of the tooling's (468 T93, `fixup::head::WHOLE`).
const TOOL: &str = "rust/gate/crates/x";

// The gate's stand-in: where the common directory holds `stream-red` and the tree no `fixed.txt` (the file the fix-up adds), the
// red's Phase line written to the feature's event log as a check writes its own, then the gate goes on "running" - up to 10 s -
// until the lane's log holds batch `lane.jsonl`'s `fixup` line of this run (`seen` says whether it did, `early` or `late`); then,
// where `stream-out` stands, that printed as the gate's output and the gate running on until an `appended` wake; red.
fn paced_gate() -> String {
    let until = |what: &str| {
        format!("i=0; while [ $$i -lt 100 ] && ! tail -n +$$n \"$$c/l7r-lane/lane.jsonl\" | grep -q '{what}'; do sleep 0.1; i=$$((i+1)); done; ")
    };
    [
        "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); ",
        "if [ -f \"$$c/stream-red\" ] && [ ! -f fixed.txt ]; then n=$$(wc -l < \"$$c/l7r-lane/lane.jsonl\"); ",
        "mkdir -p \"$$c/l7r-events\"; now=$$(date -u +%Y-%m-%dT%H:%M:%S.%N | cut -c1-23)Z; ",
        "sed \"s|@TREE@|$$(pwd)|; s|@T@|$$now|g\" \"$$c/stream-red\" >> \"$$c/l7r-events/$$SPECIFY_FEATURE.jsonl\"; ",
        &until("\"event\":\"fixup\""),
        "if [ $$i -lt 100 ]; then echo early; else echo late; fi > \"$$c/seen\"; ",
        "if [ -f \"$$c/stream-out\" ]; then cat \"$$c/stream-out\"; ",
        &until("\"appended\""),
        "fi; exit 1; fi\n",
    ]
    .concat()
}

// A red Phase line of `step` over the crate `lib` (`@T@` and `@TREE@` the stand-in's).
fn phase(step: &str) -> String {
    phase_of("lib", step)
}

// A red Phase line of `step` over the crate `dir`.
fn phase_of(dir: &str, step: &str) -> String {
    format!(
        "{{\"ev\":\"Phase\",\"src\":\"rust\",\"step\":\"{step}\",\"t0\":\"@T@\",\"t1\":\"@T@\",\"code\":101,\"clone\":\"@TREE@\",\"crates\":[\"{dir}\"]}}\n"
    )
}

// The lane's environment: the gate read every 0.1 s, each appended red's wake said at once (468 T37's hold at 0).
fn fast(key: &str) -> Option<String> {
    match key {
        KNOB => Some("0.1".to_owned()),
        WAKE_KNOB => Some("0".to_owned()),
        _ => None,
    }
}

fn seen(w: &World) -> String {
    let said = std::fs::read_to_string(w.common.join("seen"));
    said.unwrap().trim().to_owned()
}

// The reviewer's `reply` recorded for batch `id`, as `make tier-review DO=record` records it.
fn record(w: &World, id: &str, reply: &str) {
    let file = w.dir.path().join(format!("reply-{id}.md"));
    std::fs::write(&file, reply).unwrap();
    let said = l7r_gate_lane_dispatch::review::cli(
        &["record", id, &file.to_string_lossy()],
        &w.common,
        &w.clone,
        "2026-12-01T03:00:00Z",
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
}

// The fix-up builder's one commit on batch `id`'s ref, adding `file`: its sha.
fn fix_up_in(w: &World, id: &str, file: &str) -> String {
    let name = format!("{}{id}", super::super::fixup::REF);
    let tree = w.dir.path().join(format!("fix-{id}-{file}"));
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &name]);
    put(&tree, file, "fixed\n");
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &[
            "commit",
            "-qm",
            "the fix-up\n\nDecisions:\n- the lint mended",
        ],
    );
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", &name, &sha]);
    sha
}
