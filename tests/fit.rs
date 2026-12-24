//! A box whose geometry comes from somewhere else (`docs/DESIGN.md`).
//!
//! Two halves, one idea. `size=` hangs a box of a known size by one of its nine
//! points, so "the next box, 40 to the right of this one" is a coordinate and a
//! width rather than a hand-computed corner; `fit` wraps things that are already
//! drawn, so a frame around three boxes cannot be wrong when one of them moves.
//!
//! The keepers of this file are the edges of those two: `pad` is a length and
//! does not scale with the group, `fit` covers a turned shape's corners rather
//! than its edge midpoints, and `circle fit` takes the half diagonal because
//! that is the radius PGF's `circle` shape has.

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

/// The last axis-aligned box in the figure — the frame, when the things it
/// wraps are boxes too.
fn rect(fig: &helixlang::Figure) -> (P, P) {
    let Some(Item::Rect { min, max, .. }) = fig
        .items
        .iter()
        .rev()
        .find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("图里应该有一条 Item::Rect");
    };
    (*min, *max)
}

/// The one circle in the figure.
fn circle(fig: &helixlang::Figure) -> (P, f32) {
    let Some(Item::Circle { center, r, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Circle { .. }))
    else {
        panic!("图里应该有一条 Item::Circle");
    };
    (*center, *r)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.02
}

fn same(p: P, x: f32, y: f32) -> bool {
    close(p.x, x) && close(p.y, y)
}

/// The whole point of `size=`: the same box, said twice, is the same box.
#[test]
fn a_sized_box_is_the_box_its_two_corners_describe() {
    let corners = ok("draw rect([60, 180],[220, 236]) | stroke('text');");
    let sized = ok("draw rect([140, 208]) | size([160, 56]) | stroke('text');");
    let (a_min, a_max) = rect(&corners);
    let (b_min, b_max) = rect(&sized);
    assert_eq!((a_min, a_max), (b_min, b_max));
}

/// The nine words are the ones a shape's name takes, so `anchor=` reads like
/// `anchor("box","north")`.
#[test]
fn the_anchor_word_says_which_corner_hangs_on_the_point() {
    // A 160×56 box hung by (40, 10): `west` starts there and grows right,
    // `north` ends there and grows down, `center` straddles it.
    let cases = [
        ("west", (40.0, -18.0), (200.0, 38.0)),
        ("east", (-120.0, -18.0), (40.0, 38.0)),
        ("north", (-40.0, -46.0), (120.0, 10.0)),
        ("south", (-40.0, 10.0), (120.0, 66.0)),
        ("north_west", (40.0, -46.0), (200.0, 10.0)),
        ("south_east", (-120.0, 10.0), (40.0, 66.0)),
        ("center", (-40.0, -18.0), (120.0, 38.0)),
    ];
    for (word, want_min, want_max) in cases {
        let fig = ok(&format!(
            "draw rect([40, 10]) | size([160, 56]) | anchor('{word}') | stroke('text');"
        ));
        let (min, max) = rect(&fig);
        assert!(
            same(min, want_min.0, want_min.1),
            "`{word}` 的 min 是 {min:?}"
        );
        assert!(
            same(max, want_max.0, want_max.1),
            "`{word}` 的 max 是 {max:?}"
        );
    }
}

/// One number is a square, and the pair spelling says the same thing.
#[test]
fn one_size_number_is_a_square() {
    let one = ok("draw rect([0, 0]) | size(56) | stroke('text');");
    let pair = ok("draw rect([0, 0]) | size([56, 56]) | stroke('text');");
    assert_eq!(rect(&one), rect(&pair));
}

