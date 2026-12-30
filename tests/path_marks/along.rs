//! PGF's text along path advances half a character before and after placing it.
use helixlang::{compile, ir::Item, pdf, svg};

#[test]
fn spaces_advance_and_the_anchor_centres_the_whole_label() {
    let fig = compile(
        r#"draw line([0,0],[100,0], name='p');
draw text(on_path('p',0.5),"A B", along=true, face='mono', size=10, offset=4, anchor='base');"#,
    )
    .unwrap();
    let chars: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text {
                pos,
                text,
                text_length: Some(w),
                ..
            } => Some((pos, text, *w)),
            _ => None,
        })
        .collect();
    assert_eq!(chars.len(), 2);
    assert_eq!(chars[0].1, "A");
    assert_eq!(chars[1].1, "B");
    assert!((chars[0].0.x - (50.0 - chars[0].2)).abs() < 0.001);
    assert!((chars[1].0.x - (50.0 + chars[1].2)).abs() < 0.001);
    assert_eq!(chars[0].0.y, 4.0);
}

#[test]
fn river_label_follows_both_slopes() {
    let fig = compile(
        r#"draw curve([40,30],[90,150],[170,150],[220,30], name='c', stroke='text_dim');
draw text(on_path('c',0.5),"Blue [River]{color=accent}", along=true, anchor='base', offset=4, size=16);"#,
    )
    .unwrap();
    let letters: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { rotate, color, .. } => Some((*rotate, *color)),
            _ => None,
        })
        .collect();
    assert_eq!(letters.len(), 9);
    assert!(letters[0].0 > 0.0 && letters[8].0 < 0.0);
    assert_ne!(letters[0].1, letters[8].1);
    assert_eq!(svg::to_svg(&fig).matches("<text ").count(), 9);
    assert!(pdf::to_pdf(&fig).is_ok());
}

#[test]
fn invalid_placements_fail() {
    for tail in [
        r#"text([0,0],"x")"#,
        r#"text(on_path('p',1),"x")"#,
        r#"text(on_path('p',0),"x", anchor='base_east')"#,
        r#"text(on_path('p',0),"a\nb")"#,
        r#"text(on_path('p',0),"x", sloped=true)"#,
        r#"text(on_path('p',0),"x", rotate=0)"#,
        r#"text(on_path('p',0),"x", bg='bg')"#,
    ] {
        let source = format!(
            "draw line([0,0],[100,0], name='p');\ndraw {tail} | with(along=true);"
        );
        let errors = compile(&source).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|d| d.line == 2 && d.msg.contains("along")),
            "{source}: {errors:?}"
        );
    }
}

#[test]
fn vertical_path_uses_its_left_normal_and_world_coordinates() {
    let fig = compile(
        r#"draw line([20,0],[20,100], name='p');
draw group(rotate=30) { draw text(on_path('p',0.5),"X", along=true, anchor='center', offset=3); }"#,
    )
    .unwrap();
    let Item::Text { pos, rotate, .. } = fig.items.last().unwrap() else {
        panic!()
    };
    assert!((pos.x - 17.0).abs() < 0.001);
    assert!((*rotate - 90.0).abs() < 0.001);
}

#[test]
fn forward_path_uses_incoming_tangent_at_a_repeated_vertex() {
    let fig = compile(
        r#"draw text(on_path('p',0.5),"A[B]{color=accent}C",along=true,anchor='base',face='mono',size=10);
draw point([9,9],'p');
draw line([0,0],[50,0],[50,0],[50,50],name='p');"#,
    ).unwrap();
    let letters: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, rotate, .. } => Some((*pos, *rotate)),
            _ => None,
        })
        .collect();
    assert_eq!(letters.len(), 3);
    assert_eq!(letters[0].1, 0.);
    assert_eq!(letters[1], (helixlang::P::new(50., 0.), 0.));
    assert_eq!(letters[2].1, 90.);
}

#[test]
fn fraction_rounding_preserves_the_outgoing_tangent_just_past_a_joint() {
    // At 3 / 42 the f32 round trip lands just beyond the first segment.
    let fig = compile(
        "draw line([0,0],[3,0],[3,39],name='p');
         draw text(on_path('p',0),'A',along=true,anchor='base_west',face='mono',size=10);",
    ).unwrap();
    let Item::Text { rotate, .. } = fig.items.last().unwrap() else {
        panic!()
    };
    assert_eq!(*rotate, 90.);
}
