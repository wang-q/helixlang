//! Rows share a baseline and gap. Local keys override only one piece.

use helixlang::{Anchor, Item, compile};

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

/// 一段正文的左端与量出来的宽度。
fn text(fig: &helixlang::Figure, i: usize) -> (f32, f32) {
    let Some(Item::Text {
        pos,
        anchor,
        text_length,
        ..
    }) = fig.items.get(i)
    else {
        panic!("第 {i} 项应当是正文：{:?}", fig.items.get(i));
    };
    assert_eq!(*anchor, Anchor::West, "行里的字从左边缘起");
    assert_eq!(pos.y, 50.0, "整行在一条基线上");
    (pos.x, text_length.unwrap_or(0.0))
}

/// 一段公式的左端与量出来的宽度。
fn math(fig: &helixlang::Figure, i: usize) -> (f32, f32) {
    let Some(Item::Math {
        pos,
        anchor,
        metrics,
        ..
    }) = fig.items.get(i)
    else {
        panic!("第 {i} 项应当是公式：{:?}", fig.items.get(i));
    };
    assert_eq!(*anchor, Anchor::West, "行里的公式从左边缘起");
    assert_eq!(pos.y, 50.0, "公式落在正文的基线上，不是自己的中间");
    (pos.x, metrics.width)
}

