//! A tip is ink of its own: a path can be drawn as nothing but its tips, and the
//! paper grows to hold them (`docs/HELIXLANG.md` §2.7 与 §3.1，
//! `DESIGN.md`「尖是独一份的墨」).
//!
//! TikZ says the same in the section on adding tips to a path
//! (`pgfmanual-en-tikz-actions.tex:611-641`): `\path[tips, -{Latex[open]}]` is a
//! path that is not drawn, and the tips are drawn anyway. Two things follow.
//! A tip is not part of the stroke, so `stroke="none"` never silences one — it
//! only takes the line away. And a tip is drawn beyond the end the path gave up,
//! so the picture's box has to take its outline in; for a figure whose only ink
//! is a tip, that box is the tip and nothing else.

use helixlang::{Figure, compile, svg};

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

fn out(src: &str) -> String {
    svg::to_svg(&ok(src))
}

/// The `d` strings of the paths in the file, in the order they were written.
fn paths(svg: &str) -> Vec<String> {
    svg.lines()
        .filter(|l| l.starts_with("<path"))
        .map(|l| {
            l.split("d=\"")
                .nth(1)
                .expect("a path has d")
                .split('"')
                .next()
                .unwrap()
                .to_string()
        })
        .collect()
}

/// How many of those paths are stroked at all.
fn stroked(svg: &str) -> usize {
    svg.lines()
        .filter(|l| l.starts_with("<path") && l.contains(" stroke=\""))
        .count()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.02
}

#[test]
fn a_path_with_no_stroke_draws_its_tips_and_nothing_else() {
    // 手册 179 页第一张：`\tikz \path[tips, -{Latex[open,length=10pt,bend]}]
    // (0,0) to[bend left] (1,0);` —— 只有尖，没有线。
    let src = "draw bend([0, 0],[60, 0], angle=30, stroke='none', arrow=tip('Latex', fill='none', length=21, mode='bend'));";
    let figure = ok(src);
    assert_eq!(figure.items.len(), 1, "一条语句、一个图元");
    let style = figure.items[0].style().expect("该有一条路径");
    assert!(style.stroke.is_none(), "线不描");
    // 两个 path：线那个（没有 stroke）与尖那个（空心的轮廓，用笔画出来）。
    let file = out(src);
    assert_eq!(paths(&file).len(), 2, "线一条、尖一条：\n{file}");
    assert_eq!(stroked(&file), 1, "只有尖落了墨：\n{file}");
}

#[test]
fn a_path_with_a_stroke_draws_both() {
    // 同一页第二张：`\draw[tips, …]` 把线也画出来，两条 path 都落墨。
    let src = "draw bend([0, 0],[60, 0], angle=30, stroke='text', arrow=tip('Latex', fill='none', length=21, mode='bend'));";
    let file = out(src);
    assert_eq!(paths(&file).len(), 2, "线一条、尖一条：\n{file}");
    assert_eq!(stroked(&file), 2, "两条都描：\n{file}");
}

#[test]
fn the_paper_of_a_tip_only_path_is_the_tip() {
    // Only the tip contributes to the ink bounds of an unpainted path.
    // See `docs/design/04-ink.md`.
    let src = "draw bend([0, 0],[60, 0], angle=30, stroke='none', arrow=tip('Latex', fill='none', length=21, mode='bend'));";
    let figure = ok(src);
    let (w, h) = figure.bounds.size();
    // 尖自己的长宽各是二十来个像素，弧的弦是 60：纸比弦窄得多。
    assert!(w < 25.0 && h < 25.0, "纸该是那枚尖：{w}×{h}");
    assert!(
        figure.bounds.min.x > 20.0,
        "纸在弧的末端那一带：{:?}",
        figure.bounds
    );
}

