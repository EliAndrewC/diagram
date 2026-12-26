// What a drawn string of a page is tagged with, so that the page can highlight it by class: a key, where the whole string is one class
// (`"-"` is the not-highlighted ruling), which can be marked as a feature's PLANTING (the page's group opener adds a token that the
// stylesheet reaches; every other reader takes the key as it is); a split, one element whose fill is one class and whose stroke another,
// such as a paddy and its bund; parts, one string joined from pieces of several classes; or nothing, where nobody has ruled on it, which
// the census reports.
//
// Research: plumbing - NONE

// PROCESS: DRAWN_INK_HAS_A_KIND.exempt_by_ruling
// The not-highlighted ruling: ink that is ruled out of the highlighting, counted under its own key.
pub const NOT_HIGHLIGHTED: &str = "-";

// The title placard's reserved key: its modal is the place card, built per map.
pub const PLACE: &str = "place";

// A class key, with whether it marks the planting on that feature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    pub name: String,
    pub planted: bool,
}

impl Key {
    #[must_use]
    pub fn plain(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            planted: false,
        }
    }
}

// What one drawn string is tagged with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClsTag {
    // Nobody ruled on it.
    Unruled,
    // One class for the whole string.
    Key(Key),
    // One element, its fill one class and its stroke another.
    Split { fill: String, stroke: String },
    // One string joined from pieces, each with its own class or none.
    Parts(Vec<(Option<Key>, String)>),
}

impl ClsTag {
    #[must_use]
    pub fn key(name: &str) -> Self {
        Self::Key(Key::plain(name))
    }

    // The key, when the tag is one.
    #[must_use]
    pub fn as_key(&self) -> Option<&Key> {
        match self {
            Self::Key(k) => Some(k),
            _ => None,
        }
    }

    // Whether the tag is the not-highlighted ruling, planted or not.
    #[must_use]
    pub fn is_ruled_out(&self) -> bool {
        self.as_key().is_some_and(|k| k.name == NOT_HIGHLIGHTED)
    }

    #[must_use]
    pub fn is_unruled(&self) -> bool {
        matches!(self, Self::Unruled)
    }
}

#[cfg(test)]
mod tests {
    use super::{ClsTag, Key};

    // Asserts DRAWN_INK_HAS_A_KIND.exempt_by_ruling.
    #[test]
    fn a_tag_answers_what_it_is() {
        assert!(ClsTag::key("-").is_ruled_out());
        let planted = ClsTag::Key(Key {
            name: "-".into(),
            planted: true,
        });
        assert!(planted.is_ruled_out());
        assert!(!ClsTag::key("well").is_ruled_out());
        assert!(!ClsTag::Unruled.is_ruled_out());
        assert!(ClsTag::Unruled.is_unruled() && !ClsTag::key("a").is_unruled());
        let split = ClsTag::Split {
            fill: "a".into(),
            stroke: "b".into(),
        };
        assert_eq!(split.as_key(), None);
        assert_eq!(ClsTag::key("a").as_key(), Some(&Key::plain("a")));
    }
}
