//! Draw the grouped panels directly and compare them with the chart example.
use helixlang::{Cut, Face, Font, figure_of, ir::*, palette, svg};

const DATA: &str = include_str!("../docs/topics/groups/groups.tsv");

#[test]
fn same_panels() {
    use helixlang::{Vars, compile_with, pdf, table};
    let source = include_str!("../docs/topics/groups.md")
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;
    let vars = Vars::from([("groups".into(), table::read(DATA).unwrap().rows)]);
    let chart = compile_with(source, &vars).unwrap();
    let direct = panels();
    assert_eq!(direct.size(), chart.size());
    let a = svg::to_svg(&direct);
    let b = svg::to_svg(&chart);
    assert_eq!(a, b);
    assert!(pdf::to_pdf(&direct).is_ok());
    #[cfg(feature = "png")]
    assert_eq!(
        helixlang::png::to_png(&direct, 2).unwrap(),
        helixlang::png::to_png(&chart, 2).unwrap()
    );
}

fn main() {
    print!("{}", svg::to_svg(&panels()));
}

fn label(x: f32, y: f32, text: impl Into<String>, anchor: Anchor, size: f32) -> Item {
    Item::Text {
        pos: P::new(x, y),
        anchor,
        text: text.into(),
        size,
        color: palette::text(),
        face: Face::Ui,
        cut: Cut::Plain,
        rotate: 0.,
        text_length: None,
    }
}

fn line(pts: Vec<P>, color: Rgba, width: f32) -> Item {
    Item::Line {
        pts,
        closed: false,
        style: Style {
            stroke: Some(color),
            width,
            ..Style::default()
        },
    }
}

fn panels() -> Figure {
    let rows: Vec<Vec<f64>> = DATA
        .lines()
        .skip(1)
        .map(|row| row.split('\t').map(|s| s.parse().unwrap()).collect())
        .collect();
    let mut items = vec![Item::Rect {
        min: P::new(0., 0.),
        max: P::new(542., 358.),
        radius: 0.,
        style: Style {
            fill: Some(Paint::Solid(palette::get("bg").unwrap())),
            ..Style::default()
        },
    }];
    let half = Font::builtin().half();
    let ink = palette::text();
    let x = |kb: f64| 62. + ((kb - 3700.) / 600. * 358.) as f32;
    for (panel, (title, base, height, min, step, suffix)) in [
        ("A    Mean GC", 207., 105., 10, 10, "%"),
        ("B    Windows", 46., 92., 400, 100, ""),
    ]
    .into_iter()
    .enumerate()
    {
        items.push(label(
            16.,
            if panel == 0 { 334. } else { 157. } - 14. * half,
            title,
            Anchor::West,
            14.,
        ));
        for kb in (3700..=4300).step_by(100) {
            let at = x(kb as f64);
            if kb > 3700 {
                items.push(line(
                    vec![P::new(at, base), P::new(at, base + height)],
                    palette::get("border").unwrap(),
                    0.7,
                ));
            }
            items.push(line(vec![P::new(at, base), P::new(at, base - 5.)], ink, 1.));
            if panel == 1 {
                items.push(label(at, base - 20., kb.to_string(), Anchor::Center, 11.));
            }
        }
        items.push(line(vec![P::new(62., base), P::new(420., base)], ink, 1.));
        if panel == 1 {
            // Leave one row for the ticks and center the title in the next row.
            let center = base - 9. - 1.5 * 13.2 - 5.;
            items.push(label(
                x(4000.),
                center - 11. * half,
                "Bin center (kb)",
                Anchor::Center,
                11.,
            ));
        }
        let y = |v: f64| {
            base + ((v - min as f64) / (5 * step) as f64 * height as f64) as f32
        };
        for i in 0..=5 {
            let value = min + i * step;
            let at = y(value as f64);
            items.push(line(vec![P::new(62., at), P::new(57., at)], ink, 1.));
            items.push(label(
                53.,
                at - 11. * half,
                format!("{value}{suffix}"),
                Anchor::East,
                11.,
            ));
        }
        items.push(line(
            vec![P::new(62., base), P::new(62., base + height)],
            ink,
            1.,
        ));
        for (i, (color, name)) in [("accent", "Signal -1"), ("warm", "Signal +1")]
            .into_iter()
            .enumerate()
        {
            let color = palette::get(color).unwrap();
            let pts: Vec<_> = rows
                .iter()
                .map(|row| P::new(x(row[0]), y(row[1 + 2 * panel + i])))
                .collect();
            items.push(line(pts.clone(), color, 2.));
            for center in &pts {
                items.push(Item::Circle {
                    center: *center,
                    r: 3.,
                    style: Style {
                        fill: Some(Paint::Solid(color)),
                        ..Style::default()
                    },
                });
                items.push(line(
                    vec![
                        P::new(center.x - 2., center.y),
                        P::new(center.x + 2., center.y),
                    ],
                    ink,
                    1.,
                ));
            }
            if panel == 0 {
                let at = base + height - (i as f32 + 0.5) * 19.2;
                items.push(Item::Circle {
                    center: P::new(446., at),
                    r: 3.,
                    style: Style {
                        fill: Some(Paint::Solid(color)),
                        ..Style::default()
                    },
                });
                items.push(line(vec![P::new(444., at), P::new(448., at)], ink, 1.));
                items.push(label(462., at - 11. * half, name, Anchor::West, 11.));
            }
        }
    }
    figure_of(items)
}
