//! Named clip windows bound the contents of a group. Items drawn on either
//! side keep their own bounds and can occupy different layers.

use helixlang::{Bounds, Item, compile, svg};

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

fn windows(fig: &helixlang::Figure) -> Vec<&Item> {
    fig.items
        .iter()
        .filter_map(|i| match i {
            Item::Clip { region, .. } => Some(&**region),
            _ => None,
        })
        .collect()
}

fn size(b: Bounds) -> (f32, f32) {
    (b.max.x - b.min.x, b.max.y - b.min.y)
}

/// PGF manual p. 186. The circle's stroke extends beyond the mask.
#[test]
fn the_clipped_group_shows_only_inside_the_window() {
    let fig = ok("draw circle([0, 0],50) | width(4) | name('c');
         draw group() | clip('c') {
             draw circle([50, 0],50) | fill('#ff0000');
         }");
    assert_eq!(fig.items.len(), 2, "圆与那个窗：{:?}", fig.items);
    let Item::Circle { center, r, .. } = windows(&fig)[0] else {
        panic!("窗该是那个圆：{:?}", windows(&fig)[0]);
    };
    assert!((center.x).abs() < 1e-3 && (center.y).abs() < 1e-3);
    assert!((*r - 50.0).abs() < 1e-3, "半径该是 50，这里是 {r}");
    let (w, h) = size(fig.bounds);
    assert!(
        (w - 104.0).abs() < 1e-3 && (h - 104.0).abs() < 1e-3,
        "{:?}",
        fig.bounds
    );
}

/// PGF manual p. 187. The invisible circle contributes its geometry to the page.
#[test]
fn the_paper_is_the_window_not_what_shows_through_it() {
    let fig = ok("draw circle([0, 0],56.9) | name('c') | stroke('none');
         draw group() | clip('c') {
             draw circle([56.9, 0],56.9) | fill('#ff0000');
         }");
    let (w, h) = size(fig.bounds);
    assert!(
        (w - 113.8).abs() < 1e-3 && (h - 113.8).abs() < 1e-3,
        "{:?}",
        fig.bounds
    );
    let Item::Clip { items, .. } = &fig.items[1] else {
        panic!("第二件该是那个窗：{:?}", fig.items[1]);
    };
    assert_eq!(items.len(), 1, "窗里只有那个红的圆");

    let out = svg::to_svg(&fig);
    assert_eq!(out.matches("<clipPath").count(), 1, "{out}");
    assert!(out.contains("clip-path=\"url(#clip1)\""), "{out}");
}

#[test]
fn prior_ink_is_outside_the_window() {
    let fig = ok("draw line([100, 0],[200, 0]) | width(1);
         draw rect([0, 0],[40, 40]) | name('w') | stroke('none');
         draw group() | clip('w') {
             draw line([0, 40],[40, 80]) | width(1);
         }");
    let (w, h) = size(fig.bounds);
    assert!((fig.bounds.min.x).abs() < 1e-3, "{:?}", fig.bounds);
    assert!(
        (w - 200.5).abs() < 1e-3,
        "上面那条线一直在纸里：{:?}",
        fig.bounds
    );
    assert!(
        (h - 40.5).abs() < 1e-3,
        "窗里那条竖线伸不出去：{:?}",
        fig.bounds
    );
}

#[test]
fn two_windows_intersect() {
    let fig = ok("draw rect([0, 0],[100, 100]) | name('a') | stroke('none');
         draw rect([20, 20],[60, 60]) | name('b') | stroke('none');
         draw group() | clip('a') {
             draw group([line([0, 0],[100, 100]) | width(2)]) | clip('b');
         }");
    let Item::Clip { region, items } = &fig.items[2] else {
        panic!("第三件该是外面那个窗：{:?}", fig.items[2]);
    };
    let Item::Line { pts, .. } = &**region else {
        panic!("窗该是四条边的折线：{region:?}");
    };
    assert!(
        (pts[0].x).abs() < 1e-3 && (pts[2].x - 100.0).abs() < 1e-3,
        "外面那个窗是 0..100：{pts:?}"
    );
    let Item::Clip {
        region,
        items: inner,
    } = &items[0]
    else {
        panic!("里面还该有一个窗：{:?}", items[0]);
    };
    let Item::Line { pts, .. } = &**region else {
        panic!("里面的窗也是折线：{region:?}");
    };
    assert!(
        (pts[0].x - 20.0).abs() < 1e-3 && (pts[2].x - 60.0).abs() < 1e-3,
        "里面那个窗是 20..60：{pts:?}"
    );
    assert_eq!(inner.len(), 1, "线在最里层");
    let (w, h) = size(fig.bounds);
    assert!(
        (w - 100.0).abs() < 1e-3 && (h - 100.0).abs() < 1e-3,
        "{:?}",
        fig.bounds
    );
}

#[test]
fn a_named_path_is_a_window_too() {
    let fig = ok(
        "draw line([0, 0],[100, 0],[100, 60]) | stroke('none') | name('w');
         draw group() | clip('w') {
             draw circle([50, 30],40) | fill('#ff0000');
         }",
    );
    let Item::Line { pts, closed, .. } = windows(&fig)[0] else {
        panic!("窗该是那条折线：{:?}", windows(&fig)[0]);
    };
    assert!(closed, "区域是一个面，要收口");
    assert_eq!(pts.len(), 3);
}

#[test]
fn windows_require_a_shape_or_path_name() {
    for (value, msg) in [
        ("[0,0]", "requires a name"),
        ("'nope'", "No shape or path named `nope`"),
        ("'p'", "is a point"),
        ("''", "requires a name"),
    ] {
        let source = format!(
            "draw point([10,10],'p'); draw group([circle([0,0],2)]) | clip({value});"
        );
        let message = err(&source);
        assert!(message.contains(msg), "{message}");
    }
}

#[test]
fn windows_can_be_reused_in_separate_layers() {
    let fig = ok("draw rect([0,0],[10,10]) | name('a') | stroke('none');
        draw group([line([0,0],[20,20])]) | clip('a');
        layer 1;
        draw group() | clip('a') { draw circle([5,5],10); }
        draw circle([40,5],3);");
    let layers = fig.layers();
    assert_eq!(layers.len(), 2);
    assert!(matches!(layers[0], [Item::Rect { .. }, Item::Clip { .. }]));
    assert!(matches!(
        layers[1],
        [Item::Clip { .. }, Item::Circle { .. }]
    ));
    assert!((fig.bounds.max.x - 43.5).abs() < 1e-3);
    let message = err("draw circle([0,0],4) | name('a');
        draw group() | clip('a') { layer 1; draw circle([0,0],1); }");
    assert!(
        message.contains("`layer` is only allowed at top level"),
        "{message}"
    );
}

#[test]
fn a_second_clip_on_one_value_replaces_the_first() {
    let fig = ok("draw circle([0,0],1) | name('a') | stroke('none');
        draw circle([0,0],3) | name('b') | stroke('none');
        draw group([line([0,0],[10,10])]) | clip('a') | clip('b');");
    assert!(matches!(windows(&fig).as_slice(), [Item::Circle { r, .. }] if *r==3.0));
    assert_eq!(size(fig.bounds), (6., 6.));
}

#[test]
fn the_window_is_one_mask_and_one_wrapper() {
    let out = svg::to_svg(&ok(
        "draw rect([0, 0],[80, 40]) | name('w') | stroke('none');
         draw group() | clip('w') {
             draw line([0, 0],[80, 40]) | width(2);
             draw circle([40, 20],10) | fill('#ff0000');
         }",
    ));
    assert_eq!(out.matches("<clipPath").count(), 1, "{out}");
    assert_eq!(out.matches("<g ").count(), 1, "只该包一层：{out}");
    let after = out.split("<g clip-path").nth(1).expect("有一层");
    assert!(after.contains("<circle"), "{out}");
}

#[test]
fn ink_during_clipping_uses_the_outer_region() {
    for (prefix, center) in [
        ("", 50.0),
        (
            "draw circle([-100,50],10) | stroke('none') | fill('accent');",
            -5.0,
        ),
    ] {
        for extra in ["", " | clip('inner')"] {
            let fig = ok(&format!(
                "{prefix}
             draw rect([0,0],[100,100]) | name('window') | stroke('none') | fill('none');
             draw rect([20,20],[40,40]) | name('inner') | stroke('none') | fill('none');
             draw group() | clip('window') {{
                 draw group(){extra} {{
                     draw circle([1000,0],10);
                     draw point(anchor('ink','center'),'seen');
                 }}
             }}"
            ));
            let Some(helixlang::Place::Point(point)) = fig.names.get("seen") else {
                panic!("missing point");
            };
            assert!((point.x - center).abs() < 1e-3, "{point:?}");
            assert!((point.y - 50.0).abs() < 1e-3, "{point:?}");
        }
    }
}
