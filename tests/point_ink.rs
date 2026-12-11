//! 一个点只有一颗点的墨色：`point` 收哪几个键、`dot` 要什么
//! （`docs/HELIXLANG.md` §2.2 的 `point`，`DESIGN.md` 的「默认墨」）。
//!
//! 带 `dot` 的 `point` 画的是一个填了一色的圆，所以只有 `fill=` / `stroke=` /
//! `color=` / `opacity=` 有落点；笔宽、虚线与瓦片都会被 `resolve_ink` 读进 `Style`
//! 然后什么也不画——真键写成那样，图就跟写的不一样了，这一层不静默（`AGENTS.md`）。

use helixlang::{Item, compile};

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

/// 四个墨色键落在点上，点就画成那个颜色与那个透明度。
#[test]
fn a_dot_keeps_the_four_colour_keys() {
    let fig = ok("point (10, 10) name=p dot fill=accent opacity=0.5;");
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

/// 写成形状或笔的那些键，一个点没有地方放它们，所以各报一句。
#[test]
fn the_keys_a_dot_cannot_use_are_named() {
    for key in [
        "width=5",
        "dash=dashed",
        "dashphase=2",
        "cap=round",
        "join=round",
        "miterlimit=3",
        "pattern=dots",
        "fillrule=evenodd",
        "tips=never",
    ] {
        let src = format!("point (10, 10) name=p {key} dot;");
        let said = message(&src);
        let name = key.split('=').next().unwrap();
        assert!(
            said.contains("只认一颗点的墨色"),
            "`{key}` 该说这一句：{said}"
        );
        assert!(said.contains(name), "要指到是哪个键：{said}");
    }
}

/// 值与键两样都错时只说一句：值那一句已经说了这句话错在哪儿，不必再点一次名。
#[test]
fn a_key_that_complains_about_its_value_is_not_named_twice() {
    for src in [
        "point (10, 10) name=p double=4 dot;",
        "point (10, 10) name=p core=2 dot;",
        "point (10, 10) name=p dashexpand dot;",
        "point (10, 10) name=p patterncolor=accent dot;",
        "point (10, 10) name=p width=x dot;",
    ] {
        assert_eq!(count(src), 1, "{src} 只该报一句：{}", message(src));
    }
}

/// 写了 `dot` 又把两样墨都拿掉：点画不出来，这一句要说出来。
#[test]
fn a_dot_with_no_ink_left_is_refused() {
    for src in [
        "point (10, 10) name=p dot stroke=none;",
        "point (10, 10) name=p dot fill=none;",
    ] {
        let said = message(src);
        assert!(said.contains("一种墨也没有"), "{said}");
        assert_eq!(count(src), 1, "只该报这一句：{said}");
    }
}

/// 不带 `dot` 的 `point` 什么都不画，它是 `\coordinate`：`stroke=none` 也没拿走什么。
#[test]
fn a_point_that_draws_nothing_takes_a_name_and_no_ink() {
    let fig = ok("point (10, 10) name=a stroke=none;\nline (a) (60, 60);\n");
    assert_eq!(fig.items.len(), 1, "{:?}", fig.items);
    assert!(
        matches!(fig.items[0], Item::Line { .. }),
        "{:?}",
        fig.items[0]
    );
}
