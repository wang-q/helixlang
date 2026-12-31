//! Check tutorial and gallery sources, previews and geometry.
//! The runnable excerpts are checked separately in tests/parse.rs.

use std::path::{Path, PathBuf};

use helixlang::{
    Arrow, Cut, Face, Item, P, Paint, Place, Seg, Vars, compile, compile_with, geom, svg,
};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs")
        .join("tutorials")
}

fn stems(extension: &str) -> Vec<PathBuf> {
    let mut names: Vec<PathBuf> = std::fs::read_dir(dir())
        .expect("读不了 docs/tutorials/")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != extension {
                return None;
            }
            Some(PathBuf::from(path.file_stem()?))
        })
        .collect();
    names.sort();
    names
}

fn drawings() -> Vec<PathBuf> {
    let mut sources: Vec<_> = stems("hxs")
        .into_iter()
        .map(|stem| dir().join(stem).with_extension("hxs"))
        .collect();
    let examples = dir().parent().unwrap().join("examples");
    for entry in std::fs::read_dir(examples).unwrap() {
        let folder = entry.unwrap().path();
        if folder.is_dir() {
            let source = folder
                .join(folder.file_name().unwrap())
                .with_extension("hxs");
            assert!(source.is_file(), "Missing {}", source.display());
            assert!(
                source.with_extension("toml").is_file(),
                "Missing metadata for {}",
                source.display()
            );
            sources.push(source);
        }
    }
    sources
}

// A standalone example may also supply a tutorial's source and preview.
#[test]
fn every_tutorial_has_one_drawing() {
    let prose = stems("md");
    let figures = stems("hxs");
    let previews = stems("png");
    let sources = drawings();
    assert!(
        prose.iter().any(|stem| stem != "README"),
        "No tutorials found"
    );
    for stem in &prose {
        if stem == "README" {
            continue;
        }
        let matches = sources
            .iter()
            .filter(|path| path.file_stem() == Some(stem.as_os_str()))
            .count();
        assert_eq!(matches, 1, "Expected one source for {}", stem.display());
        let text =
            std::fs::read_to_string(dir().join(stem).with_extension("md")).unwrap();
        let link = if figures.contains(stem) {
            stem.display().to_string()
        } else {
            format!("../examples/{0}/{0}", stem.display())
        };
        for ext in ["hxs", "png"] {
            assert!(
                text.contains(&format!("]({link}.{ext})")),
                "Missing link to {link}.{ext}"
            );
        }
    }
    for stem in previews {
        assert!(
            prose.contains(&stem) && figures.contains(&stem),
            "Orphaned tutorial preview for {}",
            stem.display()
        );
    }
    for stem in figures {
        assert!(
            prose.contains(&stem),
            "{} 有源文件，却没有同名的 .md",
            stem.display()
        );
    }
}

fn drawing_vars(source: &Path) -> Vars {
    let mut vars = Vars::new();
    if source.with_extension("toml").is_file() {
        for entry in std::fs::read_dir(source.parent().unwrap()).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "tsv") {
                let name = path.file_stem().unwrap().to_str().unwrap();
                let text = std::fs::read_to_string(&path).unwrap();
                let table = helixlang::table::read_value(&text)
                    .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                vars.insert(name.to_owned(), table.into());
            }
        }
    }
    vars
}

#[test]
fn every_drawing_parses_with_its_own_tables() {
    for path in drawings() {
        let source = std::fs::read_to_string(&path).unwrap();
        helixlang::parse::parse_with(
            &source,
            &drawing_vars(&path),
            helixlang::Font::builtin(),
        )
        .unwrap_or_else(|errors| panic!("{}: {errors:?}", path.display()));
    }
}

/// The preview is rendered at 2× by `tools/svg2png.py`. Its pixels may differ
/// across renderers, but its canvas must still match the current source.
#[test]
fn every_preview_matches_its_compiled_canvas() {
    for source_path in drawings() {
        let source = std::fs::read_to_string(&source_path).expect("读不了源文件");
        let figure =
            compile_with(&source, &drawing_vars(&source_path)).unwrap_or_else(|diags| {
                let message = diags
                    .iter()
                    .map(|d| d.to_string())
                    .collect::<Vec<_>>()
                    .join("\n");
                panic!("{} 编不过：\n{message}", source_path.display());
            });
        let preview_path = source_path.with_extension("png");
        let preview = std::fs::read(&preview_path).expect("读不了教程预览图");
        assert!(
            preview.starts_with(b"\x89PNG\r\n\x1a\n") && preview.len() >= 24,
            "{} 不是有效的 PNG 文件头",
            preview_path.display()
        );
        let actual = (
            u32::from_be_bytes(preview[16..20].try_into().expect("PNG IHDR width")),
            u32::from_be_bytes(preview[20..24].try_into().expect("PNG IHDR height")),
        );
        let (width, height) = figure.bounds.size();
        let expected = ((width * 2.0).round() as u32, (height * 2.0).round() as u32);
        assert_eq!(
            actual,
            expected,
            "{} 的像素尺寸与当前源码画布不一致",
            preview_path.display()
        );
    }
}

