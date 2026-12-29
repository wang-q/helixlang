//! `mark` on path statements: general marks at positions along a path.
//!
//! A mark is anchored at a fraction or distance along the host path and
//! emitted as an ordinary IR item. Only shortening changes the host path.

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
        Ok(_) => panic!("expected an error: {src}"),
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
fn wave_heads_do_not_move_marks_or_named_path_samples() {
    let positions = |arrow: &str| {
        let fig = ok(&format!(
            "draw line([0,0],[168,0], name='wave', wave=[2.4,12], width=1.4,
                arrow='{arrow}', mark=mark('Circle', at=0.98, length=2, width=2));
             draw point(on_path('wave',0.98),'p');"
        ));
        let helixlang::Place::Point(p) = fig.names["p"] else {
            panic!("expected a point on the wave");
        };
        let (minx, miny, maxx, maxy) = bounds(&fig.items[1]);
        assert!(close((minx + maxx) / 2.0, p.x));
        assert!(close((miny + maxy) / 2.0, p.y));
        p
    };
    let p = positions("none");
    assert!(p.y.abs() > 1.0, "sample the last trough: {p:?}");
    assert_eq!(positions("end"), p);
    assert_eq!(positions("both"), p);
}

#[test]
fn a_mark_sits_at_a_fraction_of_the_line() {
    let fig = ok(
        "draw line([0, 0],[100, 0], mark=mark('Circle', at=0.5, length=8, width=8));",
    );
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
fn a_mark_position_can_be_a_fraction_or_a_distance() {
    let fig = ok("draw line([0, 0],[100, 0], mark=[
            mark('Circle', at=0.5, length=4, width=4),
            mark('Circle', distance=80, length=4, width=4)
         ]);");
    let (_, marks) = host_and_marks(&fig);
    assert_eq!(marks.len(), 2);
    let b0 = bounds(marks[0]);
    let b1 = bounds(marks[1]);
    assert!(close((b0.0 + b0.2) / 2.0, 50.0));
    assert!(close((b1.0 + b1.2) / 2.0, 80.0));
}

#[test]
fn anchors_choose_which_point_sits_on_the_path() {
    let fig = ok("draw line([0, 0],[100, 0],
            mark=mark('Triangle', at=0.5, length=10, width=8, anchor='tip'));");
    let (_, marks) = host_and_marks(&fig);
    let (minx, _, maxx, _) = bounds(marks[0]);
    assert!(
        close(minx, 40.0) && close(maxx, 50.0),
        "tip at 50: {minx}..{maxx}"
    );

    let fig = ok("draw line([0, 0],[100, 0],
            mark=mark('Triangle', at=0.5, length=10, width=8, anchor='base'));");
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
        "draw line([0, 0],[100, 0],
            mark=mark('Triangle', at=0.5, length=10, width=8, anchor='tip', reversed=true));",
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
    let plain = ok("draw line([0, 0],[100, 0],
            mark=mark('Triangle', at=0.5, length=10, width=8, slant=0.5));");
    let flipped = ok("draw line([0, 0],[100, 0],
            mark=mark('Triangle', at=0.5, length=10, width=8, slant=0.5, flip=true));");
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
    let fig = ok("draw line([0, 0],[100, 0], stroke='accent',
            mark=mark('Circle', at=0.5, fill='warm', stroke='text', line_width=2));");
    let (_, marks) = host_and_marks(&fig);
    let style = marks[0].style().expect("mark style");
    assert_eq!(
        style.fill,
        Some(helixlang::Paint::Solid(palette::get("warm").unwrap()))
    );
    assert_eq!(style.stroke, palette::get("text"));
    assert!(close(style.width, 2.0));

    let fig =
        ok("draw line([0, 0],[100, 0], stroke='accent', mark=mark('Circle', at=0.5));");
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

    let fig = ok("draw line([0, 0],[100, 0], mark=mark('To', at=0.5));");
    let (_, marks) = host_and_marks(&fig);
    let style = marks[0].style().expect("mark style");
    assert_eq!(style.fill, None);
    assert_eq!(style.stroke, Some(palette::text()));

    let fig = ok("draw line([0, 0],[100, 0], mark=mark('Bar', at=0.5));");
    let (_, marks) = host_and_marks(&fig);
    let style = marks[0].style().expect("mark style");
    assert_eq!(style.fill, None, "a bar is a stroke, not a filled shape");
    assert_eq!(style.stroke, Some(palette::text()));
}

