// The `--root` that a check over a whole tree takes.

use std::path::Path;

use super::Outcome;

// PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
// The tree a check's `--root` names, `root` where none is given; the refusal of one that is not there, which holds no fault to find.
pub(super) fn named_root<'a>(args: &'a [String], root: &'a Path) -> Result<&'a Path, Outcome> {
    let at = args.iter().position(|a| a == "--root");
    let Some(given) = at.and_then(|at| args.get(at + 1)) else {
        return Ok(root);
    };
    match karo_gate_core::record::args::given_root(given) {
        Ok(_) => Ok(Path::new(given)),
        Err(said) => Err(Outcome {
            stdout: said.stdout,
            stderr: said.stderr,
            code: said.code,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::Path;

    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    // Catches a mistyped root read as a tree with no fault in it.
    #[test]
    fn a_check_asked_of_a_root_that_is_not_there_is_refused() {
        for name in [
            "coverage-marks",
            "guard-deps",
            "pipe-race",
            "rust-tooling",
            "audit-register",
        ] {
            let words = [name, "--root", "/nonexistent/at/all"].map(str::to_owned);
            let said = super::super::cli(&words, Path::new("/nonexistent"));
            assert_eq!((said.code, said.stdout.as_str()), (1, ""), "{name}");
            assert!(said.stderr.starts_with("FileNotFoundError"), "{name}");
        }
    }
}
