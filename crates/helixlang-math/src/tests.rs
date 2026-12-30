//! Exercise the layout API without a parser.
use crate as math;
use crate::{
    fragment,
    node::{Glyph, Mode, Node},
    typeset,
};
use helixlang_figure::ir::{MathPart, MathStyle, Rgba};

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
    let svg = fragment(&nodes, 20., ink, MathStyle::Display).unwrap();
    assert_eq!(set.metrics.ascent, svg.ascent);
    assert!(svg.body.contains("<path"));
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
        let frag = math::fragment(&nodes, 18., Rgba::rgb(1., 1., 1.), MathStyle::Inline)
            .unwrap();
        assert_eq!(frag.view_box[2], 18.);
        assert!(
            frag.body.contains("<path")
                || frag.body.contains("<image")
                || frag.body.contains(ch)
        );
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
            fragment(&nodes, 16., ink, MathStyle::Inline).err(),
            Some(error)
        );
    }
}
