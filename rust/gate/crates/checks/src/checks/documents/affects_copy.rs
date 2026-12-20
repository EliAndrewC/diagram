// THE VOCABULARY'S COPY AT ITS OLD PATH (496 T18, until T20 removes it). `affects.json` stands at `.tooling/affects.json`; the old path
// holds a second copy, not a link as our templates do, because a filing (`land/file_staged/held.rs`) reads it out of a commit by
// `git show`, which prints a link's text: a build from before T18 filing a commit that holds a link there stopped on
// `JSONDecodeError`, so no feature directory could be filed until that build moved on.

use super::root;

#[test]
fn the_old_path_holds_the_vocabulary_s_own_bytes() {
    let read = |home: &str| {
        let at = root().join(home).join("affects.json");
        assert!(!at.is_symlink(), "{}", at.display());
        std::fs::read_to_string(at).unwrap()
    };
    // a difference: edit .tooling/affects.json, then cp it over .specify/affects.json
    let same = read(".tooling") == read(".specify");
    assert!(same, "cp .tooling/affects.json .specify/ (until T20)");
}
