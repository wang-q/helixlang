//! `beside` measures from a shape's boundary or an explicit anchor to the
//! new point. For circles the new point is the center. The default distance
//! is one centimeter per axis, scoped to the current group. A scalar distance
//! at a corner is measured along the diagonal.

use helixlang::{Item, P, compile};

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

/// The centre of the circle a name is on.
fn centre(fig: &helixlang::Figure, name: &str) -> P {
    match fig.names.get(name) {
        Some(helixlang::Place::Shape(shape)) => shape.center,
        other => panic!("`{name}` 应该是一个形状，实际是 {other:?}"),
    }
}

/// A step of 42 below a circle of radius 20 leaves the centre 62 lower, not 42.
#[test]
fn the_step_starts_at_the_edge_not_the_centre() {
    let fig = ok(
        "draw circle([100, 100],20) | name('a');\ndraw circle(beside('a','below',42),20) | name('b');",
    );
    let b = centre(&fig, "b");
    assert!((b.x - 100.0).abs() < 1e-3, "同一列：{b:?}");
    assert!((b.y - 38.0).abs() < 1e-3, "100 − 20 − 42 = 38：{b:?}");
}

/// No number means one centimetre, the figure's own `node distance`.
#[test]
fn the_default_step_is_one_centimetre() {
    let fig = ok(
        "draw circle([100, 100],20) | name('a');\ndraw circle(beside('a','below'),20) | name('b');",
    );
    let b = centre(&fig, "b");
    assert!((b.y - 20.0).abs() < 1e-3, "100 − 20 − 60 = 20：{b:?}");
}

