use std::path::Path;

use helixlang::{Vars, compile, compile_with, svg};

#[test]
fn parses_every_skill_template() {
    let templates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("skills")
        .join("helixlang")
        .join("templates");
    let mut paths: Vec<_> = std::fs::read_dir(&templates)
        .unwrap_or_else(|error| panic!("{}: {error}", templates.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "hxs"))
        .collect();
    paths.sort();

    assert!(!paths.is_empty(), "no HelixLang skill templates were found");
    for path in paths {
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        helixlang::parse::parse_with(&source, &Vars::new(), helixlang::Font::builtin())
            .unwrap_or_else(|errors| {
                panic!("{} failed to parse: {errors:?}", path.display())
            });
        compile(&source).unwrap_or_else(|errors| {
            panic!("{} failed to compile: {errors:?}", path.display())
        });
    }
}

#[test]
fn parses_every_figure_and_tutorial_source() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = Vec::new();
    collect_hxs(&root.join("figures"), &mut paths);
    collect_hxs(&root.join("docs").join("tutorials"), &mut paths);
    paths.sort();

    let vars = coverage_vars();
    assert!(
        !paths.is_empty(),
        "no figure or tutorial sources were found"
    );
    for path in paths {
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        helixlang::parse::parse_with(&source, &vars, helixlang::Font::builtin())
            .unwrap_or_else(|errors| {
                panic!("{} failed to parse: {errors:?}", path.display())
            });
        compile_with(&source, &vars).unwrap_or_else(|errors| {
            panic!("{} failed to compile: {errors:?}", path.display())
        });
    }
}

#[test]
fn tutorial_examples_compile_and_excerpts_match_the_drawings() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
    let mut lessons = 0;
    for entry in std::fs::read_dir(docs.join("tutorials")).unwrap() {
        let doc = entry.unwrap().path();
        if doc.extension().is_none_or(|ext| ext != "md") || doc.ends_with("README.md") {
            continue;
        }
        let text = std::fs::read_to_string(&doc).unwrap();
        // The data import tutorial only shows shell commands.
        if !text.contains("```hxs") {
            continue;
        }
        let mut path = doc.with_extension("hxs");
        if !path.is_file() {
            path = docs
                .join("examples")
                .join(doc.file_stem().unwrap())
                .join(path.file_name().unwrap());
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let mut standalone = 0;
        for section in text.split("\n## ") {
            let title = section.lines().next().unwrap_or_default();
            for excerpt in fenced_examples(section, "hxs") {
                if title == "独立示例" {
                    standalone += 1;
                    let figure = compile(&excerpt).unwrap_or_else(|errors| {
                        panic!("{}:\n{excerpt}\n{errors:?}", doc.display())
                    });
                    assert!(!figure.items.is_empty(), "{}", doc.display());
                } else {
                    // The complete drawing supplies the surrounding bindings and names.
                    assert!(
                        source.contains(excerpt.trim()),
                        "{} ({title}) differs from {}:\n{excerpt}",
                        doc.display(),
                        path.display()
                    );
                }
            }
        }
        assert_eq!(standalone, 1, "{}", doc.display());
        lessons += 1;
    }
    assert_eq!(lessons, 6, "expected six illustrated lessons");
}

#[test]
fn parses_typed_host_inputs() {
    let mut point_runs = Vars::new();
    point_runs.insert(
        "at".to_owned(),
        helixlang::Var::Points(vec![(10.0, 20.0), (30.0, 40.0)]),
    );
    point_runs.insert(
        "name".to_owned(),
        helixlang::Var::Words(vec!["first".to_owned(), "second".to_owned()]),
    );
    assert_parses_and_compiles(
        "each zip_strict(@at,@name) as [@p,@n] { draw point(@p,@n, dot=true); }",
        &point_runs,
    );

    let mut rows = Vars::new();
    rows.insert(
        "rows".to_owned(),
        helixlang::Var::Records(vec![
            helixlang::record([
                ("x", helixlang::Var::Num(20.0)),
                ("y", helixlang::Var::Num(5.0)),
                ("label", helixlang::Var::Text("B".to_owned())),
            ]),
            helixlang::record([
                ("x", helixlang::Var::Num(10.0)),
                ("y", helixlang::Var::Num(15.0)),
                ("label", helixlang::Var::Text("A".to_owned())),
            ]),
        ]),
    );
    assert_parses_and_compiles(
        "sort_by(@rows, r => @r:x) as @ordered;
 map(@ordered, r => [@r:x,@r:y]) as @curve;
 len(@ordered) as @count;
 item(@ordered, 0) as @first;
 draw line(@curve, stroke='accent');
 draw text([0, @count],@first:label, size=12);",
        &rows,
    );

    let mut polyline = Vars::new();
    polyline.insert(
        "curve".to_owned(),
        helixlang::Var::Polyline(vec![(0.0, 0.0), (20.0, 30.0), (40.0, 0.0)]),
    );
    assert_parses_and_compiles("draw line(@curve, stroke='accent');", &polyline);

    let mut labels = Vars::new();
    labels.insert(
        "caption".to_owned(),
        helixlang::Var::Text("数据标签".to_owned()),
    );
    assert_parses_and_compiles("draw text([0, 0],@caption, size=12);", &labels);
}

fn manual_inputs(source: &str) -> Vars {
    let mut vars = Vars::new();
    for (name, tsv) in [
        ("chart", include_str!("../docs/spec/chart.tsv")),
        ("data", include_str!("../docs/spec/data.tsv")),
        ("tree", include_str!("../docs/spec/tree.tsv")),
        ("coverage", include_str!("../figures/coverage.tsv")),
    ] {
        if source.contains(&format!("@{name}")) {
            vars.insert(name.into(), helixlang::table::read(tsv).unwrap().rows);
        }
    }
    vars
}

#[test]
fn parses_grammar_manual_examples() {
    for (manual, count) in [
        (include_str!("../docs/HELIXLANG.md"), 11),
        (include_str!("../docs/spec/tree.md"), 8),
        (include_str!("../docs/spec/chart.md"), 31),
        (include_str!("../docs/spec/arrows.md"), 25),
        (include_str!("../docs/spec/output.md"), 2),
        (include_str!("../docs/spec/ir.md"), 1),
        (include_str!("../docs/spec/rendering.md"), 1),
        (include_str!("../docs/spec/text.md"), 17),
        (include_str!("../docs/spec/paths.md"), 75),
        (include_str!("../docs/spec/projection.md"), 7),
        (include_str!("../docs/spec/nodes.md"), 57),
        (include_str!("../docs/spec/painting.md"), 10),
    ] {
        let examples = fenced_examples(manual, "hxs");
        assert_eq!(examples.len(), count, "{}", manual.lines().next().unwrap());
        for source in examples {
            assert_parses_and_compiles(&source, &manual_inputs(&source));
        }
    }
}

fn section_drawings(doc: &str, heading: &str) -> Vec<String> {
    let rest = doc
        .split_once(heading)
        .unwrap_or_else(|| panic!("missing {heading}"))
        .1;
    let mut section = rest.split("\n## ").next().unwrap();
    if heading.starts_with("### ") {
        section = section.split("\n### ").next().unwrap();
    }
    fenced_examples(section, "hxs")
}

fn section_drawing(doc: &str, heading: &str) -> helixlang::Figure {
    let [source]: [String; 1] = section_drawings(doc, heading).try_into().unwrap();
    compile_with(&source, &manual_inputs(&source)).unwrap()
}

#[test]
fn documented_tree_layouts_place_nodes_and_labels() {
    use helixlang::{Item, P};

    let spec = include_str!("../docs/spec/tree.md");
    let tree = section_drawing(spec, "## 叶序与枝长");
    for (name, x, y) in [
        ("R", 20., 70.),
        ("X", 60., 100.),
        ("A", 100., 120.),
        ("B", 180., 80.),
        ("C", 100., 40.),
    ] {
        assert_eq!(tree.names[&format!("t_{name}")].at(), P::new(x, y));
    }

    let annotated = section_drawing(spec, "### 按属名对齐");
    assert_eq!(annotated.names["t_Danio"].at().y, 30.);
    assert!(annotated.items.iter().any(|item| matches!(item,
        Item::Text { text, pos, .. } if text == "Vertebrates" && *pos == P::new(310.,30.)
    )));

    let time = section_drawing(spec, "## 时间轴");
    for (label, x) in [("X", 45.), ("0", 20.), ("4", 220.)] {
        assert!(
            time.items
                .iter()
                .any(|item| matches!(item, Item::Text { text, pos, .. }
            if text == label && pos.x == x))
        );
    }
    let pruned = section_drawing(spec, "## 折叠与入枝");
    assert_eq!(pruned.names["t_X"].at(), P::new(100., 100.));
    assert_eq!(pruned.names["t_C"].at(), P::new(180., 60.));
    assert!(!pruned.names.contains_key("t_A") && !pruned.names.contains_key("t_B"));

    let tidy = section_drawing(spec, "## 按节点框排树");
    assert_eq!(tidy.names["t_S"].at(), P::new(40., 90.));
    let Item::Circle { center, .. } = tidy.items.last().unwrap() else {
        panic!("expected a marker at the east anchor");
    };
    assert!(center.x > tidy.names["t_NP"].at().x);
    assert_eq!(center.y, tidy.names["t_NP"].at().y);
}

