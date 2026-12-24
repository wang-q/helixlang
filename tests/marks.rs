//! `mark` on path statements: general marks at positions along a path.
//!
//! A mark is read from a quoted spec, anchored at a fraction or distance along
//! the host path, and emitted as ordinary IR items. The path itself is left
//! byte for byte as before unless a mark asks to shorten it.

use helixlang::{Item, P, compile, geom, palette};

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

fn host_and_marks(fig: &helixlang::Figure) -> (&Item, Vec<&Item>) {
    let mut items = fig.items.iter();
    let host = items.next().expect("host path");
    (host, items.collect())
}

fn vertices(item: &Item) -> Vec<P> {
    let Item::Path { subpaths, .. } = item else {
        panic!("mark should be an Item::Path");
    };
    let mut out = Vec::new();
    for sub in subpaths {
        out.push(sub.start);
        for seg in &sub.segs {
            out.push(match seg {
                helixlang::Seg::Line(p) => *p,
                helixlang::Seg::Curve { to, .. } => *to,
            });
        }
    }
    out
}

fn bounds(item: &Item) -> (f32, f32, f32, f32) {
    let path = geom::resolve(item).expect("item should resolve");
    let mut b = (
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    );
    for i in 0..=200 {
        let hit = geom::at(&path, i as f32 / 200.0).expect("hit");
        b = (
            b.0.min(hit.p.x),
            b.1.min(hit.p.y),
            b.2.max(hit.p.x),
            b.3.max(hit.p.y),
        );
    }
    b
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.05
}

#[test]
fn a_mark_sits_at_a_fraction_of_the_line() {
    let fig = ok("draw line([0, 0],[100, 0]) | mark(\"0.5:Circle[length=8,width=8]\");");
    let (host, marks) = host_and_marks(&fig);
    assert!(matches!(host, Item::Line { .. }));
    assert_eq!(marks.len(), 1);
    let (minx, miny, maxx, maxy) = bounds(marks[0]);
    assert!(close((minx + maxx) / 2.0, 50.0), "center x {minx}..{maxx}");
    assert!(close((miny + maxy) / 2.0, 0.0), "center y {miny}..{maxy}");
    assert!(close(maxx - minx, 8.0));
    assert!(close(maxy - miny, 8.0));
}

#[test]
fn a_mark_position_can_be_a_percent_or_a_distance() {
    let fig = ok(
        "draw line([0, 0],[100, 0]) | mark(\"50%:Circle[length=4,width=4]\") | mark(\"80px:Circle[length=4,width=4]\");",
    );
    let (_, marks) = host_and_marks(&fig);
    assert_eq!(marks.len(), 2);
    let b0 = bounds(marks[0]);
    let b1 = bounds(marks[1]);
    assert!(close((b0.0 + b0.2) / 2.0, 50.0));
    assert!(close((b1.0 + b1.2) / 2.0, 80.0));
}

#[test]
fn anchors_choose_which_point_sits_on_the_path() {
    let fig = ok(
        "draw line([0, 0],[100, 0]) | mark(\"0.5:Triangle[length=10,width=8,anchor=tip]\");",
    );
    let (_, marks) = host_and_marks(&fig);
    let (minx, _, maxx, _) = bounds(marks[0]);
    assert!(
        close(minx, 40.0) && close(maxx, 50.0),
        "tip at 50: {minx}..{maxx}"
    );

    let fig = ok(
        "draw line([0, 0],[100, 0]) | mark(\"0.5:Triangle[length=10,width=8,anchor=base]\");",
    );
    let (_, marks) = host_and_marks(&fig);
    let (minx, _, maxx, _) = bounds(marks[0]);
    assert!(
        close(minx, 50.0) && close(maxx, 60.0),
        "base at 50: {minx}..{maxx}"
    );
}

#[test]
fn reversed_points_the_shape_backwards() {
    let fig = ok(
        "draw line([0, 0],[100, 0]) | mark(\"0.5:Triangle[length=10,width=8,anchor=tip,reversed]\");",
    );
    let (_, marks) = host_and_marks(&fig);
    let (minx, _, maxx, _) = bounds(marks[0]);
    assert!(
        close(minx, 50.0) && close(maxx, 60.0),
        "tip at 50, base at 60: {minx}..{maxx}"
    );
}

