//! Exercise the layout API without a parser.
use crate as math;
use crate::{
    node::{Glyph, Mode, Node},
    typeset,
};
use helixdraw_ir::{MathPart, MathStyle, Rgba};

#[test]
fn text_boxes_cover_the_ink_above_and_below_the_baseline() {
    let text: Vec<_> = "ABC"
        .chars()
        .map(|ch| Node::Ord {
            glyph: Glyph::new(ch),
            mode: Mode::Text,
        })
        .collect();
    let set = typeset(&text, 10., Rgba::rgb(0., 0., 0.), MathStyle::Inline).unwrap();
    assert!((set.metrics.width - 21.8056).abs() < 0.001);
    assert!(
        (set.metrics.ascent - 7.16).abs() < 0.001,
        "{:?}",
        set.metrics
    );
    assert!(
        (set.metrics.descent - 0.21).abs() < 0.001,
        "{:?}",
        set.metrics
    );
}

#[test]
fn a_fraction_can_be_laid_out_without_source_text() {
    let digit = |ch| {
        Box::new(Node::Ord {
            glyph: Glyph::new(ch),
            mode: Mode::Math,
        })
    };
    let nodes = [Node::GenFrac {
        numer: digit('1'),
        denom: digit('2'),
        has_bar_line: true,
        continued: false,
        left_delim: None,
        right_delim: None,
        bar_size: None,
    }];
    let ink = Rgba::rgb(0., 0., 0.);
    let set = typeset(&nodes, 20., ink, MathStyle::Display).unwrap();
    assert!(set.parts.iter().any(|p| matches!(p, MathPart::Rule { .. })));
    let positions: Vec<_> = set
        .parts
        .iter()
        .filter_map(|p| match p {
            MathPart::Glyph { at, ch, .. } => Some((*ch, at.y)),
            _ => None,
        })
        .collect();
    assert_eq!(positions.len(), 2);
    let y = |ch| positions.iter().find(|p| p.0 == ch).unwrap().1;
    assert!(y('1') > y('2'));
}

#[test]
fn fallback_glyphs_keep_their_slot() {
    for ch in ['汉', '🙂'] {
        let nodes = [Node::Ord {
            glyph: Glyph::new(ch),
            mode: Mode::Math,
        }];
        let set = math::typeset(&nodes, 18., Rgba::rgb(1., 1., 1.), MathStyle::Inline)
            .unwrap();
        assert_eq!(set.metrics.width, 18.);
        assert!(matches!(set.parts[0],MathPart::Glyph{ch:c,..} if c==ch));
        assert!(math::font_bytes("CJK-Regular").is_none());
    }
}

#[test]
fn direct_layout_checks_depth_and_expanded_work() {
    let mut group = Node::OrdGroup { body: vec![] };
    for _ in 0..100 {
        group = Node::OrdGroup { body: vec![group] };
    }
    let mut bold = Node::Ord {
        glyph: Glyph::new('x'),
        mode: Mode::Math,
    };
    for _ in 0..16 {
        bold = Node::Pmb {
            body: vec![bold],
            mclass: "mord".into(),
        };
    }
    let mut rows = vec![vec![]; 300];
    rows[0] = vec![Node::OrdGroup { body: vec![] }; 300];
    let array = Node::Array {
        body: rows,
        row_gaps: vec![],
        hlines_before_row: vec![],
        cols: None,
        col_separation_type: None,
        hskip_before_and_after: None,
        add_jot: None,
        arraystretch: 1.,
    };
    for node in [group, bold, array] {
        let nodes = [node];
        let ink = Rgba::rgb(0., 0., 0.);
        let error = typeset(&nodes, 16., ink, MathStyle::Inline).unwrap_err();
        assert!(error.contains("resource limit"), "{error}");
        assert_eq!(
            math::prepare(&nodes, ink, MathStyle::Inline).err(),
            Some(error)
        );
    }
}

