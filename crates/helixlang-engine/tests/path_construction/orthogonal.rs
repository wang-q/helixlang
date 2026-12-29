//! Orthogonal paths with `hv` and `vh`. Their two legs correspond to
//! TikZ's `-|` and `|-` (`pgfmanual-en-tikz-paths.tex:282,305`).
//! Boundary clipping follows each end's actual direction. `on_path`
//! measures the combined length of both legs.

use helixlang_engine::{Item, P, Seg, compile};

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

/// 图里那条拐过弯的线；形状在前，所以按类型找。
fn path(fig: &helixlang_engine::Figure) -> (P, &[Seg]) {
    let Some(Item::Path { subpaths, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Path { .. }))
    else {
        panic!("拐过弯的线该画成 Item::Path：{:?}", fig.items);
    };
    let sub = &subpaths[0];
    (sub.start, &sub.segs)
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 1e-3 && (a.y - y).abs() < 1e-3
}

/// 直线段落到哪，`Seg::Line` 里写的就是那个点。
fn line_to(seg: &Seg) -> P {
    match *seg {
        Seg::Line(p) => p,
        Seg::Curve { .. } => panic!("这一步该是直线：{seg:?}"),
    }
}

/// `vh` reaches the target y before moving horizontally.
#[test]
fn a_vertical_first_step_turns_above_the_start() {
    let fig = ok("draw line([0, 0],vh([100, 60]));");
    let (start, segs) = path(&fig);
    assert!(close(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 2, "一个拐弯两段：{segs:?}");
    assert!(close(line_to(&segs[0]), 0.0, 60.0), "先竖到终点的高度");
    assert!(close(line_to(&segs[1]), 100.0, 60.0), "再横到终点");
}

/// `hv` reaches the target x before moving vertically.
#[test]
fn a_horizontal_first_step_turns_beside_the_start() {
    let fig = ok("draw line([0, 0],hv([100, 60]));");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 2, "{segs:?}");
    assert!(close(line_to(&segs[0]), 100.0, 0.0), "先横到终点的横坐标");
    assert!(close(line_to(&segs[1]), 100.0, 60.0), "再竖到终点");
}

/// 连着拐：三步成横竖相间的一条折线，六段。
#[test]
fn three_turns_make_a_stair() {
    let fig = ok("draw line([0, 0],hv([60, 40]),hv([120, 80]),hv([180, 120]));");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 6, "每个拐弯两段：{segs:?}");
    let want = [
        (60.0, 0.0),
        (60.0, 40.0),
        (120.0, 40.0),
        (120.0, 80.0),
        (180.0, 80.0),
        (180.0, 120.0),
    ];
    for (seg, (x, y)) in segs.iter().zip(want) {
        assert!(close(line_to(seg), x, y), "{seg:?} 该落在 ({x}, {y})");
    }
}

/// The first horizontal leg leaves the rectangle from the east.
#[test]
fn a_step_from_a_box_leaves_through_the_first_side() {
    let fig =
        ok("draw rect([40, 60],[120, 100], name='r');\ndraw line('r',hv([200, 140]));");
    let (start, segs) = path(&fig);
    assert!(close(start, 120.0, 80.0), "起点在东边中点上：{start:?}");
    assert!(close(line_to(&segs[0]), 200.0, 80.0), "横到拐点");
    assert!(close(line_to(&segs[1]), 200.0, 140.0), "再竖到终点");
}

/// The final vertical leg meets the destination at its south border.
#[test]
fn a_step_into_a_box_enters_on_the_side_it_comes_from() {
    let fig =
        ok("draw rect([200, 60],[280, 100], name='b');\ndraw line([0, 0],hv('b'));");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 2, "{segs:?}");
    assert!(close(line_to(&segs[0]), 240.0, 0.0), "拐点在中心正下方");
    assert!(close(line_to(&segs[1]), 240.0, 60.0), "停在盒子的南边");
}

/// 两头本来就对齐的时候，拐点与终点重合，这一步是一条直的，不拆成两段。
#[test]
fn a_step_that_lines_up_stays_one_piece() {
    let fig = ok("draw line([0, 60],hv([100, 60]));");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 1, "{segs:?}");
    assert!(close(line_to(&segs[0]), 100.0, 60.0), "{segs:?}");
}

/// `vh relative([60,40])` places the elbow at `[0,40]`.
#[test]
fn a_relative_step_turns_from_where_it_stands() {
    let fig = ok("draw line([0, 0],vh(relative([60, 40])));");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 2, "{segs:?}");
    assert!(close(line_to(&segs[0]), 0.0, 40.0), "拐点在原点的上方");
    assert!(close(line_to(&segs[1]), 60.0, 40.0), "{segs:?}");
}

