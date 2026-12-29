//! Small Chemfig-style input samples for the label and bond experiments.

use super::*;

#[test]
fn branches_restore_parent_and_incoming_angle() {
    let m = chain(
        "C-[:30]C(-[::90]C(-[::60]OH)-[::0]Cl)-[::0]C",
        P::new(0., 0.),
    )
    .unwrap();
    let pairs: Vec<_> = m.edges.iter().map(|e| (e.from, e.to)).collect();
    assert_eq!(pairs, [(0, 1), (1, 2), (2, 3), (2, 4), (1, 5)]);
    for (edge, degrees) in m.edges.iter().zip([30., 120., 180., 120., 30.]) {
        let p = m.sites[edge.from].center;
        let q = m.sites[edge.to].center;
        let (dy, dx) = (degrees as f32).to_radians().sin_cos();
        close(q.x - p.x, 72. * dx);
        close(q.y - p.y, 72. * dy);
    }
}

#[test]
fn a_label_can_receive_at_carbon_and_depart_from_oxygen() {
    let m = chain("H3C-CH2O-[,,3]CH3", P::new(0., 0.)).unwrap();
    assert_eq!(m.sites.len(), 3);
    let carbon = m.edges[0].start.x;
    close(carbon, 27.26664);
    close(m.sites[1].center.x - carbon, 72.);
    close(m.edges[1].start.x - m.sites[1].center.x, 45.6);
    close(
        m.sites[2].center.x - carbon,
        144. + 17.33328 / 2. + 27.6 + 18.66672 / 2.,
    );
    let m = chain("CH3-[:180,,,2]H3C", P::new(0., 0.)).unwrap();
    close(m.sites[1].center.x, -72.);
    let m = chain("H3C-CH(-[:90,,1,1]OH)-[,,1]CH3", P::new(0., 0.)).unwrap();
    let sites = [
        label("H3C", 2, P::new(carbon, 0.)).unwrap(),
        label("CH", 0, P::new(carbon + 72., 0.)).unwrap(),
        label("OH", 0, P::new(carbon + 72., 72.)).unwrap(),
        label("CH3", 0, P::new(carbon + 144., 0.)).unwrap(),
    ];
    let reference = draw(&sites, &[(0, 1), (1, 2), (1, 3)]).unwrap();
    assert_eq!(m.draw().unwrap(), reference);
}

#[test]
fn parentheses_belong_to_a_formula_unless_a_bond_follows() {
    let m = chain("C(CH3)3-[:180,,1]Cl", P::new(0., 0.)).unwrap();
    assert_eq!(m.sites.len(), 2);
    for (s, at) in [
        ("", 0),
        ("C-", 2),
        ("C(-O", 1),
        ("C-O)", 3),
        ("C-[:x]C", 3),
        ("C-[1", 2),
        ("C-[,,2]Cl", 5),
        ("C-[,,,2]Cl", 6),
        ("C-[:0,2]C", 6),
        ("C-C?", 3),
        ("C()", 2),
        ("C(-O)(H)", 5),
        ("C-[:0,,,,]C", 9),
    ] {
        assert_eq!(chain(s, P::new(0., 0.)).err(), Some(at), "{s}");
    }
}

#[test]
fn each_parallel_stroke_is_clipped_separately() {
    for (s, order) in [("O=[:35]C", 2), ("N~[:35]C", 3)] {
        let m = chain(s, P::new(0., 0.)).unwrap();
        assert_eq!(m.edges.len(), 1);
        let lines = m.lines(&m.edges[0]).unwrap();
        assert_eq!(lines.len(), order);
        let (dy, dx) = 35f32.to_radians().sin_cos();
        for (i, (a, b)) in lines.iter().enumerate() {
            let offset = (i as f32 - (order - 1) as f32 / 2.) * 5.;
            close(a.y * dx - a.x * dy, offset);
            close(b.y * dx - b.x * dy, offset);
            let half_width = if order == 2 { 9.33336 } else { 9. };
            let side = (a.x - 3. * dx - half_width).abs();
            let top = (a.y - 3. * dy - 8.19996).abs();
            close(side.min(top), 0.);
            let end = m.sites[1].center;
            let left = (b.x + 3. * dx - end.x + 8.66664).abs();
            let bottom = (b.y + 3. * dy - end.y + 8.19996).abs();
            close(left.min(bottom), 0.);
        }
    }
}

#[test]
fn structures_from_text() {
    let mut hxs = String::new();
    for (s, x, y) in [
        ("H3C-CH(-[:90,,1,1]OH)-[,,1]CH3", 0., 160.),
        ("H3C-C(=[:90]O)-OH", 265., 160.),
        ("H3C-CH2O-[,,3]CH3", 515., 160.),
        ("O=C=O", 0., 0.),
        ("HC~CH", 290., 0.),
        ("H2C=[:30]CH-[:-30,,1]CH3", 540., 0.),
    ] {
        hxs.push_str(&chain(s, P::new(x, y)).unwrap().draw().unwrap());
    }
    println!("{hxs}");
    let fig = helixlang::compile(&hxs).unwrap();
    assert_eq!(fig.items.len(), 38);
    assert!(helixlang::svg::to_svg(&fig).contains("<path"));
    assert!(helixlang::pdf::to_pdf(&fig).is_ok());
    #[cfg(feature = "png")]
    assert!(helixlang::png::to_png(&fig, 2).is_ok());
}

