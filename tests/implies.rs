//! `Implies`: the one head that turns a doubled line into `⟹`.
//!
//! It is the only tip here with no size of its own — every length in its
//! drawing is a multiple of `a = .25·outer + .25·inner`, the two widths of the
//! stroke under it (`pgflibraryarrows.meta.code.tex:757-790`). These tests pin
//! that arithmetic, the shape it draws, and the fact that the line is not cut:
//! the shape straddles the path's end rather than sitting behind it.

use helixlang::{Item, Style, TipKind, compile};

fn style_at(width: f32, src: &str) -> Style {
    let doc = format!("line (0, 0) (100, 0) stroke=text width={width} {src};");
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
        Item::Line { style, .. } => *style,
        other => panic!("expected a line, got {other:?}"),
    }
}

fn svg_of(width: f32, body: &str) -> String {
    let doc = format!("line (0, 0) (100, 0) stroke=text width={width} {body};");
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
fn it_is_sized_by_the_two_widths_of_the_stroke_under_it() {
    // 1.5 wide with a 6 wide core: outer 9, inner 6, so
    // a = .25·9 + .25·6 = 3.75 (`pgflibraryarrows.meta.code.tex:764-766`).
    let s = style_at(1.5, "double=bg core=6 arrow=\"-{Implies[]}\"");
    let tip = s.heads.end[0];
    assert_eq!(tip.kind, TipKind::Implies);
    assert!((tip.length - 1.34 * 3.75).abs() < 1e-4, "{}", tip.length);
    assert!((tip.width - 5.3 * 3.75).abs() < 1e-4, "{}", tip.width);
    assert!((tip.line - 1.5).abs() < 1e-4, "the limbs are one line wide");
    assert!(tip.cap_round && tip.join_round, "round ends, round bend");
    assert!(tip.is_open(), "two strokes, no fill");
}

#[test]
fn a_line_that_is_not_doubled_has_no_inner_pass() {
    // Without a core the stroke has one width, so `a` is a quarter of it and
    // the whole head shrinks — the manual says the tip only makes sense on a
    // doubled line (`pgfmanual-en-tikz-arrows.tex:2155-2158`).
    let s = style_at(4.0, "arrow=\"-{Implies[]}\"");
    let tip = s.heads.end[0];
    assert!((tip.length - 1.34 * 1.0).abs() < 1e-4, "{}", tip.length);
    assert!((tip.width - 5.3).abs() < 1e-4, "{}", tip.width);
}

#[test]
fn the_shape_straddles_the_end_of_the_path() {
    let width = 1.5;
    let svg = svg_of(width, "double=bg core=6 arrow=\"-{Implies[]}\"");
    let a = 0.25 * (2.0 * width + 6.0 + 6.0);
    // The point lies `2.06a` past the end of the path, the back of the limbs
    // `1.34a` before it: the head is drawn around the end, not behind it.
    let tip = heads(&svg);
    assert_eq!(tip.len(), 1, "{svg}");
    // Seven points: the move, one curve's three, then the other three. The
    // writer spells `x y` per point and flips `y`.
    let n = numbers(&tip[0]);
    assert!((n[0] - (100.0 - 1.34 * a)).abs() < 1e-2, "back at {}", n[0]);
    assert!((n[1] + 2.65 * a).abs() < 1e-2, "top at {}", n[1]);
    assert!(
        (n[6] - (100.0 + 2.06 * a)).abs() < 1e-2,
        "point at {}",
        n[6]
    );
    assert!(n[7].abs() < 1e-2, "the point is on the path: {}", n[7]);
}

#[test]
fn the_line_runs_to_the_end_it_always_did() {
    let bare = stroke_end(&svg_of(1.5, "double=bg core=6"));
    let tipped = stroke_end(&svg_of(1.5, "double=bg core=6 arrow=\"-{Implies[]}\""));
    assert!(
        (bare - tipped).abs() < 1e-4,
        "the head is drawn around the end, so nothing is cut: {bare} against {tipped}"
    );
}

#[test]
fn it_is_stroked_with_the_lines_width_and_never_filled() {
    let svg = svg_of(1.5, "double=bg core=6 arrow=\"-{Implies[]}\"");
    let tip = &heads(&svg)[0];
    assert!(tip.contains("fill=\"none\""), "{tip}");
    assert!(tip.contains("stroke-width=\"1.5\""), "{tip}");
}

#[test]
fn a_misspelt_name_says_which_name_it_could_not_read() {
    let d = compile("line (0, 0) (100, 0) arrow=\"-Impies\";")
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
    let doc = "\
        math (20, 40) \"=\\implies\" size=21 color=text;\n\
        line (58, 46.3) (92, 46.3) width=thin double=bg centers=5.13 arrow=\"-{Implies[]}\";";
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