#[test]
fn slant_and_flip_reshape_the_mark() {
    let plain = ok(
        "draw line([0, 0],[100, 0]) | mark(\"0.5:Triangle[length=10,width=8,slant=0.5]\");",
    );
    let flipped = ok(
        "draw line([0, 0],[100, 0]) | mark(\"0.5:Triangle[length=10,width=8,slant=0.5,flip]\");",
    );
    let (_, pm) = host_and_marks(&plain);
    let (_, fm) = host_and_marks(&flipped);
    let top = |item: &Item| {
        vertices(item)
            .into_iter()
            .find(|p| p.y > 3.0)
            .expect("a top vertex")
    };
    let (p, f) = (top(pm[0]), top(fm[0]));
    assert!(close(p.x, 47.0), "unflipped top vertex x={}", p.x);
    assert!(close(f.x, 43.0), "flipped top vertex x={}", f.x);
}

#[test]
fn own_fill_and_stroke_override_the_host_ink() {
    let fig = ok(
        "draw line([0, 0],[100, 0]) | stroke('accent') | mark(\"0.5:Circle[fill=warm,stroke=text,line=2]\");",
    );
    let (_, marks) = host_and_marks(&fig);
    let style = marks[0].style().expect("mark style");
    assert_eq!(
        style.fill,
        Some(helixlang::Paint::Solid(palette::get("warm").unwrap()))
    );
    assert_eq!(style.stroke, palette::get("text"));
    assert!(close(style.width, 2.0));

    let fig =
        ok("draw line([0, 0],[100, 0]) | stroke('accent') | mark(\"0.5:Circle\");");
    let (_, marks) = host_and_marks(&fig);
    let style = marks[0].style().expect("mark style");
    assert_eq!(
        style.fill,
        Some(helixlang::Paint::Solid(palette::get("accent").unwrap()))
    );
    assert_eq!(
        style.stroke, None,
        "a filled mark needs no outline by default"
    );

    let fig = ok("draw line([0, 0],[100, 0]) | mark(\"0.5:To\");");
    let (_, marks) = host_and_marks(&fig);
    let style = marks[0].style().expect("mark style");
    assert_eq!(style.fill, None);
    assert_eq!(style.stroke, Some(palette::text()));

    let fig = ok("draw line([0, 0],[100, 0]) | mark(\"0.5:Bar\");");
    let (_, marks) = host_and_marks(&fig);
    let style = marks[0].style().expect("mark style");
    assert_eq!(style.fill, None, "a bar is a stroke, not a filled shape");
    assert_eq!(style.stroke, Some(palette::text()));
}

#[test]
fn marks_follow_a_curve_an_arc_a_spline_and_a_closed_path() {
    let fig = ok(
        "draw arc([0, 0]) | r(50) | from(0) | to(90) | mark(\"0.5:Circle[length=2,width=2]\");",
    );
    let (_, marks) = host_and_marks(&fig);
    let (minx, miny, maxx, maxy) = bounds(marks[0]);
    assert!(close(
        (minx + maxx) / 2.0,
        50.0 * std::f32::consts::FRAC_1_SQRT_2
    ));
    assert!(close(
        (miny + maxy) / 2.0,
        50.0 * std::f32::consts::FRAC_1_SQRT_2
    ));

    let fig = ok(
        "draw curve([0, 0],[25, 50],[75, 50],[100, 0]) | mark(\"1:Circle[length=2,width=2]\");",
    );
    let (_, marks) = host_and_marks(&fig);
    let (minx, miny, maxx, maxy) = bounds(marks[0]);
    assert!(close((minx + maxx) / 2.0, 100.0));
    assert!(close((miny + maxy) / 2.0, 0.0));

    let fig = ok(
        "draw spline([0, 0],[50, 40],[100, 0]) | mark(\"0.5:Circle[length=2,width=2]\");",
    );
    let (_, marks) = host_and_marks(&fig);
    let (minx, miny, maxx, maxy) = bounds(marks[0]);
    assert!(close((minx + maxx) / 2.0, 50.0));
    assert!(close((miny + maxy) / 2.0, 40.0));

    let fig = ok(
        "draw line([0, 0],[100, 0],[100, 100],[0, 100]) | close() | mark(\"0.125:Circle[length=2,width=2]\");",
    );
    let (_, marks) = host_and_marks(&fig);
    let (minx, miny, maxx, maxy) = bounds(marks[0]);
    assert!(close((minx + maxx) / 2.0, 50.0));
    assert!(close((miny + maxy) / 2.0, 0.0));
}

