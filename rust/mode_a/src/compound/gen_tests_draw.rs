// The compound generator's drawing tests: the interiors and the gate posts on any wall, the open shed on its posts, the hearing court's
// mats on the dais's axis and the dais's caption.
//
// Research: the generator's drawing tests - NONE: fixtures and assertions, deciding nothing about a building

use super::gen_tests_seat::{b, seated, with};
use super::layout::door_specs;
use super::parts::Seated;
use super::spec::Face;

// The interiors and the gates are drawn whichever wall they stand on: a stable on a north and on a west wall, a side gate on the north
// and on the east.
#[test]
fn the_interiors_and_the_gate_posts_draw_on_any_wall() {
    let gates = r#""gates": [{"kind": "main gate", "wall": "S", "at": 50, "width": 6}, {"kind": "side gate", "wall": "N", "at": 50, "width": 6}, {"kind": "side gate", "wall": "E", "at": 25, "width": 6}]"#;
    let src = super::gen_tests::small(&format!(
        r#", "buildings": [{}, {}, {}]"#,
        b(
            "stables",
            "stables",
            "service",
            (24.0, 18.0),
            "inner",
            "N",
            r#", "interior": "stables""#
        ),
        b(
            "cell",
            "cell",
            "cell",
            (10.0, 12.0),
            "inner",
            "W",
            r#", "interior": "cell""#
        ),
        b(
            "stable2",
            "stables",
            "service",
            (18.0, 24.0),
            "outer",
            "W",
            r#", "interior": "stables""#
        )
    ));
    let p = super::spec::read(&src.replacen(
        r#""gates": [{"kind": "main gate", "wall": "S", "at": 50, "width": 6}]"#,
        gates,
        1,
    ))
    .unwrap();
    let l = seated(&p).unwrap();
    let text = super::sheet(&p, &l, &Seated::default());
    assert_eq!(text.matches(r#"data-kind="side gate""#).count(), 2);
    // two stables, each with its grooms' and its stalls' edges to the passage dashed
    assert_eq!(text.matches("stroke-dasharray=\"3 2\"").count(), 4);
}

// A stable the program gives no door is entered at a gable into its earth passage: a door on its court face would open into the grooms'
// room, and the horses would be led through the grooms' lodging. The door is on the west gable (the north one where the court face runs
// north-south), its middle at the passage's middle: the grooms' 9 ft and half the passage's 6 ft from the court face, whichever face
// that is. A declared door is kept.
#[test]
fn a_stable_is_entered_at_its_gable_into_the_passage() {
    let stable = |wall: &str, wh: (f64, f64), more: &str| {
        let p = with(
            &[b(
                "stables",
                "stables",
                "service",
                wh,
                "outer",
                wall,
                &format!(r#", "interior": "stables"{more}"#),
            )],
            "",
        );
        door_specs(&p.buildings[0])
            .iter()
            .map(|d| (d.face, (d.at * 1000.0).round() / 1000.0))
            .collect::<Vec<_>>()
    };
    // 30 ft deep: the passage's middle 12 ft from the court face, 0.4 of the gable from that side
    assert_eq!(stable("S", (18.0, 30.0), ""), [(Face::W, 0.4)]);
    assert_eq!(stable("N", (18.0, 30.0), ""), [(Face::W, 0.6)]);
    assert_eq!(stable("E", (30.0, 18.0), ""), [(Face::N, 0.4)]);
    assert_eq!(stable("W", (30.0, 18.0), ""), [(Face::N, 0.6)]);
    let declared = r#", "doors": [{"face": "E", "at": 0.5}]"#;
    assert_eq!(stable("S", (18.0, 24.0), declared), [(Face::E, 0.5)]);
}

// A stable's grooms' room opens onto the earth passage it is entered from, whichever way its court face runs. Its edge to the passage is
// dashed as the passage's edge to the stalls is: a solid edge would seal the room, the stable's only door being on the passage.
#[test]
fn a_stables_grooms_room_opens_onto_its_passage() {
    // the court face along x (the inner court's north wall) and along y (the outer court's west wall)
    for (court, wall, wh) in [("inner", "N", (24.0, 18.0)), ("outer", "W", (18.0, 24.0))] {
        let p = with(
            &[b(
                "stables",
                "stables",
                "service",
                wh,
                court,
                wall,
                r#", "interior": "stables""#,
            )],
            "",
        );
        let l = seated(&p).unwrap();
        let text = super::sheet(&p, &l, &Seated::default());
        let dashed = text.matches("stroke-dasharray=\"3 2\"").count();
        assert_eq!(dashed, 2, "the stable on the {wall} wall: the grooms' and the stalls' edges to the passage, both dashed");
    }
}

// An open-sided workshop is drawn as the hand sheet pool/magistracies/ochiba-magistracy/ochiba-magistracy.svg draws it: a hatched roof
// over open sides on six posts, with no door. The hatch is the one docs/guidance/maps/buildings/part-1.md gives covered open-air work
// spaces. A solid fill would read as the shrine's mark.
#[test]
fn an_open_shed_is_a_hatched_roof_on_six_posts_with_no_door() {
    let shed = |name: &str, wh: (f64, f64), wall: &str| {
        b(
            name,
            "cinnabar workshop",
            "shrine",
            wh,
            "inner",
            wall,
            r#", "interior": "open shed""#,
        )
    };
    // one shed wider than deep, its posts in two rows along x; one deeper than wide, in two columns along y
    let p = with(
        &[
            shed("wide", (30.0, 24.0), "E"),
            shed("deep", (12.0, 20.0), "W"),
        ],
        "",
    );
    let mut l = seated(&p).unwrap();
    l.seat_doors(&p).unwrap();
    assert!(l.doors.is_empty(), "{:?}", l.doors.len());
    let text = super::sheet(&p, &l, &Seated::default());
    let at = text.find(r#"<g data-kind="cinnabar workshop">"#).unwrap();
    let body = &text[at..at + text[at..].find("</g>").unwrap()];
    assert!(body.contains(r#"fill="url(#colonnade-hatch)""#), "{body}");
    assert!(!body.contains("#C9876C"), "{body}");
    assert_eq!(body.matches("<circle").count(), 6, "{body}");
    let drawn = &text[text.find("</defs>").unwrap()..];
    assert_eq!(drawn.matches("<circle").count(), 12, "{drawn}");
    let deep = l.seats[1].unwrap();
    let column = super::emit::n(super::emit::px(deep.0 + 10.0 / 3.0, 0.0).0);
    let on_column = text.matches(&format!(r#"<circle cx="{column}""#)).count();
    assert_eq!(on_column, 3, "{text}");
    assert!(text.contains(r#"<pattern id="colonnade-hatch""#));
}

// A cell's lattice shows beside its door: at least two bars stand clear of every door's span. On a 10 ft court face a 6 ft door can cover
// every bar set 2 ft apart, and the cell then reads as an end bay of the rowhouse it is joined to.
#[test]
fn a_cells_bars_show_beside_its_door() {
    let p = with(
        &[b(
            "cell",
            "cell",
            "cell",
            (10.0, 12.0),
            "outer",
            "S",
            r#", "interior": "cell""#,
        )],
        "",
    );
    let mut l = seated(&p).unwrap();
    l.seat_doors(&p).unwrap();
    let text = super::sheet(&p, &l, &Seated::default());
    let attr = |e: &str, k: &str| -> f64 {
        let at = e.find(&format!(r#" {k}=""#)).unwrap() + k.len() + 3;
        e[at..at + e[at..].find('"').unwrap()].parse().unwrap()
    };
    let door_mark = r#"data-kind="door" data-part-of="cell""#;
    let door_at = text.find(door_mark).unwrap();
    let door = &text[text[..door_at].rfind("<rect").unwrap()..door_at];
    let (d0, d1) = (attr(door, "x"), attr(door, "x") + attr(door, "width"));
    let at = text.find(r#"<g data-kind="cell">"#).unwrap();
    let body = &text[at..at + text[at..].find("</g>").unwrap()];
    let clear = body
        .split("<line")
        .skip(1)
        .map(|e| attr(e, "x1"))
        .filter(|&x| x < d0 - 0.5 || x > d1 + 0.5)
        .count();
    let door_span = (d0, d1);
    assert!(clear >= 2, "{clear} clear of {door_span:?}: {body}");
}

// The accused's mat lies on the dais's axis, not at the court's middle, where the two differ: a court cut short of the hall's door keeps
// its mats before the magistrate's seat. A court with no dais over it keeps them at its middle.
#[test]
fn the_accused_kneels_on_the_dais_axis() {
    let dais = r#", "rooms": [{"kind": "magistrate's dais", "caption": "dais", "x": 11, "y": 10, "w": 18, "h": 10, "style": "dais"}]"#;
    let court = r#", "zones": [{"kind": "hearing court", "x": 4, "y": 75, "w": 60, "h": 15, "floor": "white gravel"}]"#;
    let mat = |text: &str| -> String {
        let at = text.find(r#"data-kind="kneeling positions""#).unwrap();
        let x = at + text[at..].find(r#"<rect x=""#).unwrap() + 9;
        text[x..x + text[x..].find('"').unwrap()].to_owned()
    };
    let p = with(
        &[b(
            "hall",
            "office hall",
            "lord",
            (40.0, 20.0),
            "outer",
            "divider",
            dais,
        )],
        court,
    );
    let l = seated(&p).unwrap();
    let axis = l.seats[0].unwrap().0 + 20.0;
    let off = (axis - 34.0).abs();
    assert!(off > 3.0, "the dais at {axis} must be off the middle");
    let text = super::sheet(&p, &l, &Seated::default());
    assert_eq!(
        mat(&text),
        super::emit::n(super::emit::px(axis - 3.0, 0.0).0)
    );
    let bare = with(
        &[b(
            "hall",
            "office hall",
            "lord",
            (40.0, 20.0),
            "outer",
            "divider",
            "",
        )],
        court,
    );
    let text = super::sheet(&bare, &seated(&bare).unwrap(), &Seated::default());
    assert_eq!(mat(&text), super::emit::n(super::emit::px(31.0, 0.0).0));
}

// A dais's caption reads wherever the placer seats it: the hand sheets' dark ink at 7 px, never a light ink that reads only on the dais.
// The placer may seat it wholly off the dais, where white on the hall's light floor has a contrast of only about 1.8:1.
#[test]
fn a_dais_caption_is_dark_ink_that_reads_on_or_off_the_dais() {
    let dais = r#", "rooms": [{"kind": "q", "caption": "dais", "x": 11, "y": 10, "w": 18, "h": 10, "style": "dais"}]"#;
    let p = with(
        &[b(
            "hall",
            "k",
            "lord",
            (40.0, 20.0),
            "outer",
            "divider",
            dais,
        )],
        "",
    );
    let text = super::sheet(&p, &seated(&p).unwrap(), &Seated::default());
    assert!(text.contains(
        r##"<text font-size="7" font-weight="bold" fill="#3A2E1C" data-kind="q" data-names="##
    ));
    assert!(!text.contains("#FFFAE6"));
}
