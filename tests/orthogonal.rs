//! `-|` 与 `|-`：一条 `line` 里直着走到下一个点，中间拐一个直角。
//!
//! TikZ 的两个路径操作，`-|` 是"先横后竖"（`pgfmanual-en-tikz-paths.tex:282`），`|-`
//! 反过来（`:305`）。在这里它们写在两个坐标之间，说的是这一步怎么走，和 `sin` /
//! `cos` 占同一个位置。
//!
//! 守在这道门上的几条：两个方向各自拐在哪、几步连成横竖相间的折线、从形状出发先走哪条
//! 边、终点落在来路那一侧、本来就在一条直线上的步子不拆成两段、`+` 与 `++` 的起点、
//! 组的转向带着拐点转、`(名字, 0.5)` 落在拐角路径上、与 `sin` 同句、`close` 收口、
//! 以及几种写错各自说出来。

use helixlang::{Item, P, Seg, compile};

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

/// 图里那条拐过弯的线；形状在前，所以按类型找。
fn path(fig: &helixlang::Figure) -> (P, &[Seg]) {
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

/// `|-` 先竖：拐点留在起点的横坐标上，横的那一段在终点的高度上。
#[test]
fn a_vertical_first_step_turns_above_the_start() {
    let fig = ok("line [0, 0] vh [100, 60];");
    let (start, segs) = path(&fig);
    assert!(close(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 2, "一个拐弯两段：{segs:?}");
    assert!(close(line_to(&segs[0]), 0.0, 60.0), "先竖到终点的高度");
    assert!(close(line_to(&segs[1]), 100.0, 60.0), "再横到终点");
}

/// `-|` 先横：拐点留在起点的高度上。
#[test]
fn a_horizontal_first_step_turns_beside_the_start() {
    let fig = ok("line [0, 0] hv [100, 60];");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 2, "{segs:?}");
    assert!(close(line_to(&segs[0]), 100.0, 0.0), "先横到终点的横坐标");
    assert!(close(line_to(&segs[1]), 100.0, 60.0), "再竖到终点");
}

/// 连着拐：三步成横竖相间的一条折线，六段。
#[test]
fn three_turns_make_a_stair() {
    let fig = ok("line [0, 0] hv [60, 40] hv [120, 80] hv [180, 120];");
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

/// 从形状出发时，拐点在形状外面，所以起点被裁到这两条边里先走的那一条上：
/// `(r) -| …` 先横，起点就在东边。
#[test]
fn a_step_from_a_box_leaves_through_the_first_side() {
    let fig = ok("rect [40, 60] [120, 100] name=r;\nline 'r' hv [200, 140];");
    let (start, segs) = path(&fig);
    assert!(close(start, 120.0, 80.0), "起点在东边中点上：{start:?}");
    assert!(close(line_to(&segs[0]), 200.0, 80.0), "横到拐点");
    assert!(close(line_to(&segs[1]), 200.0, 140.0), "再竖到终点");
}

/// 终点也看走法：`-|` 是横着进来的，所以落在南边而不是中心。
#[test]
fn a_step_into_a_box_enters_on_the_side_it_comes_from() {
    let fig = ok("rect [200, 60] [280, 100] name=b;\nline [0, 0] hv 'b';");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 2, "{segs:?}");
    assert!(close(line_to(&segs[0]), 240.0, 0.0), "拐点在中心正下方");
    assert!(close(line_to(&segs[1]), 240.0, 60.0), "停在盒子的南边");
}

/// 两头本来就对齐的时候，拐点与终点重合，这一步是一条直的，不拆成两段。
#[test]
fn a_step_that_lines_up_stays_one_piece() {
    let fig = ok("line [0, 60] hv [100, 60];");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 1, "{segs:?}");
    assert!(close(line_to(&segs[0]), 100.0, 60.0), "{segs:?}");
}

/// 相对坐标照旧：`|- +(60, 40)` 的终点是 (60, 40)，拐点因此在 (0, 40)。
#[test]
fn a_relative_step_turns_from_where_it_stands() {
    let fig = ok("line [0, 0] vh relative([60, 40]);");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 2, "{segs:?}");
    assert!(close(line_to(&segs[0]), 0.0, 40.0), "拐点在原点的上方");
    assert!(close(line_to(&segs[1]), 60.0, 40.0), "{segs:?}");
}