#[test]
fn marks_follow_a_curve_an_arc_a_spline_and_a_closed_path() {
    let fig = ok("draw arc([0, 0], r=50, angle=[0,90],
            mark=mark('Circle', at=0.5, length=2, width=2));");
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

    let fig = ok("draw curve([0, 0],[25, 50],[75, 50],[100, 0],
            mark=mark('Circle', at=1, length=2, width=2));");
    let (_, marks) = host_and_marks(&fig);
    let (minx, miny, maxx, maxy) = bounds(marks[0]);
    assert!(close((minx + maxx) / 2.0, 100.0));
    assert!(close((miny + maxy) / 2.0, 0.0));

    let fig = ok("draw spline([0, 0],[50, 40],[100, 0],
            mark=mark('Circle', at=0.5, length=2, width=2));");
    let (_, marks) = host_and_marks(&fig);
    let (minx, miny, maxx, maxy) = bounds(marks[0]);
    assert!(close((minx + maxx) / 2.0, 50.0));
    assert!(close((miny + maxy) / 2.0, 40.0));

    let fig = ok("draw line([0, 0],[100, 0],[100, 100],[0, 100], close=true,
            mark=mark('Circle', at=0.125, length=2, width=2));");
    let (_, marks) = host_and_marks(&fig);
    let (minx, miny, maxx, maxy) = bounds(marks[0]);
    assert!(close((minx + maxx) / 2.0, 50.0));
    assert!(close((miny + maxy) / 2.0, 0.0));
}

#[test]
fn a_short_path_still_carries_a_mark() {
    let fig =
        ok("draw line([0, 0],[2, 0], mark=mark('Circle', at=0.5, length=8, width=8));");
    let (_, marks) = host_and_marks(&fig);
    let (minx, _, maxx, _) = bounds(marks[0]);
    assert!(close((minx + maxx) / 2.0, 1.0));

    let tiny = ok("draw line([0,0],[0.00005,0], mark=mark('bar', distance=0.00005));");
    assert_eq!(tiny.items.len(), 2);
    let msg = err("draw line([0,0],[0.00005,0], mark=mark('bar', distance=0.0001));");
    assert!(msg.contains("past the path's end"), "{msg}");
}

#[test]
fn shorten_cuts_the_host_path_to_the_mark_base() {
    let fig = ok(
        "draw line([0, 0],[100, 0],
            mark=mark('Stealth', at=1, length=10, width=8, anchor='tip', shorten='end'));",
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

    let fig = ok("draw line([0, 0],[100, 0],
            mark=mark('Stealth', at=0, length=10, width=8,
                anchor='tip', reversed=true, shorten='start'));");
    let (host, marks) = host_and_marks(&fig);
    let host_path = geom::resolve(host).expect("host resolves");
    assert!(close(geom::length(&host_path), 90.0));
    assert!(close(geom::at(&host_path, 0.0).unwrap().p.x, 10.0));
    let (minx, ..) = bounds(marks[0]);
    assert!(close(minx, 0.0));
}

#[test]
fn multiple_marks_keep_their_written_order() {
    let fig = ok("draw line([0, 0],[100, 0], mark=[
            mark('Circle', at=0.25),
            mark('Bar', at=0.75),
            mark('Triangle', at=1)
         ]);");
    let (_, marks) = host_and_marks(&fig);
    assert_eq!(marks.len(), 3);
    let (a, ..) = bounds(marks[0]);
    let (b, ..) = bounds(marks[1]);
    let (c, ..) = bounds(marks[2]);
    assert!(a < 30.0 && b > 70.0 && c > b);
}

