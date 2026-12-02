//! The Python command line's own readers on words written here (lane-74's fix-up r118: the walk's tests reached none of these).

use super::{stdin_dash, tee_files};

#[test]
fn a_flag_that_takes_the_program_is_no_stdin_dash() {
    assert_eq!(stdin_dash(&["python3", "-c", "x"]), None);
    assert_eq!(stdin_dash(&["python3", "-I", "-", "a"]), Some(2));
}

#[test]
fn tee_writes_its_words_past_its_options_and_redirects() {
    // a redirect's target is the next word, never a file tee writes
    assert_eq!(tee_files(&["tee", ">", "f", "a"]), (vec!["a"], false));
    // past `--`, a word like an option is a file
    assert_eq!(tee_files(&["tee", "--", "-x"]), (vec!["-x"], false));
    assert_eq!(tee_files(&["tee", "--append", "f"]), (vec!["f"], true));
}
