// The wrapper cargo calls for the workspace's crates, run (491 D4). No description stands in for it: that the shell reads the script and
// hands the compiler its own words with the coverage flags after them is the shell's to show.

use super::super::super::cover::workspace_only;
use super::scratch;
use std::collections::BTreeMap;

#[test]
fn the_wrapper_hands_the_compiler_its_words_with_the_coverage_flags_after() {
    let dir = scratch("rustc-cover-wrapper-run");
    let script = dir.join("instrument.sh");
    let flags = "-C link-arg=-fuse-ld=lld -C instrument-coverage --cfg=coverage";
    let mut env = BTreeMap::from([("RUSTFLAGS".to_owned(), flags.to_owned())]);
    workspace_only(&mut env, &script);
    // through sh, which reads the script: executing a file this test just wrote raced another test thread's fork, which held its write
    // handle open ("Text file busy")
    let ran = std::process::Command::new("sh")
        .arg(&script)
        .args(["echo", "rustc"])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "rustc -C instrument-coverage --cfg=coverage\n"
    );
}
