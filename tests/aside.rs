//! Placing a shape off another's edge (`docs/DESIGN.md`).
//!
//! TikZ's `below=of w1` is one of the two things the `positioning` library is
//! for: the gap is measured from border to border, so a shape that grows does
//! not push its neighbours away. The other is `node distance`, which is what a
//! bare `below` falls back to; here that is `spacing`, and a group keeps the
//! number written inside it.
//!
//! This file guards the measurement: the step starts at the edge, not the
//! centre; the default is one centimetre each way; one number at a corner is a
//! distance along the diagonal while a pair is one number per axis; and a
//! turned group turns the step with it, because the step is written in the
//! statement's own frame.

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
    let fig =
        ok("circle [100, 100] r=20 name=a;\ncircle beside('a','below',42) r=20 name=b;");
    let b = centre(&fig, "b");
    assert!((b.x - 100.0).abs() < 1e-3, "同一列：{b:?}");
    assert!((b.y - 38.0).abs() < 1e-3, "100 − 20 − 42 = 38：{b:?}");
}

/// No number means one centimetre, the figure's own `node distance`.
#[test]
fn the_default_step_is_one_centimetre() {
    let fig =
        ok("circle [100, 100] r=20 name=a;\ncircle beside('a','below') r=20 name=b;");
    let b = centre(&fig, "b");
    assert!((b.y - 20.0).abs() < 1e-3, "100 − 20 − 60 = 20：{b:?}");
}

