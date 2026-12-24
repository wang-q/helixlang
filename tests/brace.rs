//! PGF brace geometry (pgflibrarydecorations.pathreplacing.code.tex:140-176).
//! Signed amplitude selects the side. Each shoulder fits its part of the chord.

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

/// 图里那条路径的起点与全部段。
fn path(fig: &helixlang::Figure) -> (P, &[Seg]) {
    let Some(Item::Path { subpaths, .. }) = fig.items.first() else {
        panic!("brace 应该画成一条 Item::Path：{:?}", fig.items.first());
    };
    let sub = &subpaths[0];
    (sub.start, &sub.segs)
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 1e-3 && (a.y - y).abs() < 1e-3
}

/// Six segments connect the given endpoints with a centered tip.
#[test]
fn a_brace_rises_at_its_middle() {
    let fig = ok("draw brace([0, 0],[100, 0]) | amplitude(20) | stroke('text');");
    let (start, segs) = path(&fig);
    assert!(close(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 6, "四条曲线、两段直线：{segs:?}");
    let Seg::Curve { to: tip, .. } = segs[2] else {
        panic!("第三段是折进尖的曲线：{:?}", segs[2]);
    };
    assert!(close(tip, 50.0, 20.0), "尖在弦中点上方 20：{tip:?}");
    let Seg::Curve { to: end, .. } = *segs.last().expect("six") else {
        panic!("最后一段是弯到终点的曲线");
    };
    assert!(close(end, 100.0, 0.0), "{end:?}");
}

/// The shoulders rise to half the amplitude, then run parallel to the chord.
#[test]
fn the_shoulders_are_one_amplitude_wide() {
    let fig = ok("draw brace([0, 0],[100, 0]) | amplitude(20) | stroke('text');");
    let (_, segs) = path(&fig);
    let Seg::Curve { to: shoulder, .. } = segs[0] else {
        panic!("第一段是四分之一弯：{:?}", segs[0]);
    };
    assert!(close(shoulder, 20.0, 10.0), "{shoulder:?}");
    let Seg::Line(to) = segs[1] else {
        panic!("第二段是平的：{:?}", segs[1]);
    };
    assert!(close(to, 30.0, 10.0), "平走到尖左边一个肩宽：{to:?}");
}

/// A negative amplitude changes the side without moving either endpoint.
#[test]
fn mirror_only_turns_the_tip_over() {
    let fig = ok("draw brace([0, 0],[100, 0]) | amplitude(-20) | stroke('text');");
    let (_, segs) = path(&fig);
    let Seg::Curve { to: tip, .. } = segs[2] else {
        panic!("第三段是折进尖的曲线");
    };
    assert!(close(tip, 50.0, -20.0), "{tip:?}");
}

/// 尖朝行进方向的左边：弦朝上走时它落在左边，与 `bend` 的正角同一侧。
#[test]
fn the_tip_is_left_of_the_direction_of_travel() {
    let fig = ok("draw brace([0, 0],[0, 100]) | amplitude(20) | stroke('text');");
    let (_, segs) = path(&fig);
    let Seg::Curve { to: tip, .. } = segs[2] else {
        panic!("第三段是折进尖的曲线");
    };
    assert!(close(tip, -20.0, 50.0), "弦朝上，左边是 −x：{tip:?}");
}

/// `aspect` locates the tip along the chord and defaults to one half.
#[test]
fn aspect_moves_the_tip_along_the_chord() {
    let fig = ok(
        "draw brace([0, 0],[100, 0]) | amplitude(20) | aspect(0.25) | stroke('text');",
    );
    let (_, segs) = path(&fig);
    let Seg::Curve { to: tip, .. } = segs[2] else {
        panic!("第三段是折进尖的曲线");
    };
    assert!(close(tip, 25.0, 20.0), "{tip:?}");
    // The 25-unit side caps `amplitude(20)` at 12.5. The 75-unit side keeps 20,
    // leaving a straight segment from 45 to 80.
    let Seg::Line(left) = segs[1] else {
        panic!("第二段是平的");
    };
    assert!(close(left, 12.5, 10.0), "左边平走到 12.5：{left:?}");
    let Seg::Line(right) = segs[4] else {
        panic!("第五段是平的");
    };
    assert!(close(right, 80.0, 10.0), "右边平走到 80：{right:?}");
}

/// Both ends of the closed interval place the tip at a chord endpoint.
#[test]
fn aspect_accepts_both_endpoints() {
    for (aspect, x) in [(0, 0.0), (1, 100.0)] {
        let fig = ok(&format!(
            "draw brace([0, 0],[100, 0]) | amplitude(20) | aspect({aspect}) | stroke('text');"
        ));
        let (_, segs) = path(&fig);
        let Seg::Curve { to: tip, .. } = segs[2] else {
            panic!("第三段是折进尖的曲线");
        };
        assert!(close(tip, x, 20.0), "aspect={aspect}：{tip:?}");
    }
}

/// 弦短到放不下两个肩：两个肩各缩到所占长度的一半，括号变扁而不是对折。
#[test]
fn a_short_chord_flattens_the_shoulders() {
    let fig = ok("draw brace([0, 0],[10, 0]) | amplitude(20) | stroke('text');");
    let (_, segs) = path(&fig);
    let Seg::Curve { to: left, .. } = segs[0] else {
        panic!("第一段是四分之一弯");
    };
    assert!(close(left, 2.5, 10.0), "左肩缩到 2.5：{left:?}");
    let Seg::Curve { to: tip, .. } = segs[2] else {
        panic!("第三段是折进尖的曲线");
    };
    assert!(close(tip, 5.0, 20.0), "尖仍在中点、仍是 amp 高：{tip:?}");
    let Seg::Curve { to: right, .. } = segs[3] else {
        panic!("第四段是从尖出去的曲线");
    };
    assert!(close(right, 7.5, 10.0), "右肩也是 2.5：{right:?}");
}

/// `on_path` reaches the cusp halfway along a symmetric brace.
#[test]
fn a_brace_can_be_named() {
    let fig = ok(
        "draw brace([0, 0],[100, 0]) | amplitude(20) | stroke('text') | name('b');
 draw point(on_path('b',0.5),'m') | dot() | fill('text');",
    );
    let Some(helixlang::Place::Point(m)) = fig.names.get("m") else {
        panic!("`m` 应该是一个点：{:?}", fig.names.get("m"));
    };
    assert!(close(*m, 50.0, 20.0), "半程落在尖上：{m:?}");
}

/// Reject zero amplitude, invalid tip positions and missing endpoints.
#[test]
fn a_brace_refuses_numbers_it_cannot_draw() {
    let message = err("draw brace([0, 0],[10, 0]) | amplitude(0) | stroke('text');");
    assert!(message.contains("nonzero"), "{message}");
    let message = err("draw brace([0, 0],[10, 0]) | aspect(1.5) | stroke('text');");
    assert!(message.contains("0..=1"), "{message}");
    let message = err("draw brace([0, 0]) | amplitude(10) | stroke('text');");
    assert!(
        message.contains("Arity") && message.contains("brace"),
        "{message}"
    );
    let message =
        err("draw brace([0, 0],[10, 0]) | amplitude('wide') | stroke('text');");
    assert!(message.contains("requires a number"), "{message}");
}
