//! A grid is a set of strokes: where they fall, which ways they run, and what a
//! grid cannot have.
//!
//! The phase gets the most attention here, because it is the one thing a reader
//! notices without being told: PGF pins every lattice to the statement's origin,
//! so a box whose corner is not a multiple of the step has no line along that
//! edge (`pgfcorepathconstruct.code.tex:1150-1156`). `phase("corner")` is this
//! dialect's other reading, for a data box.

use helixlang::{Figure, Item, compile};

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

/// The x of every vertical line and the y of every horizontal one, in order.
fn xs_ys(fig: &Figure) -> (Vec<f32>, Vec<f32>) {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for item in &fig.items {
        let Item::Line { pts, closed, .. } = item else {
            panic!("grid 只发线：{item:?}");
        };
        assert!(!closed);
        if pts[0].x == pts[1].x {
            xs.push(pts[0].x);
        } else {
            ys.push(pts[0].y);
        }
    }
    (xs, ys)
}

/// 相位在语句自己的原点上，和 PGF 一样：线落在 step 的整数倍处，框的角不是
/// 整数倍就压不上一条。70 与 510 都不是 40 的倍数，那边两条线因此没有。
#[test]
fn a_grid_is_phased_on_the_origin() {
    let fig = ok("draw grid([70, 40],[510, 420],40) | stroke('text');");
    let (xs, ys) = xs_ys(&fig);
    assert_eq!(
        xs,
        (0..11).map(|k| 80.0 + k as f32 * 40.0).collect::<Vec<_>>()
    );
    assert_eq!(xs.len(), 11, "80…480：70 与 510 都不是 40 的倍数");
    // 40 是 40 的倍数，下边因此压着一条；420 不是，上边没有。
    assert_eq!(ys.len(), 10, "40…400");
    assert_eq!(*ys.first().expect("ten"), 40.0);
    assert_eq!(*ys.last().expect("ten"), 400.0);
}

/// `phase("corner")` starts at the lower coordinate on each axis.
#[test]
fn corner_phase_pins_the_near_corner() {
    let fig = ok("draw grid([70, 40],[510, 420],40) | phase('corner');");
    let (xs, ys) = xs_ys(&fig);
    assert_eq!(*xs.first().expect("twelve"), 70.0);
    assert_eq!(xs.len(), 12, "70…510 每 40 一条");
    assert_eq!(
        xs,
        (0..12).map(|k| 70.0 + k as f32 * 40.0).collect::<Vec<_>>()
    );
    // 竖线的横坐标变了，横线的纵坐标还在原点上量：40 本来就是倍数。
    assert_eq!(ys.len(), 10);
    assert_eq!(*ys.first().expect("ten"), 40.0);
}

/// 框正好落在格子上的时候两种相位一样，这是选哪个都不会错的那种图。
#[test]
fn the_two_phases_agree_when_the_box_is_on_the_lattice() {
    let a = xs_ys(&ok("draw grid([0, 0],[120, 80],40);"));
    let b = xs_ys(&ok("draw grid([0, 0],[120, 80],40) | phase('corner');"));
    assert_eq!(a, b);
    assert_eq!(a.0, vec![0.0, 40.0, 80.0, 120.0]);
    assert_eq!(a.1, vec![0.0, 40.0, 80.0]);
}

/// 负的一边也照原点量：−60 到 60 每 40 落在 −40、0、40，不是 −60、−20、20。
/// PGF 用整数除法截断，商为负时正好是向上取整（`\divide` 向零截断）。
#[test]
fn a_box_left_of_the_origin_keeps_counting_from_it() {
    let fig = ok("draw grid([-60, -40],[60, 40],40);");
    let (xs, ys) = xs_ys(&fig);
    assert_eq!(xs, vec![-40.0, 0.0, 40.0]);
    assert_eq!(ys, vec![-40.0, 0.0, 40.0]);
}

/// 相位随组的平移走：语句自己的原点不是画布的原点，网格跟着它挪。
#[test]
fn the_phase_follows_the_statement_origin() {
    let fig = ok("draw group() | at([30, 30]) { draw grid([0, 0],[60, 60],20); }");
    let (xs, ys) = xs_ys(&fig);
    assert_eq!(xs, vec![30.0, 50.0, 70.0, 90.0]);
    assert_eq!(ys, vec![30.0, 50.0, 70.0, 90.0]);
}

/// The two entries of `step` control the axes independently.
#[test]
fn a_grid_takes_a_step_per_axis() {
    let fig = ok("draw grid([0, 0],[100, 100],[25, 50]) | stroke('text');");
    let vertical = fig
        .items
        .iter()
        .filter(|i| matches!(i, Item::Line { pts, .. } if pts[0].x == pts[1].x))
        .count();
    assert_eq!(vertical, 5, "0..100 每 25 一条");
    assert_eq!(fig.items.len(), 5 + 3, "横线 0、50、100");
    assert_eq!(
        xs_ys(&fig),
        xs_ys(&ok(
            "[25,50] as @delta; draw grid([0,0],[100,100],@delta) | stroke('text');"
        ))
    );
}

#[test]
fn grid_step_diagnostics_show_a_number_and_an_array() {
    let wanted = ["| step(40)", "| step([40,60])"];
    for source in [
        "draw grid([0,0],[100,100]);",
        "draw grid([0,0],[100,100],'wrong');",
    ] {
        let message = err(source);
        for spelling in wanted {
            assert!(message.contains(spelling), "{source}: {message}");
        }
    }
}

