// A PART PAST THE BAR ROLLED OVER: a unit's own edits are made in the part that holds it, so a part can grow past the md-size bar
// where no split of the file itself reaches it, and the size check then refuses a batch that changes it (a `plan/` part is let past
// once, to twice the bar). Each listed part past [`MD_BOUND`] keeps its oldest units within [`FILL`] (never fewer than one) and its
// newer ones move, whole and in order, into new parts numbered after every part listed, their lines written right after its own, so
// the file reads back byte for byte. A part of one unit has nothing to move and stands, for md-size to name.

use std::path::Path;

use super::{body, io, line_end, Series, FILL, MD_BOUND};

impl Series {
    // Roll over each listed part of feature directory `d`'s file past [`MD_BOUND`], `text` the file as read: the file's text after,
    // and the new parts written, feature-relative, in order (none where every part stands within). The file and the parts are staged.
    //
    // # Errors
    // A file or part that cannot be written, or a `git add` that fails (a held index lock).
    // PROCESS: MARKDOWN_SIZE_CAPPED.units_moved_whole
    pub(super) fn roll_parts(
        &self,
        d: &Path,
        feature: &str,
        mut text: String,
    ) -> Result<(String, Vec<String>), String> {
        let mut written = Vec::new();
        // each part cut short, with what it keeps: written once the new parts are staged
        let mut cut = Vec::new();
        for part in self.listed(&text) {
            let at = d.join(&part);
            let whole = std::fs::read_to_string(&at).unwrap_or_default();
            if whole.len() <= MD_BOUND {
                continue;
            }
            let units = body(&whole);
            let opening = whole.len() - units.len();
            let starts = (self.cuts)(units, 0);
            // the oldest units kept, within FILL with what stands before them, the first always
            let mut keep = 1;
            while keep < starts.len()
                && opening + starts.get(keep + 1).copied().unwrap_or(units.len()) <= FILL
            {
                keep += 1;
            }
            if keep >= starts.len() {
                continue;
            }
            let runs: Vec<&str> = starts[keep..]
                .iter()
                .zip(
                    starts[keep + 1..]
                        .iter()
                        .chain(std::iter::once(&units.len())),
                )
                .map(|(a, b)| &units[*a..*b])
                .collect();
            let new = self.packed(feature, self.last_number(&text), "", &runs);
            for (path, part_text) in &new {
                let file = d.join(path);
                io(&file, std::fs::write(&file, part_text))?;
            }
            cut.push((at, whole[..opening + starts[keep]].to_owned()));
            // listed, so its line stands in the list: the new parts' lines go right after it
            let from = text.find(self.mark).unwrap_or(0);
            let found = from + text[from..].find(&format!("- `{part}`")).unwrap_or(0);
            let lines = new
                .iter()
                .map(|(p, _)| format!("- `{p}`\n"))
                .collect::<Vec<_>>()
                .concat();
            text.insert_str(line_end(&text, found), &lines);
            written.extend(new.into_iter().map(|(p, _)| p));
        }
        if !written.is_empty() {
            super::super::stage_parts(d, &written)?;
            cut.push((d.join(self.file), text.clone()));
            for (file, kept) in cut {
                io(&file, std::fs::write(&file, kept))?;
            }
            super::super::stage_paths(d, &[self.file, self.dir])?;
        }
        Ok((text, written))
    }
}
