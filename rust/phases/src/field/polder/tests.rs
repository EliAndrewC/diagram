// The polder's tests: the block's shape and plots, a dike-pond's creeks (their width, their place between the banks, the drift
// eased to give them room), the resting plots and the outfall.
//
// Research:
//     the polder's tests - NONE: fixtures and assertions; each rule's claim is at the unit it tests

use super::{outfall, polder, rest, shape, MODULE_FT};
use crate::field::geom::{inside, seg_dist, signed_area};

// A dike-pond block's share of water and its leftover form: Kuwabata's three parts water to seven of dike, every parcel a pond.
const WET: Option<(f64, &str)> = Some((0.3, "none"));

#[test]
fn the_shape_wastes_least() {
    assert_eq!(shape(24, 1.0), (6, 4));
    let (r, c) = shape(34, 0.5);
    assert!(r * c >= 34 && r * c - 34 < c);
    assert_eq!(shape(1, 0.0), (1, 1));
}

#[test]
fn a_rice_polder_and_a_dike_pond_block() {
    let paddy = 15.0 * 1.3 * 43_560.0;
    for (dikepond, layout) in [(None, "mosaic"), (WET, "mosaic"), (WET, "chessboard")] {
        let p = polder(paddy, dikepond, layout, 90.0, (3200.0, 3200.0), 1.0, 4);
        let area: f64 = p.plots.iter().map(|x| signed_area(&x.ring).abs()).sum();
        assert!(area >= paddy * 0.8, "{area} for {paddy}");
        assert!(p
            .plots
            .iter()
            .all(|x| x.ring.len() == 4 || x.ring.len() == 6));
        assert!(p.plots.iter().any(|x| x.low));
        #[expect(clippy::cast_precision_loss, reason = "a parcel's few corners")]
        let center = |r: &[(f64, f64)]| {
            (
                r.iter().map(|q| q.0).sum::<f64>() / r.len() as f64,
                r.iter().map(|q| q.1).sum::<f64>() / r.len() as f64,
            )
        };
        assert!(p
            .plots
            .iter()
            .all(|x| inside(center(&x.ring), &p.inner_env)));
        assert!(!inside(p.pond.0, &p.inner_env));
        assert!(
            p.fringe.len() == 16
                && p.fringe
                    .iter()
                    .all(|q| (q.0 - p.pond.0 .0).abs() <= 82.0 + 40.0 + 1e-9)
        );
        assert!(p.ditches.len() >= 4 && p.feeder.len() == 3);
        if dikepond.is_some() {
            let paired = p
                .plots
                .iter()
                .filter(|x| signed_area(&x.ring).abs() > MODULE_FT.1 * MODULE_FT.1 * 1.5)
                .count();
            if layout == "mosaic" {
                assert!(paired * 2 > p.plots.len());
            } else {
                // the chessboard's ponds are its squares, never paired
                assert_eq!(paired, 0);
            }
        } else {
            assert!(p.plots.len() > p.shape.0 * p.shape.1);
        }
    }
    let p = polder(paddy, None, "mosaic", 90.0, (3200.0, 3200.0), 1.0, 4);
    assert!(rest(&p.plots, 4, false).is_empty() && rest(&[], 4, true).is_empty());
    for seed in 0..10 {
        let r = rest(&p.plots, seed, true);
        assert!((1..=4).contains(&r.len()));
        for (k, &i) in r.iter().enumerate() {
            for &j in &r[k + 1..] {
                let (a, b) = (&p.plots[i], &p.plots[j]);
                assert!(a.col != b.col || a.row > b.row + b.span || b.row > a.row + a.span);
            }
        }
    }
    // the outfall runs down the fall off the canvas, whichever way the fall
    for (deg, canvas) in [
        (90.0, (6400.0, 6400.0)),
        (0.0, (6400.0, 6400.0)),
        (180.0, (6400.0, 6400.0)),
        (270.0, (6400.0, 6400.0)),
        (45.0, (6400.0, 6400.0)),
    ] {
        let run = outfall((3200.0, 3300.0), deg, canvas);
        let end = run[run.len() - 1];
        assert_eq!(run.len(), 3, "two turns of 45 degrees onto the fall");
        assert!(end.0 < 0.0 || end.1 < 0.0 || end.0 > canvas.0 || end.1 > canvas.1);
    }
    let flat = polder(paddy, WET, "chessboard", 90.0, (0.0, 0.0), 1.0, 4);
    let warped = polder(paddy, WET, "mosaic", 90.0, (0.0, 0.0), 1.0, 4);
    assert_ne!(flat.plots, warped.plots, "the mosaic bends the lattice");
}

