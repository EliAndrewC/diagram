// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
//
// `$_`, the last word of the command run before, which a `mkdir -p <dir>; cd $_` enters: read as a name no one assigns, the `cd` would go
// home (S2632).

use super::split::Sep;
use super::written::unredirected;
use super::{bind, expand, strip_quote_chars, Env};

// The words of a loop, a branch or a test, which leave `$_` as it was or set it to what the walk does not follow.
const NO_COMMAND: [&str; 9] = [
    "for", "case", "select", "done", "fi", "esac", "function", "[[", "((",
];

// The last word of the command run last, None where the walk does not know it, and the separator that command stood after.
#[derive(Default)]
pub(super) struct Last(Option<(String, Sep)>);

impl Last {
    // `$_` set for a command that stands after `sep`. The command before it may have been skipped by its own `&&` or `||`: then `$_` is an
    // earlier one's, unless this one runs only where that one did.
    pub(super) fn read(&self, env: &mut Env, sep: Sep) {
        let known = self
            .0
            .as_ref()
            .filter(|(_, own)| *own == Sep::List || (*own, sep) == (Sep::And, Sep::And));
        let value = known.map_or(bind::UNREAD, |(w, _)| w);
        env.insert("_".to_owned(), value.to_owned());
    }

    // The command of words `toks` runs, after `sep`, a pipe feeding it or not. One a pipe feeds runs in a subshell, and the `exit` of a
    // `|| exit 1` runs only where nothing after it does.
    pub(super) fn ran(&mut self, toks: &[&str], env: &Env, home: &str, (sep, piped): (Sep, bool)) {
        if sep == Sep::Or && matches!(toks.first(), Some(&("exit" | "return"))) {
            return;
        }
        let words = unredirected(toks.iter());
        let word = words
            .last()
            .filter(|_| !piped && !NO_COMMAND.contains(&toks[0]))
            .and_then(|w| expand(strip_quote_chars(w), env, home))
            // bash reads a bare `$_` again: a blank splits it and a glob in it is a list of names
            .filter(|w| !w.contains(|c: char| c.is_whitespace() || "*?[{".contains(c)));
        self.0 = word.map(|w| (w, sep));
    }
}

#[cfg(test)]
mod tests {
    use super::super::walk;

    // Where the last write of `cmd` lands, the shell standing in `/s`.
    fn last(cmd: &str) -> Option<String> {
        walk(cmd, Some("/s"), "", "/h").targets.pop().unwrap().path
    }

    // Catches the `mkdir -p <dir>; cd $_; cat > f` of 2026-12-28 placed in the home directory, and a `$_` taken for a command's word that
    // was skipped, ran in a subshell or set none.
    // Asserts WHO_MAY_WRITE_WHERE.builder_confined.
    #[test]
    fn the_last_word_is_the_command_s_before() {
        for (cmd, at) in [
            ("mkdir -p /a/b; cd $_; touch f", "/a/b/f"),
            ("mkdir -p a/b >/l && cd \"$_\" && touch f", "/s/a/b/f"),
            ("mkdir -p /a || exit 1; cd ${_}; touch f", "/a/f"),
            ("mkdir -p \"/a/$(basename /x/y)\"; cd $_; touch f", "/a/y/f"),
            ("mkdir /a; D=$_; mkdir /b; touch $D/f", "/a/f"),
            ("cd a; cd $_; touch f", "/s/a/a/f"),
            (
                "mkdir /a; if true; then mkdir /b; cd $_; touch f; fi",
                "/b/f",
            ),
        ] {
            assert_eq!(last(cmd).as_deref(), Some(at), "{cmd}");
        }
        for cmd in [
            "touch $_/f",
            "x && mkdir /a; touch $_/f",
            "mkdir /a || mkdir /b; touch $_/f",
            "mkdir /a | cat /b; touch $_/f",
            "mkdir /a; (mkdir /b); touch $_/f",
            "for d in a b; do touch $_/f; done",
            "mkdir /a*; touch $_/f",
            "X=1; touch $_/f",
            "D=$_; touch $D/f",
        ] {
            assert_eq!(last(cmd), None, "{cmd}");
        }
    }
}
