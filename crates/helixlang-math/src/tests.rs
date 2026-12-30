//! Exercise the layout API without a parser.
use crate as math;
use crate::{
    node::{Glyph, Mode, Node},
    typeset,
};
use helixlang_ir::{MathPart, MathStyle, Rgba};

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
fn every_face_has_an_embedded_file() {
    // The renderer asks for a face by the name the engine prints; if the name
    // and the file ever drift apart the glyphs would silently fall back.
    for face in [
        "Main-Regular",
        "Math-Italic",
        "Size4-Regular",
        "AMS-Regular",
    ] {
        let file = math::ttf_file(face).unwrap_or_else(|| panic!("{face} 没有文件"));
        assert!(file.starts_with("KaTeX_"), "{file}");
        let bytes = math::font_bytes(face).expect("bytes");
        assert!(bytes.len() > 1024, "{face} 只有 {} 字节", bytes.len());
    }
    assert!(
        math::ttf_file("Cjk-Regular").is_none(),
        "没有内嵌的中文字面"
    );
}

#[test]
fn each_face_states_its_own_baseline() {
    // `hhea`, in em. Two faces, two different numbers — which is the whole
    // reason one `BASELINE_EM` for the family was wrong: an italic variable and
    // a roman digit do not sit on the same line when they share it.
    let (ascent, descent) = math::vertical("Main-Regular").expect("Main-Regular");
    assert!((ascent - 0.903).abs() < 1e-4, "{ascent}");
    assert!((descent - 0.272).abs() < 1e-4, "{descent}");
    let (ascent, descent) = math::vertical("Math-Italic").expect("Math-Italic");
    assert!((ascent - 0.717).abs() < 1e-4, "{ascent}");
    assert!((descent - 0.218).abs() < 1e-4, "{descent}");
    // A name with no embedded file has no metrics, and says so rather than
    // borrowing another face's.
    assert!(math::vertical("Cjk-Regular").is_none());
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
fn embedded_faces_are_borrowed_and_reused() {
    for name in [
        "Main-Regular",
        "Math-Italic",
        "Size1-Regular",
        "AMS-Regular",
    ] {
        let bytes = math::font_data(name).unwrap();
        assert_eq!(bytes, math::font_bytes(name).unwrap());
        assert!(std::ptr::eq(
            math::font_face(name).unwrap(),
            math::font_face(name).unwrap()
        ));
    }
    assert!(math::font_face("CJK-Regular").is_none());
    assert!(math::font_data("unknown").is_none());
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
fn an_unknown_stretchy_arrow_is_not_drawn_as_a_right_arrow() {
    let arrow = Node::XArrow {
        label: r"\xunknowndirection".into(),
        body: Box::new(Node::OrdGroup { body: Vec::new() }),
        below: None,
    };
    let error = math::prepare(&[arrow], Rgba::rgb(0., 0., 0.), MathStyle::Display)
        .expect_err("unknown arrow label");
    assert!(error.contains(r"\xunknowndirection"), "{error}");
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
