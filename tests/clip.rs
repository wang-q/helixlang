//! Showing part of a group: `group clip=<名字>`.
//!
//! TikZ's `\clip` is a path drawn into the state, and everything after it in the
//! scope is cut by that path. A state that lives between statements is the one
//! thing this language does not have, so the same thought is said at the scope:
//! a group is shown through a region. The region is a name — a shape or a path
//! the figure already has — because a region is a thing the drawing owns, not a
//! second way of describing it.
//!
//! What this file guards: the held items are held (and only once, in the mask),
//! the region reads the shape the name stands for including a turned one, the
//! figure is as big as the visible part, and the three names that cannot be a
//! region say so.

use helixlang::{Bounds, Item, P, compile, svg};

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

fn draft(src: &str) -> String {
    svg::to_svg(&ok(src))
}

fn close(a: P, b: P) {
    assert!(
        (a.x - b.x).abs() < 1e-3 && (a.y - b.y).abs() < 1e-3,
        "({}, {}) 应该是 ({}, {})",
        a.x,
        a.y,
        b.x,
        b.y
    );
}

/// 组里的东西一个不少地进了裁切，而描在外面的是那个区域，不是它们。
#[test]
fn a_group_is_shown_through_its_region() {
    let fig = ok("rect (20, 20) (120, 80) name=frame stroke=none fill=none;
         group clip=frame {
             line (0, 0) (160, 100) stroke=text;
             circle (60, 50) r=20 fill=text;
         }");
    let mask = fig
        .items
        .iter()
        .find_map(|i| match i {
            Item::Clip { region, items } => Some((region, items)),
            _ => None,
        })
        .expect("应该有一个裁切");
    let (region, items) = mask;
    assert_eq!(items.len(), 2, "里面有两件东西：{items:?}");
    let Item::Line { pts, closed, .. } = &**region else {
        panic!("盒子该是四条边的线：{region:?}");
    };
    assert!(closed, "区域是一个面，要收口");
    assert_eq!(pts.len(), 4);
    // 名字是世界坐标，所以这个盒子就是画出来的那个盒子。
    close(pts[0], P::new(20.0, 20.0));
    close(pts[2], P::new(120.0, 80.0));
}

/// 圆是圆的：组只等比缩放，一个半径说得清。椭圆的一个半径说不清，所以它是
/// 自己的那种。
#[test]
fn a_circle_region_stays_a_circle() {
    let fig = ok("circle (70, 60) r=40 name=hole stroke=none fill=none;
         group clip=hole { line (0, 0) (200, 120) stroke=text; }");
    let region = fig
        .items
        .iter()
        .find_map(|i| match i {
            Item::Clip { region, .. } => Some(&**region),
            _ => None,
        })
        .expect("应该有一个裁切");
    let Item::Circle { center, r, .. } = region else {
        panic!("圆该是圆：{region:?}");
    };
    close(*center, P::new(70.0, 60.0));
    assert!((*r - 40.0).abs() < 1e-3, "半径该是 40，这里是 {r}");
}

/// 转过的组里，名的盒子也转过来了：区域的四个角因此不是那个直角盒子，而是它
/// 转过的样子。
#[test]
fn a_turned_box_region_is_the_box_that_was_drawn() {
    let fig = ok(
        "group rotate=90 { rect (0, 0) (100, 40) name=r stroke=none fill=none; }
         group clip=r { line (-20, -20) (120, 120) stroke=text; }",
    );
    let region = fig
        .items
        .iter()
        .find_map(|i| match i {
            Item::Clip { region, .. } => Some(&**region),
            _ => None,
        })
        .expect("应该有一个裁切");
    let Item::Line { pts, .. } = region else {
        panic!("盒子该是四条边的线：{region:?}");
    };
    // 转过 90°：盒子在纸上成了竖的，从 (0,0) 到 (0,100) 那一栏。
    let xs: Vec<f32> = pts.iter().map(|p| p.x).collect();
    let ys: Vec<f32> = pts.iter().map(|p| p.y).collect();
    let (x0, x1) = (
        xs.iter().cloned().fold(f32::MAX, f32::min),
        xs.iter().cloned().fold(f32::MIN, f32::max),
    );
    let (y0, y1) = (
        ys.iter().cloned().fold(f32::MAX, f32::min),
        ys.iter().cloned().fold(f32::MIN, f32::max),
    );
    assert!((x1 - x0 - 40.0).abs() < 1e-3, "转过来以后宽是 40：{pts:?}");
    assert!((y1 - y0 - 100.0).abs() < 1e-3, "高该是 100：{pts:?}");
}

/// 图有多大看的是看得见的部分：裁掉的那半边不算，区域自己也不算。
#[test]
fn the_figure_is_as_big_as_what_it_shows() {
    let fig = ok("rect (0, 0) (100, 100) name=frame stroke=none fill=none;
         group clip=frame { circle (300, 300) r=200 fill=text; }");
    let want = Bounds {
        min: P::new(0.0, 0.0),
        max: P::new(100.0, 100.0),
    };
    assert!(
        (fig.bounds.min.x - want.min.x).abs() < 1e-3
            && (fig.bounds.max.x - want.max.x).abs() < 1e-3
            && (fig.bounds.min.y - want.min.y).abs() < 1e-3
            && (fig.bounds.max.y - want.max.y).abs() < 1e-3,
        "边界该收在区域里：{:?}",
        fig.bounds
    );
}

/// 一条起了名字的线也能当区域，收口由裁切自己加。
#[test]
fn a_named_path_can_be_the_region() {
    let fig = ok("line (10, 10) (90, 10) (90, 60) stroke=none name=wedge;
         group clip=wedge { line (0, 0) (120, 90) stroke=text; }");
    let region = fig
        .items
        .iter()
        .find_map(|i| match i {
            Item::Clip { region, .. } => Some(&**region),
            _ => None,
        })
        .expect("应该有一个裁切");
    let Item::Line { pts, closed, .. } = region else {
        panic!("折线该还是折线：{region:?}");
    };
    assert!(closed, "区域是一个面，要收口");
    assert_eq!(
        pts,
        &vec![P::new(10.0, 10.0), P::new(90.0, 10.0), P::new(90.0, 60.0)]
    );
}

/// 区域写进 `<clipPath>`，组里那些图元包在 `<g clip-path>` 里：掩膜只在 `<defs>`
/// 里出现一次，不跟着正文明一遍。
#[test]
fn the_region_is_a_mask_and_the_group_is_wrapped() {
    let out = draft(
        "rect (0, 0) (100, 80) name=f stroke=none fill=none;
         group clip=f { line (0, 0) (100, 80) stroke=text; }",
    );
    assert_eq!(out.matches("<clipPath").count(), 1, "{out}");
    assert!(out.contains("clip-path=\"url(#clip1)\""), "{out}");
    assert_eq!(out.matches("<g ").count(), 1, "只该包一层：{out}");
    // 盒子在掩膜里画一遍，正文里不再画。
    assert_eq!(
        out.matches("M 0 -0 L 100 -0 L 100 -80 L 0 -80 Z").count(),
        1,
        "{out}"
    );
}

/// 三种名字当不了区域：一个点、不认识的名字、带圆弧的路径。
#[test]
fn three_names_that_cannot_be_a_region() {
    let message = err("point (10, 10) name=p;
         group clip=p { line (0, 0) (50, 50) stroke=text; }");
    assert!(message.contains("是一个点"), "{message}");

    let message = err("group clip=nope { line (0, 0) (50, 50) stroke=text; }");
    assert!(message.contains("没有叫 `nope`"), "{message}");

    let message = err("arc center=(60, 60) r=40 from=0 to=90 name=a stroke=none;
         group clip=a { line (0, 0) (120, 120) stroke=text; }");
    assert!(message.contains("圆弧"), "{message}");

    let message = err("group clip=42 { line (0, 0) (50, 50) stroke=text; }");
    assert!(message.contains("要一个名字"), "{message}");
}