/// The first one is the entry point of the documentation, so it has to keep
/// using what the text tells a reader to look at: a grid whose step is half the
/// radius, one circle, one solid wedge, tick labels wearing `bg=true`, and formulas
/// in the colour of the line each one names.
#[test]
fn the_first_tutorial_teaches_what_it_says() {
    let source = include_str!("../docs/tutorials/01-a-unit-circle.hxs");
    let figure = compile(source).unwrap_or_else(|diags| {
        let message = diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        panic!("01-a-unit-circle.hxs 编不过：\n{message}");
    });

    let (width, height) = figure.bounds.size();
    assert!((width - 800.0).abs() < 1e-3, "宽是 {width}");
    assert!((height - 540.0).abs() < 1e-3, "高是 {height}");
    assert_eq!(figure.splits.len(), 2, "应当有 0/1/2 三层");

    assert!(
        source.contains("as [@x, @t] {") && source.contains("as [@y, @t] {"),
        "Both sets of ticks use `each` to pair positions with labels"
    );

    for name in ["o", "p", "f", "t"] {
        assert!(figure.names.contains_key(name), "缺命名点 {name}");
    }

    let mut circles = 0;
    let mut wedges = 0;
    let mut maths = Vec::new();
    let mut texts = Vec::new();
    let mut circle_at = None;
    let mut first_tick_at = None;
    for (index, item) in figure.items.iter().enumerate() {
        match item {
            Item::Circle { .. } => {
                circles += 1;
                circle_at = Some(index);
            }
            Item::Wedge { .. } => wedges += 1,
            Item::Math { latex, size, .. } => {
                maths.push(latex.as_str());
                // Tick labels use size 13, segment labels 14 and the equations 18.
                if (*size - 13.0).abs() < 1e-3 {
                    first_tick_at.get_or_insert(index);
                }
            }
            Item::Text { text, .. } => texts.push(text.as_str()),
            _ => {}
        }
    }

    assert_eq!(circles, 1);
    assert_eq!(wedges, 1, "角度扇形是这张图的重点");

    // An axis-aligned `bg=true` patch only covers earlier items. In the tutorial
    // the circle precedes the two `\foreach` loops so the arc cannot cross the
    // digit 1. Check drawing order directly.
    assert!(
        circle_at < first_tick_at,
        "圆要画在刻度之前：先圆后刻度，底色才盖得住圆周（circle {circle_at:?}，\
         第一个刻度数字 {first_tick_at:?}）"
    );

    // The patch behind the fraction must clear the horizontal axis.
    let axis_y = match figure.names["o"] {
        Place::Point(p) => p.y,
        Place::Shape(_) => unreachable!("`o` 是 `point`，不是形状"),
    };
    for item in &figure.items {
        if let Item::Rect { min, max, .. } = item {
            let (w, h) = (max.x - min.x, max.y - min.y);
            // Exclude the page background and the panel on the right.
            if w < 60.0 && h < 40.0 {
                assert!(
                    !(min.y < axis_y && max.y > axis_y),
                    "一块刻度底色跨过了水平轴：{min:?}..{max:?}（轴在 {axis_y}）"
                );
            }
        }
    }
    for formula in ["\\alpha", "\\sin 30^\\circ", "\\tan 30^\\circ"] {
        assert!(
            maths.iter().any(|m| m.contains(formula)),
            "缺公式 {formula}；实际有 {maths:?}"
        );
    }
    assert!(texts.contains(&"单位圆上的 30°"));
    assert!(texts.iter().any(|t| t.contains("所有长度都按")));

    let document = svg::to_svg(&figure);
    assert!(
        document.contains("viewBox=\"0 -540 800 540\""),
        "包围盒没有铺满画布"
    );
    assert!(document.contains("单位圆上的 30°"));
}

#[test]
fn unit_circle_labels_follow_the_segments_when_the_angle_changes() {
    let source = include_str!("../docs/tutorials/01-a-unit-circle.hxs");
    for angle in [30, 45] {
        let src = source.replace("30 as @deg;", &format!("{angle} as @deg;"));
        let fig = compile(&src).unwrap();
        assert_eq!(fig.number("deg"), Some(f64::from(angle)));
        let [o, f, p, t] = ["o", "f", "p", "t"].map(|name| point(&fig, name));
        assert_eq!(f, P::new(p.x, o.y));
        for (formula, expected) in [
            (r"\sin\alpha", P::new(f.x - 8., (f.y + p.y) / 2. - 4.)),
            (r"\cos\alpha", P::new((o.x + f.x) / 2., o.y - 18.)),
            (r"\tan\alpha", P::new(t.x + 8., o.y + 24.)),
        ] {
            assert!(
                fig.items.iter().any(|item| {
                    matches!(item, Item::Math { latex, pos, .. } if latex == formula
                        && (pos.x - expected.x).hypot(pos.y - expected.y) < 1e-3)
                }),
                "{formula} at {angle} degrees should be at {expected:?}"
            );
        }
    }
}

