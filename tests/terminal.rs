#![cfg(feature = "png")]
use helixlang::{
    compile,
    terminal::{Options, render},
};
#[test]
fn preview() {
    let f =
        compile(r#"page options(bbox=[[0,0],[100,50]]); draw line([0,0],[100,50]); draw text([50,25],"label");"#)
            .unwrap();
    let mut opt = Options {
        cols: 40,
        rows: 10,
        ..Default::default()
    };
    let s = render(&f, &opt).unwrap();
    assert_eq!(s.lines().count(), 10);
    assert!(s.contains("label") && s.chars().any(|c| ('⠀'..='⣿').contains(&c)));
    opt.ascii = true;
    assert!(render(&f, &opt).unwrap().is_ascii());
    opt.color = true;
    assert!(render(&f, &opt).unwrap().contains("\x1b["));
    opt.rows = 0;
    assert!(render(&f, &opt).is_err());
}
#[test]
fn tree() {
    let f = compile(r#"draw tree([0,0],"((A,B),(C,D));", depth=160, gap=40);"#).unwrap();
    let s = render(&f, &Options::default()).unwrap();
    assert!(s.contains("┤") && s.contains("┌"), "{s}");
    let ascii = render(
        &f,
        &Options {
            ascii: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(ascii.contains("+---") && ascii.contains("|"));
    for c in "ABCD".chars() {
        assert!(s.contains(c), "{s}");
    }
}

#[test]
fn label_width_and_errors() {
    let mut f = compile(r#"draw text([0,0],"中文é");"#).unwrap();
    let mut opt = Options {
        cols: 5,
        rows: 1,
        ..Default::default()
    };
    assert_eq!(render(&f, &opt).unwrap(), "中文é\n");
    opt.ascii = true;
    assert!(render(&f, &opt).is_err());
    opt.ascii = false;
    f.items.push(f.items[0].clone());
    assert!(render(&f, &opt).is_err());
    f.items.pop();
    if let helixlang::ir::Item::Text { text, .. } = &mut f.items[0] {
        *text = "\x1b[0m".into();
    }
    assert!(render(&f, &opt).is_err());
}

#[test]
fn only_a_full_page_bg_behind_the_plot_is_terminal_paper() {
    let preview = |background: &str| {
        let source = format!(
            "page options(bbox=[[0,0],[100,50]]);
            {background}
            draw line([10,10],[90,40],width=3);"
        );
        render(&compile(&source).unwrap(), &Options::default()).unwrap()
    };
    let full = "draw rect([0,0],[100,50],fill='bg',stroke='none');";
    let plain = preview("");
    assert!(plain.chars().any(|c| ('⠁'..='⣿').contains(&c)));
    assert_eq!(preview(full), plain);
    assert_eq!(preview(&full.replace("'bg'", "'#ffffff'")), plain);
    for block in [
        full.replace("'bg'", "alpha('#ffffff',0.5)"),
        full.replace("'bg'", "'#fffffe'"),
        full.replace("100,50", "70,40"),
        full.replace("'bg'", "'accent'"),
        full.replace("'none'", "'text'"),
        full.replace(");", ",fading='north');"),
        format!("{full}{full}"),
    ] {
        assert_ne!(preview(&block), plain, "{block}");
    }
}

#[test]
fn transparent_chart_labels_do_not_take_cells_or_need_glyphs() {
    let preview = |top: f32, nested: f32| {
        let source = format!(
            r#"
            page options(bbox=[[0,0],[120,60]]);
            draw text([50,25],"shown");
            draw text([50,25],"hidden",color=alpha("text",{top}));
            draw rect([0,0],[120,60],name="window",stroke="none");
            draw group(clip="window") {{
                draw text([50,25],"🪐",color=alpha("text",{nested}));
                draw line([10,10],[110,10],width=3);
            }}"#
        );
        render(&compile(&source).unwrap(), &Options::default())
    };
    let text = preview(0., 0.).unwrap();
    assert!(text.contains("shown") && !text.contains("hidden"));
    assert!(text.chars().any(|c| ('⠁'..='⣿').contains(&c)));
    assert!(
        preview(0., 0.1)
            .unwrap_err()
            .contains("grouped or clipped labels")
    );
    assert!(preview(1., 0.).unwrap_err().contains("label collision"));
}

#[test]
fn a_faded_orthogonal_line_uses_dots() {
    let fig =
        compile("draw line([0,0],[100,0],[100,40],fading='east',width=3);").unwrap();
    let text = render(&fig, &Options::default()).unwrap();
    assert!(text.chars().any(|c| ('⠁'..='⣿').contains(&c)), "{text}");
}

#[test]
fn density_grid() {
    use helixlang::terminal::density;
    let mut opt = Options {
        cols: 5,
        rows: 2,
        ..Default::default()
    };
    let points = [1, 4, 8, 12, 20]
        .into_iter()
        .enumerate()
        .flat_map(|(x, n)| std::iter::repeat_n((x as f64, 1.), n));
    assert_eq!(
        density(points, [0., 4.], [0., 1.], &opt).unwrap(),
        "·░▒▓█\n     \n"
    );
    opt.ascii = true;
    assert_eq!(
        density([(4., 0.), (5., 1.)], [0., 4.], [0., 1.], &opt).unwrap(),
        "     \n    #\n"
    );
    assert!(density([(f64::NAN, 0.)], [0., 1.], [0., 1.], &opt).is_err());
    assert!(density([], [0., 0.], [0., 1.], &opt).is_err());
}

#[test]
#[ignore = "manual throughput check"]
fn density_throughput() {
    for n in [100_000, 1_000_000] {
        let now = std::time::Instant::now();
        let data = (0..n).map(|i| ((i % 1000) as f64, (i / 1000) as f64));
        let out = helixlang::terminal::density(
            data,
            [0., 1000.],
            [0., 1000.],
            &Options::default(),
        )
        .unwrap();
        println!("{n} points: {:?}", now.elapsed());
        assert_eq!(out.lines().count(), 24);
        assert!(out.contains('█'));
    }
}

// The six observations in docs/maintenance/hosts.md.
const TVA_POINTS: [(f64, f64); 6] =
    [(1., 1.), (2., 4.), (3., 2.), (4., 6.), (5., 3.), (6., 5.)];

#[test]
fn tva_sample_bins() {
    let opts = Options {
        cols: 6,
        rows: 6,
        ..Default::default()
    };
    let plot =
        helixlang::terminal::density(TVA_POINTS, [0.5, 6.5], [0.5, 6.5], &opts).unwrap();
    assert_eq!(plot, "   █  \n     █\n █    \n    █ \n  █   \n█     \n");
}

#[test]
fn density_axes() {
    use helixlang::terminal::density_chart;
    let mut opt = Options {
        cols: 40,
        rows: 10,
        ..Default::default()
    };
    for size in [opt, Options::default()] {
        let s = density_chart(TVA_POINTS, [1., 6.], [1., 6.], &size).unwrap();
        println!("{s}");
        assert_eq!(s.lines().count(), usize::from(size.rows));
        assert!(
            s.lines()
                .all(|l| l.chars().count() == usize::from(size.cols))
        );
        assert!(s.contains("Max:1"));
        assert_eq!(s.matches('█').count(), TVA_POINTS.len() + 1); // Include the legend.
    }
    opt.ascii = true;
    let empty = density_chart([], [-1., 1.], [-0.5, 0.5], &opt).unwrap();
    assert!(empty.is_ascii() && empty.contains("Max:0") && empty.contains("-0.5"));
    opt.cols = 8;
    assert!(density_chart([], [-1., 1.], [0., 1.], &opt).is_err());
}

#[test]
fn tva_series() {
    use helixlang::terminal::{box_chart, line_chart, scatter_chart};
    let opt = Options {
        cols: 40,
        rows: 10,
        ..Default::default()
    };
    let range = [1., 6.];
    let bits = |s: &str| {
        s.chars()
            .filter(|c| ('⠁'..='⣿').contains(c))
            .map(|c| (c as u8).count_ones())
            .sum::<u32>()
    };
    let stats = [(3., [1., 2.25, 3.5, 4.75, 6.])];
    for (size, rows) in [(opt, [2, 4, 6]), (Options::default(), [6, 11, 17])] {
        let dots = scatter_chart(TVA_POINTS, range, range, &size).unwrap();
        assert_eq!(bits(&dots), TVA_POINTS.len() as u32);
        let line = line_chart(TVA_POINTS, range, range, &size).unwrap();
        assert!(bits(&line) > bits(&dots));
        let boxes = box_chart(stats, range, range, &size).unwrap();
        for (row, glyph) in rows.into_iter().zip(["┌┴┐", "├─┤", "└┬┘"])
        {
            assert!(boxes.lines().nth(row - 1).unwrap().contains(glyph));
        }
        for plot in [dots, line, boxes] {
            println!("{plot}");
            assert_eq!(plot.lines().count(), usize::from(size.rows));
            assert!(
                plot.lines()
                    .all(|l| l.chars().count() == usize::from(size.cols))
            );
        }
    }
    assert!(box_chart([(2., [1., 4., 3., 5., 6.])], range, range, &opt).is_err());
    assert!(line_chart([(1., 7.)], range, range, &opt).is_err());
}

#[test]
fn categorical_boxes() {
    use helixlang::terminal::category_boxes;
    let opt = Options {
        cols: 41,
        rows: 10,
        ..Default::default()
    };
    let stats = [1., 2., 3., 4., 5.];
    let plot = category_boxes(&[("样本", stats)], [0., 6.], &opt).unwrap();
    let lines: Vec<_> = plot.lines().collect();
    assert!(lines[9].contains("样本"));
    assert_eq!(lines[8].chars().position(|c| c == '┬'), Some(21));
    assert!(
        lines
            .iter()
            .all(|l| unicode_width::UnicodeWidthStr::width(*l) == 41)
    );
    assert!(category_boxes(&[("A", stats), ("A", stats)], [0., 6.], &opt).is_err());
}

#[test]
fn signed_bars() {
    use helixlang::terminal::category_bars;
    let p = category_bars(
        &[("Left", -2.), ("Right", 2.)],
        [-2., 2.],
        &Options {
            cols: 32,
            rows: 9,
            ..Default::default()
        },
    )
    .unwrap();
    println!("{p}");
    assert!(p.contains("Left") && p.contains("Right"));
    assert!(
        p.lines().next().unwrap().ends_with("███     ")
            || p.lines().next().unwrap().contains('█')
    );
    assert!(p.lines().nth(6).unwrap().contains('█'));
}

#[test]
fn tva_layers() {
    use helixlang::terminal::*;
    let o = Options {
        cols: 48,
        rows: 14,
        ..Default::default()
    };
    let r = [0., 6.];
    let fit = [(0., 1.), (6., 4.)];
    let obs = [(1., 3.), (2., 2.), (4., 6.)];
    let plot = series_chart(
        &[
            Series {
                label: "samples",
                points: &obs,
                marker: 'o',
                connect: false,
            },
            Series {
                label: "y=0.5x+1",
                points: &fit,
                marker: '+',
                connect: true,
            },
        ],
        r,
        r,
        ["time", "value"],
        &o,
    )
    .unwrap();
    assert!(
        plot.contains("samples") && plot.contains("y=0.5x+1") && plot.contains("time")
    );
    assert!(
        plot.contains('o')
            && plot.contains('+')
            && plot.chars().any(|c| ('⠁'..='⣿').contains(&c))
    );
    let heat = binned_chart(&[0, 1, 2, 5], 2, r, r, &o).unwrap();
    assert!(heat.contains("Max:5"));
    assert!(binned_chart(&[1], 0, r, r, &o).is_err());
    let s = grouped_bars(&[("a", &[2., -1.]), ("b", &[1., 2.])], [-2., 4.], true, &o)
        .unwrap();
    assert!(s.contains('█') && s.contains('▓'));
    let b = grouped_boxes(&[("A", &[([1., 2., 3., 4., 5.], &[6.])])], r, &o).unwrap();
    assert!(b.contains('○'));
}

#[test]
fn subcell_series() {
    use helixlang::terminal::{line_chart, scatter_chart};
    let opt = Options {
        cols: 12,
        rows: 7,
        ..Default::default()
    };
    let r = [0., 1.];
    let dots = scatter_chart([(0., 1.), (0.075, 1.), (1., 0.)], r, r, &opt).unwrap();
    assert!(dots.lines().next().unwrap().contains('⠉'));
    assert!(dots.lines().nth(4).unwrap().ends_with('⢀'));
    let line = line_chart([(0., 0.), (0., 1.), (1., 1.)], r, r, &opt).unwrap();
    assert!(
        line.lines()
            .take(5)
            .all(|s| s.contains('⡇') || s.contains('⡏'))
    );
    let ascii =
        line_chart([(0., 0.), (0., 1.)], r, r, &Options { ascii: true, ..opt }).unwrap();
    assert!(ascii.is_ascii() && ascii.matches('*').count() == 2);
    assert!(scatter_chart([(f64::NAN, 0.)], r, r, &opt).is_err());
}

#[test]
fn category_ticks_follow_bars() {
    for cols in 16..32 {
        let opt = Options {
            cols,
            rows: 8,
            ..Default::default()
        };
        let result = helixlang::terminal::category_bars(
            &[("a", 1.), ("b", 1.), ("c", 1.)],
            [-1., 1.],
            &opt,
        )
        .unwrap();
        let lines: Vec<_> = result.lines().collect();
        for (i, c) in lines[7]
            .chars()
            .enumerate()
            .filter(|(_, c)| !c.is_whitespace())
        {
            assert_eq!(lines[6].chars().nth(i), Some('┬'), "{c}");
            assert_eq!(lines[0].chars().nth(i), Some('█'));
        }
    }
}

#[test]
fn vertical_labels_follow_reading_order_and_reserve_whole_characters() {
    let source = |angle: i32, text: &str| {
        compile(&format!(
            "page options(bbox=[[0,0],[100,100]]);
             draw text([50,50],'{text}',anchor='center',rotate={angle});"
        ))
        .unwrap()
    };
    for (angle, expected) in [(90, "CBA"), (-90, "ABC"), (270, "ABC")] {
        let fig = source(angle, "ABC");
        for ascii in [false, true] {
            let options = Options {
                cols: 8,
                rows: 3,
                ascii,
                color: false,
            };
            let s = render(&fig, &options).unwrap();
            assert_eq!(s.split_whitespace().collect::<String>(), expected);
            assert_eq!(s.lines().count(), 3);
            assert_eq!(
                s.lines()
                    .map(|s| s.find(['A', 'B', 'C']).unwrap())
                    .collect::<Vec<_>>(),
                [4, 4, 4]
            );
        }
    }
    let opt = Options {
        cols: 2,
        rows: 3,
        ..Options::default()
    };
    let fig = source(90, "月份");
    let s = render(&fig, &opt).unwrap();
    assert_eq!(s.split_whitespace().collect::<String>(), "份月");
    assert!(
        s.lines()
            .all(|s| unicode_width::UnicodeWidthStr::width(s) == 2)
    );
    for (angle, text) in [(45, "ABC"), (180, "ABC"), (90, "ABCD"), (90, "e\u{301}")] {
        assert!(
            render(&source(angle, text), &opt).is_err(),
            "{angle} {text}"
        );
    }
    let mut crowded = fig.clone();
    crowded.items.push(fig.items[0].clone());
    assert!(render(&crowded, &opt).unwrap_err().contains("collision"));
}

#[test]
fn publication_paper_leaves_space_between_terminal_marks() {
    let src = r##"import("plot.hxs") as @plot;
        @plot:theme:paper(420,260,14) as @t;
        page @t:page;
        draw @t:background;
        draw chart([75,65],[395,235],style=@t:chart,
            x_axis=options(title="Days"),y_axis=options(title="Rate"))
            | scatter(x=[1,2,3],y=[2,4,3],style=@t:point);"##;
    let fig = compile(src).unwrap();
    let opt = Options::default();
    let s = render(&fig, &opt).unwrap();
    assert!(s.contains("Days"));
    assert_eq!(
        s,
        render(
            &compile(&src.replace("draw @t:background;", "")).unwrap(),
            &opt
        )
        .unwrap()
    );
    assert!(s.chars().filter(|c| *c == ' ').count() > 800);
}
