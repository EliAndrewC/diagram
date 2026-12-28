// What a repository in memory says of its commits and refs: `log`, `rev-list`, `for-each-ref`, `diff-tree`, `grep`, and `check-attr`'s answer from
// `.gitattributes`.

use std::borrow::Cow;
use std::fmt::Write as _;

use fancy_regex::Regex;

use super::names::printed;
use super::read::{about, blob_id, counted, listed, patch, relative};
use super::state::{changes, limited, Change, Commit, Repo, Tree, Words};
use super::write::valued;
use super::{dates, extended, fails, refused, said};
use crate::Said;

// Each of `ids` cut to seven letters, with a space between.
fn short(ids: &[String]) -> String {
    let each: Vec<&str> = ids.iter().map(|id| &id[..7]).collect();
    each.join(" ")
}

// `format` with each `%` placeholder of `git log` answered of `c`, written by `who`. One not known here stops the test.
pub(super) fn formatted(format: &str, c: &Commit, who: &str) -> String {
    let mut out = String::new();
    let mut rest = format;
    while let Some((before, after)) = rest.split_once('%') {
        out += before;
        let Some(name) = PLACES.iter().find(|name| after.starts_with(**name)) else {
            let start: String = after.chars().take(3).collect();
            panic!("the test's git in memory does not know `%{start}` of a log");
        };
        out += &placed(name, c, who);
        rest = &after[name.len()..];
    }
    out + rest
}

// The placeholders known here.
const PLACES: [&str; 23] = [
    "n", "x00", "x01", "x09", "x1e", "x1f", "H", "P", "p", "h", "aI", "as", "ad", "cI", "cs", "ct",
    "at", "ae", "an", "B", "b", "s", LEDGER,
];

// What the placeholder `name`, one of [`PLACES`], says of `c`: that one alone is worked out, since the dates were most of a log's time.
fn placed(name: &str, c: &Commit, who: &str) -> String {
    match name {
        "n" => "\n".to_owned(),
        "x00" => "\0".to_owned(),
        "x01" => "\x01".to_owned(),
        "x09" => "\t".to_owned(),
        "x1e" => "\x1e".to_owned(),
        "x1f" => "\x1f".to_owned(),
        "H" => c.id.clone(),
        "P" => c.parents.join(" "),
        "p" => short(&c.parents),
        "h" => c.id[..7].to_owned(),
        "aI" => dates::shown(c.authored),
        "as" => dates::shown(c.authored)[..10].to_owned(),
        // as `--date=iso` has it, which every asker of it gives
        "ad" => dates::spaced(c.authored),
        "cI" => dates::shown(c.when),
        "cs" => dates::shown(c.when)[..10].to_owned(),
        "ct" => c.when.to_string(),
        "at" => c.authored.to_string(),
        "ae" => "t@t".to_owned(),
        "an" => who.to_owned(),
        "B" => format!("{}\n", c.message.trim_end()),
        "b" => body(&c.message),
        "s" => c.message.lines().next().unwrap_or_default().to_owned(),
        _ => trailers(&c.message, "Ledger-rows"),
    }
}

// The one asking of trailers known here.
const LEDGER: &str = "(trailers:key=Ledger-rows,separator=%x2C)";

// The trailers of `message` with the key `key`, whatever its case, joined by commas: of its last paragraph, below its subject, where each
// line of that is a trailer. Git also reads a paragraph of trailers and other lines where git itself wrote one of them.
fn trailers(message: &str, key: &str) -> String {
    let last = message.trim_end().rsplit_once("\n\n");
    let rows: Option<Vec<(&str, &str)>> = last.map_or(Some(Vec::new()), |(_, p)| {
        p.lines().map(|l| l.split_once(": ")).collect()
    });
    let word = |k: &str| k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let rows = rows.filter(|r| r.iter().all(|(k, _)| word(k)));
    let named = rows
        .into_iter()
        .flatten()
        .filter(|(k, _)| k.eq_ignore_ascii_case(key));
    let each: Vec<String> = named.map(|(k, v)| format!("{k}: {v}")).collect();
    each.join(",")
}

