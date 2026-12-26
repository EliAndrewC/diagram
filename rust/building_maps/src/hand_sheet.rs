// Where each element's start tag lies in a sheet's text ([`start_tags`]), by which an element of the XML tree is found again in the source.
//
// Research:
//     the hand sheet's start tags - NONE: where each element's start tag lies in a sheet's text, deciding nothing about a building

use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_research::pyre::py;

use crate::sheet::Offsets;

// The sheet reader's own tokens ([`crate::sheet::TOKENS`]). A plainer pattern for a tag would count a tag-like run in a CDATA section, miss
// an element named outside [A-Za-z], or end a tag at a `>` in a quoted attribute value, and each of these shifts the index that every later
// element is paired by.
static TAG: LazyLock<Regex> = LazyLock::new(|| py(crate::sheet::TOKENS));

// Where each element's start tag lies in the source, in document order - the order of `Element::elements` in `etree.rs`, so a Shape's
// `at` is its index here. Comments, declarations and end tags are not elements. Each span is in code points.
#[must_use]
pub fn start_tags(src: &str) -> Vec<(usize, usize)> {
    let offsets = Offsets::new(src);
    TAG.find_iter(src)
        .map_while(Result::ok)
        .filter(|m| {
            m.as_str().starts_with('<')
                && !matches!(src.as_bytes()[m.start() + 1], b'!' | b'?' | b'/')
        })
        .map(|m| (offsets.at(m.start()), offsets.at(m.end())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::start_tags;

    #[test]
    fn a_start_tag_is_an_element_s_and_its_span_is_in_code_points() {
        // the spans are in code points; a tag-like run in a CDATA section is no element
        let src = "<?xml version=\"1.0\"?><!-- <a> --><svg>\u{6c34}<rect x=\"1\"/></svg><![CDATA[ a > <b> ]]>";
        assert_eq!(start_tags(src), [(33, 38), (39, 52)]);
    }
}