/// `hv` follows the canvas axes even inside a rotated group.
#[test]
fn a_turned_group_keeps_the_corner_on_the_page() {
    let fig = ok("draw group(rotate=90) { draw line([0, 0],hv([100, 60])); }");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 2, "{segs:?}");
    // (100, 60) 转过 90° 落在 (-60, 100)；拐点取它的横坐标与原点的纵坐标。
    assert!(close(line_to(&segs[0]), -60.0, 0.0), "先横，仍在纸上横着");
    assert!(close(line_to(&segs[1]), -60.0, 100.0), "{segs:?}");
}

/// 拐过的线仍是一条路径：一半的长度落在横的那一段上。
#[test]
fn a_label_at_halfway_sits_on_the_turned_path() {
    let fig = ok(
        "draw line([0, 0],hv([100, 60]), name='l'); draw point(on_path('l',0.5),'m');",
    );
    let Some(place) = fig.names.get("m") else {
        panic!("点了名就该在名字表里：{:?}", fig.names.keys());
    };
    let pos = place.at();
    assert!(close(pos, 80.0, 0.0), "全长 160，一半落在横段上：{pos:?}");
}

/// 一条线里可以既有拐弯也有正弦：一步说一种走法，不冲突。
#[test]
fn a_turn_and_a_sine_share_one_line() {
    let fig = ok("draw line([0, 0],hv([100, 60]),sine([200, 60]));");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 3, "{segs:?}");
    assert!(close(line_to(&segs[0]), 100.0, 0.0), "{segs:?}");
    assert!(close(line_to(&segs[1]), 100.0, 60.0), "{segs:?}");
    let Seg::Curve { to, .. } = segs[2] else {
        panic!("第三段是正弦：{:?}", segs[2]);
    };
    assert!(close(to, 200.0, 60.0), "{to:?}");
}

/// `close` 收口时最后一段是直的，从终点回到起点。
#[test]
fn a_closed_turn_comes_back_straight() {
    let fig = ok("draw line([0, 0],hv([100, 60]), close=true);");
    let (start, segs) = path(&fig);
    assert_eq!(segs.len(), 3, "{segs:?}");
    assert!(close(line_to(&segs[2]), start.x, start.y), "回到起点");
}

/// 拐点也进图的边界：一条 100×60 的折线不比这更大。
#[test]
fn the_bounds_take_the_corner_in() {
    let fig = ok("draw line([0, 0],hv([100, 60]));");
    let (w, h) = fig.bounds.size();
    // 拐点在 (100, 0)，终点的横坐标与拐点相同，所以横竖都没有超出这个方框；
    // 外面那半个线宽照旧各让 0.5。
    assert!((w - 101.0).abs() < 1e-1, "宽：{w}");
    assert!((h - 61.0).abs() < 1e-1, "高：{h}");
}

/// 前面还没有点，就没有"这一步"。
#[test]
fn a_turn_needs_a_point_before_it() {
    let message = err("draw line(hv([100, 60]));");
    assert!(message.contains("has no preceding coordinate"), "{message}");
}

/// 一段只有一种走法。
#[test]
fn one_step_is_one_way_of_walking() {
    let message = err("draw line([0,0],hv(vh([100,60])));");
    assert!(
        message.contains("A path segment cannot use both"),
        "{message}"
    );
    let message = err("draw line([0,0],sine(hv([100,60])));");
    assert!(
        message.contains("A path segment cannot use both"),
        "{message}"
    );
}

/// 拐了弯要跟一个点，否则那一段没有终点。
#[test]
fn a_turn_needs_a_point_after_it() {
    let message = err("draw line([0,0],hv());");
    assert!(
        message.contains("Arity") && message.contains("hv"),
        "{message}"
    );
}

/// 别的语句没有"这一步"。
#[test]
fn only_a_line_has_turns() {
    let message = err("draw curve([0,0],hv([100,0]),[150,50],[200,0]);");
    assert!(
        message.contains("`hv` can be used only in `line`"),
        "{message}"
    );
    let message = err("draw rect([0,0],hv([100,100]));");
    assert!(
        message.contains("point") || message.contains("number"),
        "{message}"
    );
}

/// `wave` requires a straight chord. An orthogonal step bends along the way.
#[test]
fn a_wave_and_a_turn_are_one_too_many() {
    let message = err("draw line([0, 0],hv([100, 60]), wave=[6, 20]);");
    assert!(message.contains("wave"), "{message}");
    assert!(message.contains("hv"), "{message}");
}

/// `corner` indexes written vertices. The elbow of an orthogonal step is implicit.
#[test]
fn a_corner_and_a_turn_are_one_too_many() {
    let message = err("draw line([0, 0],hv([100, 60]), corner=12);");
    assert!(message.contains("corner"), "{message}");
    assert!(
        message.contains("cannot be in the same `line`"),
        "{message}"
    );
}