// The words of `message` below its subject, ended by one newline; nothing where it has none.
fn body(message: &str) -> String {
    let below = message.trim().split_once("\n\n");
    below.map_or_else(String::new, |(_, b)| {
        format!("{}\n", b.trim_start_matches('\n'))
    })
}

// The row of the change `c` from `a` to `b`, in the words of `w`: its path, its letter too, or its modes and ids, these cut to git's
// least length but with `--no-abbrev`: a test's repository is too small for git to print more.
pub(super) fn row(c: &Change, w: &Words, a: &Tree, b: &Tree) -> String {
    row_of(c, w, (a, b), if w.has("--no-abbrev") { 40 } else { 7 })
}

// [`row`], an id in its raw form `long` letters.
fn row_of(c: &Change, w: &Words, (a, b): (&Tree, &Tree), long: usize) -> String {
    let id = |text: Option<&String>| text.map_or_else(|| "0".repeat(40), |t| blob_id(t));
    let mode = |text: Option<&String>| if text.is_some() { "100644" } else { "000000" };
    let gap = if w.has("-z") { '\0' } else { '\t' };
    let (old, path) = (printed(w, &c.old), printed(w, &c.path));
    match c.how {
        _ if w.has("--name-only") => path.into_owned(),
        _ if w.has("--numstat") => counted(c, w, a, b),
        _ if w.has("-p") => patch(c, a, b, about(w)).trim_end_matches('\n').to_owned(),
        'R' => {
            assert!(w.has("--name-status"), "a renamed file's raw row");
            format!("R100{gap}{old}{gap}{path}")
        }
        how if w.has("--name-status") => format!("{how}{gap}{path}"),
        how => {
            let (was, now) = (a.get(&c.old), b.get(&c.path));
            let ids = [was, now].map(|t| id(t)[..long].to_owned());
            let modes = [mode(was), mode(now)];
            let (modes, ids) = (modes.join(" "), ids.join(" "));
            format!(":{modes} {ids} {how}{gap}{path}")
        }
    }
}

// What `log` looks for in the files a commit changed: the lines a pattern finds (`-G`), or words as often as they stand (`-S`), given
// themselves or, with `--pickaxe-regex`, as a pattern.
enum Sought<'a> {
    Lines(Regex),
    Times(Regex),
    Words(&'a str),
}

impl Sought<'_> {
    fn of<'t>(&self, text: Option<&'t String>) -> Vec<&'t str> {
        let text = text.map_or("", String::as_str);
        match self {
            Self::Lines(found) => {
                let lines = text.lines();
                lines.filter(|l| found.is_match(l).unwrap()).collect()
            }
            // told apart by how many there are, whatever each one reads
            Self::Times(found) => found
                .find_iter(text)
                .map_while(Result::ok)
                .map(|_| "")
                .collect(),
            Self::Words(words) => text.matches(words).collect(),
        }
    }
}

// Whether the message of `c` holds what each `--grep=` of `w` asks: one of them or with `--all-match` all, in any case with `-i`,
// each a pattern but with `-F`.
fn says(c: &Commit, w: &Words) -> bool {
    let read = |t: &str| {
        if w.has("-i") {
            t.to_lowercase()
        } else {
            t.to_owned()
        }
    };
    let asked = w.flags.iter().filter_map(|f| f.strip_prefix("--grep="));
    let asked: Vec<String> = asked.map(read).collect();
    let message = read(&c.message);
    let mut found = asked.iter().map(|words| {
        if w.has("-F") {
            return message.contains(&**words);
        }
        // a basic pattern reads these as themselves
        let plain = |c: char| !w.has("-E") && "(){}|+?".contains(c);
        let mut rule = "(?m)".to_owned();
        for c in words.chars() {
            rule += if plain(c) { "\\" } else { "" };
            rule.push(c);
        }
        extended::built(&rule).is_match(&message).unwrap()
    });
    if w.has("--all-match") {
        return found.all(|f| f);
    }
    asked.is_empty() || found.any(|f| f)
}