/// 第二段起在第一段的右边缘，第三段起在第二段的右边缘：位移是量出来的。
#[test]
fn a_row_lays_its_pieces_one_after_the_other() {
    let fig = ok(r#"draw row([10, 50],["半径",math("r"),"是 5"]) | gap(8);"#);
    let (x0, w0) = text(&fig, 0);
    let (x1, w1) = math(&fig, 1);
    let (x2, _) = text(&fig, 2);
    assert_eq!(x0, 10.0, "第一段就在给的点上");
    // 整像素取整，位移最多差一格。
    assert!(
        (x1 - (x0 + w0 + 8.0)).abs() <= 1.0,
        "公式该从正文的右边缘加 gap 起：{} 对 {}",
        x1,
        x0 + w0 + 8.0
    );
    assert!(
        (x2 - (x1 + w1 + 8.0)).abs() <= 1.0,
        "第三段该从公式的右边缘加 gap 起：{} 对 {}",
        x2,
        x1 + w1 + 8.0
    );
}

/// 段末的空格不是字，是一段空白：字还是那么宽，下一段却被推远。
#[test]
fn a_space_at_the_end_of_a_piece_is_a_gap_too() {
    let tight = ok(r#"draw row([10, 50],["半径",math("r")]) | gap(8);"#);
    let spaced = ok(r#"draw row([10, 50],["半径 ",math("r")]) | gap(8);"#);
    let (t0, tw) = text(&tight, 0);
    let (s0, sw) = text(&spaced, 0);
    let (t1, _) = math(&tight, 1);
    let (s1, _) = math(&spaced, 1);
    assert_eq!(t0, s0, "空格不该挪动前面的字");
    assert!(
        (sw - tw).abs() <= 1.0,
        "空格不画，字量出来还是一样宽：{} 对 {}",
        sw,
        tw
    );
    assert!(s1 > t1 + 1.0, "后面那段因此更靠右：{} 对 {}", s1, t1);
}

/// Increasing `gap` moves every later piece in the row.
#[test]
fn the_gap_is_the_same_between_every_pair() {
    let tight = ok(r#"draw row([10, 50],["甲","乙","丙"]) | gap(0);"#);
    let loose = ok(r#"draw row([10, 50],["甲","乙","丙"]) | gap(24);"#);
    let (t0, tw) = text(&tight, 0);
    let (l0, _) = text(&loose, 0);
    let (t1, _) = text(&tight, 1);
    let (l1, _) = text(&loose, 1);
    let (t2, _) = text(&tight, 2);
    let (l2, _) = text(&loose, 2);
    assert_eq!(l0, t0, "第一段不受间距影响");
    assert!((l1 - t1 - 24.0).abs() <= 1.0, "第二段右移一个 gap");
    assert!(
        (l2 - t2 - 48.0).abs() <= 1.0,
        "第三段右移两个 gap：{} 对 {} + 48",
        l2,
        t2
    );
    // 第二段在紧排时的位置仍由第一段的宽度决定。
    assert!((t1 - (t0 + tw)).abs() <= 1.0);
}

/// 字号与颜色写在整行上，正文与公式都照办。
#[test]
fn one_size_and_one_colour_run_through_the_whole_line() {
    let fig = ok(r#"draw row([10, 50],["面积",math("S")]) | size(20) | color('warm');"#);
    let warm = helixlang::palette::get("warm").expect("调色板里有 warm");
    for item in &fig.items {
        match item {
            Item::Text { size, color, .. } => {
                assert_eq!(*size, 20.0);
                assert_eq!(*color, warm);
            }
            Item::Math { size, color, .. } => {
                assert_eq!(*size, 20.0);
                assert_eq!(*color, warm);
            }
            other => panic!("一行里只有字与公式：{other:?}"),
        }
    }
}

/// 一段里可以有两种颜色：拆成两个 run，位置照样接着量。
#[test]
fn a_piece_may_hold_more_than_one_ink() {
    let fig = ok(r#"draw row([10, 50],["[半径]{color=warm}r"," 是 5"]) | gap(6);"#);
    let (x0, w0) = text(&fig, 0);
    let (x1, _) = text(&fig, 1);
    let warm = helixlang::palette::get("warm").expect("调色板里有 warm");
    let Some(Item::Text { color, text, .. }) = fig.items.first() else {
        panic!("第一段先是一截暖色的字");
    };
    assert_eq!(text, "半径");
    assert_eq!(*color, warm);
    assert!(
        (x1 - (x0 + w0)).abs() <= 1.0,
        "第二截从第一截的右边缘起：{} 对 {}",
        x1,
        x0 + w0
    );
}

/// The row constructor takes exactly one position and an array of pieces.
#[test]
fn a_row_says_what_it_cannot_hold() {
    for (source, expected) in [
        (
            "draw row([10,50],[]);",
            "requires at least one text or math piece",
        ),
        ("draw row([10,50]);", "Arity"),
        ("draw row([10,50],'甲');", "array of pieces"),
        ("draw row([10,50],['甲'", "Syntax"),
        ("draw row([10,50],[[1,2]]);", "Row piece 1 requires text"),
        ("draw row([10,50],['甲\\n乙']);", "is a single line"),
        ("draw row([10,50],[math()]);", "Arity"),
        ("draw row([0,0],['first',3]);", "Row piece 2 requires text"),
        ("draw row(['甲']) | size(12);", "Arity"),
        ("draw row([10,50],[20,50],['甲']);", "Arity"),
    ] {
        let error = err(source);
        assert!(error.contains(expected), "{source}: {error}");
    }
}

#[test]
fn local_keys_measure_pieces_and_restore_defaults() {
    let fig = ok(
        r#"draw row([0,0],[text("A") | size(24) | face('serif') | cut('bold'),math("x") | size(18) | color('warm'),"B"]) | size(12) | gap(3);"#,
    );
    let Item::Text {
        size,
        face,
        cut,
        color,
        ..
    } = fig.items[0]
    else {
        panic!()
    };
    assert_eq!(size, 24.);
    assert_eq!(face, helixlang::Face::Serif);
    assert_eq!(cut, helixlang::Cut::Bold);
    let Item::Math {
        size,
        pos,
        color: ink,
        metrics,
        ..
    } = fig.items[1]
    else {
        panic!()
    };
    assert_eq!(size, 18.);
    assert_ne!(color, ink);
    let x = face.width(helixlang::Font::builtin(), cut, "A", 24.) + 3.;
    assert_eq!(pos.x, x.round());
    let Item::Text {
        size,
        pos,
        color: last,
        ..
    } = fig.items[2]
    else {
        panic!()
    };
    assert_eq!(pos.x, (x + metrics.width + 3.).round());
    assert_eq!((size, last), (12., color));
}

#[test]
fn reject_invalid_piece_options() {
    for (piece, expected) in [
        ("text('a') | size(-1)", "negative"),
        ("math('x') | face('mono')", "face"),
        ("text('a') | gap(2)", "gap"),
        ("math('x') | color('none')", "color"),
        ("text('a') | rotate(1)", "rotate"),
    ] {
        let message = err(&format!("draw row([0,0],[{piece}]);"));
        assert!(message.contains(expected), "{piece}: {message}");
    }
    err(r#"draw math([0,0],"x") | rotate(20) | bg('warm');"#);
}

#[test]
fn rotated_formula_swaps_bounds_and_uses_both_writers() {
    let a = ok(r#"draw math([30,40],"x+y") | size(20) | anchor('center');"#);
    let b =
        ok(r#"draw math([30,40],"x+y") | size(20) | anchor('center') | rotate(90);"#);
    assert!(
        (a.bounds.max.x - a.bounds.min.x - b.bounds.max.y + b.bounds.min.y).abs()
            < 0.001
    );
    assert!(helixlang::svg::to_svg(&b).contains("rotate(-90 30 -40)"));
    let pdf = helixlang::pdf::to_pdf(&b).unwrap();
    let pdf = String::from_utf8_lossy(&pdf);
    let matrix = pdf
        .lines()
        .filter_map(|s| s.strip_suffix(" cm"))
        .nth(1)
        .unwrap();
    let actual: Vec<f32> = matrix
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    assert_eq!(actual.len(), 6);
    for (n, want) in actual.iter().zip([0., 1., -1., 0., 70., 10.]) {
        assert!((n - want).abs() < 0.001, "{matrix}");
    }
}

#[test]
fn turned_row_shares_one_pivot() {
    let fig = ok(
        r#"draw row([10,30],[math("x") | size(24),math("x") | size(24)]) | rotate(90);"#,
    );
    let Item::Math {
        pos: a,
        rotate,
        metrics,
        ..
    } = fig.items[0]
    else {
        panic!()
    };
    let Item::Math { pos: b, .. } = fig.items[1] else {
        panic!()
    };
    assert_eq!(rotate, 90.);
    assert!((a.x - b.x).abs() < 0.001);
    assert!((b.y - a.y - (metrics.width + 6.).round()).abs() < 0.001);
}

#[test]
fn a_row_gap_takes_horizontal_then_vertical_spacing() {
    let src = r#"draw row([0,50],["A","B",'\n',"C","D"]) | matrix() | gap(16,8);"#;
    let fig = ok(src);
    assert_eq!(
        helixlang::svg::to_svg(&fig),
        helixlang::svg::to_svg(&ok(&src.replace("gap(16,8)", "gap([16,8])")))
    );
    let wider = ok(&src.replace("gap(16,8)", "gap(20,11)"));
    let get = |item: &Item| match item {
        Item::Text { pos, .. } => *pos,
        _ => panic!("expected text"),
    };
    let d = get(&fig.items[3]);
    let moved = get(&wider.items[3]);
    assert!((moved.x - d.x - 4.).abs() < 0.001);
    assert!((moved.y - d.y + 3.).abs() < 0.001);
}

#[test]
fn stacked_mixed_rows_share_baselines_and_reserve_tall_formulas() {
    let fig = ok(
        r#"draw row([10,100],["Slope",math("m"),'\n',"Ratio",math("\frac{a}{b}") | size(36)]) | size(12) | gap(6,5);"#,
    );
    let [
        Item::Text { pos: a, .. },
        Item::Math {
            pos: b,
            metrics: first,
            ..
        },
        Item::Text { pos: c, .. },
        Item::Math {
            pos: d,
            metrics: last,
            ..
        },
    ] = fig.items[..]
    else {
        panic!()
    };
    assert_eq!(a.y, b.y);
    assert_eq!(c.y, d.y);
    assert_eq!(a.x, c.x);
    assert!(a.y - c.y >= first.descent + last.ascent + 4.999);
    assert!(helixlang::pdf::to_pdf(&fig).is_ok());
}

#[test]
fn a_matrix_shares_column_origins_and_one_rotation() {
    for angle in [0, 90] {
        let fig = ok(&format!(
            r#"draw row([12,100],["V",math("V"),'\n',"Resistance",math("V")]) | matrix() | rotate({angle});"#
        ));
        let [
            Item::Text { .. },
            Item::Math { pos: a, .. },
            Item::Text { .. },
            Item::Math { pos: b, .. },
        ] = fig.items[..]
        else {
            panic!()
        };
        if angle == 0 {
            assert_eq!(a.x, b.x);
            assert!(a.y > b.y);
        } else {
            assert!((a.y - b.y).abs() < 0.001);
            assert!(a.x < b.x);
        }
    }
}

#[test]
fn broken_rows_are_diagnosed() {
    for src in [
        r#"draw row([0,0],['\n',"x"]);"#,
        r#"draw row([0,0],["x",'\n']);"#,
        r#"draw row([0,0],["x",'\n','\n',"y"]);"#,
        r#"draw row([0,0],["a","b",'\n',"x"]) | matrix();"#,
        r#"draw row([0,0],["x",'\n',"y"]) | gap(6,-1);"#,
    ] {
        err(src);
    }
}

#[test]
fn named_matrix_fits_a_frame() {
    let f = ok(
        r#"draw group() | name('panel') { draw row([0,50],["R",math("U/I"),'\n',"Power",math("UI")]) | matrix(); } draw rect('panel') | fit() | pad(6);"#,
    );
    assert_eq!(f.items.len(), 5);
}