#[test]
fn unit_circle_rejects_a_tangent_with_no_finite_endpoint() {
    let source = include_str!("../docs/tutorials/01-a-unit-circle.hxs");
    for angle in ["90", "-90", "270", "89.99999"] {
        let src = source.replace("30 as @deg;", &format!("{angle} as @deg;"));
        let errors = compile(&src).expect_err(angle);
        assert!(
            errors.iter().any(|d| d.msg.contains("null")),
            "{angle}: {errors:?}"
        );
    }
}

/// The second one is the manual's whole picture: two nets, the capacity `s ≤ 3`
/// on the left, the two red places `s` and `s̄` on the right, the tokens, and the
/// snaked arrow with its three-line caption in between.
///
/// What is checked is what the prose promises: eleven places, eight transitions,
/// twenty-eight edges that stop on a shape's border, seven tokens, two fitted
/// panels, and a caption whose `capacity` and `two places` wear another ink.
#[test]
fn the_second_tutorial_draws_the_whole_petri_net() {
    let source = include_str!("../docs/tutorials/02-a-petri-net.hxs");
    let figure = compile(source).unwrap_or_else(|diags| {
        let message = diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        panic!("02-a-petri-net.hxs 编不过：\n{message}");
    });

    // Check the calls in the drawing, excluding its commentary.
    let source = source
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        source.contains(r#"draw edges("e1",["#)
            && source.matches(r#"], style=@edge);"#).count() == 8,
        "The eight transitions use `edges`"
    );
    assert!(
        source.contains(r#"draw "w1" | beside("below",60) | circle(18,"#)
            && source.contains(r#"draw "c1" | beside("left",60) | rect(size="#),
        "The tutorial locates circles and rectangles with `beside`"
    );

    let mut circles = Vec::new();
    let mut maths = Vec::new();
    let mut texts = Vec::new();
    let mut panels = 0;
    let mut waves = 0;
    for item in &figure.items {
        match item {
            Item::Circle { center, r, .. } => circles.push((*center, *r)),
            Item::Math { latex, .. } => maths.push(latex.as_str()),
            Item::Text {
                text, color, cut, ..
            } => texts.push((text.as_str(), *color, *cut)),
            Item::Rect { radius, .. } if *radius > 0.0 => panels += 1,
            Item::Line { pts, style, .. } if pts.len() > 64 => {
                waves += 1;
                assert_eq!(style.arrow, Arrow::End);
                let end = geom::arrow_ends(&geom::resolve(item).unwrap()).unwrap().end;
                assert!(
                    end.dir.0 > 0.999,
                    "Replacement must point right: {:?}",
                    end.dir
                );
            }
            _ => {}
        }
    }

    // Eleven places, four single tokens and three tokens in s2.
    assert_eq!(circles.len(), 18, "十一个库所加七颗令牌：{}", circles.len());
    // Only the two background panels have rounded corners.
    assert_eq!(panels, 2, "两张网各一块圆角底");
    assert_eq!(waves, 1, "中间那条蛇形箭头");

    let tokens: Vec<_> = circles
        .iter()
        .filter_map(|(p, r)| (*r == 5.6).then_some(*p))
        .collect();
    let center = |name: &str| match &figure.names[name] {
        Place::Shape(shape) => shape.center,
        _ => panic!("expected a place named {name}"),
    };
    let s2 = center("s2");
    assert_eq!(
        tokens,
        [
            center("w1"),
            center("w2"),
            center("w1b"),
            center("w2b"),
            s2.shifted(0., 7.8),
            s2.shifted(-6.8, -4.2),
            s2.shifted(6.8, -4.2)
        ]
    );

    for name in ["s \\le 3", "s", "\\bar s"] {
        assert!(maths.contains(&name), "缺标签 {name}；实际有 {maths:?}");
    }
    assert_eq!(
        maths.iter().filter(|m| **m == "2").count(),
        4,
        "四条弧上各一个 2"
    );

    // The caption highlights the capacity and the replacement places.
    let caption: Vec<&str> = texts.iter().map(|(t, _, _)| *t).collect();
    assert!(caption.contains(&"replacement of"));
    assert!(caption.contains(&"capacity"));
    assert!(caption.contains(&"two places"));
    let red = texts
        .iter()
        .find(|(t, _, _)| *t == "capacity")
        .map(|(_, c, _)| *c)
        .unwrap();
    assert_eq!(
        red,
        helixlang::palette::get("miss").unwrap(),
        "capacity 是红的"
    );
    let plain = texts
        .iter()
        .find(|(t, _, _)| *t == "replacement of")
        .map(|(_, c, _)| *c)
        .unwrap();
    assert_ne!(plain, red, "正文那句话不变色");

    // Every path that names a shape must stop on it, not inside it.
    let mut ends = 0;
    for item in &figure.items {
        let pair: Vec<P> = match item {
            Item::Line { pts, .. } => vec![pts[0], *pts.last().expect("line")],
            Item::Curve { p0, p3, .. } => vec![*p0, *p3],
            _ => continue,
        };
        for end in pair {
            for (center, r) in &circles {
                let d = ((end.x - center.x).powi(2) + (end.y - center.y).powi(2)).sqrt();
                assert!(
                    d > r - 0.5,
                    "端点 {end:?} 扎进了半径 {r} 的圆里（距离 {d}）"
                );
                ends += 1;
            }
        }
    }
    assert!(ends > 0, "图里应当有从形状出发的路径");
}

/// The third one is a compass construction: two circles through each other's
/// centre, the crossing above them, and the triangle that follows. What the
/// prose promises is exactly that — no coordinate for `C` anywhere, two equal
/// radii, a filled triangle on the bottom layer, and three dots on its corners.
#[test]
fn the_third_tutorial_constructs_its_point() {
    let source = include_str!("../docs/tutorials/03-euclids-elements.hxs");
    let figure = compile(source).unwrap_or_else(|diags| {
        let message = diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        panic!("03-euclids-elements.hxs 编不过：\n{message}");
    });

    assert!(
        source
            .lines()
            .any(|s| s.starts_with("draw circle(") && s.contains("through=")),
        "The circles use the opposite vertex as their `through` point"
    );
    assert!(
        source.contains(r#"draw meet("D","E","#) && source.contains(r#"take="above""#),
        "The third vertex is the upper intersection"
    );

    let (a, b, c) = (
        point(&figure, "A"),
        point(&figure, "B"),
        point(&figure, "C"),
    );
    // Both circles have radius AB. Each side meeting C must have that length.
    let side = (b.x - a.x).hypot(b.y - a.y);
    for from in [a, b] {
        let got = (c.x - from.x).hypot(c.y - from.y);
        assert!(
            (got - side).abs() < 1e-3,
            "等边三角形：边长 {side}，这里 {got}"
        );
    }
    assert!(c.y > a.y && c.y > b.y, "`take='above'` 取上面那个：{c:?}");

    let mut rims = Vec::new();
    let mut dots = Vec::new();
    let mut filled = 0;
    let mut maths = Vec::new();
    let mut texts = Vec::new();
    for item in &figure.items {
        match item {
            Item::Circle { center, r, style } => {
                if (r - side).abs() < 1e-3 && style.fill.is_none() {
                    rims.push(*r);
                } else {
                    dots.push(*center);
                }
            }
            // The two line strokes are separate from the closed fill.
            Item::Line {
                closed: true,
                style,
                pts,
                ..
            } if style.stroke.is_none() && style.fill.is_some() => {
                filled += 1;
                assert_eq!(pts.len(), 3, "三角形三个顶点");
            }
            Item::Math { latex, .. } => maths.push(latex.as_str()),
            Item::Text {
                text, color, cut, ..
            } => texts.push((text.as_str(), *color, *cut)),
            _ => {}
        }
    }
    assert_eq!(rims.len(), 2, "两个圆，半径都是 {side}");
    assert_eq!(dots, [a, b, c]);
    assert_eq!(filled, 1, "一块填色的三角形");

    for name in ["A", "B", "C", "D", "E"] {
        assert!(maths.contains(&name), "缺字母 {name}；实际有 {maths:?}");
    }

    // The caption colors distinguish the triangle from the given segment.
    let ink = |word: &str| {
        texts
            .iter()
            .find(|(t, _, _)| *t == word)
            .map(|(_, c, _)| *c)
            .unwrap_or_else(|| panic!("说明里缺 `{word}`：{texts:?}"))
    };
    assert_eq!(
        ink("equilateral triangle"),
        helixlang::palette::get("warm").unwrap()
    );
    assert_eq!(
        ink("finite straight line"),
        helixlang::palette::get("accent").unwrap()
    );
    assert_ne!(ink("Proposition I"), ink("equilateral triangle"));

    // Color spans keep the surrounding italics. The next sentence is upright.
    let cut = |word: &str| {
        texts
            .iter()
            .find(|(t, _, _)| *t == word)
            .map(|(_, _, c)| *c)
            .unwrap_or_else(|| panic!("说明里缺 `{word}`：{texts:?}"))
    };
    assert_eq!(cut("Proposition I"), Cut::Bold, "标题是 `\\textbf`");
    for word in [
        "To construct an",
        "equilateral triangle",
        "on a given",
        "finite straight line",
        ".",
    ] {
        assert_eq!(cut(word), Cut::Italic, "斜体那句里的 `{word}` 也要斜");
    }
    assert_eq!(cut("Let"), Cut::Plain, "换色不换字面：正文那一行不该跟着斜");
}

#[test]
fn the_second_euclid_tutorial_needs_segments_long_enough_to_reach_the_circles() {
    let source = include_str!("../docs/tutorials/03b-euclids-second.hxs");
    // The limiting factor is 1 + BC / AB, between these two hundredths.
    let errors = compile(&source.replace("3.75", "2.76")).unwrap_err();
    assert!(errors[0].to_string().contains("do not intersect"));
    compile(&source.replace("3.75", "2.77")).unwrap();
}

/// The third chapter's second figure: one proposition further. `D` is
/// Proposition I reused, `E` and `F` are the two lines *produced* by `lerp` with a factor of 3.75,
/// and `G` and `L` are a rim crossed with a straight piece — the case that
/// needed `meet` to take a stroke and not only a circle.
///
/// What the prose promises: `AL` really is as long as `BC` (the whole point of
/// the proposition), `D` is the third vertex of the equilateral triangle on
/// `AB`, `G` sits on the rim of `H`, and `L` on the rim of `K`.
#[test]
fn the_second_euclid_tutorial_places_the_length() {
    let source = include_str!("../docs/tutorials/03b-euclids-second.hxs");
    let figure = compile(source).unwrap_or_else(|diags| {
        let message = diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        panic!("03b-euclids-second.hxs 编不过：\n{message}");
    });

    // Both named rays must be extended and intersected in the source.
    assert!(
        source.contains(r#"draw line("D",lerp("D","A",3.75),"#)
            && source.contains(r#"draw line("D",lerp("D","B",3.75),"#),
        "Both paths extend past A and B using `lerp`"
    );
    assert!(
        source.contains(r#"draw meet("H","ray_b","#)
            && source.contains(r#"draw meet("K","ray_a","#),
        "G and L are intersections of a circle and a segment"
    );
    assert!(
        source
            .lines()
            .any(|s| s.starts_with("draw circle(") && s.contains("through=")),
        "两个圆都是 `through=…`：半径是到那个点的距离"
    );

    let (a, b, c) = (
        point(&figure, "A"),
        point(&figure, "B"),
        point(&figure, "C"),
    );
    let (d, g, l) = (
        point(&figure, "D"),
        point(&figure, "G"),
        point(&figure, "L"),
    );
    let gap = |p: P, q: P| (q.x - p.x).hypot(q.y - p.y);

    // Proposition II transfers the length BC to AL.
    let (bc, al) = (gap(b, c), gap(a, l));
    assert!(
        (al - bc).abs() < 1e-2,
        "命题 II 要的正是这个：AL = {al}，BC = {bc}"
    );

    // Proposition I supplies D, the third vertex of the equilateral triangle.
    let ab = gap(a, b);
    for from in [a, b] {
        let got = gap(from, d);
        assert!(
            (got - ab).abs() < 1e-2,
            "D 到 A、B 都该是 AB：{got} 对 {ab}"
        );
    }
    assert!(
        d.y > a.y && d.y > b.y,
        "`take='above'` 取 AB 上面那个：{d:?}"
    );

    // G lies on circle H of radius BC, and L on circle K of radius DG.
    assert!((gap(b, g) - bc).abs() < 1e-2, "G 是圆 H 与 BF 的交点");
    let dg = gap(d, g);
    assert!((gap(d, l) - dg).abs() < 1e-2, "L 是圆 K 与 AE 的交点");

    let mut rims = Vec::new();
    let mut dots = Vec::new();
    let mut strokes = Vec::new();
    let mut maths = Vec::new();
    let mut texts = Vec::new();
    for item in &figure.items {
        match item {
            // Two of the four circles use `stroke="none"` and serve only to locate D.
            Item::Circle { center, r, style } => {
                if style.fill.is_some() {
                    dots.push(*center);
                } else if style.stroke.is_some() {
                    rims.push(*r);
                }
            }
            Item::Line { pts, style, .. } => {
                if let Some(ink) = style.stroke {
                    strokes.push((pts.clone(), ink));
                }
            }
            Item::Math { latex, .. } => maths.push(latex.as_str()),
            Item::Text {
                text, color, cut, ..
            } => texts.push((text.as_str(), *color, *cut)),
            _ => {}
        }
    }
    rims.sort_by(f32::total_cmp);
    let want = {
        let mut two = [bc, dg];
        two.sort_by(f32::total_cmp);
        two
    };
    assert_eq!(
        rims.len(),
        2,
        "画出来的是两个圆：半径 BC 与 DG（另两个只用来算 D，`stroke='none'`）"
    );
    for (got, want) in rims.iter().zip(want) {
        assert!((got - want).abs() < 1e-2, "圆的半径：{got} 对 {want}");
    }
    assert_eq!(dots, [a, b, c, d, g, l]);

    // Check the colors of the given and constructed segments.
    let ink_of = |from: P, to: P| {
        strokes
            .iter()
            .find(|(pts, _)| {
                pts.len() == 2
                    && ((pts[0].x - from.x).abs() < 1e-2
                        && (pts[1].x - to.x).abs() < 1e-2
                        || (pts[0].x - to.x).abs() < 1e-2
                            && (pts[1].x - from.x).abs() < 1e-2)
            })
            .map(|(_, ink)| *ink)
    };
    assert_eq!(
        ink_of(b, c).expect("BC 那条线"),
        helixlang::palette::get("accent").unwrap(),
        "BC 是 input"
    );
    assert_eq!(
        ink_of(a, l).expect("AL 那条线"),
        helixlang::palette::get("miss").unwrap(),
        "AL 是 output"
    );

    for name in ["A", "B", "C", "D", "E", "F", "G", "H", "K", "L"] {
        assert!(maths.contains(&name), "缺字母 {name}；实际有 {maths:?}");
    }

    // The heading is bold and the proposition italic.
    let cut = |word: &str| {
        texts
            .iter()
            .find(|(t, _, _)| *t == word)
            .map(|(_, _, c)| *c)
            .unwrap_or_else(|| panic!("说明里缺 `{word}`：{texts:?}"))
    };
    let ink = |word: &str| {
        texts
            .iter()
            .find(|(t, _, _)| *t == word)
            .map(|(_, c, _)| *c)
            .unwrap_or_else(|| panic!("说明里缺 `{word}`：{texts:?}"))
    };
    assert_eq!(cut("Proposition II"), Cut::Bold, "标题是 `\\textbf`");
    assert_eq!(cut("To place a"), Cut::Italic, "那句是 `\\emph`");
    assert_eq!(cut("given"), Cut::Italic, "斜体不止一行");
    assert_eq!(cut("Let"), Cut::Plain, "正文那几行不跟着斜");
    assert_eq!(
        ink("given point"),
        helixlang::palette::get("warm").unwrap(),
        "given point 是源码的 `\\textcolor{{orange}}`"
    );
    assert_eq!(
        ink("BC"),
        helixlang::palette::get("accent").unwrap(),
        "BC 是 input"
    );
    // The given point A and constructed endpoint L occupy separate color runs.
    assert_eq!(
        ink("L"),
        helixlang::palette::get("miss").unwrap(),
        "L 是 output"
    );
}

/// Where a name landed, for the construction tests above.
fn point(figure: &helixlang::Figure, name: &str) -> P {
    match figure.names.get(name) {
        Some(helixlang::Place::Point(p)) => *p,
        other => panic!("`{name}` 应该是一个点，实际是 {other:?}"),
    }
}

/// Pascal unsigned numbers, from the second diagram on page 70 of the manual.
/// Check the measured dimensions, the three skip loops and the optional sign.
///
/// Check serif italic and monospaced labels, a vertical two-stop
/// gradient such as `fill=["text","miss"]` and rounded rectangles.
#[test]
fn the_graph_tutorial_draws_the_pascal_syntax() {
    let source = include_str!("../docs/tutorials/04-diagrams-as-simple-graphs.hxs");
    let figure = compile(source).unwrap_or_else(|diags| {
        let message = diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        panic!("04-diagrams-as-simple-graphs.hxs 编不过：\n{message}");
    });

    // Four circles, a pill and two rectangular boxes.
    let (mut rounds, mut pills, mut boxes) = (0, 0, 0);
    for item in &figure.items {
        match item {
            Item::Circle { r, style, .. } if (*r - 25.5).abs() < 1e-3 => {
                rounds += 1;
                assert!(
                    matches!(style.fill, Some(Paint::Shade { .. })),
                    "圆里也该是渐变：{:?}",
                    style.fill
                );
            }
            // The full-page background is also a rectangle.
            Item::Rect {
                min,
                max,
                radius,
                style,
            } => {
                let (w, h) = (max.x - min.x, max.y - min.y);
                if *radius == 0.0 && w > 1000.0 {
                    continue;
                }
                assert!((h - 51.0).abs() < 1e-3, "三个矩形节点都是 51 高：{h}");
                assert!(
                    matches!(style.fill, Some(Paint::Shade { .. })),
                    "框里也该是渐变：{:?}",
                    style.fill
                );
                if (*radius - 25.5).abs() < 1e-3 {
                    pills += 1;
                    assert!((w - 104.0).abs() < 1e-3, "`digit` 量出来 104 宽：{w}");
                } else {
                    boxes += 1;
                    // Only terminals and wires use rounded corners.
                    assert_eq!(*radius, 0.0, "非终结符不该磨角");
                    assert!((w - 231.0).abs() < 1e-3, "量出来 77pt，就是 231：{w}");
                }
            }
            _ => {}
        }
    }
    assert_eq!(
        (rounds, pills, boxes),
        (4, 1, 2),
        "四个圆、一个胶囊、两个框"
    );

    // Nonterminals are italic serif, terminals are monospaced.
    let (mut serif, mut mono) = (0, 0);
    for item in &figure.items {
        if let Item::Text { face, cut, .. } = item {
            match face {
                Face::Serif => {
                    serif += 1;
                    assert_eq!(*cut, Cut::Italic, "`font=\\itshape`：衬线并且斜");
                }
                Face::Mono => mono += 1,
                Face::Ui => panic!("这张图里没有正文字面"),
            }
        }
    }
    assert_eq!((serif, mono), (2, 5), "两个非终结符、五个终结符");

    // The direct route from E past the sign branches carries no arrowheads.
    let heads = figure
        .items
        .iter()
        .filter(|item| {
            let style = match item {
                Item::Line { style, .. } | Item::Path { style, .. } => style,
                _ => return false,
            };
            style.arrow == Arrow::End
        })
        .count();
    assert_eq!(heads, 13, "每个框前一个，每条绕行线一个");

    let (p7, p8) = (point(&figure, "p7"), point(&figure, "p8"));
    assert!(
        figure.items.iter().any(|item| {
            item.style().is_some_and(|s| s.arrow == Arrow::No && s.stroke.is_some())
                && geom::resolve(item).is_some_and(|path| {
                    matches!(path.segs.as_slice(), [geom::Seg::Line { a, b }] if *a == p7 && *b == p8)
                })
        }),
        "An unsigned exponent such as 1E2 needs a straight path from p7 to p8"
    );

    // The signs share an x coordinate and sit 55 px either side of the main path.
    let center = |name: &str| match figure.names.get(name) {
        Some(Place::Shape(shape)) => shape.center,
        other => panic!("`{name}` 应该是一个形状：{other:?}"),
    };
    let (plus, minus) = (center("plus"), center("minus"));
    assert!((plus.x - minus.x).abs() < 1e-3, "{plus:?} 对 {minus:?}");
    assert!(
        ((plus.y - 130.0) - 55.0).abs() < 1e-3,
        "往上 55：{}",
        plus.y
    );
    assert!(
        ((minus.y - 130.0) + 55.0).abs() < 1e-3,
        "往下 55：{}",
        minus.y
    );

    // The three skip loops have offsets of 51, -51 and -93.
    let horizontal = |y: f32| {
        figure.items.iter().any(|item| {
            let Item::Path { subpaths, .. } = item else {
                return false;
            };
            let (start, segs) = (&subpaths[0].start, &subpaths[0].segs);
            let mut from = *start;
            for seg in segs {
                let to = match seg {
                    Seg::Line(p) => *p,
                    Seg::Curve { to, .. } => *to,
                };
                if (from.y - y).abs() < 1e-3
                    && (to.y - y).abs() < 1e-3
                    && (from.x - to.x).abs() > 1.0
                {
                    return true;
                }
                from = to;
            }
            false
        })
    };
    assert!(horizontal(181.0), "上面那条绕行线抬 51");
    assert!(horizontal(79.0), "`digit` 那条沉 51");
    assert!(horizontal(37.0), "底下那条沉 93");

    // The entry arrow reaches the west side of the first box.
    let west = center("ui1").x - 231.0 / 2.0;
    // Rounding can turn a line into a path even when it has no corners.
    let (entry, width) = figure
        .items
        .iter()
        .find_map(|item| match item {
            Item::Line { pts, style, .. } if (pts[0].x - 40.0).abs() < 1e-3 => {
                Some((pts[1], style.width))
            }
            Item::Path {
                subpaths, style, ..
            } if (subpaths[0].start.x - 40.0).abs() < 1e-3 => {
                match subpaths[0].segs.first() {
                    Some(Seg::Line(p)) => Some((*p, style.width)),
                    _ => None,
                }
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("入口那条线从 (40, 130) 出发"));
    let cut = helixlang::Tip::head(width).shorten(width);
    assert!(
        (entry.x - (west - cut)).abs() < 1e-3,
        "线的末端在边框里 {cut} 处：{} 对 {}",
        entry.x,
        west - cut
    );
}

const DNA: &str = include_str!("../docs/examples/dna-double-helix/dna-double-helix.hxs");

#[cfg(feature = "png")]
#[test]
fn dna_canvas_and_browser_preview_are_transparent() {
    let drawing = helixlang::png::to_png(&compile(DNA).unwrap(), 1).unwrap();
    let preview =
        include_bytes!("../docs/examples/dna-double-helix/dna-double-helix.png");
    for bytes in [drawing.as_slice(), preview.as_slice()] {
        let image = tiny_skia::Pixmap::decode_png(bytes).unwrap();
        assert_eq!(image.pixel(0, 0).unwrap().alpha(), 0);
    }
}

#[test]
fn dna_backbones_alternate_in_front_of_the_base_pairs() {
    let fig = compile(DNA).unwrap();
    let mut strands = Vec::new();
    let mut rungs = Vec::new();
    for (index, item) in fig.items.iter().enumerate() {
        let Some(style) = item.style() else { continue };
        match style.width {
            13.5 => {
                let path = geom::resolve(item).unwrap();
                let ends = geom::arrow_ends(&path).unwrap();
                strands.push((
                    index,
                    ends.start.tip.x..ends.end.tip.x,
                    style.stroke.unwrap().hex(),
                ));
            }
            9.5 => {
                let path = geom::resolve(item).unwrap();
                let [geom::Seg::Line { a, b }] = path.segs[..] else {
                    panic!("Each base is one straight segment");
                };
                assert_eq!(a.x, b.x);
                rungs.push((index, a, b));
            }
            _ => {}
        }
    }

    // Half a rise at each end, a tenth of the projected length left open.
    assert_eq!(rungs.len(), 2 * 31);
    let (pairs, _) = rungs.as_chunks::<2>();
    for (i, &[(_, a, b), (_, c, d)]) in pairs.iter().enumerate() {
        let turns = (i as f32 + 0.5) / 10.0;
        let height = |lag: f32| 100.0 * (std::f32::consts::TAU * (turns - lag)).cos();
        assert!((a.x - (17.0 + 34.0 * i as f32)).abs() < 1e-3);
        assert_eq!(a.x, c.x);
        assert!((a.y - height(0.0)).abs() < 1e-3);
        assert!((c.y - height(0.375)).abs() < 1e-3);
        assert!(((b.y - d.y) - 0.1 * (a.y - c.y)).abs() < 1e-3);
    }

    // The first crossing is 3/16 of a turn in. The next is half a turn later.
    assert_eq!(strands.len(), 2 * 7);
    for i in 0..6 {
        let x = 63.75 + 170.0 * i as f32;
        let mut crossing = strands.iter().filter(|(_, span, _)| span.contains(&x));
        let (back, _, _) = crossing.next().unwrap();
        let (front, _, ink) = crossing.next().unwrap();
        assert!(crossing.next().is_none());
        assert!(*back < rungs[0].0 && *front > rungs.last().unwrap().0);
        assert_eq!(ink, if i % 2 == 0 { "#264653" } else { "#6d597a" });
    }
}

#[test]
fn dna_groove_braces_share_the_purple_peak_as_the_phase_changes() {
    use geom::Seg::Cubic;

    for (lag, peak) in [("3/8", 467.5), ("1/4", 425.0)] {
        let fig =
            compile(&DNA.replace("3/8 as @lag", &format!("{lag} as @lag"))).unwrap();
        let mut spans = Vec::new();
        for item in &fig.items {
            let Some(path) = geom::resolve(item) else {
                continue;
            };
            if let [Cubic { p0, .. }, .., Cubic { p3, .. }] = path.segs[..]
                && p0.y > 100.0
                && p0.y == p3.y
            {
                spans.push((p0.x, p3.x));
            }
        }
        assert_eq!(spans, [(340.0, peak), (peak, 680.0)]);
        for (name, (left, right)) in
            ["minor groove", "major groove"].into_iter().zip(spans)
        {
            assert!(fig.items.iter().any(|item| matches!(
                item, Item::Text { text, pos, .. } if text == name && pos.x == (left + right) / 2.0
            )));
        }
    }
}

#[test]
fn dna_turn_bracket_aligns_with_two_troughs_and_encloses_ten_pairs() {
    use geom::Seg::{Cubic, Line};

    let fig = compile(DNA).unwrap();
    let mut troughs = Vec::new();
    let mut centers = Vec::new();
    let mut bracket = None;
    let mut verticals = Vec::new();
    for item in &fig.items {
        let Some(path) = geom::resolve(item) else {
            continue;
        };
        let Some(style) = item.style() else { continue };
        match path.segs[..] {
            [.., Cubic { p3, .. }]
                if style.stroke.is_some_and(|c| c.hex() == "#264653")
                    && p3.y == -100.0 =>
            {
                troughs.push(p3)
            }
            [Line { a, .. }] if style.width == 9.5 => centers.push(a.x),
            [Line { a, .. }, Line { a: l, b: r }, Line { b, .. }] if !path.closed => {
                bracket = Some([a, l, r, b])
            }
            [Line { a, b }] if a.x == b.x => verticals.push((a, b)),
            _ => {}
        }
    }
    let [a, left, right, b] = bracket.expect("An upward bracket below the helix");
    assert_eq!((a.x, left.x), (troughs[1].x, troughs[1].x));
    assert_eq!((b.x, right.x), (troughs[2].x, troughs[2].x));
    assert_eq!(left.y, right.y);
    assert!(left.y < a.y && a.y == b.y && a.y < troughs[1].y);

    assert!(
        !verticals.iter().any(|(p, q)| {
            left.x < p.x
                && p.x < right.x
                && p.y.min(q.y) <= left.y
                && left.y <= p.y.max(q.y)
        }),
        "The bracket must have no interior ticks"
    );

    // Each end falls halfway between two neighboring pairs.
    centers.dedup();
    centers.retain(|x| (left.x..right.x).contains(x));
    assert_eq!(centers.len(), 10);
    assert_eq!(centers[0] - left.x, 17.0);
    assert_eq!(right.x - centers[9], 17.0);
}

#[test]
fn nwr_tree_shows_taxa_and_internal_names() {
    let fig = compile(include_str!("../docs/tutorials/nwr-common.hxs")).unwrap();
    let svg = svg::to_svg(&fig);
    for name in [
        "Homo",
        "Pan",
        "Mus",
        "Danio",
        "Homininae",
        "Euarchontoglires",
        "Euteleostomi",
    ] {
        assert!(svg.contains(&format!(">{name}</text>")), "{name}");
    }
    helixlang::pdf::to_pdf(&fig).unwrap();
}
