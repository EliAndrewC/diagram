// The source tags' file, which `source-applicability`'s bundle carries, is in step with the vocabulary it is derived from: the file says
// that a test holds it, and this is that test.

use super::root;

#[test]
fn the_source_tags_file_is_in_step_with_the_vocabulary() {
    let got = l7r_gate_research::tools::contract::run(&["--check".to_owned()], &root()).unwrap();
    assert_eq!(got.code, 0, "{}", got.stderr);
}
