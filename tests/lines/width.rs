use super::*;
use helixlang::{Paint, Rgba, svg};

fn caps(fig: &Figure) -> Vec<(P, f32, Rgba)> {
    fig.items
        .iter()
        .filter_map(|it| match it {
            Item::Circle { center, r, style } => {
                let Some(Paint::Solid(ink)) = style.fill else {
                    panic!()
                };
                Some((*center, *r, ink))
            }
            _ => None,
        })
        .collect()
}

fn pieces(fig: &Figure) -> Vec<&[P]> {
    fig.items
        .iter()
        .filter_map(|it| match it {
            Item::Line {
                pts, closed: true, ..
            } => Some(pts.as_slice()),
            _ => None,
        })
        .collect()
}

#[test]
fn prices_give_full_width_at_each_month_and_each_symbol_starts_separately() {
    let fig = plot("price-width", "stocks");
    let dots = caps(&fig);
    assert_eq!(dots.len(), 560);
    assert_eq!(pieces(&fig).len(), 555);
    let mut previous = None;
    let mut groups = 0;
    for ((p, r, _), row) in dots.iter().zip(tsv("stocks").lines().skip(1)) {
        let mut fields = row.split('\t');
        let name = fields.next().unwrap();
        let month = fields.next().unwrap().parse::<f32>().unwrap();
        let value = fields.next().unwrap().parse::<f32>().unwrap();
        if previous.as_deref() != Some(name) {
            groups += 1;
            previous = Some(name.to_owned());
            assert_eq!(month, if name == "GOOG" { 55. } else { 0. });
        }
        point(*p, 6. * month, 0.5 * value);
        assert!((2. * r - 1.5 - value / 90.).abs() < 0.001);
    }
    assert_eq!(groups, 5);
}

#[test]
fn no_taper_crosses_a_missing_start_of_month() {
    let fig = plot("broken-width", "quotes");
    let dots = caps(&fig);
    let polys = pieces(&fig);
    assert_eq!(dots.len(), 85);
    assert_eq!(polys.len(), 79);
    let mut next = 0;
    let mut start = 0;
    for n in [5, 18, 18, 18, 20, 6] {
        for pair in dots[start..start + n].windows(2) {
            let p = polys[next];
            point(
                P::new((p[0].x + p[3].x) / 2., (p[0].y + p[3].y) / 2.),
                pair[0].0.x,
                pair[0].0.y,
            );
            point(
                P::new((p[1].x + p[2].x) / 2., (p[1].y + p[2].y) / 2.),
                pair[1].0.x,
                pair[1].0.y,
            );
            next += 1;
        }
        start += n;
    }
    point(dots[0].0, 0., 4. * (93.24 - 90.));
    point(dots[84].0, 710., 4. * (137.2 - 90.));
}

#[test]
fn crop_differences_are_chronological_and_use_the_same_width_scale() {
    let source = example("crop-difference");
    let rows = tsv("barley");
    let fig = plot("crop-difference", "barley");
    let dots = caps(&fig);
    assert_eq!(dots.len(), 120);
    assert_eq!(pieces(&fig).len(), 60);
    let mut lines = rows.lines();
    let header = lines.next().unwrap();
    let reversed = format!("{header}\n{}\n", lines.rev().collect::<Vec<_>>().join("\n"));
    let other = compile_with(&source, &data("barley", &reversed)).unwrap();
    assert_eq!(svg::to_svg(&fig), svg::to_svg(&other));
    for [(p, a, c), (q, b, d)] in dots.as_chunks::<2>().0 {
        point(*q, p.x + 80., p.y);
        assert_eq!(c, d);
        if (b - a).abs() > 0.05 {
            assert_eq!(b > a, c.b > c.r);
        }
    }
    let mut actual = dots.iter().map(|(_, r, _)| *r * 10.).collect::<Vec<_>>();
    actual.sort_by(f32::total_cmp);
    let mut expected = rows
        .lines()
        .skip(1)
        .map(|row| row.rsplit_once('\t').unwrap().1.parse::<f32>().unwrap())
        .collect::<Vec<_>>();
    expected.sort_by(f32::total_cmp);
    assert!(
        actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 0.001)
    );
    let bad = rows.replacen("1931", "1932", 1);
    assert!(compile_with(&source, &data("barley", &bad)).is_err());
}