#[test]
fn an_open_tip_leaves_the_line_short_and_the_paper_reaches_the_end() {
    // 空心的尖让线在端点前就停（`shorten`），尖自己长到写下的那个端点上：
    // 纸要跟到那里，不然尖端被画布切掉。
    let src = "draw line([0, 0],[100, 0], arrow=tip('Latex', fill='none'));";
    let tipped = ok(src);
    assert!(
        tipped.bounds.max.x > 99.0,
        "尖长到端点，纸要跟出去：{:?}",
        tipped.bounds
    );
    // 写出端照着这条框裁画布，所以墨都落在纸里。
    let file = out(src);
    let view: Vec<f32> = file
        .split("viewBox=\"")
        .nth(1)
        .expect("a viewBox")
        .split('"')
        .next()
        .unwrap()
        .split(' ')
        .map(|s| s.parse().expect("a number"))
        .collect();
    let (x0, w) = (view[0], view[2]);
    assert!(
        x0 + w >= tipped.bounds.max.x - 0.01,
        "画布要到墨的边上：{} + {} vs {}",
        x0,
        w,
        tipped.bounds.max.x
    );
    // 线自己停在内里，笔尖那一截不归它画。
    let d = paths(&file)[0].clone();
    let last: f32 = d
        .split(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<f32>().expect("a number"))
        .next_back()
        .expect("一条线的末端");
    assert!(last.abs() < 90.0, "线停在尖的背后：{d}");
}

#[test]
fn a_filled_tip_is_inside_the_path_and_still_widens_the_paper() {
    // 实心的尖也裁线：线停在尖里，画的最后一笔就是尖的轮廓，尖的尖端仍是写下的
    // 端点。所以纸的右边只到那里，那条线自己也到不了半根线宽以外去。
    let fig = ok("draw line([0, 0],[100, 0], arrow='end');");
    assert!(close(fig.bounds.max.x, 100.0), "{:?}", fig.bounds);
    assert!(
        fig.bounds.max.y > 1.0 && fig.bounds.min.y < -1.0,
        "倒钩比半个线宽宽：{:?}",
        fig.bounds
    );
}

#[test]
fn the_start_end_wears_tips_too() {
    // 起点那一端也画：`{Latex[open]}-` 是止段空着、起段一支尖。它的尖落在
    // x=0 上、身子往路径里长，把纸往上下撑开的正是它的倒钩。
    let fig = ok(
        "draw line([0, 0],[100, 0], stroke='none', arrow=tip('Latex', at='start', fill='none'));",
    );
    assert!(
        fig.bounds.max.y > 1.0 && fig.bounds.min.y < -1.0,
        "起点的尖也落墨：{:?}",
        fig.bounds
    );
    assert!(
        fig.bounds.size().0 < 15.0,
        "线不描就不进纸，纸是那枚尖：{:?}",
        fig.bounds
    );
}

#[test]
fn tips_never_leaves_no_ink_at_all() {
    // 尖不画、线也不描，这条语句什么都不留，纸是空的。
    let fig =
        ok("draw line([0, 0],[100, 0], stroke='none', tips='never', arrow='end');");
    assert!(
        close(fig.bounds.size().0, 0.0) && close(fig.bounds.size().1, 0.0),
        "什么都没有画：{:?}",
        fig.bounds
    );
}

#[test]
fn a_tip_on_a_zero_length_path_stands_up_and_makes_its_own_paper() {
    // 两端同一点：尖画在那一点上、朝上（`pgfmanual-en-tikz-arrows.tex:188-193`），
    // 线不描也不碍它。
    let fig = ok("draw line([100, 100],[100, 100], stroke='none', arrow='end');");
    let (w, h) = fig.bounds.size();
    assert!(w > 0.0 && h > 4.0, "朝上的一枚尖：{w}×{h}");
}

#[test]
fn a_closed_path_cannot_wear_tips_even_without_a_stroke() {
    // 收口的路径没有端点，这一条与描边无关：报的是"没有端点"。
    let message = err("draw circle([0, 0],10, stroke='none', arrow='end');");
    assert!(
        message.contains("has no endpoints to draw an arrow"),
        "{message}"
    );
}

#[test]
fn a_blank_path_is_no_paper_but_a_filled_one_is() {
    // 一个墨键都不写的形状只是被走过：它不进纸。填了的进，描了的也进。
    let blank = ok("draw rect([0, 0],[40, 40], stroke='none');");
    assert!(close(blank.bounds.size().0, 0.0), "{:?}", blank.bounds);
    let filled = ok("draw rect([0, 0],[40, 40], fill='bg', stroke='none');");
    assert!(close(filled.bounds.size().0, 40.0), "{:?}", filled.bounds);
}