/// One number is a distance along the way, so a corner splits it by `1/√2` on
/// each axis and the walk stays that long on the diagonal — TikZ's `node
/// distance` is the Euclidean distance, not the `L1` one
/// (`pgfmanual-en-tikz-shapes.tex:1330-1334`). Either order reads the same.
#[test]
fn a_corner_splits_one_number_along_the_diagonal() {
    let fig = ok("circle [100, 100] r=20 name=a;\n\
         circle beside('a','above left',30) r=5 name=b;\n\
         circle beside('a','left above',30) r=5 name=c;");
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

/// A written pair is one number per axis and is not split: `30, 20` walks 30
/// sideways and 20 up, which is `L1` and not what one number meant
/// (`tikzlibrarypositioning.code.tex:59-91`).
#[test]
fn a_corner_takes_a_pair_one_number_per_axis() {
    let fig = ok("circle [100, 100] r=20 name=a;\n\
                  circle beside('a','above left',[30, 20]) r=5 name=b;");
    let s = 20.0 * std::f32::consts::FRAC_1_SQRT_2;
    let b = centre(&fig, "b");
    assert!((b.x - (100.0 - s - 30.0)).abs() < 1e-3, "{b:?}");
    assert!((b.y - (100.0 + s + 20.0)).abs() < 1e-3, "{b:?}");
}

/// A side has one axis, so the second number of a pair would be written and
/// then never read. That is a mistake, not a fallback.
#[test]
fn a_pair_on_a_side_says_it_has_nowhere_to_go() {
    let message =
        err("circle [100, 100] r=20 name=a;\ncircle beside('a','below',[30, 20]) r=5;");
    assert!(
        message.contains("cannot take a pair of distances"),
        "{message}"
    );
}

/// A box is met on its side, so the gap is measured from the side and not from
/// the corner of a bounding circle.
#[test]
fn a_box_is_met_on_its_side() {
    let fig =
        ok("rect [0, 0] [100, 40] name=r;\ncircle beside('r','right',10) r=5 name=c;");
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
    let fig = ok("rect [0, 0] [70, 50] name=r;\n\
         point beside('r','right above',0) name=step;\n\
         point anchor('r','north_east') name=anchor;\n\
         circle beside('r','right above',40) r=5 name=c;");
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
    let fig = ok("group at=[100, 50] rotate=90 {\n\
                    rect [0, 0] size=[60, 40] name=r;\n\
                  }\n\
                  circle beside('r','right',10) r=5 name=c;");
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
    let fig = ok("group rotate=90 {\n\
                    circle [60, 60] r=10 name=p;\n\
                    circle beside('p','below',30) r=10 name=q;\n\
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
    let message = err("circle beside('ghost','below',20) r=5;");
    assert!(message.contains("ghost"), "{message}");
}

/// A named point works too — the phrase steps from the point itself, since
/// there is no edge to start from.
#[test]
fn a_point_steps_from_itself() {
    let fig = ok("point [100, 100] name=p;\ncircle beside('p','below',30) r=5 name=c;");
    let c = centre(&fig, "c");
    assert!((c.y - 70.0).abs() < 1e-3, "{c:?}");
}

/// An anchor already names a place, so the phrase is not a second way to say
/// the same thing — it still starts from the edge in that direction, which for
/// `west` is the same point `(a.west)` gives.
#[test]
fn a_cardinal_step_lands_where_the_anchor_does() {
    let fig = ok("circle [100, 100] r=20 name=a;\n\
         point anchor('a','west') name=w;\n\
         point beside('a','left',0) name=l;");
    assert_eq!(fig.names.get("w"), fig.names.get("l"));
}

/// The figure is still an `Item` list: a placed shape is a circle like any
/// other, and the step does not add a second thing to the picture.
#[test]
fn a_placed_shape_is_still_one_item() {
    let fig =
        ok("circle [100, 100] r=20 name=a;\ncircle beside('a','below',42) r=20 name=b;");
    let circles = fig
        .items
        .iter()
        .filter(|i| matches!(i, Item::Circle { .. }))
        .count();
    assert_eq!(circles, 2, "两个圆就是两条 Circle");
}

/// `spacing` moves the default a bare `below` walks, the way TikZ's
/// `node distance` does. It is written once and read by every statement after
/// it.
#[test]
fn spacing_moves_the_default_step() {
    let fig = ok("circle [100, 100] r=20 name=a;\n\
                  spacing 90;\n\
                  circle beside('a','below') r=5 name=b;");
    let b = centre(&fig, "b");
    assert!((b.y - (-10.0)).abs() < 1e-3, "100 − 20 − 90 = −10：{b:?}");
    let fig = ok("circle [100, 100] r=20 name=a;\n\
                  spacing [90, 30];\n\
                  circle beside('a','below') r=5 name=b;\n\
                  circle beside('a','right') r=5 name=c;");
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
        "circle [100, 100] r=20 name=a;\ncircle beside(anchor('a','center'),'above left') r=5 name=b;",
    );
    let b = centre(&fig, "b");
    assert!((b.x - 40.0).abs() < 1e-3, "100 − 60 = 40：{b:?}");
    assert!((b.y - 160.0).abs() < 1e-3, "100 + 60 = 160：{b:?}");
}

/// `spacing 60` is one number, so a corner splits it: the two centres are 60
/// apart along the diagonal, 42.4 on each axis. Writing the pair out — `60, 60`
/// — is the other reading, one centimetre each way, and the two are not the
/// same setting (`pgfmanual-en-tikz-shapes.tex:1601-1614`).
#[test]
fn one_spacing_number_is_a_distance_along_the_way() {
    let fig = ok("circle [100, 100] r=20 name=a;\n\
                  spacing 60;\n\
                  circle beside(anchor('a','center'),'above left') r=5 name=b;\n\
                  spacing [60, 60];\n\
                  circle beside(anchor('a','center'),'above right') r=5 name=c;");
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
    let fig = ok("circle [100, 100] r=20 name=a;\n\
                  spacing [90, 30];\n\
                  circle beside('a','below right') r=5 name=b;");
    let b = centre(&fig, "b");
    let s = 20.0 * std::f32::consts::FRAC_1_SQRT_2;
    assert!((b.x - (100.0 + s + 90.0)).abs() < 1e-3, "{b:?}");
    assert!((b.y - (100.0 - s - 30.0)).abs() < 1e-3, "{b:?}");
}

/// A written distance is not the default and is not touched by `spacing`.
#[test]
fn a_written_distance_ignores_spacing() {
    let fig = ok("circle [100, 100] r=20 name=a;\n\
                  spacing 200;\n\
                  circle beside('a','below',10) r=5 name=b;");
    let b = centre(&fig, "b");
    assert!((b.y - 70.0).abs() < 1e-3, "100 − 20 − 10 = 70：{b:?}");
}

/// `spacing` reaches the statements after it and no further back: the figure
/// reads top-down, and a setting is not a rewinding.
#[test]
fn spacing_does_not_reach_backwards() {
    let fig = ok("circle [100, 100] r=20 name=a;\n\
                  circle beside('a','below') r=5 name=before;\n\
                  spacing 200;\n\
                  circle beside('a','below') r=5 name=after;");
    let before = centre(&fig, "before");
    assert!((before.y - 20.0).abs() < 1e-3, "{before:?}");
    let after = centre(&fig, "after");
    assert!((after.y - (-120.0)).abs() < 1e-3, "{after:?}");
}

/// A `spacing` inside a group is that group's, like the transform written on
/// it: the statement after the block reads the old number again.
#[test]
fn a_group_keeps_its_own_spacing() {
    let fig = ok("circle [100, 100] r=20 name=a;\n\
                  group {\n\
                    spacing 200;\n\
                    circle beside('a','below') r=5 name=inside;\n\
                  }\n\
                  circle beside('a','below') r=5 name=outside;");
    let inside = centre(&fig, "inside");
    assert!((inside.y - (-120.0)).abs() < 1e-3, "{inside:?}");
    let outside = centre(&fig, "outside");
    assert!((outside.y - 20.0).abs() < 1e-3, "{outside:?}");
}

/// A negative spacing would walk the other way and overlap the shape it starts
/// from, which is what a different word is for.
#[test]
fn a_negative_spacing_says_so() {
    let message = err("spacing -5;");
    assert!(
        message.contains("`spacing` cannot be negative"),
        "{message}"
    );
    let message = err("spacing [10, -5];");
    assert!(
        message.contains("`spacing` cannot be negative"),
        "{message}"
    );
}

/// A written placement distance has the same nonnegative rule as `spacing`.
#[test]
fn negative_written_distances_are_rejected() {
    for source in [
        "circle [0, 0] r=20 name=a; circle beside('a','below',-5) r=5;",
        "circle [0, 0] r=20 name=a; circle beside('a','below',-1) r=5;",
        "circle [0, 0] r=20 name=a; circle beside('a','below left',[10, -5]) r=5;",
    ] {
        let message = err(source);
        assert!(message.contains("distance cannot be negative"), "{message}");
    }
}

/// A placement written inside a key (`group at=`, `style at=`) still walks the
/// active `spacing` when it leaves the distance out.
#[test]
fn a_placement_in_a_key_uses_the_active_spacing() {
    let group = ok("spacing 20;\npoint [50, 50] name=a;\n\
         group at=beside('a','below') {\n  circle [0, 0] r=5 name=b;\n}");
    let b = centre(&group, "b");
    assert!((b.x - 50.0).abs() < 1e-3, "同一列：{b:?}");
    assert!((b.y - 30.0).abs() < 1e-3, "50 − 20 = 30：{b:?}");

    let styled = ok("spacing 20;\npoint [50, 50] name=a;\n\
         style s=at=beside('a','below');\n\
         group style=s {\n  circle [0, 0] r=5 name=b;\n}");
    let b = centre(&styled, "b");
    assert!((b.x - 50.0).abs() < 1e-3, "同一列：{b:?}");
    assert!((b.y - 30.0).abs() < 1e-3, "50 − 20 = 30：{b:?}");
}

/// A dot before the direction word names the anchor the step starts on, which
/// is how TikZ's `on grid` reads: the two centres are the ones a distance
/// apart, not the two borders
/// (`tikzlibrarypositioning.code.tex:98-110`). The distance is written the same
/// way, so `42` is still one number for both axes.
#[test]
fn a_written_anchor_starts_the_step_there() {
    let fig = ok(
        "circle [100, 100] r=20 name=a;\ncircle beside(anchor('a','center'),'below',42) r=20 name=b;",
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
        "circle [100, 100] r=20 name=a;\ncircle beside(anchor('a','center'),'below') r=20 name=b;",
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
        "circle [100, 100] r=20 name=a;\ncircle beside(anchor('a','center'),'above left',30) r=5 name=b;",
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
    let fig = ok("rect [0, 0] [70, 50] name=r;\n\
         point beside(anchor('r','north'),'above',0) name=n;\n\
         point beside('r','above',0) name=up;\n\
         point beside(anchor('r','north_east'),'right above',0) name=c;\n\
         point beside('r','right above',0) name=corner;");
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
    let fig = ok("group rotate=90 {\n\
                    circle [60, 60] r=10 name=p;\n\
                    circle beside(anchor('p','center'),'below',30) r=10 name=q;\n\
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
        "circle [100, 100] r=20 name=a;\ncircle beside(anchor('a','middle'),'below',42) r=5 name=b;",
    );
    assert!(message.contains("middle"), "{message}");
    assert!(message.contains("has no anchor"), "{message}");
}

/// A bare point has no anchors, so there is nothing for the dot to name.
#[test]
fn a_point_has_no_anchor_to_start_from() {
    let message = err(
        "point [100, 100] name=p;\ncircle beside(anchor('p','center'),'below',30) r=5;",
    );
    assert!(message.contains("is a point"), "{message}");
}

/// A chain of boxes hung on their centres stays one spacing apart however wide
/// the words make each box: the numbers a box would need are not written down.
#[test]
fn a_chain_of_centres_keeps_one_spacing() {
    let fig = ok("rect [0, 0] [80, 40] name=one;\n\
                  rect beside(anchor('one','center'),'below',70) size=[100, 30] name=two;\n\
                  rect beside(anchor('two','center'),'below',70) size=[60, 50] name=three;");
    let (one, two, three) = (
        centre(&fig, "one"),
        centre(&fig, "two"),
        centre(&fig, "three"),
    );
    assert!((two.y - (one.y - 70.0)).abs() < 1e-3, "{one:?} {two:?}");
    assert!((three.y - (two.y - 70.0)).abs() < 1e-3, "{two:?} {three:?}");
    assert!((two.x - one.x).abs() < 1e-3 && (three.x - one.x).abs() < 1e-3);
}
