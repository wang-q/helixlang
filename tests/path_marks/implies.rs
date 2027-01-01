//! Keep the implication tip attached to its compiled stroke and manual example.

use helixlang::{Item, Style, TipKind, compile};

fn style_at(width: f32, src: &str) -> Style {
    let doc = format!("draw line([0, 0],[100, 0], stroke='text', width={width}) {src};");
    let figure = compile(&doc).unwrap_or_else(|d| {
        panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        )
    });
    match &figure.items[0] {
        Item::Line { style, .. } => style.clone(),
        other => panic!("expected a line, got {other:?}"),
    }
}

fn svg_of(width: f32, body: &str) -> String {
    let doc =
        format!("draw line([0, 0],[100, 0], stroke='text', width={width}) {body};");
    match compile(&doc) {
        Ok(f) => helixlang::svg::to_svg(&f),
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

/// The paths the tips drew: they come after the stroke, and the stroke is the
/// only one carrying `stroke-miterlimit`.
fn heads(svg: &str) -> Vec<String> {
    svg.lines()
        .filter(|l| l.starts_with("<path") && !l.contains("stroke-miterlimit"))
        .map(|l| l.to_string())
        .collect()
}

fn numbers(line: &str) -> Vec<f32> {
    let d = line
        .split("d=\"")
        .nth(1)
        .expect("a path has d")
        .split('"')
        .next()
        .unwrap();
    d.split(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("a number"))
        .collect()
}

/// Where the stroke (the first path) ends.
fn stroke_end(svg: &str) -> f32 {
    let line = svg
        .lines()
        .find(|l| l.starts_with("<path"))
        .expect("a stroke");
    numbers(line)
        .chunks(2)
        .map(|p| p[0])
        .next_back()
        .expect("two points")
}

#[test]
fn the_implies_name_works_on_plain_and_doubled_strokes() {
    for (options, expected) in [
        ("| with(arrow=tip('Implies'))", None),
        ("| with(double=['bg',6], arrow=tip('Implies'))", Some(6.)),
    ] {
        let style = style_at(1.5, options);
        assert_eq!(style.heads.end[0].kind, TipKind::Implies);
        assert_eq!(style.core, expected);
    }
}

#[test]
fn the_shape_straddles_the_line_end_pgf_hangs_it_by() {
    let width = 1.5;
    let style = style_at(width, "| with(double=['bg',6], arrow=tip('Implies'))");
    let tip = style.heads.end[0];
    let a = 0.25 * (2.0 * width + 6.0 + 6.0);
    let b = 0.5 * (2.0 * width + 6.0 - 6.0);
    // PGF records the tip end at `2.06a + .5b` past the written endpoint
    // (`pgflibraryarrows.meta.code.tex:769`). The head is hung there, so its
    // own point lands `.5b` short of the endpoint, its back `1.34a` further in.
    assert!(
        (tip.tipend - (2.06 * a + 0.5 * b)).abs() < 1e-4,
        "tip end at {}",
        tip.tipend
    );
    let svg = svg_of(width, "| with(double=['bg',6], arrow=tip('Implies'))");
    let head = heads(&svg);
    assert_eq!(head.len(), 1, "{svg}");
    // Seven points: the move, one curve's three, then the other three. The
    // writer spells `x y` per point and flips `y`.
    let n = numbers(&head[0]);
    assert!(
        (n[0] - (100.0 - tip.tipend - 1.34 * a)).abs() < 1e-2,
        "back at {}",
        n[0]
    );
    assert!((n[1] + 2.65 * a).abs() < 1e-2, "top at {}", n[1]);
    assert!((n[6] - (100.0 - 0.5 * b)).abs() < 1e-2, "point at {}", n[6]);
    assert!(n[7].abs() < 1e-2, "the point is on the path: {}", n[7]);
}

#[test]
fn the_line_stops_at_the_recorded_tip_end() {
    let bare = stroke_end(&svg_of(1.5, "| with(double=['bg',6])"));
    let tipped = stroke_end(&svg_of(
        1.5,
        "| with(double=['bg',6], arrow=tip('Implies'))",
    ));
    let style = style_at(1.5, "| with(double=['bg',6], arrow=tip('Implies'))");
    assert!(
        (bare - tipped - style.heads.end[0].tipend).abs() < 1e-2,
        "the line gives up the tip end: {bare} against {tipped}"
    );
}

#[test]
fn it_is_stroked_with_the_lines_width_and_never_filled() {
    let svg = svg_of(1.5, "| with(double=['bg',6], arrow=tip('Implies'))");
    let tip = &heads(&svg)[0];
    assert!(tip.contains("fill=\"none\""), "{tip}");
    assert!(tip.contains("stroke-width=\"1.5\""), "{tip}");
}

#[test]
fn a_misspelt_name_says_which_name_it_could_not_read() {
    let d = compile("draw line([0, 0],[100, 0], arrow=tip('Impies'));")
        .expect_err("a name this language does not know is an error");
    let text = d
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("Impies"), "{text}");
}

/// The manual's own row (page 178, the `\normalsize` one): an equals sign and
/// an `\implies` set as maths, then a doubled line whose head continues the
/// picture. 0.45ex is the equal sign's distance; at this size `ex` is 11.40
/// pixels, so `centers=5.13`.
#[test]
fn the_manual_row_of_the_equal_sign() {
    let doc = " draw math([20, 40],\"=\\implies\", size=21, color='text');
 draw line([58, 46.3],[92, 46.3], width='thin', double='bg', centers=5.13, arrow=tip('Implies'));";
    let figure = compile(doc).unwrap_or_else(|d| {
        panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        )
    });
    let tip = match &figure.items[1] {
        Item::Line { style, .. } => style.heads.end[0],
        other => panic!("expected the doubled line, got {other:?}"),
    };
    // thin is 0.4pt = 0.8435 px; the core is then 5.13 - 0.8435, and
    // a = .25·(2·0.8435 + 2·4.2865) = 2.565.
    let core = 5.13 - 0.4 * (60.0 * 2.54 / 72.27);
    let a = 0.25 * (2.0 * 0.4 * (60.0 * 2.54 / 72.27) + 2.0 * core);
    assert!((tip.length - 1.34 * a).abs() < 1e-3, "{}", tip.length);
    assert!((tip.width - 5.3 * a).abs() < 1e-3, "{}", tip.width);
    let svg = helixlang::svg::to_svg(&figure);
    assert_eq!(heads(&svg).len(), 1, "{svg}");
}
