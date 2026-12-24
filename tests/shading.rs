//! `shading` controls how a fill covers the face.
//!
//! `fill` supplies the colors. `shading("axis")` runs from top to bottom,
//! `shading("radial")` from the center to the edge, and `shading("ball")`
//! derives five stops from one color, lit from the upper left.

use helixlang::{Figure, Item, Paint, Rgba, compile, palette, svg};

fn ok(src: &str) -> Figure {
    match compile(src) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

fn err(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn fill(src: &str) -> Option<Paint> {
    match &ok(src).items[0] {
        Item::Rect { style, .. } | Item::Circle { style, .. } => style.fill,
        other => panic!("第一件东西应当是个形状：{other:?}"),
    }
}

fn grey() -> Rgba {
    Rgba::rgb(0.5, 0.5, 0.5)
}

fn white() -> Rgba {
    Rgba::rgb(1.0, 1.0, 1.0)
}

fn blue() -> Rgba {
    Rgba::rgb(0.0, 0.0, 1.0)
}

/// 三个名字都收，写下来的是 PGF 的那三种坡。
#[test]
fn a_shading_names_which_way_the_colours_run() {
    assert_eq!(
        fill("draw rect([0, 0],[10, 10]) | shading('axis');"),
        Some(Paint::Shade {
            top: grey(),
            bottom: white(),
            angle: 0.0
        })
    );
    assert_eq!(
        fill("draw rect([0, 0],[10, 10]) | shading('radial');"),
        Some(Paint::Radial {
            center: grey(),
            edge: white()
        })
    );
    assert_eq!(
        fill("draw circle([0, 0],10) | shading('ball');"),
        Some(Paint::Ball(blue()))
    );
}

/// Axis and radial shading require two colors. Ball shading takes one.
#[test]
fn the_colours_stay_the_fill_keys() {
    let accent = palette::get("accent").expect("a colour");
    let bg = palette::get("bg").expect("a colour");
    assert_eq!(
        fill("draw rect([0, 0],[10, 10]) | fill(['bg','accent']) | shading('axis');"),
        Some(Paint::Shade {
            top: bg,
            bottom: accent,
            angle: 0.0
        })
    );
    // 径向的两个头：第一个在框心，第二个在框边。
    assert_eq!(
        fill("draw rect([0, 0],[10, 10]) | fill(['bg','accent']) | shading('radial');"),
        Some(Paint::Radial {
            center: bg,
            edge: accent
        })
    );
    assert_eq!(
        fill("draw circle([0, 0],10) | fill('accent') | shading('ball');"),
        Some(Paint::Ball(accent))
    );
}

/// `shading("axis")` names the linear gradient and still honors `shadeangle`.
#[test]
fn axis_is_the_ramp_a_pair_of_colours_already_draws() {
    let Some(Paint::Shade { angle, .. }) = fill(
        "draw rect([0, 0],[10, 10]) | fill(['bg','accent']) | shading('axis') | shadeangle(90);",
    ) else {
        panic!("`fill(['warm','accent'])` 本来就是一个渐变");
    };
    assert_eq!(angle, 90.0);
}

/// 径向的两支是渲染器画的第二个 paint server：一条 `<radialGradient>`。
#[test]
fn a_radial_ramp_is_a_radial_gradient_in_the_shape_s_own_box() {
    let page = svg::to_svg(&ok("draw rect([0, 0],[10, 10]) | shading('radial');"));
    assert!(page.contains("<defs>"), "{page}");
    assert!(
        page.contains(
            "<radialGradient id=\"radial0\" cx=\"0.5\" cy=\"0.5\" r=\"0.5\">\
             <stop offset=\"0\" stop-color=\"#808080\"/>\
             <stop offset=\"1\" stop-color=\"#ffffff\"/>"
        ),
        "{page}"
    );
    assert!(page.contains("fill=\"url(#radial0)\""), "{page}");
}

/// 球是同一个径向渐变，只是灯在左上方、五个停点。
#[test]
fn a_ball_is_five_stops_lit_from_one_corner() {
    let page = svg::to_svg(&ok("draw circle([0, 0],10) | shading('ball');"));
    assert!(
        page.contains(
            "<radialGradient id=\"radial0\" cx=\"0.5\" cy=\"0.5\" r=\"1\" \
                       fx=\"0.3\" fy=\"0.3\">"
        ),
        "{page}"
    );
    // `blue!15!white`、`blue!75!white`、`blue!70!black`、`blue!50!black`、黑。
    for stop in [
        "<stop offset=\"0\" stop-color=\"#d9d9ff\"/>",
        "<stop offset=\"0.18\" stop-color=\"#4040ff\"/>",
        "<stop offset=\"0.36\" stop-color=\"#0000b3\"/>",
        "<stop offset=\"0.5\" stop-color=\"#000080\"/>",
        "<stop offset=\"1\" stop-color=\"#000000\"/>",
    ] {
        assert!(page.contains(stop), "少了一个停点：{stop}\n{page}");
    }
}

/// One `opacity` setting fades all five stops.
#[test]
fn a_ball_takes_the_statement_s_opacity_on_every_stop() {
    let page = svg::to_svg(&ok(
        "draw circle([0, 0],10) | shading('ball') | opacity(0.5);",
    ));
    assert!(page.contains("#d9d9ff80"), "{page}");
    assert!(page.contains("#00000080"), "{page}");
}

/// 一个名字都没有的时候各报一句，说清它要什么。
#[test]
fn a_shading_says_what_it_cannot_be() {
    assert!(
        err("draw rect([0, 0],[10, 10]) | shading('redial');")
            .contains("did you mean `radial`?"),
        "近处的名字应当被认出来"
    );
    assert!(
        err("draw rect([0, 0],[10, 10]) | shading(1);")
            .contains("`shading` requires a name")
    );

    let one_colour =
        err("draw rect([0, 0],[10, 10]) | fill('accent') | shading('radial');");
    assert!(
        one_colour.contains("requires a two-color `fill(['warm','accent'])`"),
        "{one_colour}"
    );
    let two_colours =
        err("draw rect([0, 0],[10, 10]) | fill(['bg','accent']) | shading('ball');");
    assert!(
        two_colours.contains("requires a single-color `fill`"),
        "{two_colours}"
    );
    let tiled = err("draw rect([0, 0],[10, 10]) | pattern('dots') | shading('axis');");
    assert!(
        tiled.contains("requires a two-color `fill(['warm','accent'])`"),
        "{tiled}"
    );
}

/// 两处矛盾各有一句话，不静默盖掉写下的东西。
#[test]
fn a_shading_refuses_to_undo_what_was_written() {
    let bare = err("draw rect([0, 0],[10, 10]) | fill('none') | shading('radial');");
    assert!(
        bare.contains("`fill('none')` in the same statement removed it"),
        "{bare}"
    );
    let turned = err("draw rect([0, 0],[10, 10]) | shading('radial') | shadeangle(90);");
    assert!(
        turned.contains("radial shade is the same in every direction"),
        "{turned}"
    );
    let ball = err("draw circle([0, 0],10) | shading('ball') | shadeangle(90);");
    assert!(
        ball.contains("radial shade is the same in every direction"),
        "{ball}"
    );
}

/// 尖要一个颜色，所以坡不能当 `pgffillcolor` 的来源。
#[test]
fn a_tip_cannot_take_a_ramp() {
    let radial = err("draw circle([0, 0],10) | shading('radial') | arrow('end');");
    assert!(!radial.is_empty(), "应当报错");
    let tip = err(
        "draw circle([0, 0],10) | fill(['bg','accent']) | arrow(\"-{Stealth[fill=pgffillcolor]}\") | shading('radial');",
    );
    assert!(tip.contains("requires a solid path `fill`"), "{tip}");
}

/// 没有形状的语句不收这个键。
#[test]
fn only_a_shape_is_shaded() {
    let text = err("draw text([0, 0],\"a\") | shading('radial');");
    assert!(text.contains("has no face for a ramp"), "{text}");
    let point = err("draw point([0, 0],'p') | shading('ball');");
    assert!(point.contains("has no face for a ramp"), "{point}");
}

/// 手册第 183 页那三张连在一起就是这一张图。
#[test]
fn the_three_panels_on_page_183_are_one_figure() {
    let fig = ok(
        "draw rect([30, 30]) | size([60, 60]) | shading('axis') | stroke('text');
         draw rect([110, 30]) | size([60, 60]) | shading('radial') | stroke('text');
         draw circle([190, 30],30) | shading('ball') | stroke('text');",
    );
    assert_eq!(fig.items.len(), 3, "{:?}", fig.items);
    let paints: Vec<_> = fig
        .items
        .iter()
        .map(|item| item.style().and_then(|s| s.fill))
        .collect();
    assert!(matches!(paints[0], Some(Paint::Shade { .. })), "{paints:?}");
    assert!(
        matches!(paints[1], Some(Paint::Radial { .. })),
        "{paints:?}"
    );
    assert!(matches!(paints[2], Some(Paint::Ball(_))), "{paints:?}");
    // 三块各用一次，定义里就是三条坡。
    let page = svg::to_svg(&fig);
    assert_eq!(page.matches("<linearGradient").count(), 1, "{page}");
    assert_eq!(page.matches("<radialGradient").count(), 2, "{page}");
}