/// `fit` wraps what is there, not what the author computed: move a box and the
/// frame moves with it.
#[test]
fn a_fitted_frame_holds_the_things_it_names() {
    let fig = ok("draw rect([60, 180],[220, 236]) | name('load');
 draw rect([260, 120],[420, 236]) | name('clean');
 draw rect(['load','clean']) | fit() | stroke('text');");
    let (min, max) = rect(&fig);
    assert!(same(min, 60.0, 120.0), "左边与下边是最小值：{min:?}");
    assert!(same(max, 420.0, 236.0), "右边与上边是最大值：{max:?}");
}

/// TikZ takes the four edge midpoints; a turned shape's box through those cuts
/// its corners off, so this one takes the corners and accepts the extra room
/// (`docs/DESIGN.md`).
#[test]
fn a_fitted_frame_covers_a_turned_shape_to_its_corners() {
    // A 40×20 box at 30°: its corners reach 40·cos30 + 20·sin30 = 44.64 across
    // and the same down, while its edge midpoints only reach 40·cos30 = 34.64.
    let fig = ok(
        "draw group() | at([100, 100]) | rotate(30) { draw rect([0, 0],[40, 20]) | name('b'); }
 draw rect('b') | fit() | stroke('text');",
    );
    let (min, max) = rect(&fig);
    let (cos, sin) = (30f32.to_radians().cos(), 30f32.to_radians().sin());
    // Half the box across, corner to corner, against the 40 and 20 sides.
    let (want_w, want_h) = (
        2.0 * (20.0 * cos + 10.0 * sin),
        2.0 * (20.0 * sin + 10.0 * cos),
    );
    assert!(
        close(max.x - min.x, want_w),
        "宽是整个角跨度：{}",
        max.x - min.x
    );
    assert!(
        close(max.y - min.y, want_h),
        "高是整个角跨度：{}",
        max.y - min.y
    );
    // The four compass anchors would give 2·20·cos30 = 34.64 across, which is
    // the box that cuts the corners off.
    assert!(max.x - min.x > 34.64, "四方位锚点的框会切掉角");
}

/// A `fit` written inside a turned group hugs the shape along the group's own
/// axes: its corners must come back into that frame before they are boxed.
#[test]
fn a_fitted_frame_inside_a_turned_group_stays_on_the_shapes_corners() {
    let fig = ok("draw group() | at([100, 100]) | rotate(45) {
 draw rect([0, 0],[40, 20]) | name('r');
 draw rect('r') | fit() | name('f');
 draw line(anchor('f','west'),anchor('f','east'));
 }");
    let Some(Item::Line { pts, .. }) = fig
        .items
        .iter()
        .rev()
        .find(|item| matches!(item, Item::Line { .. }))
    else {
        panic!("图里应该有一条从框西边到东边的线");
    };
    let dx = pts[1].x - pts[0].x;
    let dy = pts[1].y - pts[0].y;
    assert!(
        close((dx * dx + dy * dy).sqrt(), 40.0),
        "框在组自己的轴上是 40 宽，旋转后长度也应是 40：{pts:?}"
    );
}

/// `pad` pushes the four sides out; a negative one pulls them in. Reversed is
/// not a small frame, it is a mistake.
#[test]
fn pad_grows_the_frame_and_a_negative_pad_shrinks_it() {
    let out = ok(
        "draw rect([0, 0],[100, 50]) | name('a');\ndraw rect('a') | fit() | pad(12) | stroke('text');",
    );
    let (min, max) = rect(&out);
    assert!(same(min, -12.0, -12.0), "{min:?}");
    assert!(same(max, 112.0, 62.0), "{max:?}");

    let inn = ok(
        "draw rect([0, 0],[100, 50]) | name('a');\ndraw rect('a') | fit() | pad(-8) | stroke('text');",
    );
    let (min, max) = rect(&inn);
    assert!(same(min, 8.0, 8.0), "{min:?}");
    assert!(same(max, 92.0, 42.0), "{max:?}");

    let message = err(
        "draw rect([0, 0],[100, 50]) | name('a');\ndraw rect('a') | fit() | pad(-30) | stroke('text');",
    );
    assert!(message.contains("shrinks the box inside out"), "{message}");
}

/// A `fit` item that is a coordinate is just a point, so a frame can hold a
/// shape's corner and a literal alike.
#[test]
fn a_fitted_frame_takes_points_as_well_as_shapes() {
    let fig = ok(
        "draw rect([0, 0],[10, 10]) | name('a');\ndraw rect(['a',[40, 30]]) | fit() | stroke('text');",
    );
    let (min, max) = rect(&fig);
    assert!(same(min, 0.0, 0.0), "{min:?}");
    assert!(same(max, 40.0, 30.0), "{max:?}");
}

/// PGF's `circle` shape takes the length of the box's radius vector: for a 30×40
/// box that is `hypot(30, 40)/2 = 25`, not 20 and not 15.
#[test]
fn a_fitted_circle_is_as_round_as_the_box_it_wraps() {
    let fig = ok("draw point([0, 0],'a');
draw point([30, 40],'b');
 draw circle(['a','b']) | fit() | stroke('text');");
    let (center, r) = circle(&fig);
    assert!(same(center, 15.0, 20.0), "圆心是盒子的中心：{center:?}");
    assert!(close(r, 25.0), "半径是半对角线：{r}");
}

/// `pad` is a length, not a coordinate: a `group scale=2` doubles the box it
/// wraps and leaves the paper margin at 6.
#[test]
fn a_scaled_group_does_not_double_the_pad() {
    let one = ok(
        "draw rect([0, 0],[40, 30]) | name('a');\ndraw rect('a') | fit() | pad(6) | stroke('text');",
    );
    let two = ok(
        "draw group() | scale(2) { draw rect([0, 0],[40, 30]) | name('a'); }
 draw rect('a') | fit() | pad(6) | stroke('text');",
    );
    let (min1, max1) = rect(&one);
    let (min2, max2) = rect(&two);
    assert!(close(min1.x, -6.0) && close(min1.y, -6.0), "{min1:?}");
    assert!(
        close(min2.x, -6.0) && close(min2.y, -6.0),
        "缩放不放大 pad：{min2:?}"
    );
    assert!(close(max2.x, 86.0) && close(max2.y, 66.0), "{max2:?}");
    assert!(close(max2.x - max1.x, 40.0), "盒子翻倍，pad 没变");
}

/// Three ways to be two things at once, three sentences.
#[test]
fn a_box_cannot_be_sized_and_fitted_at_the_same_time() {
    let message = err(
        "draw rect([[0, 0],'w']) | size([10, 10]) | fit() | stroke('text');\ndraw point([0, 0],'w');",
    );
    assert!(message.contains("cannot both be written"), "{message}");

    let message = err(
        "draw rect('w') | fit() | anchor('west') | stroke('text');\ndraw point([0, 0],'w');",
    );
    assert!(message.contains("places itself"), "{message}");

    let message = err("draw rect([0, 0],[10, 10]) | size([4, 4]) | stroke('text');");
    assert!(message.contains("takes exactly one point"), "{message}");
}

/// A name is not a frame: a path has no outline to wrap, and saying so beats
/// wrapping its endpoints and calling it a box.
#[test]
fn a_line_is_not_something_a_frame_can_wrap() {
    let message = err(
        "draw line([0, 0],[40, 40]) | name('l') | stroke('text');\ndraw rect('l') | fit() | stroke('text');",
    );
    assert!(message.contains("is a path with no outer box"), "{message}");
}

/// A size may come from a style, and the name has to be measured with it: the
/// collect pass walks the same scopes the writer does, or `b` would be placed
/// against a box of no size.
#[test]
fn a_size_in_a_style_reaches_the_name_too() {
    let fig = ok("style card = options() | size([160, 56]);
 draw rect([100, 100]) | style('card') | anchor('north_west') | name('a');
 draw rect(offset(anchor('a','south'),[0, -20])) | style('card') | anchor('north') | name('b');
 draw rect(['a','b']) | fit() | stroke('text');");
    let (min, max) = rect(&fig);
    assert!(same(min, 100.0, -32.0), "下边是 b 的底：{min:?}");
    assert!(same(max, 260.0, 100.0), "上边是 a 的顶：{max:?}");
}

/// The six boxes a tree is made of are boxes; the frames around two groups of
/// them are `fit`. The manual's figure (p.~244) is a `child` tree, and its
/// reach — nodes named, two ellipses wrapped round some of them — is this
/// language's `rect … text= … name=` plus `ellipse fit`, written once per node.
#[test]
fn frames_wrap_a_tree_drawn_by_hand() {
    // Level 30, siblings 57 apart: TikZ's `level distance=8mm` and the default
    // `sibling distance=15mm`, in logical pixels.
    let fig = ok("draw rect([0, 0]) | text(\"root\") | name('root');
 draw rect([30, 57]) | text(\"a\") | name('a');
 draw rect([30, 0]) | text(\"b\") | name('b');
 draw rect([30, -57]) | text(\"c\") | name('c');
 draw rect([60, 28]) | text(\"d\") | name('d');
 draw rect([60, -28]) | text(\"e\") | name('e');
 draw ellipse(['root','b','d','e']) | fit() | stroke('text');
 draw ellipse(['b','c','e']) | fit() | stroke('text');
 draw line('root','a');
 draw line('root','b');
 draw line('root','c');
 draw line('b','d');
 draw line('b','e');");
    let boxes: Vec<(P, P)> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Rect { min, max, .. } => Some((*min, *max)),
            _ => None,
        })
        .collect();
    let ovals: Vec<(P, f32, f32)> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Ellipse { center, rx, ry, .. } => Some((*center, *rx, *ry)),
            _ => None,
        })
        .collect();
    assert_eq!(boxes.len(), 6, "六个框");
    assert_eq!(ovals.len(), 2, "两个椭圆");

    // The frame is the union of the boxes it names, borders included: that is
    // why `"root"` may be written where a coordinate would be, and why the
    // frame is bigger than the four centres would make it.
    let union = |idx: &[usize]| {
        let mut lo = boxes[idx[0]].0;
        let mut hi = boxes[idx[0]].1;
        for &i in idx {
            lo = P::new(lo.x.min(boxes[i].0.x), lo.y.min(boxes[i].0.y));
            hi = P::new(hi.x.max(boxes[i].1.x), hi.y.max(boxes[i].1.y));
        }
        (lo, hi)
    };
    for (oval, idx) in [(ovals[0], [0, 2, 4, 5]), (ovals[1], [2, 3, 5, 5])] {
        let (lo, hi) = union(&idx);
        let (center, rx, ry) = oval;
        assert!(
            same(center, (lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0),
            "{center:?}"
        );
        assert!(close(rx, (hi.x - lo.x) / 2.0), "半宽 {rx}");
        assert!(close(ry, (hi.y - lo.y) / 2.0), "半高 {ry}");
    }

    // The branches were written between names, so they stop at the two boxes
    // instead of running from centre to centre.
    let Some(Item::Line { pts, .. }) = fig.items.iter().find(|i| match i {
        Item::Line { pts, .. } => {
            pts.len() == 2 && close(pts[0].y, 0.0) && close(pts[1].y, 0.0)
        }
        _ => false,
    }) else {
        panic!("root 与 b 之间应该有一条横枝");
    };
    assert!(close(pts[0].x, boxes[0].1.x), "从 root 的东沿出：{pts:?}");
    assert!(close(pts[1].x, boxes[2].0.x), "到 b 的西沿止：{pts:?}");
}