#[test]
fn documented_chart_series_share_axes_and_keep_separate_runs() {
    use helixlang::{Item, P};

    let spec = include_str!("../docs/spec/chart.md");
    let samples = section_drawing(spec, "## 表与列");
    assert!(samples.items.iter().any(|item| matches!(item,
        Item::Line { pts, .. } if pts.len() == 5 && pts[2] == P::new(136.,123.6)
    )));
    assert!(samples.items.iter().any(|item| matches!(item,
        Item::Line { pts, .. } if pts.as_slice() == [P::new(136.,120.), P::new(136.,148.8)]
    )));
    let log = section_drawing(spec, "## 对数轴");
    assert!(log.items.iter().any(|item| matches!(item,
        Item::Line { pts, .. } if pts.as_slice() == [P::new(0.,24.), P::new(120.,96.), P::new(240.,60.)]
    )));

    for (heading, diagonals) in [
        (
            "## 折线与误差带",
            &[(0., 60., 48., 40.), (192., 100., 240., 40.)][..],
        ),
        (
            "## 分类轴与柱形",
            &[
                (12., 40., 108., 100.),
                (132., 40., 228., 20.),
                (12., 100., 108., 140.),
                (132., 20., 228., 0.),
            ][..],
        ),
        (
            "## 直方图",
            &[
                (0., 0., 40., 120.),
                (40., 0., 120., 80.),
                (160., 0., 240., 40.),
            ][..],
        ),
    ] {
        let fig = section_drawing(spec, heading);
        let areas = fig
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Line {
                    pts,
                    closed: true,
                    style,
                    ..
                } if style.fill.is_some() => {
                    Some((pts[0].x, pts[0].y, pts[2].x, pts[2].y))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(areas, diagonals, "{heading}");
    }
}

#[test]
fn documented_path_midpoint_and_svg_frame_use_the_compiled_geometry() {
    use helixlang::{Item, P, geom};

    let figure = section_drawing(include_str!("../docs/spec/ir.md"), "## 路径几何");
    let [line, Item::Circle { center, .. }] = &figure.items[..] else {
        panic!("expected a path and its midpoint");
    };
    let path = geom::resolve(line).unwrap();
    assert_eq!(geom::length(&path), 70.);
    let hit = geom::at(&path, 0.5).unwrap();
    assert_eq!(hit.p, P { x: 30., y: 5. });
    assert_eq!(hit.tangent, (0., 1.));
    assert_eq!(hit.p, *center);
    assert_eq!(geom::at_distance(&path, 35.).unwrap().p, hit.p);

    let frame =
        section_drawing(include_str!("../docs/spec/rendering.md"), "## SVG 坐标");
    assert_eq!(frame.bounds.size(), (144., 144.));
    assert!(svg::to_svg(&frame).contains(r#"viewBox="-12 -132 144 144""#));
}

#[test]
fn documented_regions_use_closed_contours_and_keep_the_hole() {
    use helixlang::Item;

    let spec = include_str!("../docs/spec/paths.md");
    let pair = section_drawing(spec, "### 同一对正方形");
    assert!(matches!(&pair.items[0], Item::Path { subpaths, .. }
        if subpaths.len() == 2 && subpaths.iter().all(|part| part.closed)));
    let ring = section_drawing(spec, "### 用结果裁切");
    let Some(Item::Clip { region, items }) = ring.items.last() else {
        panic!("expected a strip clipped to the ring");
    };
    assert!(matches!(region.as_ref(), Item::Path {subpaths,..} if subpaths.len() == 2));
    assert!(matches!(&items[..], [Item::Rect { .. }]));
}

#[test]
fn documented_projections_keep_positions_and_source_lines() {
    use helixlang::{Font, Item, P, compile_with_source_map};

    let spec = include_str!("../docs/spec/projection.md");
    let rotated = section_drawing(spec, "## 对象与视角");
    assert!(matches!(&rotated.items[..],
        [Item::Line { .. }, Item::Circle { center, .. }, Item::Text {pos,..}]
        if center.x.abs() < 1e-5 && center.y == 40. && *pos == P::new(8.,36.)
    ));

    let mapped = |heading: &str, origins: &[u32]| {
        let [src]: [String; 1] = section_drawings(spec, heading).try_into().unwrap();
        let figure =
            compile_with_source_map(&src, &Vars::new(), Font::builtin()).unwrap();
        let lines: Vec<_> = figure.origins().iter().map(|o| o.line).collect();
        assert_eq!(lines, origins, "{src}");
        figure
    };
    let clipped = mapped("## 透视与近平面", &[6, 4, 4, 3]);
    assert!(matches!(&clipped.figure().items[..],
        [Item::Text { pos, .. }, Item::Line { pts: a, .. }, Item::Line { pts: b, .. },
         Item::Circle { center, r: 3., .. }]
        if *pos == P::new(5.,-20.) && *center == P::new(20.,24.)
            && a.as_slice() == [P::new(10.,0.),P::new(50.,0.)]
            && b.as_slice() == [P::new(50.,12.),P::new(10.,12.)]
    ));
    let faces = mapped("## 相交面的绘制次序", &[2, 5, 2]);
    for (item, (lo, hi)) in
        faces
            .figure()
            .items
            .iter()
            .zip([(-60., 0.), (-40., 40.), (0., 60.)])
    {
        assert!(matches!(item, Item::Line {pts, closed:true, ..}
            if pts.len() == 4 && pts.iter().filter(|p| p.x == lo).count() == 2
                && pts.iter().filter(|p| p.x == hi).count() == 2));
    }

    let plane = section_drawing(spec, "## 坐标平面与路径锚点");
    assert_eq!(plane.names["A"].at(), P::new(10., 20.));
    assert_eq!(plane.names["B"].at(), P::new(130., 60.));
}

#[test]
fn documented_shape_sizes_anchors_and_borders_survive_layout() {
    use helixlang::{Item, P};

    let spec = include_str!("../docs/spec/nodes.md");
    let [frames, pair]: [String; 2] = section_drawings(spec, "### 用点和形状定框")
        .try_into()
        .unwrap();
    let fit = compile(&frames).unwrap();
    assert!(matches!(&fit.items[3], Item::Rect { min, max, .. }
        if (max.x - min.x, max.y - min.y) == (258., 78.)));
    assert!(matches!(&fit.items[4], Item::Circle { center, r, .. }
        if *center == P::new(105., 15.) && (r - 113_f32.hypot(23.)).abs() < 1e-4));

    let padded = compile(&pair).unwrap();
    assert!(matches!(&padded.items[2], Item::Rect { min, max, .. }
        if *min == P::new(-8., -8.) && *max == P::new(312., 68.)));

    for (heading, rotations) in [
        ("### 菱形、三角形与飞镖", &[0., 0., 0., 45.][..]),
        ("### 边框与文字的转角", &[0., 0., 45., 45.][..]),
        ("### 梯形的角与边", &[0., 0.][..]),
    ] {
        let fig = section_drawing(spec, heading);
        let borders = fig.items.iter().filter(|item| {
            matches!(item, Item::Line { closed: true, style, .. } if style.stroke.is_some())
        });
        assert_eq!(borders.count(), rotations.len(), "{heading}");
        let angles = fig.items.iter().filter_map(|item| match item {
            Item::Text { rotate, .. } => Some(*rotate),
            _ => None,
        });
        assert!(angles.eq(rotations.iter().copied()), "{heading}");
    }
}

#[test]
fn documented_spacing_starts_at_the_rim_or_the_explicit_anchor() {
    let net = section_drawing(
        include_str!("../docs/tutorials/02-a-petri-net.md"),
        "## 独立示例",
    );
    let boxes =
        section_drawing(include_str!("../docs/spec/coordinates.md"), "### 量中心");
    assert_eq!(net.names["w1"].at().y - net.names["c1"].at().y, 78.);
    assert_eq!(boxes.names["a"].at().y - boxes.names["b"].at().y, 60.);
}

#[test]
fn documented_transforms_place_anchors_in_canvas_coordinates() {
    use helixlang::{Item, P};

    let local = section_drawing(
        include_str!("../docs/spec/coordinates.md"),
        "### 路径锚点与局部坐标",
    );
    assert_eq!(local.names["p"].at(), P::new(30., 0.));
    assert!(matches!(&local.items[1], Item::Circle { center, .. }
        if *center == local.names["p"].at()));

    let scaled = section_drawing(include_str!("../docs/spec/groups.md"), "### 局部变换");
    assert!(matches!(&scaled.items[..], [
        Item::Rect { min, max, .. }, Item::Text { size: 12., .. }, Item::Circle { center, .. }
    ] if *min == P::new(40., 80.) && *max == P::new(200., 160.)
        && *center == P::new(204., 120.)));
}

#[test]
fn documented_bends_distinguish_local_points_from_canvas_steps() {
    use helixlang::{Item, Seg};

    let spec = include_str!("../docs/spec/coordinates.md");
    let [src]: [String; 1] = section_drawings(spec, "### 旋转组中的拐点")
        .try_into()
        .unwrap();
    let local = compile(&src).unwrap();
    let [.., Item::Line { pts, .. }, Item::Circle { center, .. }] = &local.items[..]
    else {
        panic!("expected a local corner and its marker");
    };
    assert_eq!(pts[1], *center);
    assert!((center.x - 172.76).abs() < 0.01 && (center.y - 101.04).abs() < 0.01);

    let src = src.replace("xy([120, 60],[0, 0]),[120, 60]", "hv([120, 60])");
    let canvas = compile(&src).unwrap();
    let [.., Item::Path { subpaths, .. }, _] = &canvas.items[..] else {
        panic!("expected a horizontal step followed by a vertical one");
    };
    let [Seg::Line(corner), Seg::Line(end)] = &subpaths[0].segs[..] else {
        panic!("expected two straight segments");
    };
    assert_eq!(*end, pts[2]);
    assert!((corner.x - 152.24).abs() < 0.01 && corner.y == 60.);
}

#[test]
fn documented_radii_connect_each_center_to_its_arc_start() {
    use helixlang::{Item, P, geom};

    let fig = section_drawing(include_str!("../docs/spec/coordinates.md"), "### 三瓣");
    let guides: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, style, .. } if style.dash.is_some() => {
                Some(pts.as_slice())
            }
            _ => None,
        })
        .collect();
    let arcs: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Arc { center, .. } => Some((*center, geom::resolve(item).unwrap())),
            _ => None,
        })
        .collect();
    assert_eq!((guides.len(), arcs.len()), (3, 3));
    // The drawing rounds the construction points to two decimal places.
    let close = |a: P, b: P| (a.x - b.x).hypot(a.y - b.y) < 0.01;
    for (guide, (center, arc)) in guides.into_iter().zip(arcs) {
        let start = geom::at(&arc, 0.).unwrap().p;
        let &[a, b] = guide else {
            panic!("expected a straight radius")
        };
        assert!(
            close(a, center),
            "guide starts at {a:?}, expected {center:?}"
        );
        assert!(close(b, start), "guide ends at {b:?}, expected {start:?}");
    }
}