#[test]
fn a_short_path_still_carries_a_mark() {
    let fig = ok("draw line([0, 0],[2, 0]) | mark(\"0.5:Circle[length=8,width=8]\");");
    let (_, marks) = host_and_marks(&fig);
    let (minx, _, maxx, _) = bounds(marks[0]);
    assert!(close((minx + maxx) / 2.0, 1.0));
}

#[test]
fn shorten_cuts_the_host_path_to_the_mark_base() {
    let fig = ok(
        "draw line([0, 0],[100, 0]) | mark(\"1:Stealth[length=10,width=8,anchor=tip,shorten=end]\");",
    );
    let (host, marks) = host_and_marks(&fig);
    let host_path = geom::resolve(host).expect("host resolves");
    assert!(close(geom::length(&host_path), 90.0));
    assert!(close(geom::at(&host_path, 1.0).unwrap().p.x, 90.0));
    let (_, _, maxx, _) = bounds(marks[0]);
    assert!(
        close(maxx, 100.0),
        "mark tip stays at the written end: {maxx}"
    );

    let fig = ok(
        "draw line([0, 0],[100, 0]) | mark(\"0:Stealth[length=10,width=8,anchor=tip,reversed,shorten=start]\");",
    );
    let (host, marks) = host_and_marks(&fig);
    let host_path = geom::resolve(host).expect("host resolves");
    assert!(close(geom::length(&host_path), 90.0));
    assert!(close(geom::at(&host_path, 0.0).unwrap().p.x, 10.0));
    let (minx, ..) = bounds(marks[0]);
    assert!(close(minx, 0.0));
}

#[test]
fn multiple_marks_keep_their_written_order() {
    let fig = ok(
        "draw line([0, 0],[100, 0]) | mark(\"0.25:Circle\") | mark(\"0.75:Bar\") | mark(\"1:Triangle\");",
    );
    let (_, marks) = host_and_marks(&fig);
    assert_eq!(marks.len(), 3);
    let (a, ..) = bounds(marks[0]);
    let (b, ..) = bounds(marks[1]);
    let (c, ..) = bounds(marks[2]);
    assert!(a < 30.0 && b > 70.0 && c > b);
}

#[test]
fn marks_write_through_the_pdf_writer() {
    let fig = ok(
        "draw line([0, 0],[100, 0]) | mark(\"0.5:Circle[fill=accent]\") | mark(\"1:Stealth[anchor=tip,shorten=end]\");",
    );
    let pdf = helixlang::pdf::to_pdf(&fig).expect("a mark figure should write a PDF");
    assert!(pdf.starts_with(b"%PDF-"));
    let svg = helixlang::svg::to_svg(&fig);
    assert!(svg.contains("<path"));
    assert!(close(fig.bounds.max.x, 100.0));
}

#[test]
fn marks_on_a_multi_subpath_path_follow_each_subpath() {
    let fig = ok(
        "draw paths() | mark(\"0.5:Circle[length=4,width=4]\") {\n  draw line([0, 0],[100, 0]);\n  draw line([0, 50],[100, 50]);\n}",
    );
    let (host, marks) = host_and_marks(&fig);
    assert!(matches!(host, Item::Path { .. }));
    assert_eq!(marks.len(), 2);
    let b0 = bounds(marks[0]);
    let b1 = bounds(marks[1]);
    assert!(close((b0.0 + b0.2) / 2.0, 50.0) && close((b0.1 + b0.3) / 2.0, 0.0));
    assert!(close((b1.0 + b1.2) / 2.0, 50.0) && close((b1.1 + b1.3) / 2.0, 50.0));
}