// The rule of the pattern `p` found as a whole word, no letter, digit or `_` on either side.
fn bounded(p: &str) -> Regex {
    extended::built(&format!(r"(?<![A-Za-z0-9_])(?:{p})(?![A-Za-z0-9_])"))
}

// `words` as a pattern in which each character stands for itself.
fn literal(words: &str) -> String {
    let own = |c: char| match c.is_ascii_punctuation() {
        true => format!("\\{c}"),
        false => c.to_string(),
    };
    words.chars().map(own).collect()
}

// What tells whether a line holds one of a `grep`'s `patterns`, each a whole word with `-w`: plain words where it goes `by` them.
fn holding<'a>(w: &Words, by: bool, patterns: &'a [&str]) -> impl Fn(&str) -> bool + 'a {
    let whole = w.has("-w");
    // the names of a pattern that is `(<name>|<name>...)` are looked for as they stand, since a pattern is slow to build
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let names_in = move |p: &'a str| {
        let one = p.strip_prefix('(')?.strip_suffix(')')?;
        let plain = whole && !by && one.chars().all(|c| word(c) || c == '|');
        plain.then(|| one.split('|').collect::<Vec<&str>>())
    };
    let mut names: Vec<&str> = patterns
        .iter()
        .filter_map(|p| names_in(p))
        .flatten()
        .collect();
    // a plain pattern asked for whole that is one word is found as the names are; one of several, as a rule that reads each character as itself
    let one = move |p: &str| p.chars().all(word);
    names.extend(patterns.iter().filter(|p| by && whole && one(p)));
    let rules = patterns.iter().filter(move |p| match by {
        true => whole && !one(p),
        false => names_in(p).is_none(),
    });
    let rules = rules.map(|p| match (whole, by) {
        (true, true) => bounded(&literal(p)),
        (true, false) => bounded(p),
        (false, _) => extended::built(p),
    });
    let rules: Vec<Regex> = rules.collect();
    move |line| {
        let mut words = line.split(|c| !word(c));
        rules.iter().any(|r| r.is_match(line).unwrap())
            || (!names.is_empty() && words.any(|w| names.contains(&w)))
            || (by && !whole && patterns.iter().any(|p| line.contains(p)))
    }
}

// The lines of `text` that hold what is sought and the one after each, a `--` before each run that does not follow the last.
fn with_next(text: &str, holds: &impl Fn(&str) -> bool, out: &mut Vec<String>) {
    let lines: Vec<&str> = text.lines().collect();
    let shows = |i: &usize| holds(lines[*i]) || (*i > 0 && holds(lines[i - 1]));
    let mut next = None;
    for i in (0..lines.len()).filter(shows) {
        if !out.is_empty() && next != Some(i) {
            out.push("--".to_owned());
        }
        out.push(lines[i].to_owned());
        next = Some(i + 1);
    }
}

// The second a `--since=` or an `--until=` names: `@<seconds>`, or a day with its time, one of no zone read as UTC's. None for another
// form: a window (`7.days`), or what git cannot read and takes as now.
fn second(value: &str) -> Option<u64> {
    if let Some(at) = value.strip_prefix('@') {
        return at.split(' ').next()?.parse().ok();
    }
    let plain = value.len() == 19;
    of_a_day(value).then(|| match plain {
        true => dates::seconds(value),
        false => dates::zoned(value),
    })
}

// `each` left with the commits from `--since=` on and up to `--until=` or `--before=`, where `w` gives a [`second`] for one.
fn within(each: &mut Vec<&Commit>, w: &Words) {
    let option = |name: &str| w.flags.iter().find_map(|f| f.strip_prefix(name));
    if let Some(from) = option("--since=").and_then(second) {
        each.retain(|c| c.when >= from);
    }
    if let Some(to) = option("--until=").or(option("--before=")).and_then(second) {
        each.retain(|c| c.when <= to);
    }
    if let Some(from) = option("--max-age=") {
        let from: u64 = from.parse().unwrap();
        each.retain(|c| c.when >= from);
    }
}