#[test]
fn unsorted_and_coincident_marks_follow_the_tangent_in_paint_order() {
    let fig = ok("mark('bar', at=0.5, stroke='warm') as @corner;
         draw line([0,0],[100,0],[100,100], mark=[
             mark('bar', at=0.75),
             @corner,
             mark('bar', distance=39),
             @corner | with(distance=100, stroke='accent'),
             mark('bar', at=1)
         ]);");
    let (host, marks) = host_and_marks(&fig);
    let path = geom::resolve(host).unwrap();
    assert_eq!(marks.len(), 5);
    for (item, d) in marks.iter().zip([150., 100., 39., 100., 200.]) {
        let hit = geom::at_distance(&path, d).unwrap();
        let (nx, ny) = geom::normal(&hit);
        let bar = vertices(item);
        assert!(close((bar[0].x + bar[1].x) / 2., hit.p.x));
        assert!(close((bar[0].y + bar[1].y) / 2., hit.p.y));
        assert!(close((bar[1].x - bar[0].x).abs(), 10. * nx.abs()));
        assert!(close((bar[1].y - bar[0].y).abs(), 10. * ny.abs()));
    }
    assert_eq!(marks[1].style().unwrap().stroke, palette::get("warm"));
    assert_eq!(marks[3].style().unwrap().stroke, palette::get("accent"));
}

#[test]
fn other_marks_do_not_move_a_tick_on_a_long_decorated_path() {
    let draw = |marks: &str| {
        ok(&format!(
            "mark('bar', at=0.572) as @tick;
             draw line([0,0],[20000,0], decorate=options(wave=true,
                 amplitude=2, step=10), mark={marks});"
        ))
    };
    let one = draw("@tick");
    let many = draw("[@tick, @tick | with(at=0.25), @tick | with(at=0.5)]");
    let tick = vertices(&one.items[1]);
    assert_eq!(tick, vertices(&many.items[1]));
    // 1,144 full periods from the start lie at the same wave phase.
    assert!(close((tick[0].x + tick[1].x) / 2., 11440.));
    assert!(close((tick[0].y + tick[1].y) / 2., 0.));
    let path = geom::resolve(&one.items[0]).unwrap();
    let hit = geom::at(&path, 0.572).unwrap().p;
    assert!(close(hit.x, 11440.) && close(hit.y, 0.), "{hit:?}");
    let cut = draw("@tick | with(shorten='end')");
    let end = geom::at(&geom::resolve(&cut.items[0]).unwrap(), 1.)
        .unwrap()
        .p;
    assert!(close(end.x, hit.x) && close(end.y, hit.y), "{end:?}");
}

#[test]
fn shortening_must_leave_a_drawable_interval_between_the_marks() {
    let src = "mark('bar', distance=2, shorten='start') as @a;
               mark('bar', distance=8, shorten='end') as @b;
               draw line([0,0],[10,0], mark=[@b,@a]);";
    let fig = ok(src);
    let path = geom::resolve(&fig.items[0]).unwrap();
    assert!(close(geom::length(&path), 6.));
    assert!(err(&src.replace("@b,@a", "@b,@b")).contains("Only one mark"));
    assert!(err(&src.replace("distance=8", "distance=2")).contains("no path"));
    assert!(
        err(&src.replace("distance=8", "distance=2.0000009")).contains("too little")
    );
}

#[test]
fn marks_write_through_the_pdf_writer() {
    let fig = ok("draw line([0, 0],[100, 0], mark=[
            mark('Circle', at=0.5, fill='accent'),
            mark('Stealth', at=1, anchor='tip', shorten='end')
         ]);");
    let pdf = helixlang::pdf::to_pdf(&fig).expect("a mark figure should write a PDF");
    assert!(pdf.starts_with(b"%PDF-"));
    let svg = helixlang::svg::to_svg(&fig);
    assert!(svg.contains("<path"));
    assert!(close(fig.bounds.max.x, 100.0));
}

