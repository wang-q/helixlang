//! Measure borrowed chart input and the cost of retaining a column in a closure.
use helix_expr::{Value::*, parse};
use helixlang::chart::{Chart, Series};
use std::time::Instant;

fn main() {
    let input = [List((0..100_000).map(Int).collect())];
    for src in [
        "x=>@x+1",
        "count(@data) as @n; x=>@n+@x",
        "x=>item(@data,@x)",
    ] {
        let program = parse(src).unwrap().bind(&["data"]).unwrap();
        let start = Instant::now();
        let c = program.capture(&input).unwrap();
        let capture = start.elapsed();
        let start = Instant::now();
        for i in 0..100 {
            std::hint::black_box(c.call(Int(i)).unwrap());
        }
        println!("{src} capture {capture:?}, 100 calls {:?}", start.elapsed());
    }
    let points: Vec<_> = (0..1_000_000).map(|i| (f64::from(i), 0.5)).collect();
    let series = [Series {
        points: &points,
        label: "data",
        connect: false,
        marker: 'o',
    }];
    let chart = Chart {
        series: &series,
        x: [0., 1_000_000.],
        y: [0., 1.],
        titles: ["", ""],
    };
    let start = Instant::now();
    let fig = chart.figure(320., 180.).unwrap();
    println!(
        "{} items, {:?} for figure",
        fig.items.len(),
        start.elapsed()
    );
}
