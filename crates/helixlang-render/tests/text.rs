//! Text placement from hand-built drawings.
use helixlang_render::{
    ir::{
        Anchor, Bounds, Drawing, Item, P, Rgba,
        font::{Cut, Face, Font},
    },
    pdf, svg,
};

fn page(items: &[Item]) -> Drawing<'_> {
    Drawing {
        items,
        bounds: Bounds {
            min: P::new(0., 0.),
            max: P::new(64., 32.),
        },
        font: Font::builtin(),
    }
}

fn label(text: &str, size: f32) -> Item {
    Item::Text {
        pos: P::new(48., 10.),
        anchor: Anchor::East,
        text: text.into(),
        size,
        color: Rgba::rgb(0., 0., 0.),
        face: Face::Mono,
        cut: Cut::Plain,
        rotate: 0.,
        text_length: None,
    }
}

#[test]
fn zero_size_needs_no_glyph() {
    let items = [label("字", 0.)];
    assert!(!svg::to_svg(page(&items)).contains("<text "));
    pdf::to_pdf(page(&items)).unwrap();
    let visible = [label("字", 12.)];
    assert!(pdf::to_pdf(page(&visible)).is_err());
    #[cfg(feature = "png")]
    {
        use helixlang_render::png::to_png;
        assert_eq!(
            to_png(page(&items), 1).unwrap(),
            to_png(page(&[]), 1).unwrap()
        );
        assert!(
            to_png(page(&visible), 1)
                .unwrap_err()
                .contains("missing glyph")
        );
    }
}

#[cfg(feature = "png")]
#[test]
fn terminal_ignores_zero_size_even_in_a_group() {
    use helixlang_render::terminal::{Options, render};
    let opt = Options::default();
    let empty = render(page(&[]), &opt).unwrap();
    let items = [label("hidden", 0.)];
    assert_eq!(render(page(&items), &opt).unwrap(), empty);
    let group = [Item::Opacity {
        opacity: 0.5,
        items: items.to_vec(),
        excluded: vec![],
    }];
    assert_eq!(render(page(&group), &opt).unwrap(), empty);
}

#[cfg(feature = "png")]
#[test]
fn trailing_mono_glyph_stays_at_the_east_anchor() {
    use helixlang_render::png::to_png;
    let items = [label(&format!("{}H", " ".repeat(8192)), 13.)];
    let single = [label("H", 13.)];
    assert!(to_png(page(&items), 4).unwrap() == to_png(page(&single), 4).unwrap());
}

#[test]
fn estimating_a_width_does_not_authorize_an_unmeasured_outline() {
    use helixlang_render::ir::font;
    let mut bytes = font::bytes(Font::builtin()).to_vec();
    let table = bytes[12..]
        .as_chunks_mut::<16>()
        .0
        .iter_mut()
        .find(|record| &record[..4] == b"hmtx")
        .unwrap();
    table[..4].copy_from_slice(b"xxxx");
    let font = Font::from_bytes(&bytes).unwrap();
    let mut items = [label("Hi", 12.)];
    let Item::Text { face, .. } = &mut items[0] else {
        unreachable!()
    };
    *face = Face::Ui;
    let drawing = Drawing {
        font: &font,
        ..page(&items)
    };
    assert!(svg::to_svg(drawing).contains("textLength"));
    assert!(
        svg::to_svg_with_options(drawing, svg::SvgOptions { outline_text: true })
            .unwrap_err()
            .contains("missing advance")
    );
    #[cfg(feature = "png")]
    assert!(
        helixlang_render::png::to_png(drawing, 1)
            .unwrap_err()
            .contains("missing advance")
    );
}

#[test]
fn the_single_character_has_no_spacing_to_adjust() {
    let mut items = [label("A", 16.)];
    let natural = svg::to_svg(page(&items));
    let Item::Text { text_length, .. } = &mut items[0] else {
        unreachable!()
    };
    *text_length = Some(42.);
    assert_eq!(svg::to_svg(page(&items)), natural);
    assert!(!natural.contains("textLength"));
}

#[test]
fn rotated_mono_spacing_keeps_the_anchor_and_the_space() {
    let mut items = [label("H H", 10.)];
    let Item::Text {
        text_length,
        rotate,
        ..
    } = &mut items[0]
    else {
        unreachable!()
    };
    *text_length = Some(36.);
    *rotate = 90.;
    let view = page(&items);
    let s = svg::to_svg(view);
    assert!(s.contains("textLength=\"36\""));
    assert!(s.contains("rotate(-90 30 "));
    let outline =
        svg::to_svg_with_options(view, svg::SvgOptions { outline_text: true }).unwrap();
    assert!(outline.contains("rotate(-90 30 "));
    assert!(outline.contains("translate(12 -10)"));
    assert!(outline.contains("translate(42 -10)"));
    assert_eq!(outline.matches("<use ").count(), 2);
    let bytes = pdf::to_pdf(view).unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("9 Tc"));
}
