//! Time each stage independently, using the same values as the coverage example.
use helixexpr::{Value, parse};
use helixlang::{Vars, compile, compile_with, svg, table};
use std::{hint::black_box, time::Instant};

const TSV: &str = include_str!("../figures/coverage.tsv");
const FIGURE: &str = include_str!("../figures/coverage.hxs");
const EXPR: &str = "map(@coverage, r => [80 + @r:pos * @sx, 60 + @r:depth * @sy])";
const LOOP: &str = "each range(1000) as @i {
    draw circle([@i*2, 50 + sin(rad(@i))*25],1) | fill(if(@i%2==0,'warm','accent'));
}";
const BINDINGS: &str = "each range(1000) as @i {
    [@i*2, 50 + sin(rad(@i))*25] as @p;
    if(@i%2==0,'warm','accent') as @ink;
    draw circle(@p,1) | fill(@ink);
}";

fn measure<T>(name: &str, repeats: u32, mut run: impl FnMut() -> T) {
    black_box(run());
    let mut samples = [0.; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            black_box(run());
        }
        *sample = start.elapsed().as_secs_f64() * 1e6 / f64::from(repeats);
    }
    samples.sort_by(f64::total_cmp);
    println!("{name:<30} {:>10.3} us", samples[samples.len() / 2]);
}

fn main() {
    let start = Instant::now();
    let expr = parse(black_box(EXPR)).unwrap();
    println!(
        "First expression parse         {:>10.3} us",
        start.elapsed().as_secs_f64() * 1e6
    );
    let names = ["coverage", "sx", "sy"];
    let table = table::read(TSV).unwrap();
    let inputs = [
        Value::from(&table.rows),
        Value::Float(520. / 6.),
        Value::Float(0.8),
    ];
    let vars = Vars::from([("coverage".into(), table.rows)]);
    let program = expr.bind(&names).unwrap();
    let optimized = program.optimized();
    let figure = compile_with(FIGURE, &vars).unwrap();
    for p in [&program, &optimized] {
        assert_eq!(
            p.eval(&inputs).unwrap().as_ref(),
            figure.bindings.get("curve")
        );
    }
    let inline = compile(LOOP).unwrap();
    let bound = compile(BINDINGS).unwrap();
    assert_eq!(inline.items.len(), 1000);
    assert_eq!(svg::to_svg(&inline), svg::to_svg(&bound));

    measure("Read TSV (53 rows)", 1000, || {
        table::read(black_box(TSV)).unwrap()
    });
    measure("Parse expression", 2000, || parse(black_box(EXPR)).unwrap());
    measure("Bind expression", 5000, || {
        expr.bind(black_box(&names)).unwrap()
    });
    measure("Evaluate map (53 points)", 500, || {
        program.eval(black_box(&inputs)).unwrap()
    });
    measure("Evaluate optimized map", 500, || {
        optimized.eval(black_box(&inputs)).unwrap()
    });
    measure("Compile coverage", 100, || {
        compile_with(black_box(FIGURE), &vars).unwrap()
    });
    measure("Write coverage SVG", 500, || {
        svg::to_svg(black_box(&figure))
    });
    measure("Compile 1000 circles", 3, || {
        compile(black_box(LOOP)).unwrap()
    });
    measure("Compile with local bindings", 3, || {
        compile(black_box(BINDINGS)).unwrap()
    });
}
