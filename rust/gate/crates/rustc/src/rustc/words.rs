//! A run's words read (moved out of `rustc.rs` for the 1,000-line bar, 477 T281): the commands, and each flag with the command it
//! belongs to.

use super::{changed, dependents, lint, only};

pub(super) const COMMANDS: [&str; 10] = [
    "lint",
    "format",
    "test",
    "test-counters",
    "test-no-counters",
    "hamlet",
    "cover",
    "dead",
    "uncovered",
    // the crates built on the named ones, compiled (477 T281, `dependents.rs`)
    "check",
];

pub(super) fn parse(args: &[String]) -> Option<(&str, Vec<String>, bool)> {
    let cmd = args
        .first()
        .map(String::as_str)
        .filter(|c| COMMANDS.contains(c))?;
    let (mut named, mut flag, mut rest) = (Vec::new(), false, args[1..].iter());
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--check" => flag = true,
            // one value may name several crates, as `make rust-test CRATE="a b"` passes it (461 T32), and must name one
            "--crate" => {
                let each: Vec<String> =
                    rest.next()?.split_whitespace().map(str::to_owned).collect();
                (!each.is_empty()).then_some(())?;
                named.extend(each);
            }
            // the lane's lint fix (468 T73, `lint/fix.rs`) and validation's lint, side by side in one wide slot (468 T225,
            // `lint/wide.rs`): a lint's alone
            "--fix" | lint::wide::FLAG if cmd == "lint" => {}
            // a filtered run is a `test` run's alone (`only.rs`, feature 451 T435): the rest keep results a part would stand in for
            only::FLAG if cmd == "test" => {
                only::words(rest.next()?)?;
            }
            // the correctness tier's crates (`changed.rs`, feature 461 T188), and the landing tier's lint's on its knob (462 T581):
            // a `test` or `lint` run's alone, and names a revision
            changed::FLAG if cmd == "test" || cmd == "lint" => {
                (!rest.next()?.trim().is_empty()).then_some(())?;
            }
            // the crates built on the named ones in their place (477 T281, `dependents.rs`): a `check` run's, and a `test` run's
            // of their tests reaching the change (477 T326)
            dependents::FLAG if cmd == "check" || cmd == "test" => {}
            _ => return None,
        }
    }
    // a filter with no crate is refused, its message `only::uncrated`'s (feature 451 T435)
    only::uncrated(args).is_none().then_some((cmd, named, flag))
}
