//! 一行字只认它自己的墨：`text` / `math` / `row` 收哪几个键
//! （`docs/HELIXLANG.md` §2.2 的 `text` `math` `row`，`DESIGN.md` 的「不静默降级」）。
//!
//! Text, formulas and rows take their ink from `color`. Text and formulas allow
//! `bg` as well. Reject stroke, fill and arrow settings that have no visible effect.

use helixlang_engine::{Item, compile};

fn ok(src: &str) -> helixlang_engine::Figure {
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

/// 一份源码的报错，一句一行。
fn message(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// 报了哪几条，按句数算。
fn count(src: &str) -> usize {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d.len(),
    }
}

/// 三条语句都写同一行字：`text` 一段正文、`math` 一条公式、`row` 一段正文。
fn lines(key: &str) -> [String; 3] {
    [
        format!("draw text([0, 0],\"x\") {key};"),
        format!("draw math([0, 0],\"x^2\") {key};"),
        format!("draw row([0, 0],[\"x\"]) {key};"),
    ]
}

/// 笔上的键：这三句没有描边，一行字跟着报"没有笔画"。
#[test]
fn the_pen_keys_have_no_stroke_to_land_on() {
    for key in [
        "| with(stroke='accent')",
        "| with(width=5)",
        "| with(dash='dashed')",
        "| with(dash=[[3,2],2])",
        "| with(double='accent')",
        "| with(double=['accent',2])",
        "| with(cap='round')",
        "| with(join='round')",
        "| with(join=['miter',3])",
    ] {
        for src in lines(key) {
            let said = message(&src);
            let name = key.trim_start_matches("| with(").split('=').next().unwrap();
            assert!(said.contains("has no stroke"), "`{src}` 该说这一句：{said}");
            assert!(said.contains(name), "要指到是哪个键：{said}");
        }
    }
}

/// 一个键写在另一个键之上时两句都说，各指各的键。
#[test]
fn each_key_of_a_pair_is_named() {
    for (key, names) in [
        (
            "| with(dash='dashed', dashexpand=true)",
            ["dash", "dashexpand"],
        ),
        ("| with(double='accent', centers=4)", ["double", "centers"]),
    ] {
        let said = message(&format!("draw text([0, 0],\"x\") {key};"));
        assert_eq!(
            count(&format!("draw text([0, 0],\"x\") {key};")),
            2,
            "{said}"
        );
        for name in names {
            assert!(said.contains(&format!("`{name}`")), "少了 `{name}`：{said}");
        }
    }
}

/// A label patch uses `bg`. It cannot take a shape's `fill`.
#[test]
fn the_face_keys_have_no_border_to_cover() {
    for key in [
        "| with(fill='accent')",
        "| with(fillrule='evenodd')",
        "| with(pattern='dots')",
    ] {
        for src in lines(key) {
            let said = message(&src);
            assert!(said.contains("has no face"), "`{src}` 该说这一句：{said}");
        }
    }
    let said =
        message("draw text([0, 0],\"x\", fill=['accent','text'], shading=['axis',30]);");
    assert_eq!(
        count("draw text([0, 0],\"x\", fill=['accent','text'], shading=['axis',30]);"),
        2,
        "{said}"
    );
}

/// 尖挂在一条路径的两头：这三句没有路径。
#[test]
fn the_tip_keys_have_no_path_to_sit_on() {
    for src in lines("| with(tips='never')") {
        let said = message(&src);
        assert!(said.contains("has no path"), "`{src}` 该说这一句：{said}");
        assert!(said.contains("tips"), "{said}");
    }
}

/// Text, formulas and rows set alpha with `color` and reject `opacity`.
#[test]
fn words_use_color_alpha_instead_of_opacity() {
    for src in lines("| with(opacity=0.5)") {
        let said = message(&src);
        assert!(said.contains("opacity"), "`{src}` 该点出这个键：{said}");
        assert!(said.contains("color=alpha("), "要给出可用的写法：{said}");
    }
}

/// 值与键两样都错时只说一句：值那一句已经说了错在哪儿。
#[test]
fn a_key_that_complains_about_its_value_is_not_named_twice() {
    for key in [
        "| with(width='x')",
        "| with(fill='white')",
        "| with(shading=['axis',30])",
        "| with(double=['bg',-2])",
        "| with(dash='rainbow')",
    ] {
        let src = format!("draw text([0, 0],\"x\") {key};");
        assert_eq!(count(&src), 1, "{src} 只该报一句：{}", message(&src));
    }
}

/// Reject stroke settings inherited from a named `style` on text.
#[test]
fn a_pen_key_from_a_style_is_named_too() {
    let src = "options(width=3, dash='dashed') as @edge;\ndraw text([0, 0],\"x\", style=@edge);\n";
    let said = message(src);
    assert!(said.contains("has no stroke"), "{said}");
    assert!(said.contains("`width`"), "{said}");
}

/// `arrow` 是唯一一句这三句答得上来的：`none` 说的是"这条线没有端点"。
#[test]
fn the_one_end_word_a_line_of_type_answers() {
    assert_eq!(ok("draw text([0, 0],\"x\", arrow='none');").items.len(), 1);
    let said = message("draw text([0, 0],\"x\", arrow='end');");
    assert!(said.contains("has no endpoints to draw an arrow"), "{said}");
}

#[test]
fn words_require_a_colour_instead_of_none() {
    for src in lines("| with(color='none')") {
        let said = message(&src);
        assert!(said.contains("Text needs a color"), "{src}: {said}");
    }
}

/// `bg` applies to `text` and `math`. A `row` rejects it as an unsupported option.
#[test]
fn bg_belongs_to_a_line_of_type_not_a_row() {
    let fig = ok("draw text([0, 0],\"Hi\", color='accent', bg='bg');\n");
    assert!(matches!(fig.items[0], Item::Rect { .. }), "{:?}", fig.items);
    assert!(matches!(fig.items[1], Item::Text { .. }), "{:?}", fig.items);
    let said = message("draw row([0, 0],[\"x\"], bg='bg');");
    assert!(said.contains("cannot be used on this statement"), "{said}");
}

/// 一条真实的图：三条语句各写一句，墨与底色照旧。
#[test]
fn a_figure_that_sets_three_kinds_of_words_still_sets_them() {
    let fig = ok("draw text([20, 60],\"$x$\", color='accent', bg='bg');
 draw math([20, 30],\"x^2 + 1\", color='accent');
 draw row([20, 0],[\"so\",math(\"x\")], color='accent', gap=8);
");
    let texts = fig
        .items
        .iter()
        .filter(|i| matches!(i, Item::Text { .. } | Item::Math { .. }))
        .count();
    assert_eq!(texts, 4, "{:?}", fig.items);
}