// Whether a `--since=` or `--before=` value is a day with its time, not a window (`7.days`).
pub fn of_a_day(value: &str) -> bool {
    value.as_bytes().get(10) == Some(&b'T')
}

// How many commits the option `flag` asks for at most: `-<n>`, or `-n<n>`.
pub fn most(flag: &str) -> Option<usize> {
    let n = flag.strip_prefix("-n").or_else(|| flag.strip_prefix('-'))?;
    n.parse().ok()
}

impl Repo {
    // `log`, and `show -s` of one commit: each commit in the format's words, and where its files are asked for, those it changed on its
    // parent under the paths named, one of them at least where a letter or a line is looked for.
    pub fn log(&self, from: &str, args: &[&str]) -> Said {
        let (pattern, args) = valued(args, "-G");
        let w = Words::of(&args);
        let Some(mut each) = self.walked(from, &args) else {
            return refused(128, "fatal: bad revision");
        };
        each = self.picked(&args, each);
        let option = |name: &str| w.flags.iter().find_map(|f| f.strip_prefix(name));
        each.retain(|c| says(c, &w));
        within(&mut each, &w);
        let specs = self.specs(from, &w.paths).unwrap();
        let pattern = pattern.first().copied().or(option("-G"));
        let pattern = pattern.map(|p| Sought::Lines(extended::built(p)));
        let counted = |words| match w.has("--pickaxe-regex") {
            // `^` and `$` are a line's, as git builds the pattern
            true => Sought::Times(extended::built(&format!("(?m){words}"))),
            false => Sought::Words(words),
        };
        let sought = pattern.or(option("-S").map(counted));
        let most = w.flags.iter().find_map(|f| most(f));
        let most = most.unwrap_or(each.len());
        let shown = each.into_iter().filter_map(|c| {
            let rows = self.changed(c, &w, &specs, sought.as_ref())?;
            Some((c, rows))
        });
        let mut shown: Vec<(&Commit, Vec<String>)> = shown.take(most).collect();
        if w.has("--reverse") {
            shown.reverse();
        }
        let format = option("--format=").unwrap();
        let who = self.config.get("user.name").map_or("t", String::as_str);
        let mut out = String::new();
        for (c, rows) in shown {
            if !format.is_empty() {
                let _ = writeln!(out, "{}", formatted(format, c, who));
            }
            if !rows.is_empty() {
                let gap = if format.is_empty() { "" } else { "\n" };
                let _ = writeln!(out, "{gap}{}", rows.join("\n"));
            }
        }
        said(out)
    }

    // The files of the merge `c` under `specs` that differ from every parent's, as `-c --name-only` lists them.
    fn resolved(&self, c: &Commit, specs: &[String]) -> Vec<String> {
        let now = limited(&c.tree, specs);
        let mut each = c.parents.iter().map(|p| {
            let was = limited(&self.commit_of(p).unwrap().tree, specs);
            let rows = changes(&was, &now, false).into_iter().map(|c| c.path);
            rows.collect::<Vec<String>>()
        });
        let mut names = each.next().unwrap();
        each.for_each(|other| names.retain(|n| other.contains(n)));
        names
    }

