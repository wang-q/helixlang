//! 一个点只有一颗点的墨色：`point` 收哪几个键、`dot` 要什么
//! （`docs/HELIXLANG.md` §2.2 的 `point`，`DESIGN.md` 的「默认墨」）。
//!
//! `point` with `dot=true` draws a solid disk. Reject options for strokes,
//! dashes and patterns that would have no effect on that disk.
//!
//! A plain `point` only registers a location. TikZ silently drops the ink in
//! `\coordinate[fill=red]`. Here a visible fill without `dot=true` is an error.
//!
//! `color` sets text ink. A point has no text.

use helixlang_engine::{Arrow, Item, compile};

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

/// 报了哪几条，按行数算：一句话一条。
fn count(src: &str) -> usize {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d.len(),
    }
}

fn dot_of(fig: &helixlang_engine::Figure) -> &helixlang_engine::Style {
    let Some(Item::Point { style, .. }) = fig.items.first() else {
        panic!("{:?}", fig.items);
    };
    style
}

/// 三个墨色键落在点上，点就画成那个颜色与那个透明度。
#[test]
fn a_dot_keeps_the_colour_keys() {
    let fig = ok("draw point([10, 10],'p', dot=true, fill='accent', opacity=0.5);");
    assert_eq!(fig.items.len(), 1, "{:?}", fig.items);
    let style = dot_of(&fig);
    let fill = style.fill.expect("点要有墨").at(1.0);
    assert!(
        fill.hex().starts_with("#73d9ff"),
        "是个调色板名：{}",
        fill.hex()
    );
    assert!(
        (fill.a - 0.5).abs() < 1e-5,
        "opacity 淡的是这一份墨：{}",
        fill.a
    );
}

/// A point has no ends, but it can still cancel an arrow inherited from a style.
#[test]
fn arrow_none_only_cancels_an_inherited_arrow() {
    for dot in ["", "| with(dot=true)"] {
        let ink = if dot.is_empty() {
            ""
        } else {
            "| with(fill='accent')"
        };
        let fig = ok(&format!(
            "options(arrow='end') as @tipped; draw point([10, 10],'p') {dot} | with(style=@tipped, arrow='none') {ink};"
        ));
        if dot.is_empty() {
            assert!(fig.items.is_empty(), "不写 dot 的点不画图元");
        } else {
            assert_eq!(dot_of(&fig).arrow, Arrow::No);
            assert_eq!(fig.items.len(), 1, "取消箭头不额外画图元");
        }
    }
}

/// 写成形状或笔的那些键，一个点没有地方放它们，所以各报一句。
#[test]
fn the_keys_a_dot_cannot_use_are_named() {
    for key in [
        "| with(width=5)",
        "| with(dash='dashed')",
        "| with(dash=[[3,2],2])",
        "| with(cap='round')",
        "| with(join='round')",
        "| with(join=['miter',3])",
        "| with(pattern='dots')",
        "| with(fillrule='evenodd')",
        "| with(tips='never')",
    ] {
        let src = format!("draw point([10, 10],'p', dot=true) {key};");
        let said = message(&src);
        let name = key.trim_start_matches("| with(").split('=').next().unwrap();
        assert!(
            said.contains("only takes the ink of a dot"),
            "`{key}` 该说这一句：{said}"
        );
        assert!(said.contains(name), "要指到是哪个键：{said}");
    }
}

/// 值与键两样都错时只说一句：值那一句已经说了这句话错在哪儿，不必再点一次名。
#[test]
fn a_key_that_complains_about_its_value_is_not_named_twice() {
    for src in [
        "draw point([10, 10],'p', double=4, dot=true);",
        "draw point([10, 10],'p', double=['bg',-2], dot=true);",
        "draw point([10, 10],'p', dashexpand=true, dot=true);",
        "draw point([10, 10],'p', pattern=['dots','none'], dot=true);",
        "draw point([10, 10],'p', width='x', dot=true);",
    ] {
        assert_eq!(count(src), 1, "{src} 只该报一句：{}", message(src));
    }
}

/// 写了 `dot` 又把两样墨都拿掉：点画不出来，这一句要说出来。
#[test]
fn a_dot_with_no_ink_left_is_refused() {
    for src in [
        "draw point([10, 10],'p', dot=true, stroke='none');",
        "draw point([10, 10],'p', dot=true, fill='none');",
    ] {
        let said = message(src);
        assert!(said.contains("this statement has no ink"), "{said}");
        assert_eq!(count(src), 1, "只该报这一句：{said}");
    }
}

/// A plain `point` already has no stroke for `stroke="none"` to remove.
#[test]
fn a_point_that_draws_nothing_takes_a_name_and_no_ink() {
    let fig = ok("draw point([10, 10],'a', stroke='none');\ndraw line('a',[60, 60]);\n");
    assert_eq!(fig.items.len(), 1, "{:?}", fig.items);
    assert!(
        matches!(fig.items[0], Item::Line { .. }),
        "{:?}",
        fig.items[0]
    );
}

/// 没有那颗点，三个墨键都没有落点：各报一句，说的是 `dot`。
#[test]
fn a_point_without_a_dot_names_the_ink_it_cannot_use() {
    for key in [
        "| with(fill='accent')",
        "| with(stroke='accent')",
        "| with(opacity=0.5)",
    ] {
        let src = format!("draw point([10, 10],'p') {key};");
        let said = message(&src);
        let name = key.trim_start_matches("| with(").split('=').next().unwrap();
        assert!(
            said.contains("without `dot` has no dot"),
            "`{key}` 该说这一句：{said}"
        );
        assert!(said.contains(name), "要指到是哪个键：{said}");
        assert_eq!(count(&src), 1, "只该报这一句：{said}");
    }
}

/// Both `fill="none"` and `stroke="none"` explicitly request no ink.
#[test]
fn a_point_may_say_it_has_no_ink() {
    for src in [
        "draw point([10, 10],'p', fill='none');\ndraw line('p',[60, 60]);\n",
        "draw point([10, 10],'p', stroke='none');\ndraw line('p',[60, 60]);\n",
    ] {
        let fig = ok(src);
        assert_eq!(fig.items.len(), 1, "{src}: {:?}", fig.items);
    }
}

/// A visible `fill` inherited from a style still requires `dot=true`.
#[test]
fn ink_from_a_style_reaches_a_point_without_a_dot() {
    let src = "options(fill='accent') as @s;\ndraw point([10, 10],'p', style=@s);\n";
    let said = message(src);
    assert!(said.contains("without `dot` has no dot"), "{said}");
    assert!(said.contains("`fill`"), "{said}");
}

/// `color` is unavailable on a point with or without `dot=true`.
#[test]
fn color_belongs_to_words_not_to_a_point() {
    for src in [
        "draw point([10, 10],'p', color='accent');",
        "draw point([10, 10],'p', dot=true, color='accent');",
    ] {
        let said = message(src);
        assert!(
            said.contains("cannot be used on this statement"),
            "{src}: {said}"
        );
        assert!(said.contains("`color`"), "{src}: {said}");
        assert_eq!(count(src), 1, "{src} 只该报一句：{said}");
    }
}