#[test]
fn invalid_mark_specs_report_clear_diagnostics() {
    let msg = err("draw line([0,0],[10,0]) | mark(\"0.5:Blob\");");
    assert!(msg.contains("Unknown mark shape `Blob`"), "{msg}");
    let msg = err("draw line([0,0],[10,0]) | mark(\"0.5:Circle[sparkle]\");");
    assert!(msg.contains("Unknown mark option `sparkle`"), "{msg}");
    let msg = err("draw line([0,0],[10,0]) | mark(\"1.5:Circle\");");
    assert!(msg.contains("between 0 and 1"), "{msg}");
    let msg = err("draw line([0,0],[10,0]) | mark(\"20px:Circle\");");
    assert!(msg.contains("past the path's end"), "{msg}");
    let msg = err("draw line([0,0],[10,0]) | mark(\"0.5:Circle[fill=not_a_color]\");");
    assert!(msg.contains("No color named `not_a_color`"), "{msg}");
    let msg = err("draw line([0,0],[10,0]) | mark(0.5);");
    assert!(msg.contains("requires a quoted string"), "{msg}");
    let msg = err("draw line([0,0],[10,0]) | mark(\"0.5:Circle[anchor=left]\");");
    assert!(msg.contains("`anchor=` in a mark must be"), "{msg}");
    let msg = err(
        "draw line([0,0],[10,0]) | arrow('end') | mark(\"1:Stealth[shorten=end]\");",
    );
    assert!(msg.contains("cannot be combined with `arrow`"), "{msg}");
    assert!(msg.contains("shorten=none"), "{msg}");
    let msg = err(
        "draw line([0,0],[10,0],[10,10]) | close() | mark(\"0.5:Circle[shorten=end]\");",
    );
    assert!(msg.contains("cannot shorten a closed path"), "{msg}");
    let msg = err("draw line([0,0],[0,0]) | mark(\"0.5:Circle\");");
    assert!(msg.contains("positive length"), "{msg}");
    let msg = err(
        "draw paths() | mark(\"50px:Circle\") {\n  draw line([0,0],[10,0]);\n  draw line([0,10],[10,10]);\n}",
    );
    assert!(msg.contains("needs a single subpath"), "{msg}");
    let msg = err(
        "draw paths() | mark(\"0.5:Circle[shorten=end]\") {\n  draw line([0,0],[10,0]);\n  draw line([0,10],[10,10]);\n}",
    );
    assert!(msg.contains("needs a single subpath"), "{msg}");
    let msg =
        err("draw paths() {\n  draw line([0,0],[10,0]) | mark(\"0.5:Circle\");\n}");
    assert!(
        msg.contains("A statement inside `paths` writes only shapes"),
        "{msg}"
    );
}

#[test]
fn arrows_leave_mark_positions_on_the_written_path() {
    for arrow in ["start", "end", "both"] {
        let fig = ok(&format!(
            r#"draw line([0,0],[100,0]) | arrow('{arrow}') | mark("0.25:Circle") | mark("100px:Circle[shorten=none]");"#
        ));
        let (host, marks) = host_and_marks(&fig);
        assert!(geom::length(&geom::resolve(host).unwrap()) < 100.0);
        for (mark, x) in [(marks[0], 25.0), (marks[1], 100.0)] {
            let (left, _, right, _) = bounds(mark);
            assert!(close((left + right) / 2.0, x), "{arrow} at {x}");
        }
    }
}

#[test]
fn shortening_stops_at_the_inward_edge_of_a_hollow_mark() {
    for reversed in ["", ",reversed"] {
        for (end, t, x) in [("start", 0.0, 30.0), ("end", 1.0, 20.0)] {
            let fig = ok(&format!(
                r#"draw line([0,0],[100,0]) | mark("0.25:Circle[length=10,fill=none,stroke=accent,shorten={end}{reversed}]");"#
            ));
            let path = geom::resolve(&fig.items[0]).unwrap();
            assert!(close(geom::at(&path, t).unwrap().p.x, x), "{end}{reversed}");
        }
    }
}
