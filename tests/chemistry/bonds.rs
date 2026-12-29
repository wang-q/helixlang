//! Connect labels by the source position of an element, in logical pixels.

use super::{formula_tex, measure, parse, typeset};
use helixlang::{MathBox, P, ShapeKind};
use std::collections::BTreeSet;
use std::fmt::Write;

#[test]
fn methyl_bonds_follow_the_carbon_and_leave_room_for_scripts() {
    let a = label("H3C", 2, P::new(0., 0.)).unwrap();
    let b = label("CH3", 0, P::new(72., 0.)).unwrap();
    let (start, end) = bond(&a, &b).unwrap();
    close(start.x, 11.66664);
    close(end.x, 60.33336);
    close(start.y, 0.);
    close(end.y, 0.);
    assert_eq!(bond(&b, &a).unwrap(), (end, start));
    for label in [a, b] {
        let c = label.center;
        let up = bare(P::new(c.x, c.y + 72.));
        let down = bare(P::new(c.x, c.y - 72.));
        close(bond(&label, &up).unwrap().0.y, 11.2);
        close(bond(&label, &down).unwrap().0.y, -14.8);
    }
}

#[test]
fn a_nuclide_and_a_charge_extend_the_label_not_the_symbol() {
    let c = label("^{14}_{6}C", 9, P::new(0., 0.)).unwrap();
    let left = bare(P::new(-72., 0.));
    close(bond(&c, &left).unwrap().0.x, -30.86664);
    let ion = label("Fe^3+", 0, P::new(0., 0.)).unwrap();
    let fe = label("Fe", 0, P::new(0., 0.)).unwrap();
    assert_eq!(ion.origin, fe.origin);
    let right = bare(P::new(72., 0.));
    assert!(bond(&ion, &right).unwrap().0.x > bond(&fe, &right).unwrap().0.x + 20.);
}

#[test]
fn invalid_sites_and_short_bonds_are_rejected() {
    let c = P::new(0., 0.);
    for (s, index) in [("Cl", 1), ("CH3", 2), ("Fe^3+", 3), ("OH", 2)] {
        assert!(label(s, index, c).is_err());
    }
    let a = label("C", 0, c).unwrap();
    assert!(bond(&a, &a).is_err());
    assert!(bond(&a, &label("C", 0, P::new(23., 0.)).unwrap()).is_err());
}

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.001, "{actual} vs {expected}");
}

struct Site {
    centers: Vec<P>,
    center: P,
    origin: P,
    label: Option<(String, MathBox)>,
}

fn bare(center: P) -> Site {
    Site {
        centers: vec![],
        center,
        origin: center,
        label: None,
    }
}

fn label(source: &str, offset: usize, center: P) -> Result<Site, &'static str> {
    let f = parse(source).map_err(|_| "Invalid formula")?;
    let index = f
        .parts
        .iter()
        .filter_map(|p| match p {
            super::Part::Element(span, _) => Some(span.start),
            _ => None,
        })
        .position(|start| start == offset)
        .ok_or("Expected the start of an element")?;
    place(&f, index, center).ok_or("Expected the start of an element")
}

fn place(f: &super::Formula, index: usize, center: P) -> Option<Site> {
    let mut centers: Vec<_> = measure(f)
        .into_iter()
        .map(|(span, left)| {
            let m = typeset(&format!(r"\mathrm{{{}}}", &f.source[span])).metrics;
            P::new(left + m.width / 2., (m.ascent - m.descent) / 2.)
        })
        .collect();
    let at = centers.get(index)?;
    let origin = center.shifted(-at.x, -at.y);
    for c in &mut centers {
        *c = c.shifted(origin.x, origin.y);
    }
    let tex = formula_tex(f);
    let bounds = typeset(&tex).metrics;
    Some(Site {
        centers,
        center,
        origin,
        label: Some((tex, bounds)),
    })
}

fn exit(site: &Site, from: P, dx: f32, dy: f32) -> Option<P> {
    let Some((_, m)) = &site.label else {
        return Some(from);
    };
    let (l, r) = (site.origin.x, site.origin.x + m.width);
    let (b, t) = (site.origin.y - m.descent, site.origin.y + m.ascent);
    let (x, y) = ShapeKind::leave(
        &[(l, b), (r, b), (r, t), (l, t)],
        (from.x, from.y),
        (dx, dy),
    )?;
    Some(P::new(x + 3. * dx, y + 3. * dy))
}

fn bond(a: &Site, b: &Site) -> Result<(P, P), &'static str> {
    stroke(a, a.center, b, 0.)
}

fn stroke(a: &Site, from: P, b: &Site, offset: f32) -> Result<(P, P), &'static str> {
    let dx = b.center.x - from.x;
    let dy = b.center.y - from.y;
    let length = dx.hypot(dy);
    if length == 0. {
        return Err("Coincident sites");
    }
    let shift = |p: P| p.shifted(-offset * dy / length, offset * dx / length);
    let start =
        exit(a, shift(from), dx / length, dy / length).ok_or("Stroke misses start")?;
    let end = exit(b, shift(b.center), -dx / length, -dy / length)
        .ok_or("Stroke misses end")?;
    if (end.x - start.x) * dx + (end.y - start.y) * dy <= 0. {
        return Err("No room for a bond");
    }
    Ok((start, end))
}

