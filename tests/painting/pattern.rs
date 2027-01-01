//! Lower pattern names, inks and style overrides from HXS into drawing items.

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

#[test]
fn each_pattern_name_selects_its_own_tile() {
    for (name, expected) in [
        ("dots", Tile::Dots),
        ("fivepointed-stars", Tile::Stars),
        ("bricks", Tile::Bricks),
        ("horizontal-lines-light-blue", Tile::LinesLightBlue),
        ("crosshatch-dots-light-steel-blue", Tile::DotsLightSteelBlue),
    ] {
        let source = format!("draw rect([0,0],[60,60],pattern='{name}');");
        assert_eq!(tile(&source).0, expected, "{name}");
    }
}

/// Without a second argument the tiles use the default body ink.
#[test]
fn the_tile_is_drawn_in_the_body_ink_until_a_colour_says_otherwise() {
    let (_, colour) = tile("draw rect([0, 0],[10, 10], pattern='dots');");
    assert_eq!(colour, helixlang::palette::text());
}

/// A pattern and its optional color are one value, including in a style.
#[test]
fn a_pattern_carries_its_colour_through_variables_and_styles() {
    for src in [
        "draw rect([0, 0],[10, 10], pattern=['dots','accent']);",
        "options(pattern=['dots','accent']) as @dots; draw rect([0,0],[10,10], style=@dots);",
        "draw rect([0,0],[10,10], pattern=['dots','accent']);",
    ] {
        let (_, colour) = tile(src);
        assert_eq!(colour, accent(), "{src}");
    }
}

/// The last `fill` or `pattern` in a call wins. Local paint overrides style defaults.
#[test]
fn the_last_paint_wins_and_a_statement_beats_its_style() {
    let (t, _) = tile("draw rect([0, 0],[10, 10], fill='accent', pattern='dots');");
    assert_eq!(t, Tile::Dots);
    let fig = ok("draw rect([0, 0],[10, 10], pattern='dots', fill='accent');");
    let Some(Item::Rect { style, .. }) = fig.items.first() else {
        panic!("应该画出一个框");
    };
    assert_eq!(style.fill, Some(Paint::Solid(accent())));

    // A local `fill` overrides the inherited `pattern`.
    let fig = ok(
        "options(pattern='dots') as @paved;\ndraw rect([0, 0],[10, 10], fill='accent', style=@paved);",
    );
    let Some(Item::Rect { style, .. }) = fig.items.first() else {
        panic!("应该画出一个框");
    };
    assert_eq!(style.fill, Some(Paint::Solid(accent())));
}

#[test]
fn opacity_reaches_the_pattern_ink_even_for_precolored_tiles() {
    for name in [
        "dots",
        "horizontal-lines-light-blue",
        "crosshatch-dots-light-steel-blue",
    ] {
        let source = format!("draw rect([0,0],[10,10],pattern='{name}',opacity=0.5);");
        assert_eq!(tile(&source).1.a, 0.5, "{name}");
    }
}

/// 尖取路径的填充色（`fill=pgffillcolor`）时，图案给的是它自己那道墨。
#[test]
fn a_tip_taking_the_paths_fill_gets_the_patterns_ink() {
    let out = svg(
        "draw line([0, 0],[100, 0], pattern='dots', stroke='text', arrow=tip('Stealth', fill='path'));",
    );
    assert!(out.contains("fill=\"#f2f7ff\""), "{out}");
}

/// 手册第 180 页第一例：一个铺点子的圆、一个铺五角星的矩形。
#[test]
fn the_manuals_two_patterns_are_both_drawable() {
    let fig = ok("draw circle([0, 0],60, pattern='dots');
 draw rect([0, 0],[180, 60], pattern='fivepointed-stars');");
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
    let src = "draw rect([60, -30],[120, 30], fill=mix('#000000', '#ffffff', 0.5), stroke='none');
 draw rect([60, -30],[120, 30], pattern=['bricks','#ffffff'], stroke='none');
 draw line([62.11, -30],[62.11, 30], width=2.11);
 draw line([-60, 0],[60, 0], width=6, stroke='#ff0000');";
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
    let out = svg("draw rect([0, 0],[10, 10], pattern='dots');");
    assert!(!out.contains("stroke=\""), "{out}");
    let out = svg("draw rect([0, 0],[10, 10], pattern='dots', stroke='text');");
    assert!(out.contains("stroke=\"#f2f7ff\""), "{out}");
}

/// 图案跟着填充走，所以闭合的路径一样铺：一条自己穿过自己的五角星。
#[test]
fn any_path_with_a_face_can_be_paved() {
    let out = svg(
        "draw line([0, 20],[10, 0],[20, 20],[0, 8],[20, 8], close=true, pattern='dots');",
    );
    assert!(out.contains("fill=\"url(#pat0)\""), "{out}");
    assert!(out.contains(" Z\""), "{out}");
}

/// 名字收窄成五种，别的一律报错并列出这五个。
#[test]
fn an_unknown_tile_is_refused_by_name() {
    let msg = message("draw rect([0, 0],[10, 10], pattern='grid');");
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
    let msg = message("draw rect([0, 0],[10, 10], pattern='brick');");
    assert!(msg.contains("did you mean `bricks`?"), "{msg}");
}

/// `pattern="none"` is invalid. Use `fill="none"` for an empty face.
#[test]
fn pattern_none_points_at_fill_none() {
    let msg = message("draw rect([0, 0],[10, 10], pattern='none');");
    assert!(msg.contains("For no pattern, leave the key out"), "{msg}");
    assert!(msg.contains("`fill='none'`"), "{msg}");
}

/// Inherently colored tiles reject a second argument.
#[test]
fn a_tile_with_its_own_colours_refuses_pattern_colour() {
    let msg = message(
        "draw rect([0, 0],[10, 10], pattern=['crosshatch-dots-light-steel-blue','accent']);",
    );
    assert!(msg.contains("This tile has its own color"), "{msg}");
}

/// 不带名字的 `pattern` 没有"上一层"可继承。
#[test]
fn a_pattern_requires_a_name() {
    let msg = message("draw rect([0, 0],[10, 10], pattern='unknown');");
    assert!(msg.contains("unknown") && msg.contains("pattern"), "{msg}");
}

/// Replacing a pattern drops its old color as well.
#[test]
fn a_local_pattern_replaces_the_whole_paint() {
    for src in [
        "draw rect([0,0],[10,10], pattern=['dots','warm']) | with(pattern='bricks');",
        "draw rect([0,0],[10,10], style=options(pattern=['dots','warm']), pattern='bricks');",
    ] {
        assert_eq!(
            tile(src),
            (Tile::Bricks, helixlang::palette::text()),
            "{src}"
        );
    }
    let expected = helixlang::Rgba::with_alpha(1., 0., 0., 0.5);
    assert_eq!(
        tile("draw rect([0,0],[10,10], pattern=['dots',[1,0,0,0.5]]);").1,
        expected
    );
}

/// A colored tile needs a real ink.
#[test]
fn a_pattern_requires_valid_ink() {
    for ink in ["'none'", "1", "[1,0,0]", "'bad-color'"] {
        let msg = message(&format!(
            "draw rect([0,0],[10,10], pattern=['dots',{ink}]);"
        ));
        assert!(msg.contains("color"), "{msg}");
    }
}