    // The files `c` changed on its parent under `specs`, a row each in the words of `w` where it lists them. None where a letter or what is
    // `sought` is asked for and no file changed so. Git names no file of a merge, but with `-m --first-parent` those that differ from its first parent.
    fn changed(
        &self,
        c: &Commit,
        w: &Words,
        specs: &[String],
        sought: Option<&Sought>,
    ) -> Option<Vec<String>> {
        let lists = ["--name-only", "--name-status", "--numstat", "--raw", "-p"];
        let lists = lists.iter().any(|l| w.has(l));
        let mut flags = w.flags.iter();
        let letter = flags.find_map(|f| f.strip_prefix("--diff-filter="));
        let picks = letter.is_some() || sought.is_some();
        let first = w.has("--first-parent") && w.has("-m");
        let first = first || w.has("--diff-merges=first-parent");
        // git lists such a merge once for each parent, which nothing has asked here
        let each_parent = w.has("-m") && !first && c.parents.len() > 1;
        assert!(!each_parent, "`-m` alone over a merge is not known here");
        let combined = w.has("-c");
        assert!(!combined || (w.has("--name-only") && !picks && !first));
        if combined && c.parents.len() > 1 {
            let names = self.resolved(c, specs);
            return Some(names.iter().map(|n| printed(w, n).into_owned()).collect());
        }
        if (c.parents.len() > 1 && !first) || !(lists || picks) {
            return (!picks).then(Vec::new);
        }
        let (none, was) = (Tree::new(), c.parents.first());
        let was = was.and_then(|p| self.commit_of(p)).map(|p| &p.tree);
        let (a, b) = (
            limited(was.unwrap_or(&none), specs),
            limited(&c.tree, specs),
        );
        let mut found = changes(&a, &b, !w.has("--no-renames"));
        // `d` is every change but that one
        found.retain(|c| match letter {
            Some("d") => c.how != 'D',
            Some(letters) => letters.contains(c.how),
            None => true,
        });
        if let Some(sought) = sought {
            found.retain(|c| sought.of(a.get(&c.old)) != sought.of(b.get(&c.path)));
        }
        if picks && found.is_empty() {
            return None;
        }
        let rows = found.iter().filter(|_| lists);
        Some(rows.map(|c| row(c, w, &a, &b)).collect())
    }

    // `log -g -<n> --format=<form> <ref>`: the ref's, or this tree's HEAD's, newest `n` reflog entries, the newest first, each told of the commit it moved the ref
    // to. A `%gd`, asked with `--date=unix`, is the ref with when it moved.
    pub fn last_moves(&self, w: &Words) -> Said {
        let name = w.free[0];
        if self.commit_of(name).is_none() {
            return fails(128);
        }
        let form = w.flags.iter().find_map(|f| f.strip_prefix("--format="));
        let form = form.expect("the test's git in memory");
        let most = w.flags.iter().find_map(|f| most(f));
        let short = ["refs/heads/", "refs/remotes/"]
            .iter()
            .find_map(|p| name.strip_prefix(p))
            .unwrap_or(name);
        let kept = match name {
            "HEAD" => Some(&self.stood),
            _ => self.moved.get(name),
        };
        let moves = kept.into_iter().flatten().rev();
        let rows = moves.take(most.unwrap_or(usize::MAX)).map(|(at, id)| {
            let form = form.replace("%gd", &format!("{short}@{{{at}}}"));
            formatted(&form, self.commit_of(id).unwrap(), "t") + "\n"
        });
        said(rows.collect::<String>())
    }

    pub fn rev_list(&self, from: &str, args: &[&str]) -> Said {
        let (most, args) = valued(args, "-n");
        let w = Words::of(&args);
        let Some(mut each) = self.walked(from, &args) else {
            return refused(128, "fatal: bad revision");
        };
        if w.has("--ancestry-path") {
            // those alone that descend from a commit left out
            let out = args.iter().filter_map(|a| a.strip_prefix('^'));
            let out: Vec<&Commit> = out.filter_map(|r| self.commit_of(r)).collect();
            each.retain(|c| out.iter().any(|o| self.within(o, c)));
        }
        each = self.picked(&args, each);
        within(&mut each, &w);
        if let Some(most) = most.first() {
            each.truncate(most.parse().unwrap());
        }
        if w.has("--count") {
            return said(each.len().to_string());
        }
        if w.has("-n1") || w.has("-1") {
            each.truncate(1);
        }
        if w.has("--reverse") {
            each.reverse();
        }
        let row = |c: &&Commit| {
            let when = w.has("--timestamp").then(|| c.when.to_string());
            let parents = c.parents.iter().filter(|_| w.has("--parents")).cloned();
            let words = when.into_iter().chain([c.id.clone()]).chain(parents);
            words.collect::<Vec<_>>().join(" ")
        };
        said(each.iter().map(row).collect::<Vec<_>>().join("\n"))
    }