// A creek has room between its banks. Over forty seeds, each laid as a mosaic and as a chessboard, no creek's water reaches more than
// 1.5 ft over a parcel's edge (a canal may graze the edge of a bank, says the drawing page of research question 0018). Each creek stands
// midway between the sides it runs between. A mosaic whose drift would pinch a corridor under its creek's width, or leave a parcel no room
// for its bank, is eased until neither is so; the others and every chessboard keep the whole. Each column creek's rounded end stops about
// at the ring canal's middle line, inside the dike's foot.
#[test]
fn a_creek_stands_midway_between_its_banks_and_a_pinched_mosaic_is_eased() {
    let paddy = 15.0 * 1.3 * 43_560.0;
    let (mut eased, mut whole) = (0, 0);
    for seed in 1..=40 {
        for layout in ["mosaic", "chessboard"] {
            let p = polder(paddy, WET, layout, 90.0, (3200.0, 3200.0), 1.0, seed);
            assert!(p.ease > 0.0 && p.ease <= 1.0 && p.corridor_tests > 0);
            if layout == "chessboard" {
                assert!((p.ease - 1.0).abs() < 1e-12, "a chessboard keeps the whole");
            } else if p.ease < 1.0 {
                eased += 1;
            } else {
                whole += 1;
            }
            for d in p
                .ditches
                .iter()
                .filter(|d| d.seg == "column" || d.seg == "row")
            {
                for &q in &d.pts {
                    let near = p
                        .plots
                        .iter()
                        .flat_map(|x| {
                            (0..x.ring.len()).map(move |i| {
                                seg_dist(q, x.ring[i], x.ring[(i + 1) % x.ring.len()])
                            })
                        })
                        .fold(f64::INFINITY, f64::min);
                    let (kind, w) = (d.seg, d.w);
                    let said = format!("{layout} seed {seed}: a {kind} creek {w:.1} ft wide stands {near:.2} ft off a parcel's edge");
                    assert!(near >= w / 2.0 - 1.5, "{said}");
                    assert!(p.plots.iter().all(|x| !inside(q, &x.ring)));
                    assert!(inside(q, &p.inner_env), "inside the dike's foot");
                }
                let (head, tail) = (d.pts[0], d.pts[d.pts.len() - 1]);
                let ring = &p.ditches[..4];
                let to_ring = |q: (f64, f64)| {
                    ring.iter()
                        .map(|t| seg_dist(q, t.pts[0], t.pts[1]))
                        .fold(f64::INFINITY, f64::min)
                };
                if d.seg == "column" {
                    // the rounded end, half the width long, reaches the ring canal's middle line to within 1.5 ft
                    assert!((to_ring(head) - d.w / 2.0).abs() < 1.5);
                    assert!((to_ring(tail) - d.w / 2.0).abs() < 1.5);
                }
            }
        }
    }
    // at the driest split a mosaic is eased for its banks as well as its creeks, so both kinds, eased and whole, stay common
    assert!(eased > 0 && whole > 0, "{eased} eased, {whole} whole");
}

// A dike-pond's channels are creeks and a rice polder's are ditches. The channels between a dike-pond block's ponds, down its columns and
// across its rows, are each 6 to 8 ft wide (the drawing page of research question 0018), one width the block over. A rice polder's column
// ditches are 2.5 ft at most, narrowing to 1.2, and it has no row channels. The ring canal's four trunks take the ladder of research
// question 0068 on the rice polder; on a dike-pond block each reach is the larger of that width and the creek's (the next test).
#[test]
fn a_dike_ponds_channels_are_creeks_and_a_rice_polders_stay_ditches() {
    let paddy = 15.0 * 1.3 * 43_560.0;
    let trunks = |p: &super::Polder| -> Vec<(f64, f64)> {
        p.ditches[..4].iter().map(|d| (d.w, d.w_tail)).collect()
    };
    let ladder: Vec<(f64, f64)> = vec![(4.5, 1.5), (1.5, 1.5), (4.0, 1.5), (1.2, 5.5)];
    let mut widths = Vec::new();
    for (layout, seed) in [
        ("mosaic", 4),
        ("chessboard", 4),
        ("mosaic", 21),
        ("mosaic", 7),
    ] {
        let p = polder(paddy, WET, layout, 90.0, (3200.0, 3200.0), 1.0, seed);
        let between: Vec<_> = p
            .ditches
            .iter()
            .filter(|d| d.seg == "column" || d.seg == "row")
            .collect();
        assert!(between.iter().any(|d| d.seg == "column"));
        assert!(between.iter().any(|d| d.seg == "row"));
        let found: Vec<(f64, f64)> = between.iter().map(|d| (d.w, d.w_tail)).collect();
        let creeks = found
            .iter()
            .all(|&(w, tail)| (6.0..=8.0).contains(&w) && (w - tail).abs() < 1e-9);
        let said =
            format!("{layout} seed {seed}: a creek 6 to 8 ft wide, head to tail - found {found:?}");
        assert!(creeks, "{said}");
        let one = found.iter().all(|&x| (x.0 - found[0].0).abs() < 1e-12);
        assert!(one, "one width a block");
        let wider: Vec<(f64, f64)> = ladder
            .iter()
            .map(|&(w, t)| (w.max(found[0].0), t.max(found[0].0)))
            .collect();
        assert_eq!(trunks(&p), wider);
        widths.push(found[0].0);
    }
    let same = (widths[0] - widths[1]).abs() < 1e-12;
    assert!(same, "the width is the seed's, not the layout's");
    let rolled = widths.iter().any(|&w| (w - widths[0]).abs() > 1e-9);
    assert!(rolled, "rolled block by block");
    let rice = polder(paddy, None, "mosaic", 90.0, (3200.0, 3200.0), 1.0, 4);
    assert!((rice.ease - 1.0).abs() < 1e-12 && rice.corridor_tests == 0);
    assert_eq!(trunks(&rice), ladder);
    assert!(rice.ditches.iter().all(|d| d.seg != "row"));
    let columns: Vec<_> = rice.ditches.iter().filter(|d| d.seg == "column").collect();
    assert!(!columns.is_empty());
    assert!(columns
        .iter()
        .all(|d| d.w <= 2.5 && d.w_tail <= 1.2 && d.w >= d.w_tail));
}

