//! Clip a group to a named region with `group() | clip("window")`.
//!
//! TikZ's `\clip` is a path drawn into the state, and everything after it in the
//! scope is cut by that path. A state that lives between statements is the one
//! thing this language does not have, so the same thought is said at a boundary:
//! a group is shown through a region. The top of a picture is one such boundary
//! too, and there it is a statement of its own — `clip "name";`, which lives in
//! `tests/page_clip.rs`. The region is a name either way — a shape or a path the
//! figure already has — because a region is a thing the drawing owns, not a
//! second way of describing it.
//!
//! What this file guards: the held items are held (and only once, in the mask),
//! the region reads the shape the name stands for including a turned one, the
//! figure counts the region geometry, and the three names that cannot be a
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
    let fig = ok(
        "draw rect([20, 20],[120, 80]) | name('frame') | stroke('none') | fill('none');
         draw group() | clip('frame') {
             draw line([0, 0],[160, 100]) | stroke('text');
             draw circle([60, 50],20) | fill('text');
         }",
    );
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
    let fig = ok(
        "draw circle([70, 60],40) | name('hole') | stroke('none') | fill('none');
         draw group() | clip('hole') { draw line([0, 0],[200, 120]) | stroke('text'); }",
    );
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
        "draw group() | rotate(90) { draw rect([0, 0],[100, 40]) | name('r') | stroke('none') | fill('none'); }
         draw group() | clip('r') { draw line([-20, -20],[120, 120]) | stroke('text'); }",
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

#[test]
fn ellipse_clip_regions_accept_quarter_turns_and_oblique_axes() {
    for (angle, expected) in [
        (0, (40.0, 20.0)),
        (90, (20.0, 40.0)),
        (180, (40.0, 20.0)),
        (270, (20.0, 40.0)),
    ] {
        for clipping in [
            "draw group() | clip('e') { draw circle([0, 0],100); }",
            "clip 'e'; draw circle([0, 0],100);",
        ] {
            let fig = ok(&format!(
                "draw group() | rotate({angle}) {{ draw ellipse([0, 0]) | size([80, 40]) | name('e') | stroke('none') | fill('none'); }} {clipping}"
            ));
            let region = fig
                .items
                .iter()
                .find_map(|item| match item {
                    Item::Clip { region, .. } => Some(region.as_ref()),
                    _ => None,
                })
                .expect("应该有裁切区域");
            let Item::Ellipse { rx, ry, .. } = region else {
                panic!("裁切区域应为椭圆：{region:?}");
            };
            assert!(
                (*rx - expected.0).abs() < 1e-3 && (*ry - expected.1).abs() < 1e-3,
                "角度 {angle}：{region:?}"
            );
        }
    }
    for angle in [30, 45, 120] {
        for clipping in [
            "draw group() | clip('e') { draw circle([0, 0],100); }",
            "clip 'e'; draw circle([0, 0],100);",
        ] {
            let fig = ok(&format!(
                "draw group() | rotate({angle}) {{ draw ellipse([0, 0]) | size([80, 40]) | name('e') | stroke('none') | fill('none'); }} {clipping}"
            ));
            assert_curve_clip(&fig, 4);
        }
    }
}

