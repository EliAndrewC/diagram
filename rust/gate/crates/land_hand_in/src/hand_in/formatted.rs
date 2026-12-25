// Whether the formatting hook has any file left to format at a hand-in's commit.

use super::super::unfinished::lines;
use super::{must, Hand};

// Whether every Rust file about to be committed is as a commit of this run already formatted it: a lost swap's carry applies that commit
// (`hand.sha`), and only a file `staging`'s move changed too is new to the formatting hook, a rustfmt a file.
// PROCESS: RUST_FORMATTED_ON_COMMIT.staged_formatted
pub(super) fn formatted(hand: &Hand) -> Result<bool, String> {
    if !hand.carried {
        return Ok(false);
    }
    let diff = ["diff", "--cached", "--name-only", "--no-renames"];
    let ours = [&diff[..], &["--diff-filter=ACMR", "HEAD", "--", "*.rs"]].concat();
    let ours = lines(&must(&hand.tree, &ours)?);
    let since = [&diff[..], &[&hand.sha, "--", "*.rs"]].concat();
    let since = lines(&must(&hand.tree, &since)?);
    Ok(!ours.iter().any(|f| since.contains(f)))
}
