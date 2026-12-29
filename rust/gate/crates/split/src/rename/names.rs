// What a name becomes (F532.T38). A name is a run of letters, digits, `_` and `-` that holds one of the two old names, the tooling's or the
// repository's.
//
// - In the factory's files each is renamed, small letters to small and capitals to capitals. The tooling's name alone in
//   capitals is a word of the project's and stays.
// - In any other file only a name that the factory's files use too is renamed, and the repository's never:
//   there it is that project's own.
// - `kept names` of `renaming.json` and the names of the project's own packages and programs stay everywhere.

use std::collections::BTreeSet;
use std::ops::Range;

use fancy_regex::Regex;

// What begins a name: no letter, digit or `_` before it, or one that belongs to an escape, the `n` of `\nname`.
const BEGINS: &str = r"(?:(?<![A-Za-z0-9_])|(?<=\\[ntrb]))";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    Factory,
    Other,
}

pub struct Names {
    to: String,
    // the two old names, in small letters
    tooling: String,
    repository: String,
    name: Regex,
    held: Regex,
    kept: Regex,
    // what the factory's files use
    used: BTreeSet<String>,
}

impl Names {
    // # Errors
    // A pattern could not be built.
    pub fn of(to: &str, old: [&str; 2], kept: &[String]) -> Result<Self, String> {
        let build = |p: &str| karo_text::regex::build(p).map_err(|e| e.to_string());
        let mut words: Vec<String> = kept.iter().map(|k| fancy_regex::escape(k).into()).collect();
        let any = format!("(?i:{}|{})", old[0], old[1]);
        // the longest first, so that none hides a longer one
        words.sort_by_key(|w| std::cmp::Reverse(w.len()));
        // with none kept, a pattern that nothing fits
        words.push("(?!)".to_owned());
        Ok(Self {
            to: to.to_owned(),
            tooling: old[0].to_owned(),
            repository: old[1].to_owned(),
            name: build(&format!("{BEGINS}[A-Za-z0-9_-]*{any}[A-Za-z0-9_-]*"))?,
            held: build(&any)?,
            kept: build(&format!("{BEGINS}(?:{})(?![A-Za-z0-9_])", words.join("|")))?,
            used: BTreeSet::new(),
        })
    }

    // Takes in the names of `text`, one of the factory's files.
    pub fn learn(&mut self, text: &str) {
        let lines = text.lines().filter(|l| self.holds(l));
        let names = lines.flat_map(|l| self.name.find_iter(l).map_while(Result::ok));
        let names: Vec<String> = names.map(|n| n.as_str().to_owned()).collect();
        self.used.extend(names);
    }

    // `text` renamed, and how many names in it were. The patterns are slow, so only a line that holds one is asked.
    #[must_use]
    pub fn renamed(&self, text: &str, whose: Whose) -> (String, usize) {
        let (mut out, mut count) = (String::with_capacity(text.len()), 0);
        for line in text.split_inclusive('\n') {
            if self.holds(line) {
                let (new, n) = self.line(line, whose);
                out.push_str(&new);
                count += n;
            } else {
                out.push_str(line);
            }
        }
        (out, count)
    }

    fn line(&self, text: &str, whose: Whose) -> (String, usize) {
        let kept: Vec<Range<usize>> = ranges(&self.kept, text);
        let mut out = String::with_capacity(text.len());
        let (mut done, mut count) = (0, 0);
        for name in ranges(&self.name, text) {
            let word = &text[name.clone()];
            if whose == Whose::Other && !self.the_factorys(text, &name) {
                continue;
            }
            let mut changed = false;
            for found in ranges(&self.held, word) {
                let at = name.start + found.start..name.start + found.end;
                let stays = kept.iter().any(|k| k.start < at.end && at.start < k.end);
                if stays || word == self.tooling.to_uppercase() {
                    continue;
                }
                out.push_str(&text[done..at.start]);
                out.push_str(&self.cased(&text[at.clone()]));
                done = at.end;
                changed = true;
            }
            count += usize::from(changed);
        }
        out.push_str(&text[done..]);
        (out, count)
    }

    // Whether a name in another project's file is the factory's: it uses the name too, or a bare one is its table of a `Cargo.toml` or
    // its folder of git refs.
    fn the_factorys(&self, text: &str, at: &Range<usize>) -> bool {
        let word = &text[at.clone()];
        let small = word.to_lowercase();
        // with `-` or `_` behind it alone, it begins names of that project's own, such as the keys of its notes
        if small.trim_end_matches(['-', '_']) == self.tooling {
            let before = &text[..at.start];
            return word == small && (before.ends_with("metadata.") || before.ends_with("refs/"));
        }
        !small.contains(&self.repository) && self.used.contains(word)
    }

    fn holds(&self, line: &str) -> bool {
        let small = line.to_ascii_lowercase();
        small.contains(&self.tooling) || small.contains(&self.repository)
    }

    // The tooling's own part of the names of git's refs.
    #[must_use]
    pub fn refs(&self) -> String {
        format!("refs/{}/", self.tooling)
    }

    fn cased(&self, old: &str) -> String {
        let first = |f: fn(char) -> bool| old.chars().next().is_some_and(f);
        if old.chars().all(|c| !c.is_ascii_lowercase()) {
            self.to.to_uppercase()
        } else if first(|c| c.is_ascii_uppercase()) {
            self.to[..1].to_uppercase() + &self.to[1..]
        } else {
            self.to.clone()
        }
    }
}

fn ranges(pattern: &Regex, text: &str) -> Vec<Range<usize>> {
    let found = pattern.find_iter(text).map_while(Result::ok);
    found.map(|m| m.range()).collect()
}