/// 拐点用的是纸上的横与竖，不是组的横与竖：组转过 90°，`-|` 仍是先横后竖
/// （`tikz.code.tex:2881-2905` 拿 `\pgf@x` / `\pgf@y` 拼拐点，两个都是画布上的数）。
#[test]
fn a_turned_group_keeps_the_corner_on_the_page() {
    let fig = ok("group rotate=90 { line [0, 0] hv [100, 60]; }");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 2, "{segs:?}");
    // (100, 60) 转过 90° 落在 (-60, 100)；拐点取它的横坐标与原点的纵坐标。
    assert!(close(line_to(&segs[0]), -60.0, 0.0), "先横，仍在纸上横着");
    assert!(close(line_to(&segs[1]), -60.0, 100.0), "{segs:?}");
}

/// 拐过的线仍是一条路径：一半的长度落在横的那一段上。
#[test]
fn a_label_at_halfway_sits_on_the_turned_path() {
    let fig = ok("line [0, 0] hv [100, 60] name=l; point on_path('l',0.5) name=m;");
    let Some(place) = fig.names.get("m") else {
        panic!("点了名就该在名字表里：{:?}", fig.names.keys());
    };
    let pos = place.at();
    assert!(close(pos, 80.0, 0.0), "全长 160，一半落在横段上：{pos:?}");
}

/// 一条线里可以既有拐弯也有正弦：一步说一种走法，不冲突。
#[test]
fn a_turn_and_a_sine_share_one_line() {
    let fig = ok("line [0, 0] hv [100, 60] sine [200, 60];");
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
    let fig = ok("line [0, 0] hv [100, 60] close;");
    let (start, segs) = path(&fig);
    assert_eq!(segs.len(), 3, "{segs:?}");
    assert!(close(line_to(&segs[2]), start.x, start.y), "回到起点");
}

/// 拐点也进图的边界：一条 100×60 的折线不比这更大。
#[test]
fn the_bounds_take_the_corner_in() {
    let fig = ok("line [0, 0] hv [100, 60];");
    let (w, h) = fig.bounds.size();
    // 拐点在 (100, 0)，终点的横坐标与拐点相同，所以横竖都没有超出这个方框；
    // 外面那半个线宽照旧各让 0.5。
    assert!((w - 101.0).abs() < 1e-1, "宽：{w}");
    assert!((h - 61.0).abs() < 1e-1, "高：{h}");
}

/// 前面还没有点，就没有"这一步"。
#[test]
fn a_turn_needs_a_point_before_it() {
    let message = err("line hv [100, 60];");
    assert!(message.contains("has no preceding coordinate"), "{message}");
}

/// 一段只有一种走法。
#[test]
fn one_step_is_one_way_of_walking() {
    let message = err("line [0, 0] hv vh [100, 60];");
    assert!(
        message.contains("A path segment cannot use both"),
        "{message}"
    );
    let message = err("line [0, 0] sine hv [100, 60];");
    assert!(
        message.contains("A path segment cannot use both"),
        "{message}"
    );
}

/// 拐了弯要跟一个点，否则那一段没有终点。
#[test]
fn a_turn_needs_a_point_after_it() {
    let message = err("line [0, 0] hv;");
    assert!(
        message.contains("must be followed by a coordinate"),
        "{message}"
    );
}

/// 别的语句没有"这一步"。
#[test]
fn only_a_line_has_turns() {
    let message = err("curve [0, 0] hv [100, 0] [200, 0];");
    assert!(message.contains("Invalid syntax here"), "{message}");
    let message = err("rect [0, 0] [100, 100] hv;");
    assert!(message.contains("Unknown key `hv`"), "{message}");
}

/// `wave=` 沿两点连的直弦撒，拐过弯的那一段不是直的。
#[test]
fn a_wave_and_a_turn_are_one_too_many() {
    let message = err("line [0, 0] hv [100, 60] wave=[6, 20];");
    assert!(message.contains("wave"), "{message}");
    assert!(message.contains("hv"), "{message}");
}

/// `corner=` 一个数对一个写下的顶点，拐点不在坐标里，数不进去。
#[test]
fn a_corner_and_a_turn_are_one_too_many() {
    let message = err("line [0, 0] hv [100, 60] corner=12;");
    assert!(message.contains("corner"), "{message}");
    assert!(
        message.contains("cannot be in the same `line`"),
        "{message}"
    );
}