/// 图有多大看的是那个窗：窗里铺满的墨伸不出去，窗外那圈也不进来。PGF 在用掉一条
/// 路径当裁切时就停止计数（`pgfcorepathusage.code.tex:172`），所以这里是窗自己的
/// 几何，不是"窗与墨的交"。
#[test]
fn the_figure_uses_clip_region_geometry() {
    // 圆铺满整个区域还多出去一大圈：纸就是那个窗。窗比其他墨都大的那一头，
    // 见 `tests/page_clip.rs` 的 187 页那一例。
    let fig = ok(
        "draw rect([0, 0],[100, 100]) | name('frame') | stroke('none') | fill('none');
         draw group() | clip('frame') { draw circle([50, 50],200) | fill('text'); }",
    );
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
    let fig = ok(
        "draw line([10, 10],[90, 10],[90, 60]) | stroke('none') | name('wedge');
         draw group() | clip('wedge') { draw line([0, 0],[120, 90]) | stroke('text'); }",
    );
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
        "draw rect([0, 0],[100, 80]) | name('f') | stroke('none') | fill('none');
         draw group() | clip('f') { draw line([0, 0],[100, 80]) | stroke('text'); }",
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

/// Manual page 182 (`pgfmanual-en-tikz-actions.tex:887-899`) clips the diagonals
/// of a box to a circle and a triangle. The shapes keep their own paint. Each
/// following group draws the full diagonals inside the corresponding clip.
#[test]
fn a_shape_is_a_window_for_a_picture() {
    let fig = ok(
        "draw circle([60, 60],60) | fill(mix('#ffffff', '#0000ff', 0.1)) | stroke('#0000ff')
             | width('thick') | name('c');
         draw group() | clip('c') {
             draw line([0, 0],[120, 120]) | width(1.7);
             draw line([120, 0],[0, 120]) | width(1.7);
         }
         draw line([120, 0],[180, 120],[180, 0]) | fill(['#ff0000','#ffffff']) | stroke('#ff0000')
             | width('thick') | name('t');
         draw group() | clip('t') {
             draw line([120, 0],[180, 120]) | width(1.7);
             draw line([180, 0],[120, 120]) | width(1.7);
         }",
    );
    let regions: Vec<&Item> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Clip { region, .. } => Some(&**region),
            _ => None,
        })
        .collect();
    assert_eq!(regions.len(), 2, "两个形状各一个窗：{regions:?}");

    let Item::Circle { center, r, .. } = regions[0] else {
        panic!("第一个窗是圆：{:?}", regions[0]);
    };
    close(*center, P::new(60.0, 60.0));
    assert!((*r - 60.0).abs() < 1e-3, "半径该是 60，这里是 {r}");

    // 三角形是一只开着口的 `line`，收口由裁切自己加；盒子的角就是那两条对角线画的框。
    let Item::Line { pts, closed, .. } = regions[1] else {
        panic!("第二个窗是折线：{:?}", regions[1]);
    };
    assert!(closed, "区域是一个面，要收口");
    assert_eq!(
        pts,
        &vec![P::new(120.0, 0.0), P::new(180.0, 120.0), P::new(180.0, 0.0)]
    );

    // 纸的大小是那两个形状的墨，叉画到框角上也不把它撑大。
    let half = 1.6870072 / 2.0;
    assert!(
        (fig.bounds.min.x + half).abs() < 0.01
            && (fig.bounds.max.x - 180.0 - half).abs() < 0.01,
        "边界该收在两个形状上：{:?}",
        fig.bounds
    );
}

