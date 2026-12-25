//! Line art mode: a drawing becomes centreline strokes with a width, through
//! the same `Config` / `Session` entry points as every other fitting mode.

use vtracer::ir::PathCmd;
use vtracer::{Clustering, ColorImage, Config, Error, FitMode, Hierarchical, Session, VectorDoc};

fn draw(w: usize, h: usize, ink: impl Fn(f64, f64) -> bool) -> ColorImage {
    let mut pixels = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let v = if ink(x as f64 + 0.5, y as f64 + 0.5) { 0 } else { 255 };
            pixels.extend([v, v, v, 255]);
        }
    }
    ColorImage { pixels, width: w, height: h }
}

/// A 4 px bar from (10, 20) to (90, 20).
fn bar() -> ColorImage {
    draw(100, 40, |x, y| (10. ..90.).contains(&x) && (y - 20.).abs() < 2.)
}

/// A 4 px ring of radius 30 around (50, 50).
fn ring() -> ColorImage {
    draw(100, 100, |x, y| ((x - 50.).hypot(y - 50.) - 30.).abs() < 2.)
}

fn config() -> Config {
    Config { clustering: Clustering::Binary, mode: FitMode::LineArt, ..Config::default() }
}

fn trace(cfg: &Config, img: &ColorImage) -> VectorDoc {
    cfg.build().unwrap().run(img).unwrap()
}

fn commands(doc: &VectorDoc) -> Vec<PathCmd> {
    doc.shapes.iter().flat_map(|s| &s.path.subpaths).flat_map(|p| p.commands.clone()).collect()
}

#[test]
fn a_bar_is_one_open_stroke_along_its_middle() {
    let doc = trace(&config(), &bar());
    assert_eq!(doc.shapes.len(), 1);
    let width = doc.shapes[0].stroke.expect("a stroke, not a fill");
    assert!((width - 4.).abs() < 0.5, "width {width}");
    let cmds = commands(&doc);
    assert!(!cmds.contains(&PathCmd::Close));
    for cmd in cmds {
        if let PathCmd::MoveTo(p) | PathCmd::LineTo(p) | PathCmd::CubicTo(_, _, p) = cmd {
            assert!((p.y - 20.).abs() < 0.6, "off the middle: {p:?}");
        }
    }
}

#[test]
fn a_ring_is_one_closed_stroke() {
    let doc = trace(&config(), &ring());
    assert_eq!(doc.shapes.len(), 1);
    let width = doc.shapes[0].stroke.unwrap();
    assert!((width - 4.).abs() < 0.5, "width {width}");
    assert_eq!(commands(&doc).last(), Some(&PathCmd::Close));
}

#[test]
fn needs_binary_clustering() {
    for clustering in [Clustering::ColorCluster, Clustering::Watershed] {
        let built = Config { clustering, ..config() }.build();
        assert!(matches!(built, Err(Error::Unsupported(_))));
    }
}

#[test]
fn simplify_defaults_to_half_a_pixel_and_zero_is_a_polyline() {
    let img = ring();
    let with = |simplify| commands(&trace(&Config { simplify, ..config() }, &img));
    assert_eq!(with(None), with(Some(0.5)));
    let curves = |c: &[PathCmd]| c.iter().filter(|c| matches!(c, PathCmd::CubicTo(..))).count();
    assert!(curves(&with(None)) > 0);
    let polyline = with(Some(0.));
    assert_eq!(curves(&polyline), 0);
    assert!(polyline.len() > with(None).len());
}

#[test]
fn compositing_mode_is_ignored() {
    let cutout = Config { hierarchical: Hierarchical::Cutout, ..config() };
    assert_eq!(commands(&trace(&cutout, &ring())), commands(&trace(&config(), &ring())));
}

#[test]
fn speckle_filter_applies_and_a_kept_dot_survives_the_optimizer() {
    // The bar plus one stray pixel.
    let img = draw(100, 40, |x, y| {
        (10. ..90.).contains(&x) && (y - 20.).abs() < 2. || (x, y) == (50.5, 5.5)
    });
    assert_eq!(trace(&config(), &img).shapes.len(), 1);
    for simplify in [None, Some(0.)] {
        let keep = Config { filter_speckle: 0, simplify, ..config() };
        assert_eq!(trace(&keep, &img).shapes.len(), 2);
    }
}

#[test]
fn svg_strokes_share_one_group_at_every_optimize_level() {
    // Two separate bars, so there is something to group.
    let img = draw(100, 40, |x, y| {
        (10. ..90.).contains(&x) && ((y - 10.).abs() < 1.5 || (y - 30.).abs() < 2.5)
    });
    for optimize in 0..=2 {
        let svg = Config { optimize, ..config() }.build().unwrap().to_svg(&img).unwrap();
        assert_eq!(svg.matches("<path").count(), 2);
        assert_eq!(svg.matches("stroke-width=").count(), 2);
        assert_eq!(svg.matches("fill=\"none\" stroke=\"#000000\"").count(), 1, "{svg}");
    }
}

#[test]
fn a_blank_page_has_no_strokes() {
    assert!(trace(&config(), &draw(20, 20, |_, _| false)).shapes.is_empty());
}

#[test]
fn session_switches_between_spline_and_line_art() {
    let mut session = Session::new(ring());
    let spline = Config { mode: FitMode::Spline, ..config() };
    for cfg in [&spline, &config(), &spline] {
        let one_shot = cfg.build().unwrap().to_svg(&ring()).unwrap();
        assert_eq!(session.render_svg(cfg).unwrap(), one_shot);
    }
}