#[test]
fn documented_continuations_use_the_previous_endpoint() {
    use helixlang::Item;

    let spec = include_str!("../docs/spec/paths.md");
    let arcs = section_drawing(spec, "## 接续上一笔");
    assert!(matches!(&arcs.items[2], Item::Arc { center, .. }
        if (center.x + 30.).abs() < 0.001 && center.y.abs() < 0.001));
    let chain = section_drawing(spec, "### 接成一条曲线");
    assert!(
        matches!(chain.items.last(), Some(Item::Path { subpaths, .. })
        if subpaths.len() == 1 && subpaths[0].segs.len() == 2)
    );
}

#[test]
fn documented_intersections_select_points_on_the_drawn_segments() {
    use helixlang::P;

    let spec = include_str!("../docs/spec/paths.md");
    let [circles, pair, ray]: [String; 3] =
        section_drawings(spec, "## 求交与选点").try_into().unwrap();
    let coordinates = include_str!("../docs/spec/coordinates.md");
    let crossing = |source: &str, name: &str| compile(source).unwrap().names[name].at();
    let top = crossing(&circles, "C");
    assert!(top.y > 133.);
    for (x, y) in [(148., 118.), (226., 133.)] {
        assert!(((top.x - x).hypot(top.y - y) - 78_f32.hypot(15.)).abs() < 1e-4);
    }
    assert_eq!(crossing(&pair, "c"), P::new(12., 16.));
    assert_eq!(crossing(&ray, "G"), P::new(90., 50.));
    let triangle = section_drawing(coordinates, "### 两条中线的交点");
    let center = triangle.names["g"].at();
    assert!((center.x - 380. / 3.).abs() < 1e-4 && (center.y - 205. / 3.).abs() < 1e-4);
    let curves = section_drawing(coordinates, "### 两条曲线之间的区间");
    let left = curves.names["l"].at();
    let right = curves.names["r"].at();
    assert!((right.x - 234.85).abs() < 0.01 && (right.y - 75.).abs() < 0.01);
    assert!((left.x - 65.15).abs() < 0.01 && (left.y - 75.).abs() < 0.01);
}

#[test]
fn documented_arrowheads_and_stops_match_the_drawn_lines() {
    use helixlang::{Arrow, geom};

    let spec = include_str!("../docs/spec/arrows.md");
    let fig = section_drawing(spec, "## 默认箭头与具名箭头");
    let expected = [(8., 6.72, 78.81), (8.05, 9.29, 79.13), (8.66, 10., 79.13)];
    assert_eq!(fig.items.len(), expected.len());
    for (item, (length, width, stop)) in fig.items.iter().zip(expected) {
        let style = item.style().unwrap();
        let (tips, count) = style.heads.list(Arrow::End, style.width);
        assert_eq!(count, 1);
        assert!((tips[0].length - length).abs() < 0.01);
        assert!((tips[0].width - width).abs() < 0.01);
        assert!((geom::length(&geom::resolve(item).unwrap()) - stop).abs() < 0.01);
    }

    let fig = section_drawing(spec, "### 在内侧箭头处停靠");
    assert_eq!(fig.items.len(), 2);
    for (item, end) in fig.items.iter().zip([105.69, 108.]) {
        let path = geom::resolve(item).unwrap();
        assert!((geom::at(&path, 1.).unwrap().p.x - end).abs() < 0.01);
    }

    let fig = section_drawing(spec, "### 停靠位置的计算");
    let ends = [(1.07, 98.93), (6.96, 87.14), (1.07, 98.93), (1.07, 82.32)];
    assert_eq!(fig.items.len(), ends.len());
    for (item, (start, end)) in fig.items.iter().zip(ends) {
        let path = geom::resolve(item).unwrap();
        assert!((geom::at(&path, 0.).unwrap().p.x - start).abs() < 0.01);
        assert!((geom::at(&path, 1.).unwrap().p.x - end).abs() < 0.01);
    }
}

#[test]
fn documented_marks_measure_the_path_before_shortening() {
    use helixlang::{Item, P, geom};

    let spec = include_str!("../docs/spec/arrows.md");
    let [arrow, array, trimmed]: [String; 3] = section_drawings(spec, "## 路径上的记号")
        .try_into()
        .unwrap();
    let ticks = compile(&array).unwrap();
    assert_eq!(ticks.items.len(), 4);
    for (item, x) in ticks.items[1..].iter().zip([25., 50., 75.]) {
        let bar = geom::resolve(item).unwrap();
        assert_eq!(geom::at(&bar, 0.5).unwrap().p, P::new(x, 0.));
    }
    let marked = compile(&arrow).unwrap();
    let cut = compile(&trimmed).unwrap();
    let [host, _, Item::Circle { center, .. }] = &cut.items[..] else {
        panic!("expected a shortened path, a mark and the original endpoint");
    };
    assert_eq!(geom::length(&geom::resolve(host).unwrap()), 76.);
    assert_eq!(*center, P::new(100., 0.));
    for (fig, x) in [(&marked, 40.), (&cut, 80.)] {
        let mark = geom::resolve(&fig.items[1]).unwrap();
        let a = geom::at(&mark, 0.).unwrap().p;
        let b = geom::at(&mark, 0.5).unwrap().p;
        assert!(((a.x + b.x) / 2. - x).abs() < 0.01);
    }
}