#[test]
fn one_layout_serves_multiple_sizes_without_source() {
    let ord = |ch| Node::Ord {
        glyph: Glyph::new(ch),
        mode: Mode::Math,
    };
    let sub = Node::SupSub {
        base: Some(Box::new(ord('H'))),
        sub: Some(Box::new(ord('2'))),
        sup: None,
    };
    let nodes = [
        sub,
        ord('O'),
        Node::LeftRight {
            left: "(".into(),
            right: ")".into(),
            body: vec![Node::GenFrac {
                numer: Box::new(Node::Accent {
                    base: Box::new(ord('x')),
                    label: r"\hat".into(),
                    mark: '^',
                    is_stretchy: Some(false),
                    is_shifty: Some(true),
                }),
                denom: Box::new(ord('b')),
                has_bar_line: true,
                continued: false,
                left_delim: None,
                right_delim: None,
                bar_size: None,
            }],
        },
    ];
    let ink = Rgba::with_alpha(0.1, 0.23, 0.77, 0.41);
    for style in [MathStyle::Inline, MathStyle::Display] {
        let prepared = math::prepare(&nodes, ink, style).unwrap();
        let small = prepared.typeset(12.5);
        let large = prepared.typeset(25.);
        assert_eq!(large.metrics.width, 2. * small.metrics.width);
        assert_eq!(large.metrics.descent, 2. * small.metrics.descent);

        for size in [12.5, 18.] {
            let set = prepared.typeset(size);

            assert!(
                set.parts
                    .iter()
                    .any(|p| matches!(p, MathPart::Glyph {ch:'2', at, ..} if at.y < 0.))
            );
            assert!(set.parts.iter().any(|p| matches!(p, MathPart::Rule { .. })));
            assert!(
                set.parts
                    .iter()
                    .any(|p| matches!(p, MathPart::Glyph{color,..} if *color==ink))
            );
            assert_eq!(
                format!("{set:?}"),
                format!("{:?}", typeset(&nodes, size, ink, style).unwrap())
            );
        }
    }
}

#[test]
fn ink_can_extend_above_a_zero_height_box() {
    let nodes = [Node::Smash {
        body: Box::new(Node::Ord {
            glyph: Glyph::new('x'),
            mode: Mode::Math,
        }),
        smash_height: true,
        smash_depth: true,
    }];
    let layout =
        math::prepare(&nodes, Rgba::rgb(0., 0., 0.), MathStyle::Inline).unwrap();
    assert_eq!(layout.baseline, 0.);
    assert!(layout.height + layout.depth > 0.);
    assert!(layout.typeset(16.).metrics.ascent > 0.);
}

#[test]
fn typed_arrows_keep_their_direction_and_both_labels() {
    use crate::node::Arrow;
    use helixdraw_ir::MathDraw;
    let label = |ch| {
        Box::new(Node::Ord {
            glyph: Glyph::new(ch),
            mode: Mode::Math,
        })
    };
    let layout = |kind| {
        math::prepare(
            &[Node::XArrow {
                kind,
                body: label('a'),
                below: Some(label('b')),
            }],
            Rgba::rgb(0., 0., 0.),
            MathStyle::Display,
        )
        .unwrap()
    };
    let left = layout(Arrow::Left);
    let right = layout(Arrow::Right);
    assert_eq!(left.width, right.width);
    assert_ne!(left.items, right.items);
    let labels: Vec<_> = right
        .items
        .iter()
        .filter_map(|item| match item {
            MathDraw::Glyph { char_code, y, .. } => Some((*char_code, *y)),
            _ => None,
        })
        .collect();
    assert_eq!(labels.len(), 2);
    assert_eq!((labels[0].0, labels[1].0), ('a' as u32, 'b' as u32));
    assert!(labels[0].1 < labels[1].1);
}

#[test]
fn horizontal_boxes_keep_signed_advances_and_independent_extents() {
    use crate::{hbox::make_hbox, layout_box::LayoutBox};
    let empty = make_hbox(vec![]);
    assert_eq!((empty.width, empty.height, empty.depth), (0., 0., 0.));
    let mut tall = LayoutBox::new_kern(2.);
    tall.height = 1. + f64::EPSILON;
    tall.depth = -0.5;
    let mut low = LayoutBox::new_kern(1.);
    low.height = -0.125;
    low.depth = 0.75;
    let row = make_hbox(vec![tall, LayoutBox::new_kern(-0.25), low]);
    assert_eq!(
        (row.width, row.height, row.depth),
        (2.75, 1. + f64::EPSILON, 0.75)
    );
}

