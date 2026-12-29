//! The four examples that open chapter 14 (`pgfmanual-en-tikz-paths.tex:37-74`,
//! page 153): options written in the middle of a path, and options that belong
//! to the path as a whole.
//!
//! Neither needs a path operation that carries options. TikZ switches rounding
//! on and off between two coordinates; here the same polyline is one `line`
//! with one number per corner, and `0` is the "sharp corners" the manual writes
//! in the middle. TikZ lets `color=` change mid-path and keeps only the last
//! one; here a colour is a property of the statement, so the manual's third
//! picture is one `line` and its fourth — the one the manual writes as three
//! `\path` commands — is three `line`s.
//!
//! The numbers come from the PDF's vectors on page 153 (1cm = 60px): the two
//! rounded corners cut 4pt = 8.44px along each edge, the two sharp ones none.

use helixlang_engine::{Item, Seg, compile};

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

/// Every polyline in the figure, in the order it was written. A plain `line`
/// stays an `Item::Line` — corners are what turns it into a path — so both
/// shapes are read here.
fn paths(fig: &helixlang_engine::Figure) -> Vec<(helixlang_engine::P, Vec<Seg>, bool)> {
    let mut out = Vec::new();
    for item in &fig.items {
        match item {
            Item::Path { subpaths, .. } => {
                for s in subpaths {
                    out.push((s.start, s.segs.clone(), s.closed));
                }
            }
            Item::Line { pts, closed, .. } => {
                let segs: Vec<Seg> = pts.windows(2).map(|w| Seg::Line(w[1])).collect();
                out.push((pts[0], segs, *closed));
            }
            _ => {}
        }
    }
    out
}

/// The ink of a path's stroke, as `#rrggbb`.
fn stroke(i: &Item) -> Option<String> {
    let style = match i {
        Item::Path { style, .. }
        | Item::Curve { style, .. }
        | Item::Line { style, .. } => style,
        _ => return None,
    };
    style.stroke.map(|c| c.hex())
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.03
}

fn same(p: helixlang_engine::P, x: f32, y: f32) -> bool {
    close(p.x, x) && close(p.y, y)
}

/// The polyline of both `:37-41` (switch mid-path) and `:49-53` (the same
/// switch inside braces). The two examples print the same picture: TikZ rounds
/// the corner a segment *reaches*, so the `[rounded corners]` after `(1,1)`
/// leaves that peak sharp and rounds the valley, and `[sharp corners]` before
/// `-- (3,0)` leaves the top right corner rounded. Here the peak and the
/// bottom right corner are the two zeros.
#[test]
fn a_mid_path_switch_is_one_number_per_corner() {
    let fig = ok(
        "draw line([0,0],[60,60],[120,0],[180,60],[180,0],[120,60], corner=[0, 8.44, 8.44, 0], stroke='#000000');",
    );
    let all = paths(&fig);
    assert_eq!(all.len(), 1, "一条路径");
    let (start, segs, closed) = all[0].clone();
    assert!(same(start, 0.0, 0.0));
    assert!(!closed);
    assert_eq!(segs.len(), 7, "两条直线、两段角、三条直线");

    // The peak at (60, 60) is still one vertex: the line runs through it.
    let Seg::Line(to) = segs[0] else {
        panic!("来路是直线：{:?}", segs[0]);
    };
    assert!(same(to, 60.0, 60.0), "第一个角不切：{to:?}");

    // The valley at (120, 0): 8.44px along each edge, κ handles at the vertex.
    let Seg::Line(to) = segs[1] else {
        panic!("进谷前还是直线：{:?}", segs[1]);
    };
    assert!(same(to, 114.03, 5.97), "切点在来路上退 8.44：{to:?}");
    let Seg::Curve { c1, c2, to } = segs[2] else {
        panic!("谷底是一段贝塞尔：{:?}", segs[2]);
    };
    assert!(same(c1, 117.33, 2.67), "C1 = P0 + κ·(顶点−P0)：{c1:?}");
    assert!(same(c2, 122.67, 2.67), "C2 同式：{c2:?}");
    assert!(same(to, 125.97, 5.97), "出谷的切点：{to:?}");

    // Up to the top right corner at (180, 60), which is rounded as well, then
    // straight down and back up-left to the last point.
    let Seg::Line(to) = segs[3] else {
        panic!("出谷是直线：{:?}", segs[3]);
    };
    assert!(same(to, 174.03, 54.03), "右上角的来路：{to:?}");
    let Seg::Curve { c1, c2, to } = segs[4] else {
        panic!("右上角也是一段贝塞尔：{:?}", segs[4]);
    };
    assert!(same(c1, 177.33, 57.33));
    assert!(same(c2, 180.0, 56.22));
    assert!(same(to, 180.0, 51.56), "切点在竖线上退 8.44：{to:?}");
    let Seg::Line(to) = segs[5] else {
        panic!("竖线：{:?}", segs[5]);
    };
    assert!(same(to, 180.0, 0.0), "右下角是尖的：{to:?}");
    let Seg::Line(to) = segs[6] else {
        panic!("最后一笔：{:?}", segs[6]);
    };
    assert!(same(to, 120.0, 60.0));
}