#[test]
fn oblique_bonds_leave_the_label_along_the_ray() {
    let c = label("CH3", 0, P::new(0., 0.)).unwrap();
    for deg in 0..360 {
        let angle = (deg as f32).to_radians();
        let (dy, dx) = angle.sin_cos();
        let p = P::new(dx * 72., dy * 72.);
        let (start, end) = bond(&c, &bare(p)).unwrap();
        assert_eq!(end, p);
        close(start.x * dy - start.y * dx, 0.);
        let x = start.x - 3. * dx;
        let y = start.y - 3. * dy;
        let side = (x + 8.66664).min(36.26664 - x);
        let vertical = (y + 11.8).min(8.2 - y);
        close(side.min(vertical), 0.);
    }
}

// Use the existing drawing language so the normal compiler and writers see the result.
fn draw(sites: &[Site], edges: &[(usize, usize)]) -> Result<String, String> {
    let mut hxs = String::new();
    let mut seen = BTreeSet::new();
    for &(u, v) in edges {
        if !seen.insert((u.min(v), u.max(v))) {
            return Err(format!("Duplicate bond {u}-{v}"));
        }
        let get = |id| sites.get(id).ok_or_else(|| format!("Unknown site {id}"));
        let (a, b) = bond(get(u)?, get(v)?).map_err(|e| format!("{u}-{v}: {e}"))?;
        let caps = if sites[u].label.is_none() && sites[v].label.is_none() {
            r#", cap="round""#
        } else {
            ""
        };
        line(&mut hxs, a, b, caps);
    }
    labels(&mut hxs, sites);
    Ok(hxs)
}

fn line(hxs: &mut String, a: P, b: P, caps: &str) {
    writeln!(
        hxs,
        r##"draw line([{:.5},{:.5}],[{:.5},{:.5}], width=2, stroke="#20455c"{caps});"##,
        a.x, a.y, b.x, b.y
    )
    .unwrap();
}
fn labels(hxs: &mut String, sites: &[Site]) {
    for site in sites {
        if let Some((tex, _)) = &site.label {
            let P { x, y } = site.origin;
            writeln!(hxs,r##"draw math([{x:.5},{y:.5}],{tex:?}, anchor="base_west", size=24, color="#112c40");"##).unwrap();
        }
    }
}

// Grow a regular ring on the left of an existing directed edge.
fn ring(
    sites: &mut Vec<Site>,
    edges: &mut Vec<(usize, usize)>,
    start: usize,
    next: usize,
    sides: usize,
) {
    let a = sites[start].center;
    let mut p = sites[next].center;
    let mut previous = next;
    let (mut dx, mut dy) = (p.x - a.x, p.y - a.y);
    let (sin, cos) = (std::f32::consts::TAU / sides as f32).sin_cos();
    for _ in 2..sides {
        (dx, dy) = (dx * cos - dy * sin, dx * sin + dy * cos);
        p = p.shifted(dx, dy);
        edges.push((previous, sites.len()));
        previous = sites.len();
        sites.push(bare(p));
    }
    edges.push((previous, start));
}

#[test]
fn ethane_isopropanol_and_fused_rings() {
    let mut sites = vec![
        label("H3C", 2, P::new(0., 0.)).unwrap(),
        label("CH3", 0, P::new(72., 0.)).unwrap(),
        label("H3C", 2, P::new(192., 0.)).unwrap(),
        label("CH", 0, P::new(264., 0.)).unwrap(),
        label("OH", 0, P::new(264., 72.)).unwrap(),
        label("CH3", 0, P::new(336., 0.)).unwrap(),
    ];
    let mut edges = vec![(0, 1), (2, 3), (3, 4), (3, 5)];
    let side = 48.;
    sites.extend([bare(P::new(505., side)), bare(P::new(505., 0.))]);
    edges.push((6, 7));
    ring(&mut sites, &mut edges, 6, 7, 6);
    ring(&mut sites, &mut edges, 7, 6, 6);
    assert_eq!((sites.len() - 6, edges.len() - 4), (10, 11));
    for &(i, j) in &edges[4..] {
        let (a, b) = bond(&sites[i], &sites[j]).unwrap();
        close((a.x - b.x).hypot(a.y - b.y), side);
    }
    assert_eq!(
        draw(&sites, &[(6, 7), (7, 6)]).unwrap_err(),
        "Duplicate bond 7-6"
    );
    assert_eq!(draw(&sites, &[(1, 16)]).unwrap_err(), "Unknown site 16");
    let hxs = draw(&sites, &edges).unwrap();
    println!("{hxs}");
    let fig = helixlang::compile(&hxs).unwrap();
    assert_eq!(fig.items.len(), 21);
    assert!(helixlang::svg::to_svg(&fig).contains("<path"));
    assert!(helixlang::pdf::to_pdf(&fig).is_ok());
    #[cfg(feature = "png")]
    assert!(helixlang::png::to_png(&fig, 2).is_ok());
}

#[test]
fn a_pentagon_and_hexagon_share_a_rotated_edge() {
    for deg in [0., 37., 90., 180., 271.] {
        let (dy, dx) = (deg as f32).to_radians().sin_cos();
        let a = P::new(-8., 13.);
        let b = a.shifted(dx * 48., dy * 48.);
        let mut sites = vec![bare(a), bare(b)];
        let mut edges = vec![(0, 1)];
        ring(&mut sites, &mut edges, 0, 1, 6);
        ring(&mut sites, &mut edges, 1, 0, 5);
        assert_eq!((sites.len(), edges.len()), (9, 10));
        for (i, s) in sites.iter().enumerate().skip(2) {
            let side = dx * (s.center.y - a.y) - dy * (s.center.x - a.x);
            assert!(if i < 6 { side > 0. } else { side < 0. });
        }
        for &(i, j) in &edges {
            let (p, q) = bond(&sites[i], &sites[j]).unwrap();
            close((q.x - p.x).hypot(q.y - p.y), 48.);
        }
    }
}

#[path = "chains.rs"]
mod chains;
