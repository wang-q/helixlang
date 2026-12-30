//! 形状底下的那份影子：TikZ 的 `circular drop shadow`（`docs/HELIXLANG.md`
//! §2.3，`DESIGN.md`「影子」）。
//!
//! 影子是那条路径的第二次走法：绕自己包围盒的中心放大、往右下挪一点、填半灰、
//! 到盒子边上淡掉（`libraries/tikzlibraryshadows.code.tex:69-81`）。它按**路径**来，
//! 不按形状来，所以锯齿的圆投出的是锯齿的影子——TikZ 里它是 preaction，走的就是同一条
//! 路径。淡掉的那一段是 `circle with fuzzy edge 15 percent` 的两个停点
//! （`libraries/pgflibraryfadings.code.tex:44-47`）。

use helixlang::compile;
use helixlang::{Item, Paint, Rgba, Style};

/// 影子的默认倍数与半灰，与 `compile/style.rs` 的两个常量对着写。
const SCALE: f32 = 1.1;

fn ok(src: &str) -> helixlang::Figure {
    match compile(src) {
        Ok(f) => f,
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

fn message(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 2e-2
}

/// 第一个带着淡出填充的图元：影子自己。
fn shadow_of(fig: &helixlang::Figure) -> &Item {
    fig.items
        .iter()
        .find(|item| {
            matches!(
                style_of(item),
                Some(Style {
                    fill: Some(Paint::Fade(_)),
                    ..
                })
            )
        })
        .unwrap_or_else(|| panic!("应该有一份影子：{:?}", fig.items))
}

fn style_of(item: &Item) -> Option<&Style> {
    match item {
        Item::Line { style, .. }
        | Item::Curve { style, .. }
        | Item::Arc { style, .. }
        | Item::Wedge { style, .. }
        | Item::Rect { style, .. }
        | Item::Path { style, .. }
        | Item::Circle { style, .. }
        | Item::Ellipse { style, .. } => Some(style),
        _ => None,
    }
}

/// 一份影子先画、形状后画：后画的压在上面。
#[test]
fn the_copy_goes_under_the_shape() {
    let fig = ok("draw circle([0, 0],40, shadow=true, fill='#ccccff');");
    assert_eq!(fig.items.len(), 2, "{:?}", fig.items);
    assert!(matches!(
        style_of(&fig.items[0]).map(|s| s.fill),
        Some(Some(Paint::Fade(_)))
    ));
    assert!(matches!(
        style_of(&fig.items[1]).map(|s| s.fill),
        Some(Some(Paint::Solid(_)))
    ));
}

/// 放大绕的是包围盒的中心，往右下挪 `.3ex`，形状自己一动没动。
#[test]
fn the_copy_grows_about_the_middle_of_the_box() {
    let fig = ok("draw circle([10, 20],40, shadow=true, stroke='text');");
    let Item::Circle { center, r, .. } = shadow_of(&fig) else {
        panic!("圆投的也是一份圆：{:?}", shadow_of(&fig));
    };
    assert!(close(*r, 40.0 * SCALE), "半径放大 {SCALE} 倍：{r}");
    // `.3ex` 在这套默认字下是 0.3 × 0.52 × 12 ≈ 1.9：右与下各挪这么多。
    let nudge = center.x - 10.0;
    assert!(nudge > 1.0 && nudge < 3.0, "往右挪一点：{nudge}");
    assert!(close(center.y, 20.0 - nudge), "往下挪同样多：{}", center.y);
    // 形状自己还在原处、原尺寸。
    let Item::Circle { center, r, .. } = fig.items[1] else {
        panic!("第二个图元是圆自己：{:?}", fig.items[1]);
    };
    assert!(close(center.x, 10.0) && close(center.y, 20.0) && close(r, 40.0));
}

/// An explicit shadow scale overrides the default factor of 1.1 from TikZ's `circular drop shadow`.
#[test]
fn the_scale_is_the_one_written() {
    let fig = ok("draw circle([0, 0],40, shadow=1.05, stroke='text');");
    let Item::Circle { r, .. } = shadow_of(&fig) else {
        panic!("{:?}", shadow_of(&fig));
    };
    assert!(close(*r, 42.0), "40 × 1.05 = 42，不是 {r}");
}

/// 影子里没有描边：它只是一片灰。
#[test]
fn the_copy_has_no_pen() {
    let fig = ok("draw rect([0, 0],[80, 40], shadow=true, stroke='text', width=4);");
    let style = style_of(shadow_of(&fig)).expect("影子有样式");
    assert!(style.stroke.is_none());
    assert!(style.arrow == helixlang::Arrow::No);
    assert_eq!(fig.items.len(), 2);
}

/// 按路径来，不按形状来：锯齿的圆投出锯齿的影子，点数与形状一样多。
#[test]
fn the_copy_follows_the_zigzag() {
    let fig = ok("draw circle([0, 0],40, zigzag=true, shadow=true, stroke='text');");
    let Item::Line { pts, .. } = shadow_of(&fig) else {
        panic!("锯齿之后是一个折线：{:?}", shadow_of(&fig));
    };
    let Item::Line { pts: own, .. } = &fig.items[1] else {
        panic!("{:?}", fig.items[1]);
    };
    assert_eq!(pts.len(), own.len());
    // 每个点都照同一个式子挪：p → 盒子的中心 + (p − 中心) × 倍数 + 挪位。
    // 放大的中心是**这条折线**的框中心，不是圆心那个原点：齿一里一外，框不正。
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in own {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let nudge = 0.3 * helixlang::font::Font::builtin().x_height() * 12.0;
    for (a, b) in own.iter().zip(pts) {
        assert!(close(b.x, cx + (a.x - cx) * SCALE + nudge), "{a:?} → {b:?}");
        assert!(close(b.y, cy + (a.y - cy) * SCALE - nudge), "{a:?} → {b:?}");
    }
}

/// 矩形两边都放大，圆角也跟着放大。
#[test]
fn a_box_grows_on_both_sides() {
    let fig = ok("draw rect([0, 0],[80, 40], corner=6, shadow=true, stroke='text');");
    let Item::Rect {
        min, max, radius, ..
    } = shadow_of(&fig)
    else {
        panic!("{:?}", shadow_of(&fig));
    };
    // 中心是 (40, 20)：半边 40 与 20 各乘 1.1，再往右下挪 `.3ex`。
    let nudge = 0.3 * helixlang::font::Font::builtin().x_height() * 12.0;
    assert!(close(min.x, 40.0 - 44.0 + nudge), "{min:?}");
    assert!(close(max.x, 40.0 + 44.0 + nudge), "{max:?}");
    assert!(close(min.y, 20.0 - 22.0 - nudge), "{min:?}");
    assert!(close(max.y, 20.0 + 22.0 - nudge), "{max:?}");
    assert!(close(*radius, 6.6), "圆角一起放大：{radius}");
}

/// 弧：圆心挪、半径放大，两个角不动（均匀放大不转角）。
#[test]
fn an_arc_keeps_its_angles() {
    let fig = ok("draw arc([0, 0], r=40, angle=[0,90], shadow=true, stroke='text');");
    let Item::Arc {
        r,
        from,
        to,
        center,
        ..
    } = shadow_of(&fig)
    else {
        panic!("{:?}", shadow_of(&fig));
    };
    assert!(close(*r, 44.0) && close(*from, 0.0) && close(*to, 90.0));
    // 弧的框是四分之一圆：x 与 y 都在 0..40，框心是 (20, 20)。放大绕框心，
    // 所以圆心从框心往外走 1.1 倍，再挪那一点。
    let nudge = 0.3 * helixlang::font::Font::builtin().x_height() * 12.0;
    assert!(close(center.x, 20.0 - 20.0 * SCALE + nudge), "{center:?}");
    assert!(close(center.y, 20.0 - 20.0 * SCALE - nudge), "{center:?}");
}

/// 影子进图的框：它比形状大，画布要容得下。
#[test]
fn the_copy_widens_the_frame() {
    let plain = ok("draw circle([0, 0],40, stroke='text');");
    let shadowed = ok("draw circle([0, 0],40, shadow=true, stroke='text');");
    assert!(
        shadowed.bounds.max.x > plain.bounds.max.x,
        "有影子时右边多出一截"
    );
}

/// 写出端给淡出填一条 `<radialGradient>`：八成五之前是实色，到边上透明。
#[test]
fn the_writer_fades_the_fill_towards_the_edge() {
    let svg = helixlang::svg::to_svg(&ok(
        "draw circle([0, 0],40, shadow=true, stroke='text');",
    ));
    assert_eq!(svg.matches("<radialGradient").count(), 1);
    assert!(svg.contains("fill=\"url(#fade0)\""));
    assert!(svg.contains("stop-opacity=\"0\""));
    assert!(svg.contains("stop-color=\"#808080\""), "半灰是 black!50");
    assert!(svg.contains("offset=\"0.85\""));
}

/// 手册第 189 页那一张：锯齿的圆、`shadow scale=1.05`、半灰的影。
#[test]
fn the_manuals_star_casts_one() {
    let fig = ok(
        "draw circle([0, 0],94, text=\"Hello!\", fill='#ccccff', width='thick', zigzag=true, shadow=1.05);",
    );
    assert_eq!(fig.items.len(), 3, "影、星与字：{:?}", fig.items.len());
    let style = style_of(&fig.items[0]).expect("影子有样式");
    assert!(matches!(style.fill, Some(Paint::Fade(c)) if c == Rgba::rgb(0.5, 0.5, 0.5)));
    let svg = helixlang::svg::to_svg(&fig);
    assert_eq!(svg.matches("<path").count(), 2);
}

/// 没有形状的三条语句不收：它们没有可以长大的框。
#[test]
fn a_run_of_text_casts_nothing() {
    for src in [
        "draw text([0, 0],\"a\", shadow=true);",
        "draw math([0, 0],\"x\", shadow=true);",
        r#"draw row([0, 0],["a","b"], shadow=true, gap=4);"#,
        "draw point([0, 0],'p', dot=true, shadow=true);",
    ] {
        let msg = message(src);
        assert!(
            msg.contains("has no shape to cast a shadow"),
            "{src} → {msg}"
        );
    }
}

/// Explicit shadow scales must stay positive at rendering precision.
#[test]
fn shadow_takes_one_optional_positive_scale() {
    let tiny = format!("0.{}1", "0".repeat(100));
    let msg = message("draw circle([0, 0],40, shadow=1,2);");
    assert!(msg.contains("Syntax"), "{msg}");
    let msg = message("draw circle([0, 0],40, shadow=0, stroke='text');");
    assert!(msg.contains("positive number"), "{msg}");
    let msg = message(&format!(
        "draw circle([0, 0],40, shadow={tiny}, stroke='text');"
    ));
    assert!(
        msg.contains("positive number"),
        "下溢成零的比例也必须拒绝：{msg}"
    );
    let msg = message("draw circle([0, 0],40, shadow='wide', stroke='text');");
    assert!(msg.contains("requires a number"), "{msg}");
}

#[test]
fn invisible_host_keeps_its_extent_when_the_shadow_is_smaller() {
    let fig = ok("draw rect([0,0],[80,40], stroke='none', shadow=0.5);");
    assert_eq!(fig.items.len(), 2);
    assert!(matches!(shadow_of(&fig), Item::Rect { .. }));
    assert_eq!(fig.bounds.min, helixlang::P::new(0., 0.));
    assert_eq!(fig.bounds.max, helixlang::P::new(80., 40.));
    assert!(!fig.items[0].style().unwrap().include_geometry);
    assert!(fig.items[1].style().unwrap().include_geometry);
    let rebuilt = helixlang::figure_of(fig.items);
    assert_eq!(rebuilt.bounds, fig.bounds);
}

#[test]
fn pin_effects_belong_only_to_the_leader() {
    let fig = ok(
        "draw circle([0,0],30) | pin(['east',text('X', pinedge=options(shadow=true, zigzag=true, dash=[8,4], dashexpand=true), gap=100)]); draw line([0,0],[100,0]);",
    );
    let [
        Item::Circle { .. },
        Item::Line {
            pts: copy,
            style: shade,
            ..
        },
        Item::Line { pts, style, .. },
        Item::Text { .. },
        Item::Line {
            pts: plain,
            style: last,
            ..
        },
    ] = fig.items.as_slice()
    else {
        panic!("{:?}", fig.items);
    };
    assert!(matches!(shade.fill, Some(Paint::Fade(_))));
    assert_eq!(copy.len(), pts.len());
    assert!(pts.len() > 2);
    assert_ne!(style.dashphase, 0.);
    assert_eq!(plain.len(), 2);
    assert!(last.dash.is_none());
}

#[test]
fn grid_applies_effects_to_each_line() {
    let fig = ok(
        "draw grid([0,0],[100,80],[50,40], shadow=true, dash=[8,4], dashexpand=true);",
    );
    assert_eq!(fig.items.len(), 12);
    for [shadow, host] in fig.items.as_chunks::<2>().0 {
        assert!(matches!(shadow.style().unwrap().fill, Some(Paint::Fade(_))));
        assert_ne!(host.style().unwrap().dashphase, 0.);
    }
}