#[test]
fn a_dike_pond_ring_canal_is_no_narrower_than_its_creeks_and_a_rice_polders_keeps_its_rungs() {
    let paddy = 15.0 * 1.3 * 43_560.0;
    let trunks = ["feeder", "w_toe", "e_toe", "drain"];
    for seed in 1..=12 {
        for (dikepond, layout) in [(None, "mosaic"), (WET, "mosaic"), (WET, "chessboard")] {
            let p = polder(paddy, dikepond, layout, 90.0, (3200.0, 3200.0), 1.0, seed);
            let ring: Vec<_> = p
                .ditches
                .iter()
                .filter(|d| trunks.contains(&d.seg))
                .collect();
            assert_eq!(ring.len(), 4);
            let widths: Vec<(f64, f64)> = ring.iter().map(|d| (d.w, d.w_tail)).collect();
            if dikepond.is_none() {
                // the ladder of research question 0068, untouched: the supply's arm across the head, the far flank's lateral,
                // the supply's arm down the inlet's flank, the drain
                assert_eq!(widths, [(4.5, 1.5), (1.5, 1.5), (4.0, 1.5), (1.2, 5.5)]);
                continue;
            }
            let creek = p.ditches.iter().find(|d| d.seg == "column").unwrap().w;
            assert!((6.0..=8.0).contains(&creek));
            for (d, &(w, tail)) in ring.iter().zip(&widths) {
                // every reach of the ring is at least the creek's width
                let seg = d.seg;
                let said = format!("{layout} seed {seed}: the ring's {seg} drawn {w:.2} to {tail:.2} ft against a {creek:.2} ft creek");
                assert!(w.min(tail) >= creek - 1e-9, "{said}");
            }
            // the joins through the sluices carry their trunk's width at the corner
            let join = |seg: &str| p.ditches.iter().find(|d| d.seg == seg).unwrap().w;
            assert!(join("inlet_join") >= creek - 1e-9 && join("outfall_join") >= creek - 1e-9);
            // a creek's rounded mouth on the ring's middle line stays inside the ring's water
            for c in p.ditches.iter().filter(|d| d.seg == "column") {
                for end in [c.pts[0], c.pts[c.pts.len() - 1]] {
                    let (near, tw) = ring
                        .iter()
                        .map(|t| (seg_dist(end, t.pts[0], t.pts[1]), t.w.max(t.w_tail)))
                        .fold((f64::INFINITY, 0.0), |a, b| if b.0 < a.0 { b } else { a });
                    assert!(c.w / 2.0 - near <= tw / 2.0 + 1e-6);
                }
            }
        }
    }
}

// A block no drift leaves room for is laid straight: where no share of the drift lets every parcel hold its bank, the block keeps none of
// it and lays its modules as the lattice has them.
#[test]
fn a_block_whose_banks_never_hold_keeps_none_of_its_drift() {
    let plot = |col: usize| {
        #[expect(clippy::cast_precision_loss, reason = "a small count")]
        let x = col as f64 * 182.0;
        super::Plot {
            row: 0,
            span: 1,
            col,
            ring: vec![(x, 0.0), (x + 160.0, 0.0), (x + 160.0, 160.0), (x, 160.0)],
            low: true,
        }
    };
    let lay = |_: f64| vec![plot(0), plot(1)];
    let put_at = |_: f64, u: f64, x: f64| (x, u);
    let never = |_: &[super::Plot]| false;
    let (ease, tests, laid) = super::creeks::eased(
        &put_at,
        &lay,
        (160.0, (22.0, 22.0)),
        (1, 2),
        Some((6.0, &never)),
    );
    assert!(ease.abs() < 1e-12 && tests > 0);
    assert_eq!(laid, vec![plot(0), plot(1)]);
}