    // `for-each-ref`: each ref under one of the patterns, at `--points-at`'s commit where it is given, in the format's words.
    pub fn refs_listed(&self, args: &[&str]) -> Said {
        let (at, rest) = valued(args, "--points-at");
        let (held, rest) = valued(&rest, "--contains");
        let held = match held.first().map(|rev| self.commit_of(rev)) {
            Some(None) => return fails(129),
            held => held.flatten(),
        };
        let w = Words::of(&rest);
        let format = w.flags.iter().find_map(|f| f.strip_prefix("--format="));
        let at = match at.first().map(|rev| self.commit_of(rev)) {
            Some(None) => return fails(129),
            at => at.flatten(),
        };
        let mut out = Vec::new();
        for (name, id) in &self.refs {
            let under = |p: &&str| {
                let below = name.strip_prefix(p.trim_end_matches('/'));
                below.is_some_and(|r| r.is_empty() || r.starts_with('/'))
            };
            let named = w.free.is_empty() || w.free.iter().any(under);
            if !named || at.is_some_and(|c| c.id != *id) {
                continue;
            }
            // a ref on a file names no commit
            let (made, tag) = (self.commit_of(id), self.tagged.get(id));
            let kind = match (made, tag) {
                (None, _) => "blob",
                (_, None) => "commit",
                _ => "tag",
            };
            let when = made.map_or_else(String::new, |c| c.authored.to_string());
            let subject = made.and_then(|c| c.message.lines().next());
            if held.is_some_and(|h| !made.is_some_and(|c| self.within(h, c))) {
                continue;
            }
            let stands = self.trees.iter().find(|(_, head)| head == name);
            let format = format.unwrap_or("%(objectname) commit%09%(refname)");
            let strip = format
                .split_once("%(refname:lstrip=")
                .and_then(|(_, r)| r.split_once(')'));
            let strip = strip.map_or("0", |(n, _)| n);
            let below: Vec<&str> = name.split('/').skip(strip.parse().unwrap()).collect();
            let row = format
                .replace("%(refname)", name)
                .replace(&format!("%(refname:lstrip={strip})"), &below.join("/"))
                .replace("%(objectname)", id)
                .replace("%(*objectname)", tag.map_or("", String::as_str))
                .replace("%(objecttype)", kind)
                .replace("%(authordate:unix)", &when)
                .replace("%(subject)", subject.unwrap_or_default())
                .replace("%(worktreepath)", stands.map_or("", |(top, _)| top))
                .replace("%09", "\t");
            let known = !row.contains("%(");
            assert!(known, "the test's git in memory does not know `{row}`");
            out.push(row);
        }
        let most = w.flags.iter().find_map(|f| f.strip_prefix("--count="));
        out.truncate(most.map_or(usize::MAX, |n| n.parse().unwrap()));
        said(out.join("\n"))
    }