/// The zeros are load-bearing: the same polyline with four rounded corners has
/// two more arcs and two more segments.
#[test]
fn a_zero_is_a_sharp_corner() {
    let fig = ok(
        "draw line([0,0],[60,60],[120,0],[180,60],[180,0],[120,60], corner=[8.44, 8.44, 8.44, 8.44], stroke='#000000');",
    );
    let (_, segs, _) = paths(&fig)[0].clone();
    assert_eq!(segs.len(), 9, "四个角、五条直线");
    assert!(matches!(segs[1], Seg::Curve { .. }), "第一个角也圆了");
}

/// `:61-65`: two colours on one path, and only the last one wins, so the whole
/// polyline is blue and there is no arc anywhere — `corner` is not written.
#[test]
fn the_last_colour_wins() {
    let fig = ok(
        "draw line([0,0],[60,60],[120,0],[180,60],[180,0],[120,60], stroke='#0000ff');",
    );
    let all = paths(&fig);
    assert_eq!(all.len(), 1, "整条路径一句");
    let (_, segs, _) = all[0].clone();
    assert_eq!(segs.len(), 5, "四条边、五个顶点");
    assert!(
        segs.iter().all(|s| matches!(s, Seg::Line(_))),
        "一个角也不圆"
    );
    assert_eq!(stroke(&fig.items[0]).as_deref(), Some("#0000ff"));
}

/// `:70-74`: the manual's own "split up the path into several `\path`
/// commands" — three statements, each with its own colour, joining end to end.
#[test]
fn the_split_up_version_is_three_statements() {
    let fig = ok(
        "draw line([0,0],[60,60], stroke='#000000'); draw line([60,60],[120,0],[180,60], stroke='#ff0000'); draw line([180,60],[180,0],[120,60], stroke='#0000ff');",
    );
    assert_eq!(fig.items.len(), 3);
    let colours: Vec<_> = fig.items.iter().map(stroke).collect();
    assert_eq!(
        colours,
        vec![
            Some("#000000".to_string()),
            Some("#ff0000".to_string()),
            Some("#0000ff".to_string())
        ]
    );
    let all = paths(&fig);
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].1.len(), 1, "黑线只走一步");
    assert_eq!(all[1].1.len(), 2, "红线走两步");
    assert_eq!(all[2].1.len(), 2, "蓝线走两步");
    // The three statements meet at the corners of the polyline, as the manual's
    // three `\draw`s do.
    let Seg::Line(end) = all[0].1[0] else {
        panic!("黑线是一段直线");
    };
    assert!(same(end, 60.0, 60.0));
    assert!(same(all[1].0, 60.0, 60.0), "红线从黑线的末端起笔");
    let Seg::Line(end) = all[1].1[1] else {
        panic!("红线第二段是直线");
    };
    assert!(same(end, 180.0, 60.0));
    assert!(same(all[2].0, 180.0, 60.0), "蓝线接在红线的末端");
}
