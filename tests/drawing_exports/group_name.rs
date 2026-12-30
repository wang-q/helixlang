//! `group(name="g")` registers the bounding box as a shape with anchors.
//!
//! 组自己不画墨，名字只出现在形状表里：盒子由组里图元的并集算，九个方位与角度
//! 按 `Shape` 的规则答。照 TikZ 的 `local bounding box`，盒子是纸面上的轴对齐
//! 矩形（`pgfmoduleshapes.code.tex:1147`），所以转过的组里 `north` 仍是纸上的上。
//!
//! Test anchors after scaling and rotation, nested groups, name collisions,
//! empty groups, fitted rectangles and arrows ending at group borders.

use helixlang::{Item, P, Place, Shape, compile};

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

/// The shape a name stands for.
fn shape(fig: &helixlang::Figure, name: &str) -> Shape {
    match fig.names.get(name) {
        Some(Place::Shape(s)) => *s,
        other => panic!("`{name}` 该是一个形状：{other:?}"),
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.02
}

fn same(p: P, x: f32, y: f32) -> bool {
    close(p.x, x) && close(p.y, y)
}

/// `anchor("panel","north_east")` reaches the corner of the union,
/// including the half-width of each stroke.
#[test]
fn a_group_name_is_the_box_around_its_items() {
    let fig = ok("draw group(name='panel') {
 draw rect([60, 180],[220, 236], stroke='text');
 draw rect([260, 120],[420, 236], stroke='text');
 }");
    let panel = shape(&fig, "panel");
    // 并集：x 从 60 到 420，y 从 120 到 236；描边再各外移 0.5。
    assert!(same(panel.center, 240.0, 178.0), "中心 {:?}", panel.center);
    assert!(
        same(panel.anchor("north_east").unwrap(), 420.5, 236.5),
        "右上角 {:?}",
        panel.anchor("north_east")
    );
    assert!(
        same(panel.anchor("south_west").unwrap(), 59.5, 119.5),
        "左下角"
    );
    assert!(
        same(panel.anchor("north").unwrap(), 240.0, 236.5),
        "上边中点"
    );
    assert!(same(panel.anchor("west").unwrap(), 59.5, 178.0), "左边中点");
}

#[test]
fn a_group_body_also_ends_its_statements_with_semicolons() {
    let missing = err("draw group(name='g') {\n  draw line([0, 0],[1, 1])\n}");
    assert!(missing.contains("Expected `;`"), "{missing}");
}

/// 组自己不画：图元只有里面那两条，盒子不进 `items`，也不改图的边界。
#[test]
fn a_named_group_draws_nothing_of_its_own() {
    let plain = ok("draw rect([60, 180],[220, 236], stroke='text');
 draw rect([260, 120],[420, 236], stroke='text');");
    let wrapped = ok("draw group(name='panel', at=[30, 40]) {
 draw rect([60, 180],[220, 236], stroke='text');
 draw rect([260, 120],[420, 236], stroke='text');
 }");
    assert_eq!(wrapped.items.len(), plain.items.len(), "组不添图元");
    let (a, b) = (wrapped.bounds, plain.bounds);
    assert!(close(a.min.x, b.min.x + 30.0), "平移只动坐标");
    assert!(close(a.max.y, b.max.y + 40.0));
}

#[test]
fn a_named_clipped_group_uses_the_clip_region_for_its_box() {
    let fig = ok(
        "draw rect([20, 30],[80, 70], name='window', stroke='none', fill='none');
 draw group(name='panel', clip='window') {
 draw rect([-100, -100],[200, 200], stroke='text');
 }",
    );
    let panel = shape(&fig, "panel");
    assert!(same(panel.anchor("south_west").unwrap(), 20.0, 30.0));
    assert!(same(panel.anchor("north_east").unwrap(), 80.0, 70.0));
}

/// Each miter projects the half-width of both edges onto the page axes.
#[test]
fn a_turned_group_is_measured_on_the_page() {
    let fig = ok("draw group(name='panel', at=[100, 100], rotate=30) {
 draw rect([0, 0],[40, 20], stroke='text');
 }");
    let panel = shape(&fig, "panel");
    let (cos, sin) = (30f32.to_radians().cos(), 30f32.to_radians().sin());
    let half = 0.5 * (cos + sin);
    assert!(
        close(panel.anchor("east").unwrap().x, 100.0 + 40.0 * cos + half),
        "最右 {:?}",
        panel.anchor("east")
    );
    assert!(
        close(
            panel.anchor("north").unwrap().y,
            100.0 + 40.0 * sin + 20.0 * cos + half
        ),
        "最高 {:?}",
        panel.anchor("north")
    );
    assert!(
        close(panel.anchor("west").unwrap().x, 100.0 - 20.0 * sin - half),
        "最左 {:?}",
        panel.anchor("west")
    );
    // 盒子是纸上的轴对齐矩形：`north_east` 的两个分量各自取到极值。
    let ne = panel.anchor("north_east").unwrap();
    assert!(
        close(ne.x, 100.0 + 40.0 * cos + half)
            && close(ne.y, 100.0 + 40.0 * sin + 20.0 * cos + half),
        "右上角 {ne:?}"
    );
}

/// `scale=2` doubles the box and `at` moves it. The stroke width stays fixed.
#[test]
fn a_scaled_group_scales_its_box() {
    let fig = ok("draw group(name='panel', at=[50, 50], scale=2) {
 draw rect([0, 0],[40, 20], stroke='text');
 }");
    let panel = shape(&fig, "panel");
    assert!(
        same(panel.anchor("south_west").unwrap(), 49.5, 49.5),
        "左下角 {:?}",
        panel.anchor("south_west")
    );
    assert!(
        same(panel.anchor("north_east").unwrap(), 130.5, 90.5),
        "右上角 {:?}",
        panel.anchor("north_east")
    );
}

/// Group transforms inherited from a style apply while forward names are
/// collected, as they do when the group is written.
#[test]
fn a_group_style_transforms_forward_names() {
    let fig = ok("options(at=[100, 40], rotate=90, scale=2) as @shifted;
 draw group(style=@shifted) { draw rect([0, 0],[20, 10], name='r', stroke='none', fill='none'); }
 draw line(anchor('r','east'),advance([10, 0]));");
    let shape = shape(&fig, "r");
    assert!(
        same(shape.center, 90.0, 60.0),
        "变换后的中心：{:?}",
        shape.center
    );
}

/// 组里再写组：内层匿名也一起算，内层自己有名就各算各的。
#[test]
fn an_inner_group_contributes_its_items_to_the_outer_box() {
    let fig = ok("draw group(name='outer') {
 draw rect([0, 0],[40, 20], stroke='text');
 draw group(at=[100, 0]) { draw rect([0, 0],[40, 20], stroke='text'); }
 }");
    let outer = shape(&fig, "outer");
    assert!(
        same(outer.anchor("east").unwrap(), 140.5, 10.0),
        "内层的框算在外面：{:?}",
        outer.anchor("east")
    );

    let nested = ok("draw group(name='outer') {
 draw rect([0, 0],[40, 20], stroke='text');
 draw group(name='inner', at=[100, 0]) { draw rect([0, 0],[40, 20], stroke='text'); }
 }");
    let inner = shape(&nested, "inner");
    assert!(same(inner.anchor("west").unwrap(), 99.5, 10.0), "内层自己");
    let outer = shape(&nested, "outer");
    assert!(same(outer.anchor("east").unwrap(), 140.5, 10.0), "外层一起");
}

/// The group participates in fitting and arrow clipping as a shape.
/// An explicit `anchor("panel","north")` already sits on its border.
#[test]
fn the_box_is_a_shape_other_statements_can_use() {
    let fig = ok("draw group(name='panel', at=[100, 100]) {
 draw rect([0, 0],[40, 20], stroke='text');
 }
 draw rect('panel', fit=true, pad=6, stroke='accent');
 draw line(anchor('panel','north'),advance([0, 40]), arrow=tip('Stealth'), stroke='text');");
    // `fit` 的框：盒子的边各外移 6，盒子的边是描边的外沿（99.5 … 140.5）。
    let Some(Item::Rect { min, max, .. }) = fig
        .items
        .iter()
        .rev()
        .find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("`rect fit` 该画成一个 Item::Rect：{:?}", fig.items);
    };
    assert!(close(min.x, 93.5) && close(min.y, 93.5), "{min:?}");
    assert!(close(max.x, 146.5) && close(max.y, 126.5), "{max:?}");
    // 箭头那一句从盒子的上边中点起笔。
    let Some(Item::Line { pts, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("`line` 该画成一条 Item::Line：{:?}", fig.items);
    };
    assert!(same(pts[0], 120.0, 120.5), "起笔在边上：{:?}", pts[0]);
}

/// 名字重了：与点、形状同一张表，第二个的位置上报。
#[test]
fn a_name_taken_twice_is_reported_on_the_second() {
    let msg = err("draw rect([0, 0],[40, 20], name='panel', stroke='text');
 draw group(name='panel') { draw rect([0, 0],[40, 20], stroke='text'); }");
    assert!(msg.contains("Name `panel` is already taken"), "{msg}");
    assert!(msg.contains("on line 1"), "{msg}");
}

/// A later group name must not leak backward from the probe into collection.
#[test]
fn a_group_name_is_not_available_above_its_group() {
    let msg = err("draw text(anchor('panel','north'),\"x\");
 draw group(name='panel') { draw rect([0, 0],[40, 20], stroke='text'); }");
    assert!(msg.contains("No point named `panel`"), "{msg}");
}

/// 空组：没有图元就没有盒子，名字要求一个形状。
#[test]
fn an_empty_group_has_no_box() {
    let msg = err("draw group(name='panel') { }");
    assert!(msg.contains("Nothing in the group has an extent"), "{msg}");
}

/// 只有不占地方的东西：不打点的 `point` 与 `meet` 都是零墨。
#[test]
fn a_group_of_marks_that_draw_nothing_has_no_box() {
    let msg = err("draw point([0, 0],'a');
 draw point([10, 10],'b');
 draw group(name='panel') { draw point([5, 5],'c'); }");
    assert!(msg.contains("Nothing in the group has an extent"), "{msg}");
}

/// `name` needs nonempty text.
#[test]
fn name_wants_a_word() {
    let msg = err("draw group(name=3) { draw rect([0, 0],[40, 20], stroke='text'); }");
    assert!(msg.contains("`name` requires nonempty text"), "{msg}");
}

#[test]
fn a_group_cannot_take_both_an_array_and_a_block() {
    let msg = err("draw group([0, 0]) { }");
    assert!(msg.contains("both an array and a drawing block"), "{msg}");
}

#[test]
fn only_the_last_style_transforms_forward_names() {
    let prefix =
        "options(rotate=0) as @first; options(at=[100,40], scale=2) as @ignored;
        draw line(anchor('r','center'),[50,50]);";
    let single = ok(&format!(
        "{prefix} draw group(style=@first) {{ draw rect([0,0],[20,10], name='r'); }}"
    ));
    let duplicate = ok(&format!(
        "{prefix} draw group(style=@ignored) | with(style=@first) {{ draw rect([0,0],[20,10], name='r'); }}"
    ));
    assert_eq!(
        helixlang::svg::to_svg(&single),
        helixlang::svg::to_svg(&duplicate)
    );
}

#[test]
fn nested_group_origins_are_transformed_once() {
    let nested = ok(
        "draw line(anchor('c','center'),[0,0]); draw group(at=[100,0]) { draw group(at=[10,0]) { draw circle([0,0],5, name='c'); } }",
    );
    let flat = ok(
        "draw line(anchor('c','center'),[0,0]); draw group(at=[110,0]) { draw circle([0,0],5, name='c'); }",
    );
    assert_eq!(
        helixlang::svg::to_svg(&nested),
        helixlang::svg::to_svg(&flat)
    );
    let named = ok(
        "draw point([30,40],'p'); draw group(at=[100,0], rotate=90, scale=2) { draw group(at='p') { draw circle([0,0],5, name='c'); } }",
    );
    assert!(same(shape(&named, "c").center, 30.0, 40.0));
}

#[test]
fn the_first_probe_can_start_without_any_resolved_positions() {
    let fig = ok("draw circle('a',2);
        draw group(name='g') { draw rect([0,0],[20,10]); }
        draw point(anchor('g','east'),'a');");
    let Item::Circle { center, .. } = fig.items[0] else {
        panic!()
    };
    assert!(same(center, 20.5, 5.));
    assert_eq!(fig.names["a"].at(), center);
}

#[test]
fn a_new_path_can_move_an_earlier_group_before_its_anchor_is_used() {
    let fig = ok("draw circle('q',2);
        draw group(name='g') { draw rect([0,0],[20,10]); }
        draw group(name='h') { draw circle(on_path('p',0.5),1); }
        draw point(anchor('g','east'),'a');
        draw line('a',[100,0],name='p');
        draw point(anchor('h','east'),'q');");
    let Item::Circle { center, .. } = fig.items[0] else {
        panic!()
    };
    assert!(same(center, 61.75, 2.5), "{center:?}");
    assert_eq!(center, shape(&fig, "h").anchor("east").unwrap());
}

#[test]
fn a_later_declaration_conflict_keeps_its_source_position() {
    let diags = compile(
        "draw group(name='g') { draw circle([0,0],2); }\ndraw point([1,1],'g');",
    )
    .unwrap_err();
    assert_eq!((diags[0].line, diags[0].col), (2, 1));
    assert!(diags[0].msg.contains("already taken by `group` on line 1"));
}
