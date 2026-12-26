// A word's brace groups written out, as the shell does before it reads a name: `src/{a,b}.rs` is two words, `{1..3}` three.
//
// THE ONE READER, AND BOUNDED (S1833): each group multiplies the words by its choices, so a Perl script full of braces and commas, read
// as one word, took a guard to 5 GB. Four guards each had a reader of their own; a guard that spreads a word asks this one.

// The most words one word is spread into: a knob, past any command seen.
// PROCESS: GUESS
pub const WORDS: usize = 1000;
// The most bytes written while one word is spread, which bounds the time as well, a word being read once for each time it is written.
// PROCESS: GUESS
pub const BYTES: usize = 1 << 20;

// The words the braces of `word` make, in the shell's order, a group in a group too. What the shell keeps stays written: a brace with no
// comma or range in it, one never closed, `${name}`. So does every group past [`WORDS`] or [`BYTES`].
#[must_use]
pub fn spread(word: &str) -> Vec<String> {
    let mut left = BYTES;
    let mut made = Vec::new();
    // the words still to read, the next one last, each with where its first group may open
    let mut waiting = vec![(word.to_owned(), 0)];
    while let Some((word, from)) = waiting.pop() {
        let room = WORDS.saturating_sub(made.len() + waiting.len());
        let Some((open, close, choices)) = group(&word, from, room) else {
            made.push(word);
            continue;
        };
        let cost = choices.len() * word.len();
        if choices.len() > room || cost > left {
            made.push(word);
            continue;
        }
        left -= cost;
        let (before, after) = (&word[..open], &word[close + 1..]);
        let words = choices.iter().rev();
        waiting.extend(words.map(|c| (format!("{before}{c}{after}"), open)));
    }
    made
}

// The first group of `word` that opens at `from` or later and is spread: where it opens and closes, and its choices, a range's cut
// one past `room`. One reading of the word finds it, however many braces stand in it.
fn group(word: &str, from: usize, room: usize) -> Option<(usize, usize, Vec<String>)> {
    // the braces open now, each with the commas of its own
    let mut opened: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut first: Option<(usize, usize, Vec<usize>)> = None;
    for (at, c) in word.bytes().enumerate().skip(from) {
        match c {
            b'{' => opened.push((at, Vec::new())),
            b',' => {
                if let Some((_, commas)) = opened.last_mut() {
                    commas.push(at);
                }
            }
            b'}' => {
                let Some((open, commas)) = opened.pop() else {
                    continue;
                };
                let kept = word[..open].ends_with('$')
                    || (commas.is_empty() && ends(&word[open + 1..at]).is_none());
                if !kept && first.as_ref().is_none_or(|(o, ..)| open < *o) {
                    first = Some((open, at, commas));
                }
            }
            _ => {}
        }
    }
    let (open, close, commas) = first?;
    let choices = match ends(&word[open + 1..close]) {
        Some((a, b)) if commas.is_empty() => counted(a, b, room + 1),
        _ => {
            let starts = std::iter::once(open).chain(commas.iter().copied());
            let stops = commas.iter().copied().chain([close]);
            starts
                .zip(stops)
                .map(|(a, b)| word[a + 1..b].to_owned())
                .collect()
        }
    };
    Some((open, close, choices))
}

// The two numbers of a brace's `1..5`; None for any other text.
fn ends(text: &str) -> Option<(u32, u32)> {
    let (a, b) = text.split_once("..")?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

// The numbers from `a` to `b`, up or down, the first `most` of them.
fn counted(a: u32, b: u32, most: usize) -> Vec<String> {
    if a <= b {
        (a..=b).take(most).map(|n| n.to_string()).collect()
    } else {
        (b..=a).rev().take(most).map(|n| n.to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{spread, BYTES, WORDS};

    // Catches a group read otherwise than the shell reads it.
    #[test]
    fn a_word_is_spread_as_the_shell_spreads_it() {
        for (word, made) in [
            ("a.rs", "a.rs"),
            ("src/{a,b}.rs", "src/a.rs src/b.rs"),
            ("{a,b}{1,2}", "a1 a2 b1 b2"),
            ("{src/{a,b},c}.rs", "src/a.rs src/b.rs c.rs"),
            ("f{,.bak}", "f f.bak"),
            ("{1..3}", "1 2 3"),
            ("n{3..1}", "n3 n2 n1"),
            ("{a}{b,c}", "{a}b {a}c"),
            ("{x{a,b}y}", "{xay} {xby}"),
            ("{a{b,c}", "{ab {ac"),
            ("a}{b,c}", "a}b a}c"),
            ("${a,b}/{x..y}", "${a,b}/{x..y}"),
            ("{a,1..3}", "a 1..3"),
            ("x,y", "x,y"),
        ] {
            assert_eq!(spread(word).join(" "), made, "{word}");
        }
    }

    // Catches a word whose spread grows with the product of its groups, S1833's 5 GB.
    #[test]
    fn a_word_past_the_bounds_keeps_the_rest_of_its_braces() {
        let short = spread(&"{a,b}".repeat(20));
        assert_eq!(short.len(), WORDS);
        let many = spread(&"{a,b}".repeat(400));
        let bytes: usize = many.iter().map(String::len).sum();
        assert!(many.len() > 100 && bytes <= BYTES, "{bytes}");
        let wide = format!("{{{}}}", "a,".repeat(WORDS));
        assert_eq!(spread(&wide), [wide.as_str()]);
        assert_eq!(spread("{0..4000000000}"), ["{0..4000000000}"]);
        let long = format!("{}{{a,b}}", "x".repeat(BYTES));
        assert_eq!(spread(&long), [long.as_str()]);
        let nested = "{".repeat(100_000);
        assert_eq!(spread(&nested), [nested.as_str()]);
    }
}
