//! Compositing and pen state for formula instructions in a drawing.
use helixlang_render::{
    ir::{
        Anchor, Bounds, Cap, Dash, Drawing, Item, Join, MathDraw, MathLayout, MathPath,
        MathStyle, P, Paint, Rgba, Style, font::Font,
    },
    pdf, svg,
};

const BLACK: Rgba = Rgba::rgb(0., 0., 0.);

fn page(items: &[Item]) -> Drawing<'_> {
    Drawing {
        items,
        bounds: Bounds {
            min: P::new(0., 0.),
            max: P::new(100., 100.),
        },
        font: Font::builtin(),
    }
}

fn formula(items: Vec<MathDraw>, rotate: f32) -> Item {
    let parts = MathLayout {
        width: 1.,
        height: 1.,
        depth: 0.,
        baseline: 1.,
        axis: 0.25,
        items,
    };
    Item::Math {
        pos: P::new(0., 0.),
        anchor: Anchor::West,
        rotate,
        size: 100.,
        metrics: parts.metrics(100.),
        parts,
        color: BLACK,
        style: MathStyle::Inline,
        latex: String::new(),
    }
}

#[test]
fn a_single_fill_preserves_an_oppositely_wound_hole() {
    use MathPath::{Close, LineTo, MoveTo};
    let items = [formula(
        vec![MathDraw::Path {
            x: 0.,
            y: 0.,
            fill: true,
            color: BLACK,
            commands: vec![
                MoveTo { x: 0., y: 0. },
                LineTo { x: 1., y: 0. },
                LineTo { x: 1., y: 1. },
                LineTo { x: 0., y: 1. },
                Close,
                MoveTo { x: 0.25, y: 0.25 },
                LineTo { x: 0.25, y: 0.75 },
                LineTo { x: 0.75, y: 0.75 },
                LineTo { x: 0.75, y: 0.25 },
                Close,
            ],
        }],
        0.,
    )];
    let xml = svg::to_svg(page(&items));
    assert_eq!(xml.matches("<path ").count(), 1, "{xml}");
    assert!(xml.contains("Z M25 25") && xml.contains("fill-rule=\"nonzero\""));
    let bytes = pdf::to_pdf(page(&items)).unwrap();
    let pdf = String::from_utf8_lossy(&bytes);
    assert_eq!(pdf.matches("\nh\n").count(), 2);
    assert_eq!(pdf.matches("\nf\n").count(), 1);
    #[cfg(feature = "png")]
    {
        let pix = pixels(&items);
        assert_eq!(pix.pixel(50, 50).unwrap().alpha(), 0);
        assert_eq!(pix.pixel(15, 50).unwrap().alpha(), 255);
    }
}

#[test]
fn rotating_translucent_math_restores_the_pdf_alpha_state() {
    let ink = Rgba::with_alpha(0., 0., 1., 0.5);
    let items = [
        formula(
            vec![MathDraw::Rect {
                x: 0.1,
                y: 0.1,
                width: 0.2,
                height: 0.2,
                color: ink,
            }],
            90.,
        ),
        Item::Rect {
            min: P::new(60., 10.),
            max: P::new(90., 40.),
            radius: 0.,
            style: Style {
                fill: Some(Paint::Solid(ink)),
                ..Style::default()
            },
        },
    ];
    let bytes = pdf::to_pdf(page(&items)).unwrap();
    let pdf = String::from_utf8_lossy(&bytes);
    let (before, after) = pdf.split_once("\nQ\n").unwrap();
    assert!(before.contains(" gs\n") && after.contains(" gs\n"), "{pdf}");
}

fn after_dashes() -> [Item; 2] {
    [
        Item::Line {
            pts: vec![P::new(0., 10.), P::new(100., 10.)],
            closed: false,
            style: Style {
                stroke: Some(BLACK),
                dash: Dash::of(&[5., 5.]),
                cap: Cap::Rect,
                join: Join::Bevel,
                ..Style::default()
            },
        },
        formula(
            vec![
                MathDraw::Line {
                    x: 0.25,
                    y: 0.2,
                    width: 0.5,
                    thickness: 0.02,
                    dashed: true,
                    color: BLACK,
                },
                MathDraw::Path {
                    x: 0.25,
                    y: 0.5,
                    commands: vec![
                        MathPath::MoveTo { x: 0., y: 0. },
                        MathPath::LineTo { x: 0.5, y: 0. },
                    ],
                    fill: false,
                    color: BLACK,
                },
            ],
            0.,
        ),
    ]
}

#[test]
fn rule_dashes_and_round_outlines_ignore_the_previous_pen() {
    let items = after_dashes();
    let xml = svg::to_svg(page(&items));
    assert!(xml.contains("stroke-dasharray=\"6 6\""));
    assert!(xml.contains("stroke-linecap=\"round\" stroke-linejoin=\"round\""));
    let bytes = pdf::to_pdf(page(&items)).unwrap();
    let pdf = String::from_utf8_lossy(&bytes);
    let (_, math) = pdf.split_once("[5 5] 0 d").unwrap();
    let (rule, outline) = math.split_once("[6 6] 0 d").unwrap();
    assert!(rule.contains("0 J"), "{math}");
    for op in ["[] 0 d", "1 J", "1 j", "4 w"] {
        assert!(outline.contains(op), "missing {op} in {outline}");
    }
}

#[cfg(feature = "png")]
fn pixels(items: &[Item]) -> tiny_skia::Pixmap {
    let png = helixlang_render::png::to_png(page(items), 1).unwrap();
    tiny_skia::Pixmap::decode_png(&png).unwrap()
}

#[cfg(feature = "png")]
#[test]
fn the_rasterized_pen_rounds_only_the_outline() {
    let pix = pixels(&after_dashes());
    assert_eq!(pix.pixel(24, 20).unwrap().alpha(), 0);
    assert_eq!(pix.pixel(25, 20).unwrap().alpha(), 255);
    assert!(pix.pixel(24, 50).unwrap().alpha() > 200);
    assert_eq!(pix.pixel(22, 50).unwrap().alpha(), 0);
}