#[test]
fn mapped_alphabets_have_matching_metrics_and_outlines() {
    use helixdraw_ir::font::math::{
        font_and_metric_for_mathematical_alphanumeric, glyph_slot,
    };

    for code in (0x2100..=0x214F).chain(0x1D400..=0x1D7FF) {
        let Some((font, slot)) = font_and_metric_for_mathematical_alphanumeric(code)
        else {
            continue;
        };
        let ch = glyph_slot(font, code);
        assert_eq!(ch as u32, slot, "{font} U+{code:04X}");
        let face = font.face().unwrap();
        assert!(
            face.glyph_index(ch)
                .and_then(|id| face.glyph_bounding_box(id))
                .is_some(),
            "{font} U+{code:04X}"
        );
        let metrics = |cp| {
            let m = math::metrics::get_char_metrics(font, cp)
                .unwrap_or_else(|| panic!("missing {font} metrics for U+{cp:04X}"));
            (m.width, m.height, m.depth, m.italic, m.skew)
        };
        assert_eq!(metrics(code), metrics(slot), "{font} U+{code:04X}");
    }
}

#[test]
fn roman_operator_names_advance_without_math_italic_correction() {
    use helixdraw_ir::font::math::FontId;

    for name in ["Var", "diff"] {
        let nodes = [Node::OperatorName {
            body: name
                .chars()
                .map(|ch| Node::Ord {
                    glyph: Glyph::new(ch),
                    mode: Mode::Math,
                })
                .collect(),
            always_handle_sup_sub: false,
            limits: false,
        }];
        let layout =
            math::prepare(&nodes, Rgba::rgb(0., 0., 0.), MathStyle::Inline).unwrap();
        let expected: f64 = name
            .chars()
            .map(|ch| {
                math::metrics::get_char_metrics(FontId::MainRegular, ch as u32)
                    .unwrap()
                    .width
            })
            .sum();
        assert_eq!(layout.width, expected, "{name}");
    }
}

#[test]
fn explicit_math_alphabets_keep_their_faces_inside_a_font_run() {
    use helixdraw_ir::{MathDraw, font::math::FontId};
    let nodes = [Node::Font {
        font: Some(FontId::MainBold),
        body: Box::new(Node::OrdGroup {
            body: "L𝔸𝑥𝒜𝟷R"
                .chars()
                .map(|ch| Node::Ord {
                    glyph: Glyph::new(ch),
                    mode: Mode::Math,
                })
                .collect(),
        }),
    }];
    let layout =
        math::prepare(&nodes, Rgba::rgb(0., 0., 0.), MathStyle::Inline).unwrap();
    let glyphs: Vec<_> = layout
        .items
        .iter()
        .map(|item| match item {
            MathDraw::Glyph {
                font, char_code, ..
            } => (*font, char::from_u32(*char_code).unwrap()),
            _ => panic!("expected one glyph per character"),
        })
        .collect();
    assert_eq!(
        glyphs,
        [
            (FontId::MainBold, 'L'),
            (FontId::AmsRegular, '𝔸'),
            (FontId::MathItalic, '𝑥'),
            (FontId::ScriptRegular, '𝒜'),
            (FontId::TypewriterRegular, '𝟷'),
            (FontId::MainBold, 'R'),
        ]
    );
}

#[test]
fn a_zero_height_box_recovers_the_ink_of_a_mathematical_letter() {
    let smashed = |ch| {
        let node = Node::Smash {
            body: Box::new(Node::Ord {
                glyph: Glyph::new(ch),
                mode: Mode::Math,
            }),
            smash_height: true,
            smash_depth: true,
        };
        math::prepare(&[node], Rgba::rgb(0., 0., 0.), MathStyle::Inline).unwrap()
    };
    let ordinary = smashed('f');
    let italic = smashed('𝑓');
    assert!(ordinary.height > 0. && ordinary.depth > 0.);
    assert_eq!(
        (italic.height, italic.depth),
        (ordinary.height, ordinary.depth)
    );
}

#[test]
fn vcenter_moves_the_ink_to_the_axis_with_the_box() {
    use crate::node::Measurement;
    let strip = || Node::Rule {
        width: Measurement::Em(0.2),
        height: Measurement::Em(0.04),
        shift: None,
    };
    let nodes = [Node::VCenter {
        body: Box::new(strip()),
    }];
    let set = typeset(&nodes, 20., Rgba::rgb(0., 0., 0.), MathStyle::Display).unwrap();
    let [MathPart::Rule { at, .. }] = set.parts.as_slice() else {
        panic!("{set:?}")
    };
    assert!((at.y - 5.).abs() < 0.001, "{set:?}");
}