#[test]
fn marks_on_a_multi_subpath_path_follow_each_subpath() {
    let fig = ok(
        "draw paths(mark=mark('Circle', at=0.5, length=4, width=4)) {
            draw line([0, 0],[100, 0]);
            draw line([0, 50],[100, 50]);
         }",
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
fn svg_and_boolean_regions_use_their_resolved_outlines() {
    let fig = ok("mark('bar', at=0.25) as @tick;
         draw svg('M0 0 H0 M10 0 H90', mark=@tick);
         draw circle([0,0],30, name='a');
         draw circle([36,0],30, name='b');
         draw boolean('intersection','a','b', mark=@tick);");
    // Skip the first zero-length subpath. Only the next one carries a mark.
    assert_eq!(fig.items.len(), 6);
    let bar = vertices(&fig.items[1]);
    assert_eq!(bar.len(), 2);
    assert!(bar.iter().all(|p| close(p.x, 30.0)));
    let region = geom::resolve(&fig.items[4]).unwrap();
    let hit = geom::at(&region, 0.25).unwrap();
    let bar = vertices(&fig.items[5]);
    assert!(close((bar[0].x + bar[1].x) / 2., hit.p.x));
    assert!(close((bar[0].y + bar[1].y) / 2., hit.p.y));
}

#[test]
fn invalid_mark_specs_report_clear_diagnostics() {
    let msg = err("draw line([0,0],[10,0], mark=mark('Blob', at=0.5));");
    assert!(msg.contains("Unknown mark shape `Blob`"), "{msg}");
    let msg = err("draw line([0,0],[10,0], mark=mark('Circle', at=0.5, sparkle=true));");
    assert!(msg.contains("`sparkle`"), "{msg}");
    let msg = err("draw line([0,0],[10,0], mark=mark('Circle', at=1.5));");
    assert!(msg.contains("between 0 and 1"), "{msg}");
    let msg = err("draw line([0,0],[10,0], mark=mark('Circle', distance=20));");
    assert!(msg.contains("past the path's end"), "{msg}");
    let msg =
        err("draw line([0,0],[10,0], mark=mark('Circle', at=0.5, fill='not_a_color'));");
    assert!(msg.contains("No color named `not_a_color`"), "{msg}");
    let msg = err("draw line([0,0],[10,0], mark=0.5);");
    assert!(msg.contains("mark('circle'"), "{msg}");
    let msg =
        err("draw line([0,0],[10,0], mark=mark('Circle', at=0.5, anchor='left'));");
    assert!(msg.contains("Invalid `mark` argument `anchor`"), "{msg}");
    let msg = err(
        "draw line([0,0],[10,0], arrow='end', mark=mark('Stealth', at=1, shorten='end'));",
    );
    assert!(msg.contains("cannot be combined with `arrow`"), "{msg}");
    assert!(msg.contains("shorten='none'"), "{msg}");
    let msg = err("draw line([0,0],[10,0],[10,10], close=true,
            mark=mark('Circle', at=0.5, shorten='end'));");
    assert!(msg.contains("cannot shorten a closed path"), "{msg}");
    let msg = err("draw line([0,0],[0,0], mark=mark('Circle', at=0.5));");
    assert!(msg.contains("positive length"), "{msg}");
    let msg = err("draw paths(mark=mark('Circle', distance=50)) {
            draw line([0,0],[10,0]);
            draw line([0,10],[10,10]);
         }");
    assert!(msg.contains("needs a single subpath"), "{msg}");
    let msg = err("draw paths(mark=mark('Circle', at=0.5, shorten='end')) {
            draw line([0,0],[10,0]);
            draw line([0,10],[10,10]);
         }");
    assert!(msg.contains("needs a single subpath"), "{msg}");
    let msg = err(
        "draw paths() {\n  draw line([0,0],[10,0], mark=mark('Circle', at=0.5));\n}",
    );
    assert!(
        msg.contains("A statement inside `paths` writes only shapes"),
        "{msg}"
    );
}

#[test]
fn arrows_leave_mark_positions_on_the_written_path() {
    for arrow in ["start", "end", "both"] {
        let fig = ok(&format!(
            r#"draw line([0,0],[100,0], arrow='{arrow}', mark=[
                mark('Circle', at=0.25),
                mark('Circle', distance=100, shorten='none')
             ]);"#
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
    for reversed in [false, true] {
        for (end, t, x) in [("start", 0.0, 30.0), ("end", 1.0, 20.0)] {
            let fig = ok(&format!(
                r#"draw line([0,0],[100,0],
                    mark=mark('Circle', at=0.25, length=10, fill='none',
                        stroke='accent', shorten='{end}', reversed={reversed}));"#
            ));
            let path = geom::resolve(&fig.items[0]).unwrap();
            assert!(
                close(geom::at(&path, t).unwrap().p.x, x),
                "{end},reversed={reversed}"
            );
        }
    }
}
