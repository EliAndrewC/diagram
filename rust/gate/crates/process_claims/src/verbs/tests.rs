// The command line as argparse reads it, and a failure as it is printed.

use super::{answer, path_text, Verbs};
use crate::process::cli;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|x| (*x).to_owned()).collect()
}

// The path helper's cases, which read no tree.
#[test]
fn a_path_reads_as_python_s_normpath_reads_it() {
    assert_eq!(path_text("a//b/./c/"), "a/b/c");
    assert_eq!(
        (
            path_text(""),
            path_text("/"),
            path_text("//x"),
            path_text(".")
        ),
        (
            ".".to_owned(),
            "/".to_owned(),
            "//x".to_owned(),
            ".".to_owned()
        )
    );
}

#[test]
fn a_line_that_cannot_be_read_is_a_usage_error() {
    for (args, why) in [
        (&[][..], "the following arguments are required: cmd"),
        (&["--root"], "argument --root: expected one argument"),
        (&["--bogus"], "unrecognized arguments: --bogus"),
        (&["nope"], "invalid choice: 'nope'"),
        (
            &["--ro", "x", "record", "--bundle", "x"],
            "the following arguments are required: --reply",
        ),
        (&["owed", "--nope"], "unrecognized arguments: --nope"),
    ] {
        let got = cli(&words(args));
        assert_eq!((got.code, got.stdout.as_str()), (2, ""), "{args:?}");
        assert!(got.stderr.contains(why), "{}", got.stderr);
    }
    let gone = cli(&words(&["--root=/nonexistent/at/all", "owed"]));
    assert_eq!((gone.code, gone.stdout.as_str()), (1, ""));
}

#[test]
fn a_command_is_run_at_its_base_refused_by_its_crate_or_its_failure_printed() {
    let root = karo_gate_core::checks::scratch("claims-verbs");
    let at = format!("--root={}", root.display());
    let ask = |refused: Option<&str>, more: &[&str]| {
        let args = [&[at.as_str()], more, &["go"]].concat();
        answer(
            &words(&args),
            &Verbs {
                start: &|_| (),
                specs: &|_| Some((Vec::new(), &[])),
                refused: &|_| refused.map(str::to_owned),
                body: &|_, _, _, _| Err("broke".to_owned()),
            },
        )
    };
    let refused = ask(Some("not so"), &[]);
    assert_eq!(
        (refused.code, refused.stderr.as_str()),
        (2, "karo-gate claims go: not so\n")
    );
    for more in [&[][..], &["--delta-base=abc"]] {
        let got = ask(None, more);
        assert_eq!(got.code, 1);
        assert!(got.stderr.starts_with("Traceback") && got.stderr.contains("broke"));
    }
}