/// 一项写 0：那一向不画，另一向照旧。TikZ 的 `grid [ystep=0]` 是同一件事。
#[test]
fn a_grid_can_leave_one_direction_out() {
    let fig = ok("draw grid([0, 0],[100, 100],[25, 0]) | stroke('text');");
    assert_eq!(fig.items.len(), 5, "只有竖线：0、25、…、100");
    assert!(
        fig.items
            .iter()
            .all(|i| matches!(i, Item::Line { pts, .. } if pts[0].x == pts[1].x))
    );
    let fig = ok("draw grid([0, 0],[100, 100],[0, 50]) | stroke('text');");
    assert_eq!(fig.items.len(), 3, "只有横线：0、50、100");
    assert!(
        fig.items
            .iter()
            .all(|i| matches!(i, Item::Line { pts, .. } if pts[0].y == pts[1].y))
    );
}

#[test]
fn a_grid_refuses_a_step_that_draws_nothing() {
    assert!(err("draw grid([0,0],[100,100],0);").contains("`step`"));
    assert!(err("draw grid([0,0],[100,100],-5);").contains("cannot be negative"));
    assert!(err("draw grid([0,0],[100,100],[0,-5]);").contains("cannot be negative"));
    assert!(
        err("draw grid([0,0],[100,100],200);").contains("fits only 1 lines"),
        "step 比跨度还大"
    );
    // 相位在原点时，框里一条线都落不下也要报：120 到 160 之间没有 200 的倍数。
    assert!(
        err("draw grid([120, 0],[160, 100],200);").contains("fits only 0 lines"),
        "原点相位下一个格子都没跨过"
    );
    assert!(err("draw grid([0,0],[100,100],0.01);").contains("too dense"));
    assert!(
        err("draw grid([0,0],[10,0],5);").contains("span both x and y"),
        "重合的角点没有网格可画"
    );
}

#[test]
fn a_grid_refuses_a_phase_it_does_not_know() {
    let message = err("draw grid([0,0],[40,40],10) | phase('half');");
    assert!(message.contains("Unknown `phase('half')`"), "{message}");
    assert!(message.contains("origin"), "{message}");
    let message = err("draw grid([0,0],[40,40],10) | phase(20);");
    assert!(message.contains("requires one word"), "{message}");
}

/// A grid has no face or single path name, so face styles and `name` must fail
/// both directly and when they arrive through `style`.
#[test]
fn a_grid_has_no_face_and_no_name() {
    assert!(
        err("draw grid([0,0],[10,10],5) | fill('warm');")
            .contains("has no face to fill")
    );
    assert!(
        err("draw grid([0,0],[10,10],5) | fillrule('evenodd');")
            .contains("no face for `fillrule` to count")
    );
    assert!(
        err("options() | fillrule('evenodd') as @rule; draw grid([0,0],[10,10],5) | style(@rule);")
            .contains("no face for `fillrule` to count")
    );
    assert!(
        err("options() | fill('warm') as @face; draw grid([0,0],[10,10],5) | style(@face);")
            .contains("has no face to fill")
    );
    for key in [
        "| pattern('dots')",
        "| shading('axis')",
        "| shading('axis',30)",
    ] {
        assert!(
            err(&format!("draw grid([0,0],[10,10],5) {key};"))
                .contains("has no face to fill"),
            "{key}"
        );
        assert!(
            err(&format!(
                "options() {key} as @face; draw grid([0,0],[10,10],5) | style(@face);"
            ))
            .contains("has no face to fill"),
            "style {key}"
        );
    }
    assert!(err("draw grid([0,0],[10,10],5) | name('g');").contains("single path"));
    assert!(
        err("draw grid([0,0],[10,10],5) | arrow('end');")
            .contains("endpoints to draw an arrow")
    );
}

/// 转过的 group 里网格跟着转：先在局部算线再逐点过 `xf`，转出来仍是正网格。
#[test]
fn a_grid_in_a_turned_group_turns_with_it() {
    let fig = ok(
        "draw group() | at([100, 100]) | rotate(90) { draw grid([0, 0],[40, 40],40) | stroke('text'); }",
    );
    assert_eq!(fig.items.len(), 4, "2 竖 + 2 横");
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("第一条应当是线");
    };
    assert!(
        (pts[0].x - 100.0).abs() < 1e-3 && (pts[0].y - 100.0).abs() < 1e-3,
        "局部 [0,0] 落在 group 的原点：{:?}",
        pts[0]
    );
    assert!(
        (pts[1].x - 60.0).abs() < 1e-3 && (pts[1].y - 100.0).abs() < 1e-3,
        "局部 (0,40) 转 90° 后是左边 40：{:?}",
        pts[1]
    );
}

/// 命名点也可以：`unapply` 把它拉回局部，网格先在局部铺，再一条条映射出去，
/// 所以转过的网格仍是正网格。10° 下每条线长 40，两条边都一样长。
#[test]
fn a_grid_in_a_turned_group_takes_named_corners_too() {
    let fig = ok(
        "draw point([0,0],'o'); draw group() | at([0,0]) | rotate(10) { draw grid('o',[40,40],20); }",
    );
    let lines: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Line { pts, .. } => Some(pts.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 6, "20 的步长在 40 见方里是 3+3 条线");
    for pts in lines {
        let (a, b) = (pts[0], pts[pts.len() - 1]);
        let len = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
        assert!((len - 40.0).abs() < 1e-2, "每条线上的跨度仍是 40：{len}");
    }
}
