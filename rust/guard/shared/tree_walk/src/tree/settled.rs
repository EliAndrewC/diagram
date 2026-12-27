// A command's words with its variables read, for a guard that judges what a word names.

use super::{bind, env_from, expand, strip_heredocs, substituted, uncommented};

// The words `pick` finds in `cmd`, each with the variables the command's own text sets put in, as the walk reads them: a word once for
// each value its names take, so a loop's gives one a round. A word that text does not settle (a `$(...)`, a glob, a name `read` sets)
// is an `Err`, as far as it could be read. `pick` is given the command once for each binding, its heredocs and comments left out.
#[must_use]
pub fn settled_words(
    cmd: &str,
    home: &str,
    pick: &dyn Fn(&str) -> Vec<String>,
) -> Vec<Result<String, String>> {
    let mut out = Vec::new();
    for text in bind::bound_texts(&uncommented(&strip_heredocs(cmd))) {
        let env = env_from(&text, None, home);
        for word in pick(&text) {
            let read = expand(&word, &env, home).ok_or_else(|| substituted(&word, &env, home));
            if !out.contains(&read) {
                out.push(read);
            }
        }
    }
    out
}