    // `grep` for words (`-F`, or a pattern with no letter of a pattern in it) or a pattern (`-E`), or for each one after an `-e`, in the files of a revision or, with none named, of the disk:
    // the lines, with `-l` the files, or with `-q` nothing but the exit. A line stands after its file's name and with `-n` its number, a `:` past each or with `-z` a NUL;
    // `-h` leaves the name out, and `-A1` shows the line after each too. Where a `--` stands before the pattern itself, the revision
    // follows it.
    pub fn grep(&self, from: &str, args: &[&str]) -> Said {
        let (mut patterns, asked) = valued(args, "-e");
        let apart = |a: &&str| *a == "-lzF";
        let mut rest: Vec<&str> = asked.iter().filter(|a| !apart(a)).copied().collect();
        if asked.iter().any(apart) {
            rest.splice(0..0, ["-l", "-z", "-F"]);
        }
        let w = Words::of(&rest);
        let names = w.has("-l") || w.has("-lF") || w.has("-q");
        let (h, about) = (w.has("-h"), w.has("-A1"));
        // the matches alone (`-o`) are asked for one pattern, with no file's name
        let alone = w.has("-o");
        let (mut words, mut paths) = (&w.free[..], &w.paths[..]);
        if patterns.is_empty() {
            if words.is_empty() {
                (words, paths) = (paths, &[]);
            }
            patterns.push(words[0]);
            words = &words[1..];
        }
        // none named: the directory asked in alone
        let paths = if paths.is_empty() { &["."] } else { paths };
        let Some(specs) = self.specs(from, paths) else {
            return refused(128, "fatal: a path is outside repository");
        };
        // each revision named, in turn
        let mut trees = Vec::new();
        for rev in words {
            match self.files_at(from, rev) {
                Some(tree) => trees.push((tree, format!("{rev}:"))),
                None => return refused(128, format!("fatal: unable to resolve revision: {rev}")),
            }
        }
        if words.is_empty() {
            let own = if w.has("--untracked") {
                self.work()
            } else {
                self.tracked()
            };
            trees.push((Cow::Owned(own), String::new()));
        }
        let plain = |p: &&str| !p.contains(['.', '*', '[', ']', '^', '$', '\\']);
        let by = w.has("-F") || w.has("-lF") || (!w.has("-E") && patterns.iter().all(plain));
        let known = by != w.has("-E") && !(h && names) && (h || !about);
        let known = known && (!alone || (h && !by && !about && patterns.len() == 1));
        // how many lines hold it (`-c`), a row a file that has one
        let count = w.has("-c");
        let known = known && !(count && (h || names || w.has("-z")));
        assert!(known, "the test's git in memory greps so: {args:?}");
        // in any case (`-i`), asked for a plain pattern alone
        let any = w.has("-i");
        assert!(by || !any, "the test's git in memory greps so: {args:?}");
        let lower: Vec<String> = patterns.iter().map(|p| p.to_lowercase()).collect();
        let lower: Vec<&str> = lower.iter().map(String::as_str).collect();
        let found = holding(&w, by, if any { &lower } else { &patterns });
        let holds = |l: &str| match any {
            true => found(&l.to_lowercase()),
            false => found(l),
        };
        let only = alone.then(|| extended::built(patterns[0]));
        let gap = if w.has("-z") { '\0' } else { ':' };
        let mut out = Vec::new();
        let files: Vec<_> = trees
            .iter()
            .map(|(tree, before)| (limited(tree, &specs), before))
            .collect();
        for (path, text, before) in files
            .iter()
            .flat_map(|(tree, before)| tree.iter().map(move |(p, t)| (p, t, before)))
        {
            if about {
                with_next(text, &holds, &mut out);
                continue;
            }
            let mut lines = text.lines().zip(1..).filter(|(l, _)| holds(l)).peekable();
            if lines.peek().is_none() {
                continue;
            }
            let path = match w.has("--full-name") {
                true => path.clone(),
                false => relative(from, path),
            };
            let path = printed(&w, &path);
            if count {
                let n = lines.count();
                out.push(format!("{before}{path}:{n}"));
                continue;
            }
            if alone {
                let found = lines.flat_map(|(l, _)| {
                    only.iter()
                        .flat_map(|re| re.find_iter(l).map_while(Result::ok))
                });
                out.extend(found.map(|m| m.as_str().to_owned()));
                continue;
            }
            if names {
                out.extend(lines.next().map(|_| format!("{before}{path}")));
                continue;
            }
            if text.contains('\0') {
                // of a file that is no text git tells only that it holds one
                let told = |_| format!("Binary file {before}{path} matches");
                out.extend(lines.next().map(told));
                continue;
            }
            for (line, n) in lines {
                let mut row = String::new();
                if !h {
                    let _ = write!(row, "{before}{path}{gap}");
                }
                if w.has("-n") {
                    let _ = write!(row, "{n}{gap}");
                }
                out.push(row + line);
            }
        }
        if out.is_empty() {
            return fails(1);
        }
        if w.has("-q") {
            return fails(0);
        }
        // with `-z` a file's name ends by a NUL, a line by its own end
        if names {
            return listed(&w, &out);
        }
        said(out.join("\n"))
    }

