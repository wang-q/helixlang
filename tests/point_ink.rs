//! 一个点只有一颗点的墨色：`point` 收哪几个键、`dot` 要什么
//! （`docs/HELIXLANG.md` §2.2 的 `point`，`DESIGN.md` 的「默认墨」）。
//!
//! 带 `dot` 的 `point` 画的是一个填了一色的圆，所以只有 `fill=` / `stroke=` /
//! `opacity=` 有落点；笔宽、虚线与瓦片都会被 `resolve_ink` 读进 `Style` 然后什么也
//! 不画——真键写成那样，图就跟写的不一样了，这一层不静默（`AGENTS.md`）。
//!
//! 不带 `dot` 的 `point` 是 `\coordinate`：记一个位置，不落墨。TikZ 的
//! `coordinate` 形状没有背景路径，`\coordinate[fill=red]` 读过去就丢了，一声不响；
//! CeTZ 的 `anchor("p", (1, 1))` 只有两个参数，写 `fill:` 编译不过。这里键是真的
//! （它是那颗点的键），所以走第三条：写了不是 `none` 的墨就报一句——`fill=` 加
//! 忘了 `dot` 正是它会抓的错。
//!
//! `color=` 不在这几个键里：在这个语言里它是字的墨，点没有字。

use helixlang::{Arrow, Item, compile};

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

fn dot_of(fig: &helixlang::Figure) -> &helixlang::Style {
    let Some(Item::Point { style, .. }) = fig.items.first() else {
        panic!("{:?}", fig.items);
    };
    style
}

/// 三个墨色键落在点上，点就画成那个颜色与那个透明度。
#[test]
fn a_dot_keeps_the_colour_keys() {
    let fig = ok("draw point([10, 10],'p') | dot() | fill('accent') | opacity(0.5);");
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
    for dot in ["", "| dot()"] {
        let ink = if dot.is_empty() {
            ""
        } else {
            "| fill('accent')"
        };
        let fig = ok(&format!(
            "style tipped = options() | arrow('end'); draw point([10, 10],'p') {dot} | style('tipped') | arrow('none') {ink};"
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
        "| width(5)",
        "| dash('dashed')",
        "| dashphase(2)",
        "| cap('round')",
        "| line_join('round')",
        "| miterlimit(3)",
        "| pattern('dots')",
        "| fillrule('evenodd')",
        "| tips('never')",
    ] {
        let src = format!("draw point([10, 10],'p') | dot() {key};");
        let said = message(&src);
        let name = key.trim_start_matches("| ").split('(').next().unwrap();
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
        "draw point([10, 10],'p') | double(4) | dot();",
        "draw point([10, 10],'p') | core(2) | dot();",
        "draw point([10, 10],'p') | dashexpand() | dot();",
        "draw point([10, 10],'p') | patterncolor('accent') | dot();",
        "draw point([10, 10],'p') | width('x') | dot();",
    ] {
        assert_eq!(count(src), 1, "{src} 只该报一句：{}", message(src));
    }
}

/// 写了 `dot` 又把两样墨都拿掉：点画不出来，这一句要说出来。
#[test]
fn a_dot_with_no_ink_left_is_refused() {
    for src in [
        "draw point([10, 10],'p') | dot() | stroke('none');",
        "draw point([10, 10],'p') | dot() | fill('none');",
    ] {
        let said = message(src);
        assert!(said.contains("this statement has no ink"), "{said}");
        assert_eq!(count(src), 1, "只该报这一句：{said}");
    }
}

/// 不带 `dot` 的 `point` 什么都不画，它是 `\coordinate`：`stroke=none` 也没拿走什么。
#[test]
fn a_point_that_draws_nothing_takes_a_name_and_no_ink() {
    let fig =
        ok("draw point([10, 10],'a') | stroke('none');\ndraw line('a',[60, 60]);\n");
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
    for key in ["| fill('accent')", "| stroke('accent')", "| opacity(0.5)"] {
        let src = format!("draw point([10, 10],'p') {key};");
        let said = message(&src);
        let name = key.trim_start_matches("| ").split('(').next().unwrap();
        assert!(
            said.contains("without `dot` has no dot"),
            "`{key}` 该说这一句：{said}"
        );
        assert!(said.contains(name), "要指到是哪个键：{said}");
        assert_eq!(count(&src), 1, "只该报这一句：{said}");
    }
}

/// 说"没有墨"的两种写法是实话，收下：`fill=none` 与 `stroke=none`。
#[test]
fn a_point_may_say_it_has_no_ink() {
    for src in [
        "draw point([10, 10],'p') | fill('none');\ndraw line('p',[60, 60]);\n",
        "draw point([10, 10],'p') | stroke('none');\ndraw line('p',[60, 60]);\n",
    ] {
        let fig = ok(src);
        assert_eq!(fig.items.len(), 1, "{src}: {:?}", fig.items);
    }
}

/// `style=` 里带过来的墨也一样：`fill=` 落到一个不画点的 `point` 上，报的还是那句。
#[test]
fn ink_from_a_style_reaches_a_point_without_a_dot() {
    let src = "style s = options() | fill('accent');\ndraw point([10, 10],'p') | style('s');\n";
    let said = message(src);
    assert!(said.contains("without `dot` has no dot"), "{said}");
    assert!(said.contains("`fill`"), "{said}");
}

/// `color=` 是字的墨，点没有字：带不带 `dot` 都是"这条语句不认这个键"。
#[test]
fn color_belongs_to_words_not_to_a_point() {
    for src in [
        "draw point([10, 10],'p') | color('accent');",
        "draw point([10, 10],'p') | dot() | color('accent');",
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
