// The effect a note must name before it is filed, where a check notes something its change did not touch.
//
// Filed whatever they said, such notes became tasks that often named nothing wrong. So a note is filed only when it names a wrong
// outcome that a reader of the map, the sheet or the page would meet, or the user of a tool: a command or check that crashes,
// hangs, refuses valid input or answers wrongly (`docs/process/feature-work/part-2.md`: a defect is a wrong outcome, never a
// difference). The rest are listed and not filed.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::units::re;

// The form a filed note ends in, as a refusal prints it.
pub const FORM: &str =
    "effect: <map|sheet|page|tool> - <the wrong outcome its reader or user meets>";

static EFFECT: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?is)\A(.*?)[\s|;.,]*\beffect:\s*((?:map|sheet|page|tool)\s+-\s+\S.*)\z")
});

// (the note without its effect, the effect) where `note` ends by naming one in [`FORM`]. None where it names none, and `effect:
// none` is none too.
#[must_use]
pub fn named(note: &str) -> Option<(String, String)> {
    let m = EFFECT.captures(note.trim()).ok().flatten()?;
    Some((m[1].to_owned(), m[2].trim_end().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::named;

    #[test]
    fn a_note_names_its_effect_or_none() {
        assert_eq!(
            named("the card contradicts itself | effect: map - the place card reads two winds "),
            Some((
                "the card contradicts itself".to_owned(),
                "map - the place card reads two winds".to_owned()
            ))
        );
        assert_eq!(
            named("laps the paddy; Effect: sheet - a belt on the field")
                .unwrap()
                .1,
            "sheet - a belt on the field"
        );
        // the effect on a tool's user, as the module's opening describes it
        assert_eq!(
            named("the walk skips it | effect: tool - make claims-owed names no claim after a unit is renamed")
                .unwrap()
                .1,
            "tool - make claims-owed names no claim after a unit is renamed"
        );
        for none in [
            "names only the drawn size; effect: none on the map, but the why does not cover the band",
            "the page is silent on the fringe's width",
            "wording | effect: the claim reads loosely",
            "x | effect: page -",
        ] {
            assert_eq!(named(none), None, "{none}");
        }
    }
}