#[test]
fn documented_line_options_and_branch_labels_use_distinct_measurements() {
    use helixlang::Item;

    let spec = include_str!("../docs/spec/painting.md");
    let fig = section_drawing(spec, "## 线型与双线");
    let [
        Item::Line { style: dashed, .. },
        Item::Line { style: double, .. },
        tree @ ..,
    ] = &fig.items[..]
    else {
        panic!("expected two lines and a tree");
    };
    assert_eq!(dashed.dash.unwrap().parts(), [6., 3.]);
    assert_eq!(dashed.dashphase, 2.);
    assert_eq!((double.width, double.core), (2., Some(4.)));
    assert!(tree.iter().any(|item| matches!(item,
        Item::Text { text, pos, size: 12., .. } if text == "X" && pos.x == 120. && pos.y > 60.
    )));

    let paths = include_str!("../docs/spec/paths.md");
    let expanded = section_drawing(paths, "### 短划与空档");
    let [_, original, longer, _, shorter] = &expanded.items[..] else {
        panic!("expected two pairs of dashed lines on a background");
    };
    for (line, phase, gap) in [
        (original, 0., 10.),
        (longer, 20., 10.71),
        (shorter, 20., 14.17),
    ] {
        let style = line.style().unwrap();
        let dash = style.dash.unwrap();
        assert_eq!((dash.parts()[0], style.dashphase), (20., phase));
        assert!((dash.parts()[1] - gap).abs() < 0.01);
    }
}

