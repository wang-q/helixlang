//! 用一块瓦片铺满一个面：TikZ 的 `pattern=` 与 `pattern color=`
//! （`docs/HELIXLANG.md` §2.3，`DESIGN.md`「图案」）。
//!
//! 三张瓦片的尺寸取自 `pgflibrarypatterns.code.tex`：`dots` 是 3pt 上一颗半点的圆，
//! `fivepointed stars` 是 3mm 方块里一颗半径 1mm 的星，`bricks` 是 4mm 方块上的两排砖。
//! PGF 的瓦片边框比步长大，所以落在边上的墨由邻瓦补全；SVG 把图案的内容裁在瓦片里，
//! 这里改成同一幅小图写在瓦片的四个角上。

use helixlang::{Item, Paint, Tile, compile};

/// The palette's `accent`, which a pattern colour is checked against.
fn accent() -> helixlang::Rgba {
    helixlang::palette::get("accent").unwrap()
}

fn diags(src: &str) -> Vec<helixlang::Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d,
    }
}

fn message(src: &str) -> String {
    diags(src)
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn ok(src: &str) -> helixlang::Figure {
    match compile(src) {
        Ok(f) => f,
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

fn svg(src: &str) -> String {
    helixlang::svg::to_svg(&ok(src))
}

/// The tile the first filled shape of a figure came out with.
fn tile(src: &str) -> (Tile, helixlang::Rgba) {
    for item in &ok(src).items {
        let style = match item {
            Item::Line { style, .. }
            | Item::Path { style, .. }
            | Item::Rect { style, .. } => style,
            _ => continue,
        };
        if let Some(Paint::Pattern { tile, color }) = style.fill {
            return (tile, color);
        }
    }
    panic!("应该有一个铺了图案的面：{src}");
}

/// How many times `needle` appears in `hay`.
fn count(hay: &str, needle: &str) -> usize {
    hay.matches(needle).count()
}

/// `pattern("dots")` places a half-point dot at each corner of a 3pt cell.
#[test]
fn dots_draws_a_circle_at_every_corner_of_the_tile() {
    let out = svg("draw circle([0, 0],40) | pattern('dots');");
    assert!(out.contains("<pattern id=\"pat0\""), "{out}");
    assert!(out.contains("patternUnits=\"userSpaceOnUse\""), "{out}");
    // 3pt = 6.33, 半点 = 1.05（1pt = 60 × 2.54 ÷ 72.27）。
    assert!(out.contains("width=\"6.33\" height=\"6.33\""), "{out}");
    // 四角各一颗：落在瓦片边上的半个圆由邻瓦补齐，不裁掉。
    let def = out.split("</pattern>").next().unwrap_or("");
    assert_eq!(count(def, "<circle "), 4, "{out}");
    for corner in [
        "cx=\"0\" cy=\"6.33\"",
        "cx=\"6.33\" cy=\"6.33\"",
        "cx=\"0\" cy=\"0\"",
        "cx=\"6.33\" cy=\"0\"",
    ] {
        assert!(def.contains(corner), "{corner} 不在瓦片里：{def}");
    }
    assert!(out.contains("r=\"1.05\""), "{out}");
    assert!(out.contains("fill=\"url(#pat0)\""), "{out}");
}

/// `pattern("fivepointed-stars")` uses a 3mm cell with each star centered 1mm from a corner.
#[test]
fn stars_sit_on_a_three_millimetre_square() {
    let out = svg("draw rect([0, 0],[200, 60]) | pattern('fivepointed-stars');");
    assert!(out.contains("width=\"18\" height=\"18\""), "{out}");
    // 五个点加一次收口，一条路径就够：星整个落在瓦片里，不要邻瓦补。
    assert_eq!(count(&out, "<path "), 1, "{out}");
    assert_eq!(count(&out, "L "), 4, "{out}");
    assert!(out.contains(" Z\""), "{out}");
}

/// 星的一个顶点朝上：`90°` 那一点在 `(1mm, 2mm)`，翻过来是瓦片高度减它。
#[test]
fn the_star_points_up_and_is_flipped_into_svgs_frame() {
    let out = svg("draw rect([0, 0],[200, 60]) | pattern('fivepointed-stars');");
    // 星心 (6, 6)，半径 6：90° 那一点是 (6, 12)，SVG 里是 18 − 12 = 6。
    assert!(out.contains("L 6 6"), "{out}");
}

/// `pattern("bricks")` lays two rows with staggered joints in a 4mm cell.
#[test]
fn bricks_repeat_the_two_courses_and_their_joints() {
    let out = svg("draw rect([0, 0],[200, 60]) | pattern('bricks');");
    assert!(out.contains("width=\"24\" height=\"24\""), "{out}");
    assert_eq!(count(&out, "<path "), 4, "{out}");
    // 五段线：两条横缝、三道竖缝，写在四个角上就是二十段。
    assert_eq!(count(&out, " L "), 20, "{out}");
    // 0.8pt = 1.69。
    assert!(out.contains("stroke-width=\"1.69\""), "{out}");
    assert!(out.contains("fill=\"none\""), "{out}");
}

/// Without a second argument the tiles use the default body ink.
#[test]
fn the_tile_is_drawn_in_the_body_ink_until_a_colour_says_otherwise() {
    let (_, colour) = tile("draw rect([0, 0],[10, 10]) | pattern('dots');");
    assert_eq!(colour, helixlang::palette::text());
}

/// A pattern and its optional color are one value, including in a style.
#[test]
fn a_pattern_carries_its_colour_through_variables_and_styles() {
    for src in [
        "draw rect([0, 0],[10, 10]) | pattern('dots','accent');",
        "options() | pattern('dots','accent') as @dots; draw rect([0,0],[10,10]) | style(@dots);",
        "draw rect([0,0],[10,10]) | pattern(['dots','accent']);",
    ] {
        let (_, colour) = tile(src);
        assert_eq!(colour, accent(), "{src}");
    }
}

/// The last `fill` or `pattern` in a pipeline wins. Local paint overrides style defaults.
#[test]
fn the_last_paint_wins_and_a_statement_beats_its_style() {
    let (t, _) = tile("draw rect([0, 0],[10, 10]) | fill('accent') | pattern('dots');");
    assert_eq!(t, Tile::Dots);
    let fig = ok("draw rect([0, 0],[10, 10]) | pattern('dots') | fill('accent');");
    let Some(Item::Rect { style, .. }) = fig.items.first() else {
        panic!("应该画出一个框");
    };
    assert_eq!(style.fill, Some(Paint::Solid(accent())));

    // A local `fill` overrides the inherited `pattern`.
    let fig = ok(
        "options() | pattern('dots') as @paved;\ndraw rect([0, 0],[10, 10]) | fill('accent') | style(@paved);",
    );
    let Some(Item::Rect { style, .. }) = fig.items.first() else {
        panic!("应该画出一个框");
    };
    assert_eq!(style.fill, Some(Paint::Solid(accent())));
}

/// 两处各铺一次，两处各有一份 `<pattern>`：名字按出现的次序起，互不干扰。
#[test]
fn every_paved_shape_gets_its_own_pattern() {
    let out = svg(
        "draw rect([0, 0],[10, 10]) | pattern('dots');\ndraw rect([20, 0],[30, 10]) | pattern('bricks');",
    );
    assert!(out.contains("id=\"pat0\""), "{out}");
    assert!(out.contains("id=\"pat1\""), "{out}");
    assert!(out.contains("fill=\"url(#pat0)\""), "{out}");
    assert!(out.contains("fill=\"url(#pat1)\""), "{out}");
}

/// `opacity` fades the ink on the tile's transparent background.
#[test]
fn opacity_fades_the_tiles_ink() {
    let out = svg("draw rect([0, 0],[10, 10]) | pattern('dots') | opacity(0.5);");
    // 默认墨 #f2f7ff 的半透明：八位十六进制的最后两位是 alpha。
    assert!(out.contains("fill=\"#f2f7ff80\""), "{out}");
}

/// 尖取路径的填充色（`fill=pgffillcolor`）时，图案给的是它自己那道墨。
#[test]
fn a_tip_taking_the_paths_fill_gets_the_patterns_ink() {
    let out = svg(
        "draw line([0, 0],[100, 0]) | pattern('dots') | stroke('text') | arrow(\"-{Stealth[fill=pgffillcolor]}\");",
    );
    assert!(out.contains("fill=\"#f2f7ff\""), "{out}");
}

/// 手册第 180 页第一例：一个铺点子的圆、一个铺五角星的矩形。
#[test]
fn the_manuals_two_patterns_are_both_drawable() {
    let fig = ok("draw circle([0, 0],60) | pattern('dots');
 draw rect([0, 0],[180, 60]) | pattern('fivepointed-stars');");
    let kinds: Vec<Tile> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Circle { style, .. } | Item::Rect { style, .. } => match style.fill {
                Some(Paint::Pattern { tile, .. }) => Some(tile),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(kinds, vec![Tile::Dots, Tile::Stars]);
}

/// 手册第 180 页第三例：先平涂一层，再铺一层白砖；第 16 章那面墙是同一个做法。
/// 一句只有一种面，所以这是两条语句、两个同尺寸的框。
#[test]
fn a_pattern_lays_over_a_flat_fill_in_a_second_statement() {
    let src = "draw rect([60, -30],[120, 30]) | fill(mix('#000000', '#ffffff', 0.5)) | stroke('none');
 draw rect([60, -30],[120, 30]) | pattern('bricks','#ffffff') | stroke('none');
 draw line([62.11, -30],[62.11, 30]) | width(2.11);
 draw line([-60, 0],[60, 0]) | width(6) | stroke('#ff0000');";
    let out = svg(src);
    assert!(out.contains("<rect x=\"60\" y=\"-30\" width=\"60\" height=\"60\" rx=\"0\" fill=\"#808080\"/>"), "{out}");
    assert!(
        out.contains("<rect x=\"60\" y=\"-30\" width=\"60\" height=\"60\" rx=\"0\" fill=\"url(#pat0)\"/>"),
        "{out}"
    );
    assert!(out.contains("<pattern id=\"pat0\""), "{out}");
}

/// 铺图案与平涂一样：这句话说了它自己的墨，默认的描边因此不再补上。
/// TikZ 的 `\pattern` 也是一句 `\path`，画的是面，不是边。
#[test]
fn a_paved_shape_has_no_outline_unless_it_asks_for_one() {
    let out = svg("draw rect([0, 0],[10, 10]) | pattern('dots');");
    assert!(!out.contains("stroke=\""), "{out}");
    let out = svg("draw rect([0, 0],[10, 10]) | pattern('dots') | stroke('text');");
    assert!(out.contains("stroke=\"#f2f7ff\""), "{out}");
}

/// 图案跟着填充走，所以闭合的路径一样铺：一条自己穿过自己的五角星。
#[test]
fn any_path_with_a_face_can_be_paved() {
    let out = svg(
        "draw line([0, 20],[10, 0],[20, 20],[0, 8],[20, 8]) | close() | pattern('dots');",
    );
    assert!(out.contains("fill=\"url(#pat0)\""), "{out}");
    assert!(out.contains(" Z\""), "{out}");
}

/// 名字收窄成五种，别的一律报错并列出这五个。
#[test]
fn an_unknown_tile_is_refused_by_name() {
    let msg = message("draw rect([0, 0],[10, 10]) | pattern('grid');");
    assert!(msg.contains("No pattern named `grid`"), "{msg}");
    assert!(msg.contains("`dots`"), "{msg}");
    assert!(msg.contains("`fivepointed-stars`"), "{msg}");
    assert!(msg.contains("`bricks`"), "{msg}");
    assert!(msg.contains("`horizontal-lines-light-blue`"), "{msg}");
    assert!(msg.contains("`crosshatch-dots-light-steel-blue`"), "{msg}");
}

/// 差一个字母时给出一个候选，与颜色名的「是不是」是同一条。
#[test]
fn a_near_miss_gets_a_candidate() {
    let msg = message("draw rect([0, 0],[10, 10]) | pattern('brick');");
    assert!(msg.contains("did you mean `bricks`?"), "{msg}");
}

/// `pattern("none")` is invalid. Use `fill("none")` for an empty face.
#[test]
fn pattern_none_points_at_fill_none() {
    let msg = message("draw rect([0, 0],[10, 10]) | pattern('none');");
    assert!(msg.contains("For no pattern, leave the key out"), "{msg}");
    assert!(msg.contains("`fill('none')`"), "{msg}");
}

/// `horizontal lines light blue`：100pt 宽、4pt 高的一条，两块淡蓝的横带。
///
/// 下带从 0 到 2.5pt，上带从 2pt 到 4.5pt，探出瓦片半点——那一截由下一份副本
/// 补上，所以规律是两份，不是四份：两条带都横贯整个瓦片，左右不需要邻瓦。
#[test]
fn the_light_blue_lines_are_two_bands_on_a_hundred_point_tile() {
    let out =
        svg("draw rect([0, 0],[60, 60]) | pattern('horizontal-lines-light-blue');");
    // 100pt = 210.88，4pt = 8.44。
    assert!(out.contains("width=\"210.88\" height=\"8.44\""), "{out}");
    let def = out.split("</pattern>").next().unwrap_or("");
    assert_eq!(count(def, "<rect "), 4, "两条带 × 两份：{out}");
    // `blue!10` 与 `blue!15`：一成与一成半的蓝，其余是白。
    assert!(def.contains("fill=\"#e6e6ff\""), "{def}");
    assert!(def.contains("fill=\"#d9d9ff\""), "{def}");
}

/// `crosshatch dots light steel blue`：8pt 见方，钢青的底、两对凹进去的点。
#[test]
fn the_steel_blue_dots_bring_their_own_colours() {
    let out =
        svg("draw rect([0, 0],[60, 60]) | pattern('crosshatch-dots-light-steel-blue');");
    // 8pt = 16.87。
    assert!(out.contains("width=\"16.87\" height=\"16.87\""), "{out}");
    let def = out.split("</pattern>").next().unwrap_or("");
    // 一整块钢青的底，四颗点分两种：浅的在前、深的在后。
    assert!(
        def.contains(
            "<rect x=\"0\" y=\"0\" width=\"16.87\" height=\"16.87\" fill=\"#afc3dd\"/>"
        ),
        "{def}"
    );
    assert_eq!(count(def, "<circle "), 4, "{def}");
    assert!(def.contains("fill=\"#eeeff1\""), "{def}");
    assert!(def.contains("fill=\"#8a919a\""), "{def}");
}

/// Inherently colored tiles reject a second argument.
#[test]
fn a_tile_with_its_own_colours_refuses_pattern_colour() {
    let msg = message(
        "draw rect([0, 0],[10, 10]) | pattern('crosshatch-dots-light-steel-blue','accent');",
    );
    assert!(msg.contains("This tile has its own color"), "{msg}");
}

/// `opacity` fades every color in the tile, including its background.
#[test]
fn opacity_fades_a_tile_that_paints_its_own_backdrop() {
    let out = svg(
        "draw rect([0, 0],[10, 10]) | pattern('horizontal-lines-light-blue') | opacity(0.5);",
    );
    assert!(out.contains("fill=\"#e6e6ff80\""), "{out}");
    assert!(out.contains("fill=\"#d9d9ff80\""), "{out}");
}

/// 不带名字的 `pattern` 没有"上一层"可继承。
#[test]
fn the_pattern_modifier_requires_an_argument() {
    let msg = message("draw rect([0, 0],[10, 10]) | pattern();");
    assert!(msg.contains("Arity") && msg.contains("pattern"), "{msg}");
}

/// Replacing a pattern drops its old color as well.
#[test]
fn a_local_pattern_replaces_the_whole_paint() {
    for src in [
        "draw rect([0,0],[10,10]) | pattern('dots','warm') | pattern('bricks');",
        "draw rect([0,0],[10,10]) | style(options() | pattern('dots','warm')) | pattern('bricks');",
    ] {
        assert_eq!(
            tile(src),
            (Tile::Bricks, helixlang::palette::text()),
            "{src}"
        );
    }
    let expected = helixlang::Rgba::with_alpha(1., 0., 0., 0.5);
    assert_eq!(
        tile("draw rect([0,0],[10,10]) | pattern('dots',[1,0,0,0.5]);").1,
        expected
    );
}

/// A colored tile needs a real ink.
#[test]
fn a_pattern_requires_valid_ink() {
    for ink in ["'none'", "1", "[1,0,0]", "'bad-color'"] {
        let msg = message(&format!(
            "draw rect([0,0],[10,10]) | pattern('dots',{ink});"
        ));
        assert!(msg.contains("color"), "{msg}");
    }
}
