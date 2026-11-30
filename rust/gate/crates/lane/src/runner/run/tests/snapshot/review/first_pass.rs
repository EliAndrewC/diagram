//! The landing's first pass killed under a red review (464 T67), its own file to keep review.rs under the file-scale bar (464 T155).

use super::*;

/// The landing's first pass killed at a red reply's step (464 T67): no exit code - the runner stopped with the batch open, the first
/// pass named.
#[test]
fn a_first_pass_killed_under_a_red_review_stops_the_runner_naming_it() {
    let w = review_world_with("lane-snapshot-first-killed", "");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let kill =
        "\t@if [ -f \"$$(git rev-parse --git-common-dir)/kill\" ]; then kill -9 $$PPID; fi\n";
    let first = format!("ifdef L7R_LAND_FIRST_PASS\n{kill}");
    let makefile = makefile.replacen("ifdef L7R_LAND_FIRST_PASS\n", &first, 1);
    put(&w.clone, "Makefile", &makefile);
    git(&w.clone, &["commit", "-qam", "the first pass killed"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    std::fs::write(w.common.join("kill"), "").unwrap();
    let finding = format!(
        "FINDING {} | edge | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n",
        &two[..10]
    );
    record(&w, "lane-1", &finding);
    let said = step(&l).unwrap_err();
    assert!(said.contains("make land's first pass ended with no exit code at attempt 1"));
    assert!(open(&w).open());
}
