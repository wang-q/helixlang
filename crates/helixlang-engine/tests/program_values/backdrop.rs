//! `bg=true` puts a solid patch behind a label, like TikZ's `node[fill=white]`.
//!
//! The unit circle tutorial puts ticks and line names over a grid.
//! The compiler emits a rectangle in the requested color just before the text.
//!
//! The patch covers the ink box plus `inset`. The inset is independent of group
//! scale, and rotated text cannot have an axis-aligned patch.

use helixlang_engine::{Item, P, compile};

fn ok(src: &str) -> helixlang_engine::Figure {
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

/// The one box in the figure.
fn rect(fig: &helixlang_engine::Figure) -> (P, P) {
    let boxes: Vec<&Item> = fig
        .items
        .iter()
        .filter(|i| matches!(i, Item::Rect { .. }))
        .collect();
    assert_eq!(boxes.len(), 1, "应当正好一块底色");
    let Item::Rect { min, max, .. } = boxes[0] else {
        unreachable!()
    };
    (*min, *max)
}

#[test]
fn a_patch_sits_behind_its_run() {
    let fig = ok("draw text([40, 20],\"Hi\", bg='bg');\n");
    // 文字先垫底、后落字：读图的人看到的是字压在自己的底色上。
    assert!(matches!(fig.items[0], Item::Rect { .. }));
    assert!(matches!(fig.items[1], Item::Text { .. }));
    let (min, max) = rect(&fig);
    // 底色从基线往下到降部，往上到升部，四周各让出默认的 2。
    assert!(min.y < 20.0, "底框应当探到基线以下：{min:?}");
    assert!(max.y > 20.0, "底框应当高出基线：{max:?}");
    assert!(min.x < 40.0 && max.x > 40.0);
}

#[test]
fn inset_is_how_far_the_patch_reaches() {
    let tight = ok("draw text([40, 20],\"Hi\", bg='bg', inset=0);\n");
    let loose = ok("draw text([40, 20],\"Hi\", bg='bg', inset=8);\n");
    let (a, b) = rect(&tight);
    let (c, d) = rect(&loose);
    assert!((a.x - c.x - 8.0).abs() < 1e-3, "左边多出 8");
    assert!((d.x - b.x - 8.0).abs() < 1e-3, "右边多出 8");
    assert!((d.y - b.y - 8.0).abs() < 1e-3, "上边多出 8");
}

#[test]
fn the_patch_follows_the_anchor() {
    let west = ok("draw text([100, 0],\"abcdef\", size=10, bg='bg', inset=0);\n");
    let east = ok(
        "draw text([100, 0],\"abcdef\", size=10, bg='bg', inset=0, anchor='base_east');\n",
    );
    let (a, b) = rect(&west);
    let (c, d) = rect(&east);
    assert!(
        (a.x - 100.0).abs() < 1e-3 && b.x > 100.0,
        "靠西：盒子从这点往右长"
    );
    assert!(
        (d.x - 100.0).abs() < 1e-3 && c.x < 100.0,
        "靠东：盒子从这点往左长"
    );
    assert!(
        (b.x - a.x - (d.x - c.x)).abs() < 1e-3,
        "同一个字串，同一个宽"
    );
}

#[test]
fn a_formula_wears_one_too() {
    let fig = ok("draw math([0, 0],\"\\alpha\", size=20, bg='bg');\n");
    let (min, max) = rect(&fig);
    assert!(max.y - min.y > 10.0, "公式的盒高由排版引擎量，不是字号");
    assert!(max.x - min.x > 0.0);
}

#[test]
fn a_backdrop_depends_on_the_final_angle() {
    let flat = "draw line([0,0],[100,0], name='p');
                draw on_path('p',0.5) | text('A', sloped=true, bg=true);";
    rect(&ok(flat));
    rect(&ok("draw text([0,0],'A', rotate=0, bg=true);"));
    let message = err(&flat.replace("[100,0]", "[100,50]"));
    assert!(
        message.contains("`bg` only works on unturned text"),
        "{message}"
    );
}

#[test]
fn a_turned_run_cannot_wear_one() {
    let message = err("draw text([0, 0],\"Hi\", bg='bg', rotate=30);\n");
    assert!(
        message.contains("`bg` only works on unturned text"),
        "实际报的是：{message}"
    );
}

#[test]
fn a_group_turn_counts_as_a_turn() {
    let message =
        err("draw group(rotate=15) {\n  draw text([0, 0],\"Hi\", bg='bg');\n}\n");
    assert!(
        message.contains("`bg` only works on unturned text"),
        "{message}"
    );
}

#[test]
fn a_patch_without_a_run_is_refused() {
    let message = err("draw line([0, 0],[10, 10], bg='bg');\n");
    assert!(
        message.contains("Key `bg` cannot be used on this statement"),
        "`line` 收不了底色，键要说出来：{message}"
    );
}
