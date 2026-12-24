//! `curve` 的链式写法：第一段写四个坐标，之后每多一段三次再多写两个控制点与一个终点。
//!
//! 守在这道门上的几条：四段坐标仍是一条 `Item::Curve`（旧图一字不变）、多段是一条
//! `Item::Path`（写出端用 join 接、不用 but cap 各封各的）、每段从前一段的终点起笔、
//! 相对控制点按 TikZ 的规矩各从本段起止点量、只有最外两端裁到形状边界、每种写错
//! 各自说出来。最后一条钉住手册 156 页那幅两段相接的图。

use helixlang::{Diag, Item, P, Seg, compile};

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

fn err(src: &str) -> Vec<Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags,
    }
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 1e-2 && (a.y - y).abs() < 1e-2
}

fn chain(src: &str) -> (P, Vec<(P, P, P)>) {
    let fig = ok(src);
    let Some(Item::Path { subpaths, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Path { .. }))
    else {
        panic!("多段的 `curve` 该是一条 Item::Path：{:?}", fig.items);
    };
    let sub = &subpaths[0];
    assert!(!sub.closed, "链不闭合");
    let segs = sub
        .segs
        .iter()
        .map(|s| match s {
            Seg::Curve { c1, c2, to } => (*c1, *c2, *to),
            Seg::Line(_) => panic!("链里每段都是三次：{s:?}"),
        })
        .collect();
    (sub.start, segs)
}

/// 四个坐标仍是老的一条曲线，不是一段路径。旧金样靠这一条保住。
#[test]
fn four_points_are_still_one_curve_item() {
    let fig = ok("draw curve([0, 0],[10, 20],[30, 40],[60, 0]) | stroke('text');");
    assert_eq!(fig.items.len(), 1);
    let Item::Curve { p0, c1, c2, p3, .. } = &fig.items[0] else {
        panic!("四个坐标仍该变成 Item::Curve：{:?}", fig.items);
    };
    assert!(close(*p0, 0.0, 0.0));
    assert!(close(*c1, 10.0, 20.0));
    assert!(close(*c2, 30.0, 40.0));
    assert!(close(*p3, 60.0, 0.0));
}