/// One number is a distance along the way, so a corner splits it by `1/√2` on
/// each axis and the walk stays that long on the diagonal — TikZ's `node
/// distance` is the Euclidean distance, not the `L1` one
/// (`pgfmanual-en-tikz-shapes.tex:1330-1334`). Either order reads the same.
#[test]
fn a_corner_splits_one_number_along_the_diagonal() {
    let fig = ok("draw circle([100, 100],20) | name('a');
 draw circle(beside('a','above left',30),5) | name('b');
 draw circle(beside('a','left above',30),5) | name('c');");
    // 圆没有角：`above left` 从 135° 的弧上起步，再沿斜边走 30。
    let s = 20.0 * std::f32::consts::FRAC_1_SQRT_2;
    let c = 30.0 * std::f32::consts::FRAC_1_SQRT_2;
    let b = centre(&fig, "b");
    assert!((b.x - (100.0 - s - c)).abs() < 1e-3, "{b:?}");
    assert!((b.y - (100.0 + s + c)).abs() < 1e-3, "{b:?}");
    let c = centre(&fig, "c");
    assert!(
        (c.x - b.x).abs() < 1e-3 && (c.y - b.y).abs() < 1e-3,
        "{c:?}"
    );
}

/// A written pair is one number per axis and is not split: `[30,20]` walks 30
/// sideways and 20 up, which is `L1` and not what one number meant
/// (`tikzlibrarypositioning.code.tex:59-91`).
#[test]
fn a_corner_takes_a_pair_one_number_per_axis() {
    let fig = ok("draw circle([100, 100],20) | name('a');
 draw circle(beside('a','above left',[30, 20]),5) | name('b');");
    let s = 20.0 * std::f32::consts::FRAC_1_SQRT_2;
    let b = centre(&fig, "b");
    assert!((b.x - (100.0 - s - 30.0)).abs() < 1e-3, "{b:?}");
    assert!((b.y - (100.0 + s + 20.0)).abs() < 1e-3, "{b:?}");
}

/// A side has one axis, so the second number of a pair would be written and
/// then never read. That is a mistake, not a fallback.
#[test]
fn a_pair_on_a_side_says_it_has_nowhere_to_go() {
    let message = err(
        "draw circle([100, 100],20) | name('a');\ndraw circle(beside('a','below',[30, 20]),5);",
    );
    assert!(
        message.contains("cannot take a pair of distances"),
        "{message}"
    );
}

/// A box is met on its side, so the gap is measured from the side and not from
/// the corner of a bounding circle.
#[test]
fn a_box_is_met_on_its_side() {
    let fig = ok(
        "draw rect([0, 0],[100, 40]) | name('r');\ndraw circle(beside('r','right',10),5) | name('c');",
    );
    let c = centre(&fig, "c");
    assert!((c.x - 110.0).abs() < 1e-3, "100 + 10 = 110：{c:?}");
    assert!((c.y - 20.0).abs() < 1e-3, "沿中线的右端：{c:?}");
}

/// Two words name a corner, and on a box the corner is a place of its own: a
/// 70×50 box has its 45° ray leaving the top side ten pixels left of the corner,
/// which is not where `north_east` is. Both spellings have to give one point,
/// and the number after them is split along the diagonal.
#[test]
fn a_pair_of_words_meets_a_box_at_its_corner() {
    let fig = ok("draw rect([0, 0],[70, 50]) | name('r');
 draw point(beside('r','right above',0),'step');
 draw point(anchor('r','north_east'),'anchor');
 draw circle(beside('r','right above',40),5) | name('c');");
    assert_eq!(
        fig.names.get("step"),
        fig.names.get("anchor"),
        "`right above 0` 与 `.north_east` 该是同一个点"
    );
    // 起步在盒角 (70, 50)，再沿斜边走 40：每根轴 40/√2。
    let c = centre(&fig, "c");
    let each = 40.0 * std::f32::consts::FRAC_1_SQRT_2;
    assert!((c.x - (70.0 + each)).abs() < 1e-3, "70 + 28.28：{c:?}");
    assert!((c.y - (50.0 + each)).abs() < 1e-3, "50 + 28.28：{c:?}");
}

/// A box written inside a turned group still has four sides: `right` from
/// outside must not land on a corner just because the box's axis vector is a
/// hair off zero after the turn.
#[test]
fn a_turned_box_is_still_met_on_its_side() {
    let fig = ok("draw group() | at([100, 50]) | rotate(90) {
 draw rect([0, 0]) | size([60, 40]) | name('r');
 }
 draw circle(beside('r','right',10),5) | name('c');");
    let c = centre(&fig, "c");
    assert!(
        (c.x - 130.0).abs() < 1e-3,
        "转过之后半宽 20，右侧在 120：{c:?}"
    );
    assert!((c.y - 50.0).abs() < 1e-3, "沿中线：{c:?}");
}

/// In a turned group the step is written in the group's frame, so `below`
/// points down the page turned with it. A quarter turn takes `(0, −1)` to
/// `(1, 0)`.
#[test]
fn a_turned_group_turns_the_step() {
    let fig = ok("draw group() | rotate(90) {
 draw circle([60, 60],10) | name('p');
 draw circle(beside('p','below',30),10) | name('q');
 }");
    let q = centre(&fig, "q");
    assert!(
        (q.x + 20.0).abs() < 1e-3,
        "局部 [60, 20] 转过 90° 落在 x = −20：{q:?}"
    );
    assert!((q.y - 60.0).abs() < 1e-3, "{q:?}");
}

/// The one thing the phrase cannot do is guess: a name that is not there says
/// so, with the name in it.
#[test]
fn a_name_that_is_not_there_says_so() {
    let message = err("draw circle(beside('ghost','below',20),5);");
    assert!(message.contains("ghost"), "{message}");
}

/// A named point works too — the phrase steps from the point itself, since
/// there is no edge to start from.
#[test]
fn a_point_steps_from_itself() {
    let fig = ok(
        "draw point([100, 100],'p');\ndraw circle(beside('p','below',30),5) | name('c');",
    );
    let c = centre(&fig, "c");
    assert!((c.y - 70.0).abs() < 1e-3, "{c:?}");
}

/// `beside("a","left",0)` lands on `anchor("a","west")`.
#[test]
fn a_cardinal_step_lands_where_the_anchor_does() {
    let fig = ok("draw circle([100, 100],20) | name('a');
 draw point(anchor('a','west'),'w');
 draw point(beside('a','left',0),'l');");
    assert_eq!(fig.names.get("w"), fig.names.get("l"));
}

/// The figure is still an `Item` list: a placed shape is a circle like any
/// other, and the step does not add a second thing to the picture.
#[test]
fn a_placed_shape_is_still_one_item() {
    let fig = ok(
        "draw circle([100, 100],20) | name('a');\ndraw circle(beside('a','below',42),20) | name('b');",
    );
    let circles = fig
        .items
        .iter()
        .filter(|i| matches!(i, Item::Circle { .. }))
        .count();
    assert_eq!(circles, 2, "两个圆就是两条 Circle");
}

#[test]
fn the_group_origin_uses_the_parent_step_and_its_children_use_their_own() {
    let fig = ok("draw point([5,7],'p');
        draw group() | spacing([30,40]) {
            draw group() | at(beside('p','right')) | spacing([2,3]) {
                draw circle([0,0],1) | name('origin');
                draw group([circle(beside('origin','above'),1) | name('top')]);
            }
            draw circle(beside('p','above'),1) | name('sibling');
        }
        draw circle(beside('p','right'),1) | name('outside');");
    for (name, x, y) in [
        ("origin", 35., 7.),
        ("top", 35., 11.),
        ("sibling", 5., 47.),
        ("outside", 65., 7.),
    ] {
        assert_eq!(centre(&fig, name), P { x, y }, "{name}");
    }
}

#[test]
fn a_bound_group_resolves_each_placement_against_the_selected_defaults() {
    let fig = ok("beside('p','above right') as @pos;
        group([circle(@pos,1)]) as @mark;
        options() | spacing([7,8]) as @base;
        options() | style(@base) as @s;
        draw @mark | style(@s);
        draw @mark | spacing(3) | spacing([0,4]) | style(@s);
        each [10,20] as @n { draw spacing(@mark,[@n,2]); }
        draw @mark;
        draw point([0,0],'p');");
    let centres: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Circle { center, .. } => Some((center.x, center.y)),
            _ => None,
        })
        .collect();
    assert_eq!(
        centres,
        [(7., 8.), (0., 4.), (10., 2.), (20., 2.), (60., 60.)]
    );
}

#[test]
fn spacing_is_a_group_option_and_keeps_expression_syntax() {
    for source in ["spacing 8;", "each [] as @n { spacing @n; }"] {
        let message = err(source);
        assert!(message.contains("Unknown statement `spacing`"), "{message}");
    }
    for source in [
        "draw circle([0,0],2) | spacing(8);",
        "draw circle([0,0],2) | style(options() | spacing(8));",
        "draw paths() | spacing(8) { draw line([0,0],[2,2]); }",
        "draw group() | spacing('wide') { draw circle([0,0],1); }",
    ] {
        assert!(err(source).contains("spacing"), "{source}");
    }
    ok(
        "(spacing => @spacing + 1) as @f; draw group([circle([0,0],2)]) | spacing(@f(3));",
    );
}

/// `spacing` sets the default distance of a group, like TikZ's `node distance`.
#[test]
fn spacing_moves_the_default_step() {
    let fig = ok("draw circle([100, 100],20) | name('a');
 draw group() | spacing(90) {
  draw circle(beside('a','below'),5) | name('b');
 }");
    let b = centre(&fig, "b");
    assert!((b.y - (-10.0)).abs() < 1e-3, "100 − 20 − 90 = −10：{b:?}");
    let fig = ok("draw circle([100, 100],20) | name('a');
 draw group() | spacing([90, 30]) {
  draw circle(beside('a','below'),5) | name('b');
  draw circle(beside('a','right'),5) | name('c');
 }");
    let b = centre(&fig, "b");
    assert!((b.y - 50.0).abs() < 1e-3, "纵向读书写里的第二个数：{b:?}");
    let c = centre(&fig, "c");
    assert!((c.x - 210.0).abs() < 1e-3, "横向读第一个数：{c:?}");
    assert!((c.y - 100.0).abs() < 1e-3, "{c:?}");
}

/// The default `spacing` begins as a pair, so a bare corner walks a centimetre
/// each way — TikZ starts at `node distance=1cm and 1cm` too.
#[test]
fn the_default_corner_walks_a_centimetre_each_way() {
    let fig = ok(
        "draw circle([100, 100],20) | name('a');\ndraw circle(beside(anchor('a','center'),'above left'),5) | name('b');",
    );
    let b = centre(&fig, "b");
    assert!((b.x - 40.0).abs() < 1e-3, "100 − 60 = 40：{b:?}");
    assert!((b.y - 160.0).abs() < 1e-3, "100 + 60 = 160：{b:?}");
}

/// `spacing(60)` gives a diagonal walk of 60, or about 42.4 per axis.
/// `spacing([60,60])` gives 60 per axis
/// (`pgfmanual-en-tikz-shapes.tex:1601-1614`).
#[test]
fn one_spacing_number_is_a_distance_along_the_way() {
    let fig = ok("draw circle([100, 100],20) | name('a');
 draw group() | spacing(60) {
  draw circle(beside(anchor('a','center'),'above left'),5) | name('b');
 }
 draw group() | spacing([60, 60]) {
  draw circle(beside(anchor('a','center'),'above right'),5) | name('c');
 }");
    let each = 60.0 * std::f32::consts::FRAC_1_SQRT_2;
    let b = centre(&fig, "b");
    assert!((b.x - (100.0 - each)).abs() < 1e-3, "{b:?}");
    assert!((b.y - (100.0 + each)).abs() < 1e-3, "{b:?}");
    let c = centre(&fig, "c");
    assert!((c.x - 160.0).abs() < 1e-3, "100 + 60：{c:?}");
    assert!((c.y - 160.0).abs() < 1e-3, "100 + 60：{c:?}");
}

/// A corner reads both numbers: `below right` walks 30 down and 90 right, not
/// 90 both ways.
#[test]
fn a_corner_reads_both_numbers() {
    let fig = ok("draw circle([100, 100],20) | name('a');
 draw group() | spacing([90, 30]) {
  draw circle(beside('a','below right'),5) | name('b');
 }");
    let b = centre(&fig, "b");
    let s = 20.0 * std::f32::consts::FRAC_1_SQRT_2;
    assert!((b.x - (100.0 + s + 90.0)).abs() < 1e-3, "{b:?}");
    assert!((b.y - (100.0 - s - 30.0)).abs() < 1e-3, "{b:?}");
}

/// A written distance is not the default and is not touched by `spacing`.
#[test]
fn a_written_distance_ignores_spacing() {
    let fig = ok("draw circle([100, 100],20) | name('a');
 draw group() | spacing(200) {
  draw circle(beside('a','below',10),5) | name('b');
 }");
    let b = centre(&fig, "b");
    assert!((b.y - 70.0).abs() < 1e-3, "100 − 20 − 10 = 70：{b:?}");
}

/// An earlier sibling keeps the outer distance.
#[test]
fn spacing_does_not_reach_backwards() {
    let fig = ok("draw circle([100, 100],20) | name('a');
 draw circle(beside('a','below'),5) | name('before');
 draw group() | spacing(200) {
  draw circle(beside('a','below'),5) | name('after');
 }");
    let before = centre(&fig, "before");
    assert!((before.y - 20.0).abs() < 1e-3, "{before:?}");
    let after = centre(&fig, "after");
    assert!((after.y - (-120.0)).abs() < 1e-3, "{after:?}");
}

/// Siblings after a group use the outer default.
#[test]
fn a_group_keeps_its_own_spacing() {
    let fig = ok("draw circle([100, 100],20) | name('a');
 draw group() | spacing(200) {
 draw circle(beside('a','below'),5) | name('inside');
 }
 draw circle(beside('a','below'),5) | name('outside');");
    let inside = centre(&fig, "inside");
    assert!((inside.y - (-120.0)).abs() < 1e-3, "{inside:?}");
    let outside = centre(&fig, "outside");
    assert!((outside.y - 20.0).abs() < 1e-3, "{outside:?}");
}

/// A negative spacing would walk the other way and overlap the shape it starts
/// from, which is what a different word is for.
#[test]
fn a_negative_spacing_says_so() {
    let message = err("group() | spacing(-5)");
    assert!(
        message.contains("`spacing` cannot be negative"),
        "{message}"
    );
    let message = err("options() | spacing([10,-5])");
    assert!(
        message.contains("`spacing` cannot be negative"),
        "{message}"
    );
}

/// A written placement distance has the same nonnegative rule as `spacing`.
#[test]
fn negative_written_distances_are_rejected() {
    for source in [
        "draw circle([0, 0],20) | name('a'); draw circle(beside('a','below',-5),5);",
        "draw circle([0, 0],20) | name('a'); draw circle(beside('a','below',-1),5);",
        "draw circle([0, 0],20) | name('a'); draw circle(beside('a','below left',[10, -5]),5);",
    ] {
        let message = err(source);
        assert!(message.contains("distance cannot be negative"), "{message}");
    }
}

/// `at` on a group or inside a style value uses the active `spacing` for omitted distances.
#[test]
fn a_placement_in_a_key_uses_the_active_spacing() {
    let group = ok("draw group() | spacing(20) {
 draw point([50, 50],'a');
 draw group() | at(beside('a','below')) {
  draw circle([0, 0],5) | name('b');
 }
}");
    let b = centre(&group, "b");
    assert!((b.x - 50.0).abs() < 1e-3, "同一列：{b:?}");
    assert!((b.y - 30.0).abs() < 1e-3, "50 − 20 = 30：{b:?}");

    let styled = ok("draw group() | spacing(20) {
 draw point([50, 50],'a');
 options() | at(beside('a','below')) as @s;
 draw group() | style(@s) {
  draw circle([0, 0],5) | name('b');
 }
}");
    let b = centre(&styled, "b");
    assert!((b.x - 50.0).abs() < 1e-3, "同一列：{b:?}");
    assert!((b.y - 30.0).abs() < 1e-3, "50 − 20 = 30：{b:?}");
}

/// `beside(anchor("a","center"),"below",60)` starts at the center
/// as in TikZ's `on grid` (`tikzlibrarypositioning.code.tex:98-110`).
#[test]
fn a_written_anchor_starts_the_step_there() {
    let fig = ok(
        "draw circle([100, 100],20) | name('a');\ndraw circle(beside(anchor('a','center'),'below',42),20) | name('b');",
    );
    let b = centre(&fig, "b");
    assert!((b.y - 58.0).abs() < 1e-3, "100 − 42 = 58：{b:?}");
    assert!((b.x - 100.0).abs() < 1e-3, "同一列：{b:?}");
}

/// The bare `spacing` number is the default for an anchored start too: the two
/// centres are one centimetre apart.
#[test]
fn the_default_step_starts_on_the_centre_too() {
    let fig = ok(
        "draw circle([100, 100],20) | name('a');\ndraw circle(beside(anchor('a','center'),'below'),20) | name('b');",
    );
    let b = centre(&fig, "b");
    assert!((b.y - 40.0).abs() < 1e-3, "100 − 60 = 40：{b:?}");
}

/// Two words from the centre walk both axes from that point — the centre is not
/// a corner of a box, so nothing is added for the half diagonals — and one
/// number still means the same distance along the way.
#[test]
fn a_corner_from_the_centre_walks_the_diagonal() {
    let fig = ok(
        "draw circle([100, 100],20) | name('a');\ndraw circle(beside(anchor('a','center'),'above left',30),5) | name('b');",
    );
    let b = centre(&fig, "b");
    let each = 30.0 * std::f32::consts::FRAC_1_SQRT_2;
    assert!((b.x - (100.0 - each)).abs() < 1e-3, "100 − 21.21：{b:?}");
    assert!((b.y - (100.0 + each)).abs() < 1e-3, "100 + 21.21：{b:?}");
}

/// A side or a corner written as the anchor is the same place the plain phrase
/// already starts from, so the new spelling adds a reading and not a second
/// answer for the old one.
#[test]
fn an_anchor_on_the_border_lands_where_the_plain_step_does() {
    let fig = ok("draw rect([0, 0],[70, 50]) | name('r');
 draw point(beside(anchor('r','north'),'above',0),'n');
 draw point(beside('r','above',0),'up');
 draw point(beside(anchor('r','north_east'),'right above',0),'c');
 draw point(beside('r','right above',0),'corner');");
    assert_eq!(
        fig.names.get("n"),
        fig.names.get("up"),
        "`north` 与 `above`"
    );
    assert_eq!(
        fig.names.get("c"),
        fig.names.get("corner"),
        "`north_east` 与 `right above`"
    );
}

/// The start is a world point, the step is still written in the statement's
/// frame: a quarter turn takes `(0, −1)` to `(1, 0)` whatever the start is.
#[test]
fn a_turned_group_turns_the_step_from_an_anchor() {
    let fig = ok("draw group() | rotate(90) {
 draw circle([60, 60],10) | name('p');
 draw circle(beside(anchor('p','center'),'below',30),10) | name('q');
 }");
    let q = centre(&fig, "q");
    assert!(
        (q.x + 30.0).abs() < 1e-3,
        "局部 (60, 30) 转过 90° 落在 −30：{q:?}"
    );
    assert!((q.y - 60.0).abs() < 1e-3, "{q:?}");
}

/// A word that is not an anchor is the same mistake here as on a coordinate of
/// its own, and the list of words is offered either way.
#[test]
fn a_word_that_is_not_an_anchor_says_so() {
    let message = err(
        "draw circle([100, 100],20) | name('a');\ndraw circle(beside(anchor('a','middle'),'below',42),5) | name('b');",
    );
    assert!(message.contains("middle"), "{message}");
    assert!(message.contains("has no anchor"), "{message}");
}

/// A bare point has no anchors, so there is nothing for the dot to name.
#[test]
fn a_point_has_no_anchor_to_start_from() {
    let message = err(
        "draw point([100, 100],'p');\ndraw circle(beside(anchor('p','center'),'below',30),5);",
    );
    assert!(message.contains("is a point"), "{message}");
}

/// A chain of boxes hung on their centres stays one spacing apart however wide
/// the words make each box: the numbers a box would need are not written down.
#[test]
fn a_chain_of_centres_keeps_one_spacing() {
    let fig = ok(
        "draw rect([0, 0],[80, 40]) | name('one');
 draw rect(beside(anchor('one','center'),'below',70)) | size([100, 30]) | name('two');
 draw rect(beside(anchor('two','center'),'below',70)) | size([60, 50]) | name('three');",
    );
    let (one, two, three) = (
        centre(&fig, "one"),
        centre(&fig, "two"),
        centre(&fig, "three"),
    );
    assert!((two.y - (one.y - 70.0)).abs() < 1e-3, "{one:?} {two:?}");
    assert!((three.y - (two.y - 70.0)).abs() < 1e-3, "{two:?} {three:?}");
    assert!((two.x - one.x).abs() < 1e-3 && (three.x - one.x).abs() < 1e-3);
}