/// 三种名字当不了区域：一个点、不认识的名字、带圆弧的路径。
#[test]
fn three_names_that_cannot_be_a_region() {
    let message = err("draw point([10, 10],'p');
         draw group() | clip('p') { draw line([0, 0],[50, 50]) | stroke('text'); }");
    assert!(message.contains("is a point"), "{message}");

    let message = err(
        "draw group() | clip('nope') { draw line([0, 0],[50, 50]) | stroke('text'); }",
    );
    assert!(
        message.contains("No shape or path named `nope`"),
        "{message}"
    );

    let message =
        err("draw group() | clip(42) { draw line([0, 0],[50, 50]) | stroke('text'); }");
    assert!(message.contains("requires a name"), "{message}");
}

#[test]
fn a_clip_rejects_a_name_shared_by_a_place_and_a_path() {
    let message = err("draw rect([0, 0],[10, 10]) | name('x');
 draw line([20, 20],[30, 20],[30, 30],[20, 30]) | close() | name('x');
 draw group() | clip('x') { draw rect([-10, -10],[40, 40]) | fill('accent'); }");
    assert!(
        message.contains("is both a place name and a path name"),
        "{message}"
    );
}

#[test]
fn svg_clipping_uses_region_fillrule_even_without_region_ink() {
    let mut fig = ok(
        "draw paths() | fill('accent') | fillrule('evenodd') { draw circle([0,0],20); draw circle([0,0],10); };",
    );
    let mut region = fig.items.remove(0);
    if let Item::Path { style, .. } = &mut region {
        style.fill = None;
    }
    fig.items = vec![Item::Clip {
        region: Box::new(region),
        items: ok("draw rect([-30,-30],[30,30]) | fill('accent');").items,
    }];
    let output = svg::to_svg(&fig);
    let clip = output
        .split("<clipPath")
        .nth(1)
        .unwrap()
        .split("</clipPath>")
        .next()
        .unwrap();
    assert!(clip.contains("clip-rule=\"evenodd\""), "{clip}");
    let pdf = helixlang::pdf::to_pdf(&fig).unwrap();
    assert!(
        String::from_utf8_lossy(&pdf)
            .lines()
            .any(|line| line == "W*")
    );
}

#[test]
fn clipping_region_arrowheads_do_not_change_the_svg_window() {
    for source in [
        "draw line([0,0],[100,0],[100,100]) | arrow('end');",
        "draw curve([0,0],[50,0],[100,50],[100,100]) | arrow('end');",
        "draw spline([0,0],[50,50],[100,100]) | arrow('end');",
        "draw arc([0,0]) | r(100) | from(0) | to(90) | arrow('end');",
    ] {
        let mut fig = ok(source);
        let region = fig.items.remove(0);
        fig.items = vec![Item::Clip {
            region: Box::new(region),
            items: ok("draw rect([-10,-10],[120,120]) | fill('accent');").items,
        }];
        let mut plain = fig.clone();
        if let Item::Clip { region, .. } = &mut plain.items[0] {
            region.style_mut().unwrap().arrow = helixlang::Arrow::No;
        }
        assert_eq!(svg::to_svg(&fig), svg::to_svg(&plain), "{source}");
        assert_eq!(
            helixlang::pdf::to_pdf(&fig).unwrap(),
            helixlang::pdf::to_pdf(&plain).unwrap(),
            "{source}"
        );
    }
}

#[test]
fn named_clip_paths_keep_their_fill_rule_through_compilation() {
    for prefix in [
        "draw line([0,30],[18,-24],[-29,9],[29,9],[-18,-24]) | close() | name('hole') | fillrule('evenodd') | stroke('none');",
        "style odd= options() | fillrule('evenodd'); draw line([0,30],[18,-24],[-29,9],[29,9],[-18,-24]) | close() | name('hole') | style('odd') | stroke('none');",
        "bbox [[-40,-40],[40,40]]; draw line(anchor('ink','north'),[18,-24],[-29,9],[29,9],[-18,-24]) | close() | name('hole') | fillrule('evenodd') | stroke('none');",
    ] {
        for suffix in [
            "draw group() | clip('hole') { draw rect([-40,-40],[40,40]) | fill('accent'); }",
            "clip 'hole'; draw rect([-40,-40],[40,40]) | fill('accent');",
        ] {
            let fig = ok(&format!("{prefix} {suffix}"));
            let region = fig
                .items
                .iter()
                .find_map(|item| match item {
                    Item::Clip { region, .. } => Some(region),
                    _ => None,
                })
                .unwrap();
            assert_eq!(
                region.style().unwrap().fillrule,
                helixlang::ir::FillRule::EvenOdd
            );
            assert!(svg::to_svg(&fig).contains("clip-rule=\"evenodd\""));
        }
    }
}

#[test]
fn ink_after_a_clip_group_uses_the_region_for_every_child_count() {
    for count in 1..=3 {
        let body = "draw circle([1000,0],10) | fill('accent');".repeat(count);
        let fig = ok(&format!(
            "draw rect([0,0],[100,100]) | name('window') | stroke('none') | fill('none'); draw group() | clip('window') {{ {body} }} draw point(anchor('ink','center'),'seen');"
        ));
        let Some(helixlang::Place::Point(point)) = fig.names.get("seen") else {
            panic!("没有 ink 坐标");
        };
        close(*point, P::new(50.0, 50.0));
    }
}

#[test]
fn ink_inside_nested_clip_groups_and_after_exit_tracks_active_regions() {
    let fig = ok(
        "draw rect([0,0],[100,100]) | name('outer') | stroke('none') | fill('none');
         draw rect([20,20],[40,40]) | name('inner') | stroke('none') | fill('none');
         draw group() | clip('outer') {
             draw circle([1000,0],10);
             draw point(anchor('ink','center'),'inside');
             draw group() | clip('inner') {
                 draw circle([-1000,0],10);
                 draw point(anchor('ink','center'),'nested');
             }
             draw point(anchor('ink','center'),'restored');
         }
         draw circle([200,50],10) | stroke('none') | fill('accent');
         draw point(anchor('ink','center'),'after');",
    );
    for (name, expected) in [
        ("inside", P::new(50.0, 50.0)),
        ("nested", P::new(50.0, 50.0)),
        ("restored", P::new(50.0, 50.0)),
        ("after", P::new(105.0, 50.0)),
    ] {
        let Some(helixlang::Place::Point(point)) = fig.names.get(name) else {
            panic!("没有坐标 {name}");
        };
        close(*point, expected);
    }
}

fn assert_curve_clip(fig: &helixlang::Figure, count: usize) {
    let Some(Item::Clip { region, .. }) = fig.items.last() else {
        panic!("missing clip")
    };
    let Item::Path { subpaths, .. } = region.as_ref() else {
        panic!("missing path")
    };
    assert_eq!(subpaths.len(), 1);
    assert!(subpaths[0].closed);
    assert_eq!(subpaths[0].segs.len(), count);
    assert!(
        subpaths[0]
            .segs
            .iter()
            .all(|seg| matches!(seg, helixlang::Seg::Curve { .. }))
    );
}

#[test]
fn arc_windows_close_with_a_chord() {
    for clip in [
        "draw group() | clip('a') { draw line([0,0],[120,120]); }",
        "clip 'a'; draw line([0,0],[120,120]);",
    ] {
        let fig = ok(&format!(
            "draw arc([60,60]) | r(40) | from(0) | to(90) | name('a') | stroke('none'); {clip}"
        ));
        assert_curve_clip(&fig, 1);
    }
}