struct Edge {
    from: usize,
    to: usize,
    start: P,
    order: u8,
}

#[derive(Default)]
struct Chain {
    sites: Vec<Site>,
    edges: Vec<Edge>,
}

impl Chain {
    fn lines(&self, e: &Edge) -> Result<Vec<(P, P)>, &'static str> {
        (0..e.order)
            .map(|i| {
                let offset = (f32::from(i) - f32::from(e.order - 1) / 2.) * 5.;
                stroke(&self.sites[e.from], e.start, &self.sites[e.to], offset)
            })
            .collect()
    }
    fn draw(&self) -> Result<String, &'static str> {
        let mut hxs = String::new();
        for edge in &self.edges {
            for (p, q) in self.lines(edge)? {
                line(&mut hxs, p, q, "");
            }
        }
        labels(&mut hxs, &self.sites);
        Ok(hxs)
    }
}

// One-based selectors, with the byte position retained for bad references.
#[derive(Default)]
struct Options {
    angle: i32,
    from: Option<(usize, usize)>,
    to: Option<(usize, usize)>,
}

fn options(s: &str, i: &mut usize, previous: i32) -> Result<Options, usize> {
    let mut opts = Options::default();
    if !s[*i..].starts_with('[') {
        return Ok(opts);
    }
    let end = *i + s[*i..].find(']').ok_or(*i)?;
    *i += 1;
    for (field, v) in s[*i..end].split(',').enumerate() {
        match field {
            0 if !v.is_empty() => {
                let (base, number) = if let Some(n) = v.strip_prefix("::") {
                    (previous, n)
                } else {
                    (0, v.strip_prefix(':').ok_or(*i)?)
                };
                let delta = number.parse::<i32>().map_err(|_| *i)?;
                opts.angle = (base + delta.rem_euclid(360)) % 360;
            }
            0..=3 if v.is_empty() => (),
            2 | 3 => {
                let n = v
                    .parse::<usize>()
                    .ok()
                    .and_then(|n| n.checked_sub(1))
                    .ok_or(*i)?;
                if field == 2 {
                    opts.from = Some((n, *i));
                } else {
                    opts.to = Some((n, *i));
                }
            }
            _ => return Err(*i),
        }
        *i += v.len() + 1;
    }
    Ok(opts)
}

fn fragment<'a>(s: &'a str, i: &mut usize) -> Result<super::super::Formula<'a>, usize> {
    let start = *i;
    let mut depth = 0;
    while let Some(&c) = s.as_bytes().get(*i) {
        match c {
            b'(' if matches!(s.as_bytes().get(*i + 1), Some(b'-' | b'=' | b'~')) => {
                break;
            }
            b'(' => depth += 1,
            b')' if depth == 0 => break,
            b')' => depth -= 1,
            b'-' | b'=' | b'~' => break,
            _ => (),
        }
        *i += 1;
    }
    parse(&s[start..*i]).map_err(|at| start + at)
}

fn chain(s: &str, origin: P) -> Result<Chain, usize> {
    let mut i = 0;
    let first = fragment(s, &mut i)?;
    let mut m = Chain::default();
    m.sites.push(place(&first, 0, origin).unwrap());
    let (mut current, mut angle) = (0, 0);
    let mut stack = Vec::new();
    while i < s.len() {
        let order = match s.as_bytes()[i] {
            b'(' if matches!(s.as_bytes().get(i + 1), Some(b'-' | b'=' | b'~')) => {
                stack.push((i, current, angle));
                i += 1;
                continue;
            }
            b')' => {
                (_, current, angle) = stack.pop().ok_or(i)?;
                i += 1;
                continue;
            }
            b'-' => 1,
            b'=' => 2,
            b'~' => 3,
            _ => return Err(i),
        };
        i += 1;
        let opts = options(s, &mut i, angle)?;
        angle = opts.angle;
        let right = !(90..=270).contains(&angle);
        let source = &m.sites[current].centers;
        let (from, at) = opts
            .from
            .unwrap_or((if right { source.len() - 1 } else { 0 }, i));
        let start = *source.get(from).ok_or(at)?;
        let (dy, dx) = (angle as f32).to_radians().sin_cos();
        let f = fragment(s, &mut i)?;
        let (to, at) = opts.to.unwrap_or_else(|| {
            (
                if right {
                    0
                } else {
                    f.parts
                        .iter()
                        .filter(|part| matches!(part, super::super::Part::Element(..)))
                        .count()
                        - 1
                },
                i,
            )
        });
        let target = place(&f, to, start.shifted(72. * dx, 72. * dy)).ok_or(at)?;
        let next = m.sites.len();
        m.edges.push(Edge {
            from: current,
            to: next,
            start,
            order,
        });
        m.sites.push(target);
        current = next;
    }
    if let Some((at, _, _)) = stack.pop() {
        return Err(at);
    }
    Ok(m)
}