    // `diff-tree`: the files a commit changed on its one parent, nothing of a merge, or of a first commit but with `--root`, or what
    // changed between two.
    pub fn diff_tree(&self, from: &str, w: &Words) -> Said {
        let sides = match w.free[..] {
            [one] => {
                let Some(c) = self.commit_of(one) else {
                    return fails(128);
                };
                match &c.parents[..] {
                    [parent] => {
                        let was = &self.commit_of(parent).unwrap().tree;
                        Some((Cow::Borrowed(was), Cow::Borrowed(&c.tree)))
                    }
                    [] if w.has("--root") => {
                        Some((Cow::Owned(Tree::new()), Cow::Borrowed(&c.tree)))
                    }
                    _ => return said(""),
                }
            }
            _ => {
                let of = |rev: &str| self.files_at(from, rev);
                of(w.free[0]).zip(of(w.free[1]))
            }
        };
        let Some((a, b)) = sides else {
            return fails(128);
        };
        let specs = self.specs(from, &w.paths).unwrap();
        let (a, b) = (limited(&a, &specs), limited(&b, &specs));
        let mut found = changes(&a, &b, w.has("-M"));
        let mut flags = w.flags.iter();
        if let Some(letter) = flags.find_map(|f| f.strip_prefix("--diff-filter=")) {
            found.retain(|c| letter.contains(c.how));
        }
        // made for a program to read, it prints its ids whole, as `log` and `diff` do not
        let rows = found.iter().map(|c| row_of(c, w, (&a, &b), 40));
        listed(w, &rows.collect::<Vec<_>>())
    }

    // The merge driver `.gitattributes` gives `path`, the last line that names it.
    pub fn driver(&self, path: &str) -> Option<String> {
        let rules = std::fs::read_to_string(self.top.join(".gitattributes")).ok()?;
        let mut found = None;
        for rule in rules.lines().filter(|l| !l.starts_with('#')) {
            let mut words = rule.split_whitespace();
            let pattern = words.next().unwrap_or_default();
            let driver = words.find_map(|w| w.strip_prefix("merge="));
            if let Some(driver) = driver.filter(|_| meets(pattern, path)) {
                found = Some(driver.to_owned());
            }
        }
        found
    }

    // `check-attr merge -- <path>`.
    pub fn attribute(&self, from: &str, w: &Words) -> Said {
        assert_eq!(w.free, ["merge"], "the test's git in memory");
        let path = w.paths[0];
        let Some(named) = self.spec(from, path) else {
            return refused(128, "fatal: a path is outside repository");
        };
        let driver = self.driver(&named);
        said(format!(
            "{}: merge: {}",
            printed(w, path),
            driver.as_deref().unwrap_or("unspecified")
        ))
    }
}

// Whether the whole of `path` is what `pattern` names: `*` stands for any run of letters but `/`, a `**/` for any run of directories, and
// a `**` at its end for all that stands below.
pub(super) fn matched(pattern: &[u8], path: &[u8]) -> bool {
    match (pattern, path) {
        ([], _) => path.is_empty(),
        ([b'*', b'*'], _) => true,
        ([b'*', b'*', b'/', more @ ..], _) => {
            let mut below = (0..path.len()).filter(|i| *i == 0 || path[i - 1] == b'/');
            below.any(|i| matched(more, &path[i..]))
        }
        ([b'*', more @ ..], _) => {
            let end = path.iter().position(|b| *b == b'/').unwrap_or(path.len());
            (0..=end).any(|i| matched(more, &path[i..]))
        }
        ([p, more @ ..], [c, rest @ ..]) => p == c && matched(more, rest),
        _ => false,
    }
}

// Whether a pattern of `.gitattributes` names `path`: one with no `/` is asked of its last part.
fn meets(pattern: &str, path: &str) -> bool {
    let path = if pattern.contains('/') {
        path
    } else {
        path.rsplit('/').next().unwrap_or(path)
    };
    matched(pattern.trim_start_matches('/').as_bytes(), path.as_bytes())
}
