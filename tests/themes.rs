//! One sheet and its style records can be used independently.
use helixlang::{
    Face, Figure, Item, P, Paint, bounds_of, compile, execute, palette, pdf, svg,
};

const PAGE: &str = r#"import("plot.hxs") as @plot;
@plot:theme:paper(540,300,14) as @t;
page @t:page;
draw @t:background;
draw text([75,273],"Measured values",style=@t:heading,anchor="west");
draw chart([75,65],[@t:width-120,@t:height-60],style=@t:chart,
    x_axis=options(min=0,max=2,title="Days",grid=true,ticks=[0,1,2]),
    y_axis=options(min=0,max=4,title="Index",grid=true,ticks=[0,2,4]))
    | line(x=[0,1,2],y=[1,2,3],style=@t:line,legend="Fit")
    | scatter(x=[0,2],y=[2,3],style=@t:point,legend="Data");"#;

fn figure(s: &str) -> Figure {
    compile(s).unwrap_or_else(|ds| panic!("{s}: {ds:?}"))
}

fn series(fig: &Figure) -> Vec<P> {
    fig.items
        .iter()
        .find_map(|i| match i {
            Item::Line { pts, .. } if pts.len() == 3 => Some(pts.clone()),
            _ => None,
        })
        .unwrap()
}

#[test]
fn paper_and_screen_share_geometry_and_change_every_label() {
    let paper = figure(PAGE);
    let screen = figure(&PAGE.replace(":paper", ":screen"));
    assert_eq!(series(&paper), series(&screen));
    assert_ne!(svg::to_svg(&paper), svg::to_svg(&screen));
    for (fig, face) in [(&paper, Face::Serif), (&screen, Face::Ui)] {
        assert_eq!(fig.size(), (540., 300.));
        let area = bounds_of(&fig.items[1..], &fig.font).unwrap();
        assert!(
            area.min.x >= 0.
                && area.min.y >= 0.
                && area.max.x < 540.
                && area.max.y < 300.,
            "{area:?}"
        );
        let mut words = vec![];
        for item in &fig.items {
            if let Item::Text {
                face: actual,
                text,
                size,
                ..
            } = item
            {
                assert_eq!(face, *actual, "{text}");
                if text != "Measured values" {
                    assert_eq!(*size, 14.);
                }
                words.push(text.as_str());
            }
        }
        for label in ["Measured values", "Days", "Index", "Fit", "Data"] {
            assert!(words.contains(&label), "{words:?}");
        }
        assert!(pdf::to_pdf(fig).unwrap().starts_with(b"%PDF"));
        #[cfg(feature = "png")]
        assert!(
            helixlang::png::to_png(fig, 1)
                .unwrap()
                .starts_with(b"\x89PNG")
        );
    }
    let Item::Rect { style, .. } = &paper.items[0] else {
        panic!("no background")
    };
    assert_eq!(
        style.fill,
        Some(Paint::Solid(helixlang::Rgba::rgb(1., 1., 1.)))
    );
    let bigger = figure(&PAGE.replace("540,300", "720,360"));
    assert_eq!(bigger.size(), (720., 360.));
    assert_eq!(series(&bigger)[1], P::new(337.5, 182.5));
}

#[test]
fn local_font_and_width_override_chart_style_without_changing_series_or_siblings() {
    let src = r#"options(face="serif",width=1.5,size=12,grid_style=options(stroke="warm",width=0.25)) as @style;
    chart([0,0],[200,100],style=@style,x_axis=options(min=0,max=2,grid=true,ticks=[1]))
        | line(x=[0,2],y=[1,2],width=3,stroke="accent",legend="A") as @c;
    draw @c | with(face="mono",width=2);
    draw group(at=[0,200]) {draw @c;}"#;
    let fig = figure(src);
    let mut faces = vec![];
    let mut widths = vec![];
    let mut grids = 0;
    for item in fig.items {
        match item {
            Item::Text { face, text, .. } if text == "A" => faces.push(face),
            Item::Line { pts, style, .. } if style.stroke == palette::get("warm") => {
                assert_eq!(style.width, 0.25);
                assert_eq!(pts[0].x, 100.);
                grids += 1;
            }
            Item::Line { pts, style, .. }
                if pts[0].x == 0. && pts[1].x == 200. && pts[0].y == pts[1].y =>
            {
                widths.push(style.width)
            }
            Item::Line { style, .. } if style.stroke == palette::get("accent") => {
                assert_eq!(style.width, 3.)
            }
            _ => {}
        }
    }
    assert_eq!(faces, [Face::Mono, Face::Serif]);
    assert_eq!(widths, [2., 1.5]);
    assert_eq!(grids, 2);
}

#[test]
fn invalid_sheet_and_guide_styles_are_diagnosed() {
    for args in ["0,40,11", "120,-1,12", "80,50,0", "90,30,1/0", "1e50,70,10"] {
        let src = format!("import('plot.hxs') as @plot; @plot:theme:paper({args})");
        assert!(execute(&src).is_err(), "{src}");
    }
    for (option, msg) in [
        ("face='bad'", "face"),
        ("width=-0.1", "width"),
        ("width=0", "width"),
        ("grid_style='bad'", "grid_style"),
        ("grid_style=options(fill='warm')", "fill"),
        ("grid_style=options(stroke='none')", "stroke"),
        ("grid_style=options(width=0)", "width"),
    ] {
        let src =
            format!("draw chart([0,0],[200,100],\n {option}) | line(x=[1,2],y=[1,2]);");
        let err = compile(&src).unwrap_err();
        assert!(
            err.iter().any(|e| e.line == 2 && e.msg.contains(msg)),
            "{src}: {err:?}"
        );
    }
}

#[test]
fn each_theme_in_the_manual_is_a_separate_sheet() {
    let doc = include_str!("../docs/spec/chart.md");
    let examples = doc
        .split_once("## 图表的字体和线宽")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    let figures = examples
        .split("```hxs\n")
        .skip(1)
        .map(|tail| figure(tail.split_once("\n```").unwrap().0))
        .collect::<Vec<_>>();
    assert_eq!(figures.len(), 2);
    for fig in &figures {
        assert_eq!(fig.size(), (470., 232.));
        #[cfg(feature = "png")]
        {
            let text = helixlang::terminal::render(fig, &Default::default()).unwrap();
            assert!(text.contains("Fit") && text.contains("Day"));
            assert!(text.chars().filter(|c| *c == ' ').count() > 1000);
        }
    }
}

#[test]
fn chart_axes_and_grid_use_the_same_named_widths_as_lines() {
    let f = figure(
        r#"draw chart([0,0],[100,100],width="thick",
        x_axis=options(min=0,max=2,ticks=[1],grid=true),
        grid_style=options(width="thin",stroke="warm"))
        | line(x=[0,2],y=[0,2],stroke="accent",width="thick");
        draw line([150,0],[150,100],width="thin",stroke="warm");"#,
    );
    let lines = f
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { style, pts, .. } => Some((pts.as_slice(), style.width)),
            _ => None,
        })
        .collect::<Vec<_>>();
    let width = |a: P, b: P| lines.iter().find(|(pts, _)| *pts == [a, b]).unwrap().1;
    let thick = width(P::new(0., 0.), P::new(100., 0.));
    let thin = width(P::new(50., 0.), P::new(50., 100.));
    assert_eq!(thick, width(P::new(0., 0.), P::new(100., 100.)));
    assert_eq!(thin, width(P::new(150., 0.), P::new(150., 100.)));
    assert_eq!(thick, 2. * thin);
}
