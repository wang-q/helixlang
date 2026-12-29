"""Compare the bundled HXS statistics with the sibling tva plot library."""
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
TVA = ROOT.parent / "tva"

# Both programs consume the same arrays. The tva storage order is x-major.
B = float(2 ** 53)
CASES = [[1, 2, 3, 20], [0, 17, 18, 19], [880, 880, 880, 860],
         [890, 810, 810, 820], [0.5, B, B, B, B + 2, B + 4]]
ORIGINS = "[0,100000000,1000000000,1000000000000]"
HXS = """import("plot.hxs") as @p;
map(BOXES,sample=>{
    @p:stat:boxplot(@sample) as @r;
    concat(@r:five,@r:outliers)
}) as @boxes;
map(ORIGINS,b=>{
    @p:stat:linear([@b,@b+1,@b+2,@b+3],[1,3,5,7]) as @m;
    [@m:slope,@m:intercept]
}) as @fits;
1/9 as @w;
map(range(0,10),i=>@i*@w) as @edges;
bin_counts([0,0.7777777777777776,item(@edges,7),0.7777777777777778,1],
    @edges,[0,0,0,0,1],[0,0.5,1]) as @cells;
[@boxes,@fits,@cells]
"""
RUST = """use tva::libs::plot::{compute_bins_2d, regression::calculate_regression, stats::BoxStats};
fn main() {
    let samples: &[&[f64]] = &[BOXES];
    let boxes: Vec<_> = samples.iter().map(|xs| {
        let b = BoxStats::calculate(xs).unwrap();
        let mut row = vec![b.min,b.q1,b.median,b.q3,b.max];
        row.extend(b.outliers);
        row
    }).collect();
    let fits = ORIGINS.map(|n: i64| {
        let b = n as f64;
        let points = [(b,1.),(b+1.,3.),(b+2.,5.),(b+3.,7.)];
        let (slope, intercept) = calculate_regression(&points).unwrap();
        [slope, intercept]
    });
    let x: f64 = 7. * (1. / 9.);
    let (bins,..) = compute_bins_2d(&[0.,x.next_down(),x,x.next_up(),1.],
        &[0.,0.,0.,0.,1.],9,2,None,None);
    let cells = [0,1].map(|j| (0..9).map(|i| bins[2*i+j].count).collect::<Vec<_>>());
    println!("[{:?},{:?},{:?}]",boxes,fits,cells);
}
"""


def build(directory, *target):
    output = subprocess.check_output(
        ["cargo", "build", "--message-format=json-render-diagnostics", *target],
        cwd=directory, text=True
    )
    deps = set()
    for line in output.splitlines():
        event = json.loads(line)
        if event.get("reason") != "compiler-artifact":
            continue
        if event["target"]["name"] == "hxs" and event["executable"]:
            return Path(event["executable"]), deps
        if event["target"]["name"] == "tva":
            return next(Path(p) for p in event["filenames"] if p.endswith(".rlib")), deps
        deps.update(Path(p).parent for p in event["filenames"])
    raise SystemExit(f"Missing cargo artifact for {directory}")


def main():
    if not (TVA / "Cargo.toml").is_file():
        raise SystemExit(f"Expected a tva checkout at {TVA}")
    hxs, _ = build(ROOT, "--locked", "--bin", "hxs")
    library, deps = build(TVA, "--lib")
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "compare.hxs"
        probe = Path(tmp) / "compare.rs"
        slices = ", ".join("&" + json.dumps(list(map(float, row))) for row in CASES)
        for path, program, boxes in [(source, HXS, json.dumps(CASES)), (probe, RUST, slices)]:
            path.write_text(program.replace("BOXES", boxes).replace("ORIGINS", ORIGINS),
                            encoding="utf-8")
        subprocess.run(["rustc", "--edition=2021", probe, "--out-dir", tmp, "--extern",
                        f"tva={library}", *(f"-Ldependency={p}" for p in sorted(deps))],
                       check=True)
        helix = json.loads(subprocess.check_output([hxs, source]))
        tva = json.loads(subprocess.check_output([probe.with_suffix(hxs.suffix)]))
    expected = [
        [[1, 1.75, 2.5, 7.25, 7.25, 20], [12.75, 12.75, 17.5, 18.25, 19, 0],
         [875, 875, 880, 880, 880, 860], [810, 810, 815, 837.5, 837.5, 890],
         [B, B, B, B + 2, B + 2, 0.5, B + 4]],
        [[2, 1 - 2 * b] for b in json.loads(ORIGINS)],
        [[1, 0, 0, 0, 0, 0, 1, 2, 0], [0, 0, 0, 0, 0, 0, 0, 0, 1]],
    ]
    for i, name in enumerate(["whiskers and outliers", "regression", "2D bins"]):
        if not helix[i] == tva[i] == expected[i]:
            raise SystemExit(f"{name}: HXS {helix[i]}, tva {tva[i]}, expected {expected[i]}")
        print(f"{name}: {helix[i]}")


if __name__ == "__main__":
    main()
