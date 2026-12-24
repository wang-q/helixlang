//! Cutting the rest of the picture: `clip "name";`.
//!
//! TikZ's `\clip` is a path written into the state: everything after it in the
//! scope is painted only where that path is. A state between statements is the
//! one thing this language does not have, so the cut is said at a boundary a
//! statement can point at — the top of the picture, where "everything after" is
//! the rest of the file.
//!
//! What this file guards: the statements under the window are the ones folded
//! into it and the ones above it are not, the paper is the window rather than
//! what shows through it (manual page 187), two windows intersect, and the five
//! ways of writing one wrong each say so.

use helixlang::{Bounds, Item, compile, svg};

fn ok(src: &str) -> helixlang::Figure {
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

fn windows(fig: &helixlang::Figure) -> Vec<&Item> {
    fig.items
        .iter()
        .filter_map(|i| match i {
            Item::Clip { region, .. } => Some(&**region),
            _ => None,
        })
        .collect()
}

fn size(b: Bounds) -> (f32, f32) {
    (b.max.x - b.min.x, b.max.y - b.min.y)
}

/// 手册 186 页那一例（`pgfmanual-en-tikz-actions.tex:1208-1213`）：一个画出来的
/// 圆，红的圆只留下落在里面的那一弯。画出来的圆在窗上面，所以它不算被裁的那一份。
#[test]
fn the_rest_of_the_picture_shows_only_inside_the_window() {
    let fig = ok("draw circle([0, 0],50) | width(4) | name('c');
         clip 'c';
         draw circle([50, 0],50) | fill('#ff0000');");
    assert_eq!(fig.items.len(), 2, "圆与那个窗：{:?}", fig.items);
    let Item::Circle { center, r, .. } = windows(&fig)[0] else {
        panic!("窗该是那个圆：{:?}", windows(&fig)[0]);
    };
    assert!((center.x).abs() < 1e-3 && (center.y).abs() < 1e-3);
    assert!((*r - 50.0).abs() < 1e-3, "半径该是 50，这里是 {r}");
    // 纸是这个画出来的圆的墨：半径加半个线宽，红的圆跑出去的那截不算。
    let (w, h) = size(fig.bounds);
    assert!(
        (w - 104.0).abs() < 1e-3 && (h - 104.0).abs() < 1e-3,
        "{:?}",
        fig.bounds
    );
}

/// 手册 187 页那一例（`:1221-1226`）：要裁的那个圆**不画**，所以纸就是那个圆
/// （2cm 见方），而看得见的只有一弯 1cm 宽的豆子。PGF 在用掉一条路径当裁切时就
/// 停止计数（`pgfcorepathusage.code.tex:172`），窗自己进尺寸，窗里进的墨不进。
#[test]
fn the_paper_is_the_window_not_what_shows_through_it() {
    let fig = ok("draw circle([0, 0],56.9) | name('c') | stroke('none');
         clip 'c';
         draw circle([56.9, 0],56.9) | fill('#ff0000');");
    let (w, h) = size(fig.bounds);
    assert!(
        (w - 113.8).abs() < 1e-3 && (h - 113.8).abs() < 1e-3,
        "{:?}",
        fig.bounds
    );
    // 看得见的那弯只有一半宽：纸没有跟着它收。
    let Item::Clip { items, .. } = &fig.items[1] else {
        panic!("第二件该是那个窗：{:?}", fig.items[1]);
    };
    assert_eq!(items.len(), 1, "窗里只有那个红的圆");

    let out = svg::to_svg(&fig);
    assert_eq!(out.matches("<clipPath").count(), 1, "{out}");
    assert!(out.contains("clip-path=\"url(#clip1)\""), "{out}");
}

/// 窗只管它下面的语句：上面画过的东西照旧落在纸里，哪怕它远在窗外面。
#[test]
fn ink_above_the_window_is_not_cut() {
    let fig = ok("draw line([100, 0],[200, 0]) | width(1);
         draw rect([0, 0],[40, 40]) | name('w') | stroke('none');
         clip 'w';
         draw line([0, 40],[40, 80]) | width(1);");
    let (w, h) = size(fig.bounds);
    assert!((fig.bounds.min.x).abs() < 1e-3, "{:?}", fig.bounds);
    assert!(
        (w - 200.5).abs() < 1e-3,
        "上面那条线一直在纸里：{:?}",
        fig.bounds
    );
    assert!(
        (h - 40.5).abs() < 1e-3,
        "窗里那条竖线伸不出去：{:?}",
        fig.bounds
    );
}

/// 两个窗叠在一起就是取交集：后一个落进前一个里面，写出端因此是两层 `<g>`。
/// PGF 的裁切是累加的（`pgfmanual-en-tikz-actions.tex:1202-1206`）。
#[test]
fn two_windows_intersect() {
    let fig = ok("draw rect([0, 0],[100, 100]) | name('a') | stroke('none');
         draw rect([20, 20],[60, 60]) | name('b') | stroke('none');
         clip 'a';
         clip 'b';
         draw line([0, 0],[100, 100]) | width(2);");
    let Item::Clip { region, items } = &fig.items[2] else {
        panic!("第三件该是外面那个窗：{:?}", fig.items[2]);
    };
    let Item::Line { pts, .. } = &**region else {
        panic!("窗该是四条边的折线：{region:?}");
    };
    assert!(
        (pts[0].x).abs() < 1e-3 && (pts[2].x - 100.0).abs() < 1e-3,
        "外面那个窗是 0..100：{pts:?}"
    );
    let Item::Clip {
        region,
        items: inner,
    } = &items[0]
    else {
        panic!("里面还该有一个窗：{:?}", items[0]);
    };
    let Item::Line { pts, .. } = &**region else {
        panic!("里面的窗也是折线：{region:?}");
    };
    assert!(
        (pts[0].x - 20.0).abs() < 1e-3 && (pts[2].x - 60.0).abs() < 1e-3,
        "里面那个窗是 20..60：{pts:?}"
    );
    assert_eq!(inner.len(), 1, "线在最里层");
    // 纸是外面那个窗，没有跟着里面那个收。
    let (w, h) = size(fig.bounds);
    assert!(
        (w - 100.0).abs() < 1e-3 && (h - 100.0).abs() < 1e-3,
        "{:?}",
        fig.bounds
    );
}

/// 一条起了名字的路径也能当窗，收口由裁切自己加。
#[test]
fn a_named_path_is_a_window_too() {
    let fig = ok(
        "draw line([0, 0],[100, 0],[100, 60]) | stroke('none') | name('w');
         clip 'w';
         draw circle([50, 30],40) | fill('#ff0000');",
    );
    let Item::Line { pts, closed, .. } = windows(&fig)[0] else {
        panic!("窗该是那条折线：{:?}", windows(&fig)[0]);
    };
    assert!(closed, "区域是一个面，要收口");
    assert_eq!(pts.len(), 3);
}

/// 五处写错各有各的话：不是名字、两个坐标、认不在的名字、一个点、写在组里。
#[test]
fn five_windows_that_cannot_be_written() {
    let message = err("clip [0, 0];");
    assert!(
        message.contains("requires the name of a shape or path"),
        "{message}"
    );

    let message = err("draw rect([0, 0],[10, 10]) | name('a'); clip 'a' 'a';");
    assert!(message.contains("Invalid syntax here"), "{message}");

    let message = err("clip 'nope';");
    assert!(
        message.contains("No shape or path named `nope`"),
        "{message}"
    );

    let message = err("draw point([10, 10],'p'); clip 'p';");
    assert!(message.contains("is a point"), "{message}");

    let message =
        err("draw rect([0, 0],[10, 10]) | name('a'); draw group() { clip 'a'; }");
    assert!(message.contains("only allowed at top level"), "{message}");
}

/// 窗与图层画不到一起：裁的是整幅画剩下的部分，图层把它切成几摞就说不清裁谁了。
#[test]
fn a_window_and_a_layer_do_not_mix() {
    let message = err("draw rect([0, 0],[10, 10]) | name('a');
         draw line([0, 0],[10, 10]);
         layer 1;
         clip 'a';");
    assert!(
        message.contains("`clip` cannot be written after `layer`"),
        "{message}"
    );

    let message = err("draw rect([0, 0],[10, 10]) | name('a');
         draw line([0, 0],[10, 10]);
         clip 'a';
         layer 1;");
    assert!(message.contains("after `clip`"), "{message}");
}

#[test]
fn repeating_the_current_layer_does_not_conflict_with_clipping() {
    let before = ok(
        "draw rect([0, 0],[10, 10]) | name('a'); draw line([0, 0],[10, 10]); layer 0; clip 'a'; draw line([10, 0],[0, 10]);",
    );
    assert_eq!(before.layers().len(), 1);

    let after = ok(
        "draw rect([0, 0],[10, 10]) | name('a'); draw line([0, 0],[10, 10]); clip 'a'; layer 0; draw line([10, 0],[0, 10]);",
    );
    assert_eq!(after.layers().len(), 1);
}

/// 带键、以及带一个字符串，都是把窗当成了形状：它只收一个名字。
#[test]
fn a_window_takes_no_keys() {
    let message = err("draw rect([0, 0],[10, 10]) | name('a'); clip 'a' width=2;");
    assert!(message.contains("Invalid syntax here"), "{message}");

    let message = err("draw rect([0, 0],[10, 10]) | name('a'); clip 'a' \"x\";");
    assert!(message.contains("Invalid syntax here"), "{message}");
}

/// 窗里的图元不是“不见了”，而是照着窗的几何写进 `<clipPath>`：文件里各出现一次。
#[test]
fn the_window_is_one_mask_and_one_wrapper() {
    let out = svg::to_svg(&ok(
        "draw rect([0, 0],[80, 40]) | name('w') | stroke('none');
         clip 'w';
         draw line([0, 0],[80, 40]) | width(2);
         draw circle([40, 20],10) | fill('#ff0000');",
    ));
    assert_eq!(out.matches("<clipPath").count(), 1, "{out}");
    assert_eq!(out.matches("<g ").count(), 1, "只该包一层：{out}");
    // 窗里的两件都在那一层里面。
    let after = out.split("<g clip-path").nth(1).expect("有一层");
    assert!(after.contains("<circle"), "{out}");
}

#[test]
fn ink_during_top_level_clipping_uses_the_outer_region() {
    for (prefix, center) in [
        ("", 50.0),
        (
            "draw circle([-100,50],10) | stroke('none') | fill('accent');",
            -5.0,
        ),
    ] {
        for extra in ["", "clip 'inner';"] {
            let fig = ok(&format!(
                "{prefix}
             draw rect([0,0],[100,100]) | name('window') | stroke('none') | fill('none');
             draw rect([20,20],[40,40]) | name('inner') | stroke('none') | fill('none');
             clip 'window';
             {extra}
             draw group() {{ draw circle([1000,0],10); }}
             draw point(anchor('ink','center'),'seen');"
            ));
            let Some(helixlang::Place::Point(point)) = fig.names.get("seen") else {
                panic!("missing point");
            };
            assert!((point.x - center).abs() < 1e-3, "{point:?}");
            assert!((point.y - 50.0).abs() < 1e-3, "{point:?}");
        }
    }
}