/// 七个坐标是两段三次，接在写下的那个点上，一条路径连着画。
#[test]
fn seven_points_make_one_chain_of_two_cubics() {
    let (start, segs) = chain(
        "draw curve([0, 0],[10, 20],[30, 40],[60, 0],[90, 0],[90, 20],[60, 20]) | stroke('text');",
    );
    assert!(close(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 2, "两段三次：{segs:?}");
    let (c1, c2, to) = segs[0];
    assert!(close(c1, 10.0, 20.0) && close(c2, 30.0, 40.0) && close(to, 60.0, 0.0));
    let (c1, c2, to) = segs[1];
    assert!(close(c1, 90.0, 0.0), "第二段的第一个控制点：{c1:?}");
    assert!(close(c2, 90.0, 20.0), "第二个控制点：{c2:?}");
    assert!(close(to, 60.0, 20.0), "终点：{to:?}");
}

/// 十个点三段：起点之后每三个坐标一段，数不错位。
#[test]
fn ten_points_make_three_cubics() {
    let (start, segs) = chain(
        "draw curve([0, 0],[1, 1],[2, 2],[3, 0],[4, 0],[5, 1],[6, 0],[7, 0],[8, 1],[9, 0]) | stroke('text');",
    );
    assert!(close(start, 0.0, 0.0));
    assert_eq!(segs.len(), 3, "三段三次：{segs:?}");
    assert!(close(segs[0].2, 3.0, 0.0));
    assert!(close(segs[1].2, 6.0, 0.0));
    assert!(close(segs[2].2, 9.0, 0.0));
}

/// A segment's first control and end are relative to its start. The
/// second control is relative to its end, even on later segments
/// (`pgfmanual-en-tikz-coordinates.tex:945`).
#[test]
fn relative_points_measure_from_each_cubic_own_ends() {
    let (start, segs) = chain(
        "draw curve([0, 0],relative([10, 10]),relative([20, 10]),relative([40, 0]),relative([10, 0]),relative([0, 10]),relative([-10, 10])) | stroke('text');",
    );
    assert!(close(start, 0.0, 0.0));
    let (c1, c2, to) = segs[0];
    assert!(close(c1, 10.0, 10.0), "第一个控制点从起点量：{c1:?}");
    assert!(close(c2, 60.0, 10.0), "第二个从终点量（40+20）：{c2:?}");
    assert!(close(to, 40.0, 0.0), "终点从起点量：{to:?}");
    let (c1, c2, to) = segs[1];
    assert!(close(c1, 50.0, 0.0), "第二段控制点从上一段终点量：{c1:?}");
    assert!(
        close(c2, 30.0, 20.0),
        "第二个从本段终点量（30+0,10+10）：{c2:?}"
    );
    assert!(close(to, 30.0, 10.0), "终点从上一段终点量：{to:?}");
}

/// `advance` needs an existing start point.
#[test]
fn a_step_at_the_start_is_refused() {
    let d = err("draw curve(advance([1, 1]),[2, 2],[3, 3],[4, 4]) | stroke('text');");
    assert!(
        d.iter()
            .any(|x| x.to_string().contains("measure from the previous point")),
        "{:?}",
        d.iter().map(|x| x.to_string()).collect::<Vec<_>>()
    );
}

/// 点数不对：少于四个、或多出来的不是三个一组，各自说清该写几个。
#[test]
fn a_wrong_number_of_points_is_refused() {
    for src in [
        "draw curve([0, 0],[1, 1],[2, 2]) | stroke('text');",
        "draw curve([0, 0],[1, 1],[2, 2],[3, 3],[4, 4]) | stroke('text');",
        "draw curve([0, 0],[1, 1],[2, 2],[3, 3],[4, 4],[5, 5],[6, 6],[7, 7],[8, 8]) | stroke('text');",
    ] {
        let d = err(src);
        assert!(
            d.iter()
                .any(|x| x.to_string().contains("then three more per segment")),
            "{src} → {:?}",
            d.iter().map(|x| x.to_string()).collect::<Vec<_>>()
        );
    }
}

/// 段数再多也只裁最外两端：中间的接点写在形状上也不往边界挪。
#[test]
fn only_the_outer_ends_are_trimmed() {
    let (start, segs) = chain(
        "draw curve([0, 0],[10, 20],[30, 40],[60, 0],[90, 0],[90, 20],[60, 20]) | stroke('text');",
    );
    // 中间的点 (60, 0) 是两段的接缝，它仍是第一段的终点；端点没有被别的形状牵动。
    assert!(close(segs[0].2, 60.0, 0.0), "{:?}", segs[0].2);
    assert!(close(start, 0.0, 0.0));
    assert!(close(segs[1].2, 60.0, 20.0));
}

/// 手册 156 页 The Curve-To Operation 的第一例（`pgfmanual-en-tikz-paths.tex:329-335`）：
/// `10pt` 粗的一笔走两段三次，中间是连续的接角，两端是平头。PDF 里墨的框按
/// 1cm = 60 换成像素是 (0,0)–(300,60)；两点控制点各写成两次，与 TikZ 省略
/// `and` 时 d = c 的规矩一致。两段之间若有 but cap，接角会豁一道口子；钉住
/// 它是一条 Item::Path，就是为了防止退回两句 `curve`。
#[test]
fn the_two_cubic_example_on_page_156_is_one_stroke() {
    let (start, segs) = chain(
        "draw curve([0, 0],[60, 60],[60, 60],[240, 0],[300, 0],[300, 60],[240, 60]) | stroke('text') | width(21.09);",
    );
    assert!(close(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 2, "两段三次：{segs:?}");
    let (c1, c2, to) = segs[0];
    assert!(close(c1, 60.0, 60.0) && close(c2, 60.0, 60.0) && close(to, 240.0, 0.0));
    let (c1, c2, to) = segs[1];
    assert!(close(c1, 300.0, 0.0) && close(c2, 300.0, 60.0) && close(to, 240.0, 60.0));
}
