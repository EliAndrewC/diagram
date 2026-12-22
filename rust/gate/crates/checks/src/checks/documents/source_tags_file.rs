// The source tags' file, which `source-applicability`'s bundle carries, is in step with the vocabulary it is derived from (500 T66: the
// file said a test held it and none did since the Python's went).

use super::root;

#[test]
fn the_source_tags_file_is_in_step_with_the_vocabulary() {
    let got = l7r_gate_research::tools::contract::run(&["--check".to_owned()], &root()).unwrap();
    assert_eq!(got.code, 0, "{}", got.stderr);
}
