// `house_style_hooks`'s cases; a British word here is the point of the case, so this file is exempt from that guard.
//
// Two directions for every guard: each table carries the cases it must fire on and the cases it must stay quiet on, and the quiet half is
// deliberately the longer one. Every false positive this project has paid for is in these tables as a regression case. **A mention is
// not an invocation.**

use super::{cmd, edit, write, Case};

pub(super) fn cases() -> Vec<Case> {
    vec![
        // These five are corrected, not refused: both rules are exact substitutions, and a session refused for one would only retype the
        // same edit with the fix. An edit the table cannot fully fix still refuses, and the GM's own writing is never corrected.
        ("a British spelling in a spec", edit("/r/specs/x/spec.md", "", "the licence is granted"), "rewritten:the license is granted"),
        ("another, in prose", edit("/r/docs/a.md", "", "the centre of the map"), "rewritten:the center of the map"),
        ("the archaic territory word", edit("/r/docs/a.md", "", "the lord demesne"), "rewritten:the lord domain"),
        ("an em-dash", edit("/r/docs/a.md", "", "a dash \u{2014} here"), "rewritten:a dash - here"),
        ("an en-dash", edit("/r/docs/a.md", "", "a range 1\u{2013}2"), "rewritten:a range 1 - 2"),
        // ...and what the correction must never touch
        ("a backticked MENTION is not a use", edit("/r/docs/a.md", "", "the word `colour` is British"), "ok"),
        // A quotation is someone else's text, so its spellings and dashes stand. Corner brackets, curly quotes and the HTML quotation
        // elements are held out everywhere; straight double quotes only in a prose file - in code they delimit a string.
        ("a British spelling inside a footnote quotation", edit("/r/research/site/q/a.html", "", "<li id=\"fn-3\">「depressional centres」 (gloss)</li>"), "ok"),
        ("an en-dash inside curly quotes", edit("/r/docs/a.md", "", "Wikipedia: “Tang (618\u{2013}907)”"), "ok"),
        ("a straight-quoted passage in prose", edit("/r/docs/a.md", "", "the chapter reads \"a draught animal\" on the page"), "ok"),
        ("an HTML <q> element", edit("/r/research/site/q/a.html", "", "<q>a plain-colour sheath</q>"), "ok"),
        ("a straight-quoted string in CODE is still corrected", edit("/r/l7r/x.py", "", "label = \"the colour\""), "rewritten:label = \"the color\""),
        ("a quotation beside a plain violation: only the plain one is corrected", edit("/r/docs/a.md", "", "「colour」 and the colour"), "rewritten:「colour」 and the color"),
        ("the GM verbatim request is refused, not corrected", edit("/r/specs/164-x/request.md", "", "fix the colour"), "blocked"),
        // a split request's part is the GM's words as request.md is
        ("a split request's part is refused, not corrected", edit("/r/specs/483-x/request/01-the-question.md", "", "fix the colour"), "blocked"),
        ("American spellings", edit("/r/docs/a.md", "", "the center is gray, the color honors judgment"), "ok"),
        // the files that must QUOTE the forbidden words in order to state the rule
        ("CLAUDE.md stating the rule", edit("/r/CLAUDE.md", "", "never write colour or centre"), "ok"),
        // the GM's own writing is theirs
        ("the GM's canonical file", edit("/host-l7r-repo/setting/l7r.md", "", "the colour of the sky"), "ok"),
        ("a SOURCE block in our file", edit("/r/docs/a.md", "", "<!-- SOURCE: GM NOTES - DO NOT MODIFY -->the colour<!-- END SOURCE -->"), "ok"),
        // A Bash heredoc is a write, so its text is corrected like an edit's: guard the action, not one route to it. What the command only
        // names is held out: a search, a path, a quoted token, a code span, a quotation.
        ("prose written by heredoc", cmd("cat > docs/a.md <<'EOF'\nthe colour is grey\nEOF"), "rewritten:cat > docs/a.md <<'EOF'\nthe color is gray\nEOF"),
        ("clean prose by heredoc", cmd("cat > docs/a.md <<'EOF'\nthe color is gray\nEOF"), "ok"),
        // A heredoc to a file outside the project is left alone, whatever shares its command: an agent's reply recorded verbatim must
        // not have its words rewritten because `make claims-checked` stands in the same command
        ("a reply heredoc to /tmp beside its recording", cmd("cat > /tmp/s/r.txt <<'EOF'\nVERDICT a DRIFTED - labelled centre\nEOF\nmake claims-checked BUNDLE=/tmp/b REPLY=/tmp/s/r.txt"), "ok"),
        ("a /tmp heredoc beside a project one: only the project's is corrected", cmd("cat > /tmp/s/r.txt <<'EOF'\ncentre\nEOF\ncat > docs/a.md <<'EOF'\ncentre\nEOF"), "rewritten:cat > /tmp/s/r.txt <<'EOF'\ncentre\nEOF\ncat > docs/a.md <<'EOF'\ncenter\nEOF"),
        // The whole payload is read, not only its heredoc bodies: a write can travel by any other route through Bash
        ("an echo append", cmd("echo 'the centre of it' >> docs/a.md"), "rewritten:echo 'the center of it' >> docs/a.md"),
        // A sed fix is only warned on, and a replacement pair written any other way is the same shape: correcting either would replace a
        // word with itself, and the fix would do nothing.
        ("a sed fix is left exactly as typed", cmd("sed -i 's/centre/center/g' docs/a.md"), "warned:centre"),
        ("a sed replacement that INTRODUCES one", cmd("sed -i 's/center/centre/g' docs/a.md"), "warned:centre"),
        ("a replacement pair in a Python sweep", cmd("python3 - <<'PY'\nt = t.replace(\"the centre of\", \"the center of\")\nPY"), "warned:centre"),
        // ...and the shapes where the word is named rather than written, each taken from a real command
        ("a sweep's own word list", cmd("python3 - <<'PY'\nWORDS = {'colour', 'centre'}\nPY"), "ok"),
        ("a regex alternation", cmd("python3 -c \"re.compile(r'(colour|centre)')\""), "ok"),
        ("a path that carries the word in its name", cmd("cat docs/colour-notes.md"), "ok"),
        ("a negated search is still a search", cmd("! grep -qiE 'colour|centre' docs/a.md"), "ok"),
        // A separator inside quotes is not a separator: split on every `|`, the pieces of this grep would not look like a search, and
        // the em-dash in its pattern would be corrected to a hyphen, so that it silently searched for the wrong character.
        ("a quoted alternation holding a dash is one search", cmd("grep -oE '\\*\\*(HIGH|MEDIUM|LOW)\\*\\*|\u{2014} \\*\\*(HIGH|LOW)' a.md"), "ok"),
        ("the research session's exact sweep is not rewritten", cmd("for f in *.md; do echo \"=== $f\"; grep -oE '\\*\\*(HIGH|MEDIUM|LOW)\\*\\*|\u{2014} \\*\\*(HIGH|LOW)' \"$f\" | sed 's/[\u{2014}*]//g' | sort; done"), "warned:\u{2014}"),
        // The session's own state directory is outside the project, as `/tmp` is: the auto-memory's index line format uses an em-dash.
        ("the auto-memory index", cmd("cat >> /home/agent/.claude/projects/-diagram/memory/MEMORY.md <<'EOF'\n- [A](b.md) \u{2014} the hook\nEOF"), "ok"),
        // ...and the exemption is decided by where the write lands. Judging every path the command mentions is wrong in both directions:
        // the case above mentions `b.md` in its own body, and the case below mentions the memory file while it writes a project file.
        ("a memory read beside a project write", cmd("grep -c x /home/agent/.claude/projects/-diagram/memory/MEMORY.md; cat > docs/x.md <<'EOF'\nthe colour of it\nEOF"), "rewritten:grep -c x /home/agent/.claude/projects/-diagram/memory/MEMORY.md; cat > docs/x.md <<'EOF'\nthe color of it\nEOF"),
        ("a scratchpad write", cmd("cat > /tmp/claude-1000/x/notes.md <<'EOF'\nthe colour of it\nEOF"), "ok"),
        // ...and the write target is read as the main-tree guard reads one (`l7r_tree_walk::tree::walk`), because a scan of the raw text
        // mistakes a target behind a variable, or a quote line in a heredoc's body.
        ("a memory write behind a variable", cmd("M=/home/agent/.claude/projects/-diagram/memory/MEMORY.md; cat >> $M <<'EOF'\n- [A](b.md) \u{2014} the colour\nEOF"), "ok"),
        ("a memory directory behind a variable", cmd("M=/home/agent/.claude/projects/-diagram/memory; cat > $M/project_x.md <<'EOF'\nthe colour of it\nEOF"), "ok"),
        ("a scratchpad heredoc whose body carries a quote line", cmd("cat > /tmp/claude-1000/x/b.md <<'EOF'\n> the colour, quoted from the page\nEOF"), "ok"),
        // A program heredoc can write anywhere, and where every target that can be resolved is outside the project the command is left
        // alone. The two mistakes are not equal: a correction that should not have happened rewrites someone else's text silently,
        // while one that did not happen leaves a spelling that `make quick` fails on.
        ("a program heredoc beside a /tmp log", cmd("python3 - <<'PY' > /tmp/gate.log\np.write_text(\"the centre of it\")\nPY"), "ok"),
        // ...but where a commit message lands is known: it goes into the repository, and `tree::walk` reports it, so this one is
        // corrected even though its only redirect goes to /tmp.
        ("a commit message beside a /tmp log", cmd("git commit -m 'the centre of it' && make test-full > /tmp/g.log"), "rewritten:git commit -m 'the center of it' && make test-full > /tmp/g.log"),
        // ...and the shapes that must stay quiet, or the guard fires on correct work
        ("searching for the word", cmd("git grep -n \"centre\" -- docs/"), "ok"),
        ("a code span NAMING the word", cmd("echo 'the token `colour` is British' >> docs/a.md"), "ok"),
        ("a prose quotation keeps its own characters", cmd("cat >> docs/a.md <<'EOF'\n「a plain colour sheath」\nEOF"), "ok"),
        // gm-request.md is a verbatim transcript of the GM speaking; correcting it defeats its purpose
        ("the GM's own words, by heredoc", cmd("cat > specs/128-x/gm-request.md <<'EOF'\nthey wrote colour\nEOF"), "ok"),
        // the notice a write to the GM's own file gives
        ("the GM's own words, by echo, are only reported", cmd("echo colour >> specs/100-x/request.md"), "warned:leave their words as written"),
        ("merely GREPPING for one", cmd("grep -n colour docs/a.md"), "ok"),
        // a session scratchpad is outside the project: a reader agent's result file there holds page text verbatim
        ("a file under /tmp is not project content", edit("/tmp/claude-1000/x/scratchpad/result.json", "", "{\"t\": \"the colour\"}"), "ok"),
        // A file that holds the word table is never corrected, or the hook would Americanize its own list of what to correct. A fixture is a
        // verbatim record: `tests/hooks/fixtures/` holds commands that really ran, several of them house-style sweeps, and correcting one
        // falsifies the measurement it reproduces.
        ("the decision module's own word table", edit("/r/scripts/hooks/lib/hm_house.py", "", "PAIRS = {\"colour\": \"color\"}"), "ok"),
        ("a recorded command corpus", write("/r/tests/hooks/fixtures/corpus.json", "{\"command\": \"sed -i s/centre/center/ docs/a.md\"}"), "ok"),
    ]
}