#[test]
fn the_ball_shading_table_matches_the_emitted_colour_stops() {
    let spec = include_str!("../docs/spec/painting.md");
    let chapter = spec
        .split_once("### 渐变")
        .unwrap()
        .1
        .split("\n### ")
        .next()
        .unwrap();
    let [ball]: [String; 1] = fenced_examples(chapter, "hxs").try_into().unwrap();
    let page = svg::to_svg(&compile(&ball).unwrap());
    let mut stops = page.split("<stop ").skip(1);
    let mut count = 0;
    for line in chapter.lines().filter(|s| s.starts_with('|')).skip(2) {
        let mut fields = line.trim_matches('|').split('|').map(str::trim);
        let offset = fields.next().unwrap();
        let color = fields.nth(1).unwrap().trim_matches('`');
        let expected = format!(r#"offset="{offset}" stop-color="{color}""#);
        assert!(
            stops.next().unwrap().starts_with(&expected),
            "{line}: {page}"
        );
        count += 1;
    }
    assert_eq!(count, 5);
    assert!(stops.next().is_none());
}

#[test]
fn documented_runs_and_inline_formulas_preserve_their_spacing() {
    use helixlang::Item;

    let text = include_str!("../docs/spec/text.md");
    let title = section_drawing(text, "### 多段文字的起点");
    assert_eq!(title.items.len(), 3);
    for (run, (x, width)) in
        title
            .items
            .iter()
            .zip([(0., 101.57), (105., 13.92), (123., 9.18)])
    {
        assert!(matches!(run, Item::Text { pos, text_length: Some(w), .. }
            if pos.x == x && (w - width).abs() < 0.005));
    }

    let row = section_drawing(text, "### 正文与公式之间的间距");
    assert!(matches!(&row.items[..], [
        Item::Text { pos: a, text_length: Some(_), .. },
        Item::Math { pos: x, .. },
        Item::Text { pos: b, text_length: None, .. },
    ] if a.x == 0. && b.x == 26. && a.y == x.y && x.y == b.y));
}

#[test]
fn documented_frames_measure_prior_ink_and_overlapping_strokes() {
    use helixlang::Item;

    let painting = include_str!("../docs/spec/painting.md");
    let frame = section_drawing(painting, "### 读取当前画框");
    assert!(matches!(&frame.items[1], Item::Rect { min, max, .. }
        if (max.x - min.x, max.y - min.y) == (41., 41.)));
    assert_eq!(frame.bounds.size(), (42., 42.));

    let frame = section_drawing(painting, "### 同一路径的多次绘制");
    assert_eq!(frame.bounds.size(), (144., 144.));
    assert!(matches!(&frame.items[..], [
        Item::Rect { style: outer, .. }, Item::Rect { style: inner, .. },
    ] if outer.width == 24. && inner.width == 12.));
}

#[test]
fn documented_labels_distinguish_shape_and_page_directions() {
    use helixlang::Item;

    let text = include_str!("../docs/spec/text.md");
    let labels = section_drawing(text, "### 旋转形状上的标注");
    assert!(labels.items.iter().any(|item| matches!(item,
        Item::Text { pos, text, rotate: 0., .. } if text == "B" && pos.x < 60. && pos.y > 40.
    )));
    assert!(labels.items.iter().any(|item| matches!(item,
        Item::Text { pos, text, .. } if text == "C" && pos.x == 138.
    )));
}

#[test]
fn documented_math_styles_share_a_baseline_and_change_the_fraction() {
    use helixlang::{Item, MathStyle};

    let spec = include_str!("../docs/spec/text.md");
    let [example]: [String; 1] =
        section_drawings(spec, "## 公式样式").try_into().unwrap();
    let fig = compile(&example).unwrap();
    let [
        Item::Math {
            pos: a,
            metrics: display,
            style: MathStyle::Display,
            ..
        },
        Item::Math {
            pos: b,
            metrics: inline,
            style: MathStyle::Inline,
            ..
        },
    ] = &fig.items[..]
    else {
        panic!("expected the same fraction in both styles");
    };
    assert_eq!(a.y, b.y);
    assert!(display.ascent > inline.ascent && display.descent > inline.descent);
    for invalid in ["inline", "inline=1"] {
        assert!(compile(&example.replace("inline=true", invalid)).is_err());
    }
}

#[test]
fn documented_text_boxes_use_the_column_and_the_given_vertical_metrics() {
    use helixlang::Item;

    let spec = include_str!("../docs/spec/nodes.md");
    for (heading, expected) in [
        (
            "### 内边距",
            &[(25.94, 19.2, 1), (37.94, 31.2, 1), (61.94, 55.2, 1)][..],
        ),
        ("### 显式换行", &[(64., 43.2, 2); 3][..]),
        (
            "### 上高与下深",
            &[(11.62, 20.4, 1), (11.62, 27., 1), (11.62, 27., 1)][..],
        ),
        (
            "### 按列宽折行",
            &[(202., 26.4, 1), (132., 40.8, 2), (82., 55.2, 3)][..],
        ),
        ("### 中文的折点", &[(122., 40.8, 2)][..]),
        ("### 两端对齐", &[(200., 67.2, 3), (200., 67.2, 11)][..]),
    ] {
        let fig = section_drawing(spec, heading);
        // Each frame follows the background and precedes its own text runs.
        let boxes = fig.items[1..]
            .chunk_by(|_, item| !matches!(item, Item::Rect { .. }))
            .collect::<Vec<_>>();
        assert_eq!(boxes.len(), expected.len(), "{heading}");
        for (items, &(w, h, n)) in boxes.into_iter().zip(expected) {
            let [
                Item::Rect {
                    min, max, style, ..
                },
                runs @ ..,
            ] = items
            else {
                panic!("expected a rectangle in {heading}");
            };
            assert!(style.stroke.is_some());
            assert!((max.x - min.x - w).abs() < 0.005, "{heading}");
            assert!((max.y - min.y - h).abs() < 0.005, "{heading}");
            assert_eq!(runs.len(), n, "{heading}");
        }
    }
}

#[test]
fn both_readmes_have_standalone_drawings() {
    use helixlang::{Item, execute, expr::Value};

    let en = include_str!("../README.md");
    let zh = include_str!("../README.zh-CN.md");
    let examples = fenced_examples(en, "hxs");
    assert_eq!(examples, fenced_examples(zh, "hxs"));
    let [first, pipeline, standard, project]: [String; 4] = examples.try_into().unwrap();
    assert_eq!(execute(&standard).unwrap().figure.items.len(), 3);
    let files = [
        ("main.hxs".into(), project),
        (
            "dot.hxs".into(),
            r#"p => circle(@p,3,fill="accent")"#.into(),
        ),
    ]
    .into();
    let mapped = helixlang::compile_files(
        "main.hxs",
        &files,
        &Vars::new(),
        helixlang::Font::builtin(),
    )
    .unwrap();
    assert_eq!(mapped.figure().items.len(), 2);
    assert_parses_and_compiles(&pipeline, &Vars::new());

    // The Rust snippets also embed programs outside the hxs fences.
    let embedded = [en, zh].map(|doc| {
        let (_, rest) = doc.split_once("helixlang::execute(\"").unwrap();
        rest.split_once("\")").unwrap().0
    });
    for program in [first.as_str(), embedded[0], embedded[1]] {
        let run = execute(program).unwrap();
        assert_eq!(run.result, Some(Value::Int(20)));
        assert!(matches!(
            &run.figure.items[..],
            [Item::Circle { r: 10., .. }]
        ));
    }
}

#[test]
fn both_readme_banners_show_an_executable_unit_circle() {
    for banner in [
        include_str!("../assets/readme/hero.svg"),
        include_str!("../assets/readme/hero.zh-CN.svg"),
    ] {
        let (_, group) = banner.split_once(r#"<g id="source""#).unwrap();
        let (group, _) = group.split_once("</g>").unwrap();
        // Each code line is a text element with highlighted spans, after a caption.
        let lines: Vec<String> = group
            .lines()
            .filter(|line| line.trim_start().starts_with("<text "))
            .skip(1)
            .map(|line| line.trim().split(['<', '>']).step_by(2).collect())
            .collect();
        assert_eq!(lines.len(), 5);
        let source = lines.join("\n");
        let figure =
            compile(&source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
        assert_eq!(figure.items.len(), 4, "{source}");
    }
}

#[test]
fn current_release_examples_compile() {
    let changes = include_str!("../CHANGELOG.md");
    let unreleased = changes.split("\n## ").nth(1).unwrap();
    for source in fenced_examples(unreleased, "hxs") {
        assert_parses_and_compiles(&source, &Vars::new());
    }
}

#[test]
fn specification_walkthrough_returns_the_count_and_draws_each_position() {
    use helixlang::{Item, execute, expr::Value};

    let manual = include_str!("../docs/spec/README.md");
    let [source]: [String; 1] = fenced_examples(manual, "hxs").try_into().unwrap();
    let run = execute(&source).unwrap();
    assert_eq!(run.result, Some(Value::Int(3)));
    assert_eq!(run.figure.items.len(), 3);
    for (item, x) in run.figure.items.iter().zip([10., 30., 50.]) {
        assert!(matches!(item, Item::Circle { center, r: 4., .. }
            if center.x == x && center.y == 8.));
    }
}

#[test]
fn spec_examples_run_in_the_documented_host() {
    use helixlang::expr::{self, Value::*};

    let programs = include_str!("../docs/spec/programs.md");
    let guide = include_str!("../docs/spec/data.md");
    let coordinates = include_str!("../docs/spec/coordinates.md");
    let drawings = include_str!("../docs/spec/graphics.md");
    for (document, count) in [
        (guide, 13),
        (coordinates, 37),
        (drawings, 8),
        (include_str!("../docs/spec/groups.md"), 12),
    ] {
        let drawings = fenced_examples(document, "hxs");
        assert_eq!(drawings.len(), count);
        for source in drawings {
            assert_parses_and_compiles(&source, &manual_inputs(&source));
        }
    }

    let mut results = Vec::new();
    for document in [programs, guide] {
        for source in fenced_examples(document, "helixexpr") {
            let program = expr::parse(&source).unwrap().bind(&[]).unwrap();
            let value = program.eval(&[]).unwrap().unwrap();
            assert_eq!(program.optimized().eval(&[]), Ok(Some(value.clone())));
            assert_eq!(
                helixlang::execute(&source).unwrap().result,
                Some(value.clone())
            );
            results.push(value);
        }
    }
    assert_eq!(
        results,
        [
            Int(60),
            List([Int(12), Int(6)].into()),
            Int(11),
            List([List([Int(100), Int(80), Int(60)].into()), Int(3), Int(60)].into()),
            List(["002", "001", "003"].map(|id| Text(id.into())).into()),
            List([Int(0), Int(3), Int(10)].into()),
            Text("Depth: 1.250".into())
        ]
    );
}

#[test]
fn documented_unit_circle_agrees_with_and_without_destructuring() {
    use helixlang::{Item, P};

    for (doc, heading) in [
        (
            include_str!("../docs/spec/coordinates.md"),
            "### 用单位圆核对角度",
        ),
        (include_str!("../docs/spec/data.md"), "### 角度和弧度"),
    ] {
        let fig = section_drawing(doc, heading);
        assert!(matches!(&fig.items[..], [
            Item::Circle { center: origin, r: 130., .. }, Item::Circle { center: point, r: 3., .. }
        ] if *origin == P::new(250., 270.) && (point.x - 362.5833).abs() < 0.0001
            && point.y == 335.));
    }
}

#[test]
fn path_steps_and_bound_drawings_match_their_explicit_geometry() {
    for (guide, section, direct) in [
        (
            include_str!("../docs/spec/coordinates.md"),
            "## 坐标与路径",
            "draw line([0,0],[12,0],[0,8],[12,8]);",
        ),
        (
            include_str!("../docs/spec/groups.md"),
            "## 组合样式和图块",
            "draw line([0,0],[8,0], stroke='accent'); draw circle([12,8],3);",
        ),
    ] {
        let (_, rest) = guide.split_once(section).unwrap();
        let body = rest.split("\n## ").next().unwrap();
        let example = &fenced_examples(body, "hxs")[0];
        let figure = compile(example).unwrap();
        let expected = compile(direct).unwrap();
        assert_eq!(svg::to_svg(&figure), svg::to_svg(&expected), "{example}");
    }
}

#[test]
fn changing_a_page_edge_keeps_the_frame_and_the_other_edge() {
    let guide = include_str!("../docs/spec/groups.md");
    let (_, rest) = guide.split_once("### 纸张设置").unwrap();
    let body = rest.split("\n## ").next().unwrap();
    let [paper]: [String; 1] = fenced_examples(body, "hxs").try_into().unwrap();
    let setup = compile(&paper).unwrap();
    assert_eq!(setup.size(), (220., 140.));

    let change = body
        .split('`')
        .find(|s| s.starts_with("page options(left="))
        .unwrap();
    let changed = compile(&format!("{paper}{change}")).unwrap();
    assert_eq!(changed.size(), (222., 140.));
    assert_eq!(changed.bounds.min.x, 8.);
    assert_eq!(changed.bounds.max.x, setup.bounds.max.x);
}

#[test]
fn the_four_directives_draw_the_same_half_disks_with_each_and_map() {
    use helixlang::{Font, Item, compile_with_source_map, expr::Value};
    let (_, guide) = include_str!("../docs/spec/groups.md")
        .split_once("## 同一张图中的四条指令")
        .unwrap();
    let [example]: [String; 1] = fenced_examples(guide, "hxs").try_into().unwrap();
    let traced =
        compile_with_source_map(&example, &Vars::new(), Font::builtin()).unwrap();
    let figure = traced.figure();
    assert_eq!(figure.size(), (144., 96.));
    assert_eq!(figure.splits, [1]);
    assert_eq!(traced.execution().result, Some(Value::Int(4)));
    let Item::Clip { items, .. } = &figure.items[1] else {
        panic!("the second layer must contain the clipped marks");
    };
    let centers: Vec<_> = items
        .iter()
        .map(|item| {
            let Item::Circle { center, r: 10., .. } = item else {
                panic!("expected a disk with radius 10");
            };
            (center.x, center.y)
        })
        .collect();
    assert_eq!(centers, [(24., 48.), (136., 48.), (80., 80.), (80., 16.)]);
    let copies: Vec<_> = traced.origins()[1]
        .children
        .iter()
        .map(|s| s.each_copy)
        .collect();
    assert_eq!(copies, [Some(1), Some(2), Some(3), Some(4)]);

    let (setup, _) = example.split_once("draw group(").unwrap();
    let alternative = guide
        .split('`')
        .find(|s| s.starts_with("draw @dirs | map("))
        .unwrap();
    let mapped = compile(&format!("{setup}{alternative}")).unwrap();
    assert_eq!(svg::to_svg(figure), svg::to_svg(&mapped));
}

#[test]
fn documented_point_expressions_match_the_bound_paths() {
    use helixlang::{Item, P, execute, expr::Value};
    let (_, doc) = include_str!("../docs/spec/programs.md")
        .split_once("## 绘图参数")
        .unwrap();
    let [points, lines]: [String; 2] = fenced_examples(doc, "hxs").try_into().unwrap();
    let run = execute(&points).unwrap();
    assert_eq!(run.result, Some(Value::Int(3)));
    assert_eq!(run.figure.items.len(), 4);
    for (i, item) in run.figure.items[1..].iter().enumerate() {
        assert!(matches!(item, Item::Circle {center, ..}
            if center.x == 10. * i as f32 && center.y == (i * i) as f32));
    }
    let figure = compile(&lines).unwrap();
    assert_eq!(figure.items.len(), 2);
    for item in &figure.items {
        assert!(matches!(item, Item::Line { pts, .. }
            if pts[..] == [P::new(0., 0.), P::new(10., 20.)]));
    }
}

#[test]
fn documented_programs_return_their_values_alongside_the_drawing() {
    use helixlang::{
        Item, execute,
        expr::{self, Value::*},
    };
    let (doc, _) = include_str!("../docs/spec/programs.md")
        .split_once("## 绘图参数")
        .unwrap();
    let (intro, _) = doc.split_once("## 取得结果").unwrap();
    let [plain]: [String; 1] = fenced_examples(intro, "helixexpr").try_into().unwrap();
    let expected = expr::parse(&plain)
        .unwrap()
        .bind(&[])
        .unwrap()
        .eval_bindings(&[])
        .unwrap();
    assert_eq!(expected.result, Some(Int(60)));
    let run = execute(&plain).unwrap();
    assert_eq!(run.result, expected.result);
    assert!(!run.has_drawing());

    let [
        radii,
        marks,
        options,
        rebound,
        captured,
        destructured,
        scoped,
    ]: [String; 7] = fenced_examples(doc, "hxs").try_into().unwrap();
    let symbols = execute(&marks).unwrap();
    assert_eq!(symbols.figure.items.len(), 6);
    assert!(symbols.bindings().is_empty());
    let circles = execute(&radii).unwrap();
    assert_eq!(circles.result, expected.result);
    assert_eq!(circles.bindings(), &expected.bindings);
    assert_eq!(circles.figure.items.len(), 3);
    for (item, radius) in circles.figure.items.iter().zip([10., 20., 30.]) {
        assert!(matches!(item, Item::Circle {r,..} if *r == radius));
    }
    let marked = execute(&options).unwrap();
    assert_eq!(marked.result, Some(Text("OK".into())));
    let direct = compile(
        r#"draw circle([0,0],3,fill="warm"); draw circle([20,0],8,fill="accent");"#,
    )
    .unwrap();
    assert_eq!(
        helixlang::svg::to_svg(&marked.figure),
        helixlang::svg::to_svg(&direct)
    );
    let saved = execute(&captured).unwrap();
    assert_eq!(saved.result, Some(List([Int(11), Int(30)].into())));
    assert_eq!(saved.figure.items.len(), 2);
    for (item, x) in saved.figure.items.iter().zip([10., 30.]) {
        assert!(matches!(item, Item::Circle {center,..} if center.x == x));
    }

    for (source, xs, last) in [
        (&rebound, &[10., 30.][..], 30),
        (&destructured, &[10., 40.][..], 40),
        (&scoped, &[30., 11., 20.][..], 20),
    ] {
        let run = execute(source).unwrap();
        assert_eq!(run.result, None);
        assert_eq!(run.bindings()["x"], Int(last));
        assert_eq!(run.figure.items.len(), xs.len());
        for (item, x) in run.figure.items.iter().zip(xs) {
            assert!(matches!(item, Item::Circle { center, .. } if center.x == *x));
        }
    }
}

#[test]
fn documented_data_drawings_keep_their_units_and_formatting() {
    use helixlang::{Item, P, Paint, Rgba, palette};

    let doc = include_str!("../docs/spec/data.md");
    let example = |heading| {
        let examples = section_drawings(doc, heading);
        compile(&examples[0]).unwrap()
    };

    let lookup = example("### 在图稿中写表");
    assert!(matches!(&lookup.items[..], [Item::Text { text, .. }] if text == "25"));

    let bars = example("### 每轮的局部计算");
    let expected = [(20., "A"), (80., "B"), (140., "C")];
    assert_eq!(bars.items.len(), 2 * expected.len());
    for (pair, (h, label)) in bars.items.as_chunks::<2>().0.iter().zip(expected) {
        assert!(matches!(pair,
            [Item::Rect { min, max, .. }, Item::Text { pos, text, .. }]
            if max.y - min.y == h && pos.y == max.y + 10. && text == label
        ));
    }

    let path = example("## 点数组与路径");
    let [Item::Line { pts, .. }, dots @ ..] = &path.items[..] else {
        panic!("expected a line followed by the vertex markers");
    };
    assert_eq!(
        pts.as_slice(),
        [P::new(0., 10.), P::new(30., 20.), P::new(60., 5.)]
    );
    assert_eq!(pts.len(), dots.len());
    for (point, dot) in pts.iter().zip(dots) {
        assert!(matches!(dot, Item::Circle {center, ..} if center == point));
    }

    let peak = section_drawing(doc, "### 从两列数据得到一条路径");
    assert_eq!(peak.names["peak"].at(), P::new(155., 114.));
    assert!(peak.items.iter().any(|item| matches!(item,
        Item::Text { text, pos, .. } if text == "235" && *pos == P::new(155.,124.)
    )));

    let labels = example("## 文字、颜色和绘图参数");
    assert!(matches!(&labels.items[..],
        [Item::Text { text: a, .. }, Item::Text { text: b, .. }, Item::Math { .. }]
        if a == "Depth: 1.250" && b == "1.250"
    ));
    let colors = example("### 按条件选色");
    let fills = [
        Rgba {
            a: 0.45,
            ..palette::get("accent").unwrap()
        },
        palette::get("warm").unwrap(),
        Rgba::rgb(1., 0.8, 0.8),
    ];
    assert_eq!(colors.items.len(), fills.len());
    for (item, color) in colors.items.iter().zip(fills) {
        assert_eq!(item.style().unwrap().fill, Some(Paint::Solid(color)));
    }
}

#[test]
fn parses_documented_geometry_alternatives() {
    for step in ["", "sine", "cosine", "hv", "vh"] {
        let source = format!("draw line([0, 0],{step}([10, 10]));");
        assert_parses_and_compiles(&source, &Vars::new());
    }

    for first in ["", "sine", "cosine", "hv", "vh"] {
        for second in ["", "sine", "cosine", "hv", "vh"] {
            let source = format!(
                "draw line([0, 0],{first}([20, 10]),{second}([40, 0]), corner=[0,0], close=true, stroke='accent');"
            );
            assert_parses_and_compiles(&source, &Vars::new());
        }
    }
    assert_parses_and_compiles(
        "draw line([0, 0],sine([20, 10]),cosine([40, 0]), width=2, stroke='warm');",
        &Vars::new(),
    );
    for source in [
        "draw line(sine([0, 0]),[10, 10]);",
        "draw line([0,0],sine(cosine([10,10])));",
        "draw line([0,0],hv());",
        "draw line([0, 0]);",
    ] {
        assert!(
            helixlang::parse::parse_subset(source).is_err(),
            "parser accepted invalid path steps: {source}"
        );
    }

    let shapes = "draw rect([0, 0], size=[20, 10], anchor='center', name='box');
 draw rect('box', fit=true, pad=2, name='wrapped');
 draw ellipse([40, 0], size=[20, 10], anchor='west', name='oval');
 draw ellipse(['box','oval'], fit=true, pad=1, name='ellipses');
 draw circle([80, 0],10, name='round');
 draw circle([100, 0], through='round', name='through');
 draw circle(['box','round'], fit=true, pad=1, name='circles');";
    assert_parses_and_compiles(shapes, &Vars::new());

    for source in [
        "draw grid([0, 0],[100, 80],20);",
        "draw grid([0, 0],[100, 80],[20,40], phase='corner');",
        "draw grid([0, 0],[100, 80],[20,40], phase='origin');",
        "draw grid([0, 0],[100, 80],[20,0]);",
        "draw grid([0, 0],[100, 80],[0,20]);",
    ] {
        assert_parses_and_compiles(source, &Vars::new());
    }
}

#[test]
fn parse_matches_key_precedence_and_annotation_options() {
    for key in ["angle", "looseness", "mindist"] {
        assert_last_option(
            "draw bend([0,0],[100,0])",
            &format!("| with({key}=1)"),
            &format!("| with({key}=9)"),
        );
    }

    for (base, initial, last) in [
        (
            "draw parabola([0,0],[100,40])",
            "| with(height=10)",
            "| with(height=30)",
        ),
        (
            "draw brace([0,0],[100,0])",
            "| with(amplitude=10, aspect=0.3)",
            "| with(amplitude=20, aspect=0.7)",
        ),
        (
            "draw arc()",
            "| with(at=[0,0], r=30, angle=[0,90])",
            "| with(at=[10,10], r=40, angle=[20,160])",
        ),
        (
            "draw wedge([0,0])",
            "| with(r=[10,30], angle=[0,90])",
            "| with(r=[15,40], angle=[20,160])",
        ),
        (
            "draw grid([0,0],[100,100])",
            "| with(step=20)",
            "| with(step=40)",
        ),
        ("draw circle([0,0])", "| with(r=20)", "| with(r=30)"),
        (
            "draw point([0,0], dot=true)",
            "| with(name='a')",
            "| with(name='b')",
        ),
        (
            "page options(bbox=[[0,0],[100,100]]); page options()",
            "| with(left=10, right=90)",
            "| with(left=20, right=80)",
        ),
        (
            "draw point([20,0],'a'); draw point([40,0],'b'); draw circle([0,0])",
            "| with(through='a')",
            "| with(through='b')",
        ),
        (
            "draw circle([0,0],30, name='a'); draw circle([30,0],30, name='b'); draw meet('a','b')",
            "| with(take='above', name='p')",
            "| with(take='below', name='q')",
        ),
        (
            "draw parabola([0,0],[100,40])",
            "| with(apex=[50,60])",
            "| with(apex=[40,80])",
        ),
    ] {
        assert_last_option(base, initial, last);
    }

    let edge = "draw edges([0,0],[arm([100,0], angle=40)]);";
    let repeated_edge = "draw edges([0,0],[arm([100,0], angle=20) | with(angle=40)]);";
    assert_parses_and_compiles(edge, &Vars::new());
    assert_parses_and_compiles(repeated_edge, &Vars::new());
    assert_eq!(
        svg::to_svg(&compile(edge).unwrap()),
        svg::to_svg(&compile(repeated_edge).unwrap())
    );

    for source in [
        r#"draw text([0,0],1, format='signed', pad=3); draw text([0,20],{-1}, format='signed', pad=3); draw text([0,40],1, decimals=0) | with(decimals=2); draw text([0,60],1, fixed=1) | with(fixed=2); draw text([0,80],1, decimals=0, pad=2) | with(pad=3, prefix="A") | with(prefix="B"); draw text([0,100],1, format='plain') | with(format='signed');"#,
        "options(fill='paper', stroke='warm', width=2) as @base; draw rect([0,0],[30,20], style=@base, stroke='accent');",
        "draw rect([0,0],[30,20], fill='paper', pattern='dots');",
        "draw rect([0,0],[30,20], pattern='dots', fill='paper');",
    ] {
        assert_parses_and_compiles(source, &Vars::new());
    }
    assert_last_option(
        "draw rect([0,0],[30,20])",
        "| with(fill='paper')",
        "| with(fill='accent')",
    );

    let style_route = "options(fill='paper', stroke='warm', width=2) as @base; draw rect([0,0],[30,20], style=@base, stroke='accent');";
    let explicit_route =
        "draw rect([0,0],[30,20], fill='paper', stroke='accent', width=2);";
    assert_parses_and_compiles(style_route, &Vars::new());
    assert_parses_and_compiles(explicit_route, &Vars::new());
    assert_eq!(
        svg::to_svg(&compile(style_route).unwrap()),
        svg::to_svg(&compile(explicit_route).unwrap())
    );

    let label_options = [
        "draw circle([0,0],30) | label(['east',text(\"A\", name='a', color='warm', anchor='north')]);",
        "draw circle([0,0],30) | label(['east',text(\"A\", anchor='north', name='a', color='warm')]);",
    ];
    for source in label_options {
        assert_parses_and_compiles(source, &Vars::new());
    }
    assert_eq!(
        svg::to_svg(&compile(label_options[0]).unwrap()),
        svg::to_svg(&compile(label_options[1]).unwrap())
    );
    let annotations = "draw circle([0,0],30) | label(['west',\"W\"]) | label(['east',\"E\"]) | pin(['north',\"N\"]) | pin(['south',\"S\"]);";
    assert_parses_and_compiles(annotations, &Vars::new());
    let one_annotation = "draw circle([0,0],30) | label(['west',\"W\"]);";
    assert_ne!(
        svg::to_svg(&compile(one_annotation).unwrap()),
        svg::to_svg(&compile(annotations).unwrap())
    );

    let pin_single = "draw circle([0,0],30) | pin(['east',text(\"X\", pinedge=options(shorten=4, arrow=tip('to', at='start')), gap=30)]);";
    let pin_nested_duplicate = "draw circle([0,0],30) | pin(['east',text(\"X\", pinedge=options(shorten=20) | with(shorten=4, arrow=tip('to', at='start')), gap=30)]);";
    let pin_outer_duplicate = "draw circle([0,0],30) | pin(['east',text(\"X\", pinedge=options(shorten=20)) | with(pinedge=options(shorten=4), gap=30)]);";
    let pin_distance_duplicate = "draw circle([0,0],30) | pin(['east',text(\"X\", pinedge=options(shorten=4, arrow=tip('to', at='start')), gap=50) | with(gap=30)]);";
    let pin_anchor_duplicate = "draw circle([0,0],30) | pin(['east',text(\"X\", anchor='south') | with(anchor='north')]);";
    let pin_anchor_single =
        "draw circle([0,0],30) | pin(['east',text(\"X\", anchor='north')]);";
    for source in [
        pin_single,
        pin_nested_duplicate,
        pin_outer_duplicate,
        pin_distance_duplicate,
        pin_anchor_duplicate,
        pin_anchor_single,
    ] {
        assert_parses_and_compiles(source, &Vars::new());
    }
    for (base, repeated) in [
        (pin_single, pin_nested_duplicate),
        (
            "draw circle([0,0],30) | pin(['east',text(\"X\", pinedge=options(shorten=4), gap=30)]);",
            pin_outer_duplicate,
        ),
        (pin_single, pin_distance_duplicate),
    ] {
        let expected = svg::to_svg(&compile(base).unwrap());
        assert_eq!(
            svg::to_svg(&compile(repeated).unwrap()),
            expected,
            "{repeated}"
        );
    }
    assert_eq!(
        svg::to_svg(&compile(pin_anchor_duplicate).unwrap()),
        svg::to_svg(&compile(pin_anchor_single).unwrap())
    );

    assert!(
        helixlang::parse::parse_subset("draw circle([0,0],'bad') | with(r=20);")
            .is_err()
    );
    assert!(
        compile("draw circle([0,0],'bad') | with(r=20);").is_err(),
        "a later valid key must not hide an invalid first value"
    );

    for source in [
        "draw bend([0,0],[100,0], angle='bad') | with(angle=20);",
        "draw parabola([0,0],[100,40], aspect='bad') | with(aspect=0.5);",
        "draw brace([0,0],[100,0], amplitude='bad') | with(amplitude=20);",
        "draw arc(r='bad') | with(r=20, angle=[0,90]);",
        "draw wedge([0,0], r=['bad',10]) | with(r=[10,30], angle=[0,90]);",
        "draw grid([0,0],[100,100],'bad') | with(step=20);",
        "draw circle([0,0], through=5) | with(through='p');",
        "page options(left='bad') | with(left=0);",
        "draw meet('a','b', take='north') | with(take='above', name='p');",
    ] {
        assert!(
            helixlang::parse::parse_subset(source).is_err(),
            "parser accepted invalid first key: {source}"
        );
    }

    for source in [
        "draw circle([0,0],30) | pin(['east',text(\"X\", pinedge=options(shorten='bad') | with(shorten=4))]);",
        "draw circle([0,0],30) | pin(['east',text(\"X\", pinedge='bad') | with(pinedge=options(shorten=4))]);",
        "draw circle([0,0],30) | label(['east',text(\"X\", anchor='bad') | with(anchor='north')]);",
    ] {
        assert!(
            compile(source).is_err(),
            "a later valid nested option must not hide an invalid first value: {source}"
        );
    }
}

#[test]
fn diagnostics_map_back_through_caller_variables() {
    let mut vars = Vars::new();
    vars.insert(
        "at".to_owned(),
        helixlang::Var::Points(vec![(1.0, 2.0), (123.456, 2.0)]),
    );
    vars.insert(
        "caption".to_owned(),
        helixlang::Var::Text("a much longer caption".to_owned()),
    );

    let source = "each @at as @p { draw point(@p, name=true); }";
    let expected_col = source.rfind("name=").unwrap() as u32 + 1;
    let errors = compile_with(source, &vars).unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors
            .iter()
            .all(|error| { (error.line, error.col) == (1, expected_col) }),
        "{errors:?}"
    );

    let source =
        "draw text([0,0],\"中文\");\neach @at as @p { draw point(@p, name=true); }";
    let expected_col = source.lines().nth(1).unwrap().rfind("name=").unwrap() as u32 + 1;
    let errors = compile_with(source, &vars).unwrap_err();
    assert!(
        errors
            .iter()
            .all(|error| { (error.line, error.col) == (2, expected_col) }),
        "{errors:?}"
    );

    let source = "draw text([0,0],@caption, size=true);";
    let expected_col = source.rfind("size=").unwrap() as u32 + 1;
    let errors = compile_with(source, &vars).unwrap_err();
    assert_eq!(
        (errors[0].line, errors[0].col),
        (1, expected_col),
        "{errors:?}"
    );

    for source in [
        "draw point([1 + 2, 0], name=true);",
        "draw point([123456 + 2, 0], name=true);",
    ] {
        let expected_col = source.rfind("name=").unwrap() as u32 + 1;
        let errors = compile(source).unwrap_err();
        assert_eq!(
            (errors[0].line, errors[0].col),
            (1, expected_col),
            "{errors:?}"
        );
    }

    for source in [
        "draw rect([0,0],[10,10], fill=if(1, 'accent', 'gap'), opacity=true);",
        "draw rect([0,0],[10,10], fill=mix('bg', 'accent', 0.5), opacity=true);",
    ] {
        let expected_col = source.rfind("opacity=").unwrap() as u32 + 1;
        let errors = compile(source).unwrap_err();
        assert_eq!(
            (errors[0].line, errors[0].col),
            (1, expected_col),
            "{errors:?}"
        );
    }

    let rows = Vars::from([(
        "rows".to_owned(),
        helixlang::Var::Records(vec![
            helixlang::record([("label", helixlang::Var::Text("A".to_owned()))]),
            helixlang::record([(
                "label",
                helixlang::Var::Text("a much longer label".to_owned()),
            )]),
        ]),
    )]);
    let source = "each @rows as @row { draw text([0,0],@row:label, size=true); }";
    let expected_col = source.rfind("size=").unwrap() as u32 + 1;
    let errors = compile_with(source, &rows).unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors
            .iter()
            .all(|error| { (error.line, error.col) == (1, expected_col) }),
        "{errors:?}"
    );

    let indexed_rows = Vars::from([(
        "captions".to_owned(),
        helixlang::Var::Records(vec![helixlang::record([
            ("key", helixlang::Var::Word("target".to_owned())),
            (
                "label",
                helixlang::Var::Text("a caption selected by key".to_owned()),
            ),
        ])]),
    )]);
    let source = "draw text([0,0],row_by_key(@captions,'target'):label, size=true);";
    let expected_col = source.rfind("size=").unwrap() as u32 + 1;
    let errors = compile_with(source, &indexed_rows).unwrap_err();
    assert_eq!(
        (errors[0].line, errors[0].col),
        (1, expected_col),
        "{errors:?}"
    );
}

#[test]
fn column_mapping_survives_neighboring_statements() {
    let vars = Vars::from([(
        "at".to_owned(),
        helixlang::Var::Points(vec![(1.0, 2.0), (123.456, 2.0)]),
    )]);

    for source in [
        "each zip_strict(@at,['a','b']) as [@p,@n] { draw point(@p,@n); } draw point([0,0], name=true);",
        "draw point([0,0], name=true); each zip_strict(@at,['a','b']) as [@p,@n] { draw point(@p,@n); }",
    ] {
        let expected_col = source.find("name=").unwrap() as u32 + 1;
        let errors = compile_with(source, &vars).unwrap_err();
        assert_eq!(
            (errors[0].line, errors[0].col),
            (1, expected_col),
            "{source}: {errors:?}"
        );
    }
}

#[test]
fn multibyte_syntax_errors_use_character_columns() {
    let source = "draw text([0,0],\"中文\");\n: draw rect([0,0],[10,10]);";
    let parsed = helixlang::parse::parse_subset(source).unwrap_err();
    assert_eq!((parsed[0].line, parsed[0].col), (2, 1));
}

#[test]
fn recovers_after_malformed_blocks() {
    for source in [
        "draw group() { draw rect([0,0],[1,1]); draw point([1,1]); } } draw rect([2,2],[3,3]);",
        "draw paths() { draw line([0,0],[1,1]); } } draw rect([2,2],[3,3]);",
        "draw edges([0,0],[[1,1]]); } draw rect([2,2],[3,3]);",
    ] {
        let parsed = helixlang::parse::parse_subset(source).unwrap_err();
        assert!(!parsed.is_empty(), "{source}");
    }
}

fn assert_last_option(base: &str, initial: &str, last: &str) {
    let expected = format!("{base} {last};");
    let repeated = format!("{base} {initial} {last};");
    let single = compile(&expected).expect(&expected);
    let combined = compile(&repeated).expect(&repeated);
    assert_eq!(single.names, combined.names, "{repeated}");
    assert_eq!(svg::to_svg(&single), svg::to_svg(&combined), "{repeated}");
}

fn fenced_examples(markdown: &str, language: &str) -> Vec<String> {
    let opening = format!("```{language}");
    let mut examples = Vec::new();
    let mut lines = markdown.lines();
    while let Some(line) = lines.next() {
        if line.trim() != opening {
            continue;
        }
        let mut example = String::new();
        for line in lines.by_ref() {
            if line.trim() == "```" {
                break;
            }
            example.push_str(line);
            example.push('\n');
        }
        examples.push(example);
    }
    examples
}

#[test]
fn reject_empty_statements_and_unterminated_commands() {
    for source in [
        ";",
        ";;\n",
        "draw line([0, 0],[10, 10]);;",
        ";\ndraw line([0, 0],[10, 10]);\n;",
        "draw group() { ; draw rect([0, 0],[10, 10]); }",
        "draw paths() { draw rect([0, 0],[10, 10]); ; }",
        "layer 2;; draw point([0, 0],'a');",
        "draw group() { draw circle([0,0],1); };;",
        "each [] as @i { ; }",
        "each [] as @i { layer 2 }",
        "draw row([0,0],['a',;,'b']);",
        "draw edges([0,0],[,[1,2]]);",
        "draw edges([0,0],[[1,2],,[2,3]]);",
        "draw row([0,0],['x',math('y')]);;",
        "draw edges([0,0],[[1,1]]);;",
        "layer 1",
        "draw group([circle([0,0],2)], spacing=20)",
        "draw group([circle([0,0],2)], spacing=[2,3]) draw point([0,0],'a');",
        "layer 1 draw circle([0,0],1);",
    ] {
        assert!(helixlang::parse::parse_subset(source).is_err(), "{source}");
        assert!(compile(source).is_err(), "{source}");
    }
}

#[test]
fn drawing_blocks_can_end_with_one_semicolon() {
    for source in [
        "draw group() { draw circle([0,0],1); }",
        "draw paths() { draw line([0,0],[1,1]); }",
        "each [2] as @r { draw circle([0,0],@r); }",
    ] {
        let plain = format!("{source} 42");
        let terminated = format!("{source} // block\n ; 42");
        let run = helixlang::execute(&terminated).expect(source);
        assert_eq!(run.result, Some(helixlang::expr::Value::Int(42)));
        assert_eq!(
            svg::to_svg(&run.figure),
            svg::to_svg(&compile(&plain).unwrap())
        );
    }
}

fn assert_parses_and_compiles(source: &str, vars: &Vars) {
    helixlang::parse::parse_with(source, vars, helixlang::Font::builtin())
        .unwrap_or_else(|errors| {
            panic!("source failed to parse:\n{source}\n{errors:?}")
        });
    compile_with(source, vars).unwrap_or_else(|errors| {
        panic!("source failed to compile:\n{source}\n{errors:?}")
    });
}

fn collect_hxs(directory: &Path, output: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("{}: {error}", directory.display()))
    {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_hxs(&path, output);
        } else if path.extension().is_some_and(|extension| extension == "hxs") {
            output.push(path);
        }
    }
}

fn coverage_vars() -> Vars {
    [(
        "coverage".to_owned(),
        helixlang::Var::Records(vec![
            helixlang::record([
                ("pos", helixlang::Var::Num(100.0)),
                ("depth", helixlang::Var::Num(60.0)),
            ]),
            helixlang::record([
                ("pos", helixlang::Var::Num(300.0)),
                ("depth", helixlang::Var::Num(140.0)),
            ]),
            helixlang::record([
                ("pos", helixlang::Var::Num(500.0)),
                ("depth", helixlang::Var::Num(90.0)),
            ]),
        ]),
    )]
    .into_iter()
    .collect()
}

#[path = "parse/manual.rs"]
mod manual;

#[test]
fn execution_borrows_the_compiled_figure_bindings() {
    let run = helixlang::execute("42 as @answer; @answer").unwrap();
    assert!(std::ptr::eq(run.bindings(), &run.figure.bindings));
    assert_eq!(run.figure.number("answer"), Some(42.));
    assert_eq!(run.result.as_ref(), run.bindings().get("answer"));
}
