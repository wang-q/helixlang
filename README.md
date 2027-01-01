<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/masters/helixlang-horizontal-dark.svg">
    <img src="assets/logo/masters/helixlang-horizontal.svg" width="360" alt="HelixLang logo: an hx icon beside the word helixlang, whose x is two strands crossing, one under the other.">
  </picture>
</p>

<p align="center">
  <img src="assets/readme/hero.svg" width="100%" alt="HelixLang draws SVG figures with typeset math. Five lines of HXS draw a circle and its cosine, sine and tangent segments, shown beside the full unit-circle illustration.">
</p>

<p align="center">
  <a href="https://github.com/wang-q/helixlang/actions/workflows/build.yml"><img src="https://github.com/wang-q/helixlang/actions/workflows/build.yml/badge.svg" alt="Build"></a>
  <a href="https://github.com/wang-q/helixlang/actions/workflows/publish.yml"><img src="https://github.com/wang-q/helixlang/actions/workflows/publish.yml/badge.svg" alt="Publish"></a>
  <a href="https://codecov.io/gh/wang-q/helixlang"><img src="https://codecov.io/gh/wang-q/helixlang/branch/main/graph/badge.svg" alt="codecov"></a>
</p>

<p align="center">
  <a href="https://crates.io/crates/helixlang"><img src="https://img.shields.io/crates/v/helixlang.svg" alt="Latest version on crates.io"></a>
  <a href="https://crates.io/crates/helixlang"><img src="https://img.shields.io/crates/d/helixlang.svg" alt="Downloads on crates.io"></a>
  <a href="https://docs.rs/helixlang"><img src="https://docs.rs/helixlang/badge.svg" alt="Rust API documentation"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/wang-q/helixlang" alt="MIT license"></a>
  <a href="https://wang-q.github.io/helixlang/#gallery"><img src="https://img.shields.io/badge/gallery-online-blue" alt="Online gallery"></a>
</p>

<p align="center">
  <a href="docs/tutorials">Tutorials</a> ·
  <a href="docs/examples">Examples</a> ·
  <a href="docs/charts">Chart guides</a> ·
  <a href="docs/topics">Case studies</a> ·
  <a href="docs/FUNCTIONS.md">Functions</a> ·
  <a href="docs/spec/README.md">Specification</a> ·
  <a href="docs/DESIGN.md">Design notes</a> ·
  <a href="docs/INTEGRATIONS.md">Integrations</a> ·
  <a href="README.zh-CN.md">中文</a>
</p>

HelixLang extends [HelixExpr](https://github.com/wang-q/helixexpr) with drawing
functions. A `.hxs` program can compute a value, draw a figure, or do both.
The `hxs` command and the Rust library share a compiler. They produce SVG, HTML,
PDF, PNG and terminal previews. [HelixTeX](https://github.com/wang-q/helixtex)
parses formulas and [HelixDraw](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-typeset)
lays them out alongside text, lists and tables.
Use `latex([0,0],q(Area $\pi r^2$))` to mix text and inline math in a
[caption](docs/spec/text.md#latex-片段). Captions can also contain tables and lists.
`math` starts in math mode and takes the formula body directly. For example,
`math([0,0],"x^2")` and `latex([0,0],q(\[x^2\]))` give the same display
formula. For inline math, use `math([0,0],"x^2",inline=true)` or `latex([0,0],"$x^2$")`.
For a chemical formula, use `chem([0,0],"H2O")` or `latex([0,0],q(\ce{H2O}))`.
Both expand the bundled mhchem macros. No external TeX installation is required.

## Draw a circle and return its diameter

Save this as `first.hxs`.

```hxs
10 as @r;
draw [0,0] | circle(@r, fill="accent");
@r * 2
```

`as` binds the radius. The pipeline passes the center `[0,0]` to `circle` as
its first argument. `draw` places the circle. The last expression returns `20`.
Add a semicolon to that line to keep the drawing and omit the return value.

## Run from source

Current release: 0.4.1, available with `cargo install helixlang`.
**The examples here use the 0.4 development syntax.** Build this checkout with
Rust 1.97.1 or later.
Run these commands at the root of HelixLang.

```console
$ cargo install --locked --path .
$ hxs first.hxs
```

The command writes a 20 × 20 blue circle to `first.svg` and prints `20`.
To run without installing, use `cargo run --locked --bin hxs -- first.hxs`.
A file containing only `[10,20,30] as @xs; sum(@xs)` prints `60` without
creating an SVG.

## Reuse points and label a path

```hxs
draw rect([0,0],[100,70], fill="bg");
[[10,10],[45,30],[85,20]] as @points;
draw line(@points, name="profile", stroke="accent");

circle([0,0],3, fill="warm") as @dot;
draw @points | map(p => @dot | with(at=@p)) | group();
draw "profile"
    | on_path(0.5)
    | offset([0,12])
    | text("50%", anchor="base");
```

The first rectangle supplies a dark background. Coordinates are logical pixels,
with positive y pointing up. The same three points define a path and position
three copies of `@dot`. The last pipeline finds the midpoint by path length,
moves up 12 pixels and places the label there.

Use `map` to produce an array of values and `each` to repeat a block of
instructions. See [graphics and named arguments](docs/spec/graphics.md),
[coordinates](docs/spec/coordinates.md) and [styles and groups](docs/spec/groups.md).

## Share a drawing function

The development build embeds the HXS standard library in `hxs`. Copy just
the executable to another directory and run `hxs main.hxs` with this drawing.

```hxs
import("plot.hxs") as @plot;
draw @plot:geom:dot("accent",3) | with(at=[10,10]);
draw @plot:geom:barred("warm",6,2) | with(at=[30,10]);
```

One import covers all [plotting functions](docs/FUNCTIONS.md#绘图标准库).
Pick a field by its role. For example, `@plot:stat:boxplot(@values)`
computes whiskers and outliers. Pass the five positions to `@plot:geom:box`
and draw the outliers separately. In a loop, bind the function once before
`each` with `@plot:position:jitter as @jitter;`.

For a [self-contained bar chart](docs/charts/bar.md#保留最短的柱), use
`@plot:data:rows(["id","x"],[["001",2],["002",3]]) as @rows;` to keep
the IDs as text and pass the records to a series with `data=@rows`.
For [grouped series](docs/INTEGRATIONS.md#按样式分组),
`@plot:data:split(@rows,@styles,"panel")` matches the text column `panel`
to each style's unique `key`. It returns nonempty groups in style order
and keeps the input order within each group.
To [align bars and intervals across panels](docs/charts/bar.md#跨面板保留同一城市的柱位),
set `dodge=["A","B"]` on the categorical axis and `dodge="B"` on each
series in group B. A missing group keeps its space.

For [line charts](docs/charts/line.md), use `interpolate="step-after"` to
hold each observation until the next one, or `interpolate="monotone"`
to connect increasing x positions with shape-preserving cubics.
Use `@plot:data:runs` to split observations at gaps, `@plot:geom:trail`
for tapered strokes and `@plot:position:spread` to space labels.
Set `window=[0,60]` on the y-axis to [zoom in](docs/spec/chart.md#只裁切数据的视窗)
while keeping the full series for statistics and line crossings.

For [area charts](docs/charts/area.md), use `area(x=@x,y=@values)` to
fill to zero or `area(x=@x,low=@min,high=@max)` to fill between two
observations. To stack aligned series or show their shares, use
`@plot:position:stack_area` or `@plot:position:normalize_area`.

For [bubbles](docs/charts/scatter.md), map a nonnegative column to
`magnitude` and set `r` to the largest radius. Points and
[heatmap cells](docs/charts/heatmap.md) share the same `tone`, `domain`
and `palette` options. Use `@plot:stat:bin` for
[histograms](docs/charts/histogram.md) and `@plot:stat:kde` to estimate
densities for [violin plots](docs/charts/boxes.md).
[Pie and rose charts](docs/charts/pie.md) and
[radar and radial charts](docs/charts/radar.md) use `coord` for angles
and positions. The gallery also covers [parallel coordinates](docs/charts/parallel.md),
[funnels and pyramids](docs/charts/stages.md), [bullets and sparklines](docs/charts/micro.md),
[candlesticks](docs/charts/stocks.md), [vectors and wind barbs](docs/charts/vectors.md),
[contour lines and filled bands](docs/charts/contours.md), [set intersections](docs/charts/sets.md)
and [Sankey and chord diagrams](docs/charts/flows.md).

Scientific examples include [forest plots](docs/charts/forest.md),
[paired comparisons](docs/charts/paired.md), [beeswarms](docs/charts/swarm.md),
[ridgelines](docs/charts/ridges.md), [volcano plots](docs/charts/volcano.md),
[Manhattan plots](docs/charts/manhattan.md), [QQ plots and ECDFs](docs/charts/quantiles.md)
and [correlation and scatterplot matrices](docs/charts/matrix.md).

For statistical graphics, see [regression bands](docs/charts/regression.md),
[LOESS](docs/charts/loess.md), [diagnostics](docs/charts/diagnostics.md),
[joint densities](docs/charts/joint.md), [hexagonal bins](docs/charts/hexbin.md),
[rainclouds](docs/charts/raincloud.md), [Bland–Altman plots](docs/charts/agreement.md)
and [Kaplan–Meier curves](docs/charts/survival.md).

For a project function, save `p => circle(@p,3,fill="accent")` in `dot.hxs`
without a trailing semicolon. In the same directory, use this `main.hxs`.

```hxs
import("./dot.hxs") as @dot;
draw @dot([10,10]);
draw @dot([30,10]);
```

Paths containing `/` resolve relative to the importing file and must stay
inside the project. Use `./plot.hxs` for a local file with the same name
as the embedded library. Rust and WASM callers can use the standard library
with a single source string and supply a virtual project for local files.

For dense scatter plots and area charts, pass numeric tables with `--columns`.
For grouped scatter plots,
[group the table names](docs/INTEGRATIONS.md#分组绘制数值表). Each series
counts toward the limit of one million numeric rows per figure. With
`--columns samples.tsv`, use `bin_counts(@samples,"x",@xe,"y",@ye)`
to [count up to a million rows per call](docs/maintenance/large-data-graphics.md#从数值列直接分箱)
directly from the two columns. The
[mixed TSV example](docs/INTEGRATIONS.md#从一张混合长表绘制分组散点) streams
three named partitions to temporary files before calling `hxs`.

To keep dense scatter plots small in SVG, HTML and PDF, use
[`scatter(..., raster=2)`](docs/INTEGRATIONS.md#散点图的混合导出) for one series
or `--raster-scatter 2` for the whole figure. Each selected series becomes a
transparent image at two pixels per logical unit. Axes, legend samples and
lines stay sharp when zooming. Output is vector by default.

## Export a figure

Run these examples from the repository root.

```console
$ hxs figures/tree.hxs -o out/tree.html
$ hxs figures/splicing.hxs -o out/splicing.png --scale 2
$ hxs figures/splicing.hxs -o out/splicing.pdf
$ hxs figures/cube.hxs --terminal --cols 80 --rows 24
$ hxs figures/coverage.hxs --data figures/coverage.tsv -o out/coverage.svg --profile
```

Native builds allow 10,000,000 work units per expression budget. WebAssembly
allows 1,000,000. Use `--profile` to inspect charges and `--work-limit N`
to change the allowance for each budget. Imported libraries share the entry
budget. Raising the limit can increase memory use.

Use `-s` to write SVG or HTML to standard output. For labels outside printable
ASCII, supply a suitable `--font` when exporting PNG, PDF or outlined SVG.
See [output and fonts](docs/spec/output.md), [browser previews](docs/INTEGRATIONS.md#从-svg-生成预览)
and [table inputs](docs/spec/data.md#用覆盖度图核对点数组).

## Gallery

Open a picture for the walkthrough, standalone example and complete source.
Search the [online manual](https://wang-q.github.io/helixlang/) by heading, figure name or source code.
Open any illustrated example in the [gallery](https://wang-q.github.io/helixlang/#gallery)
or [edit it in your browser](https://wang-q.github.io/helixlang/#play) with its data.

<table>
  <tr>
    <td width="50%"><a href="docs/tutorials/01-a-unit-circle.md"><img src="docs/tutorials/01-a-unit-circle.png" alt="A unit circle on a grid with the sine, cosine and tangent of 30 degrees drawn in three colours, and a card of the three formulas"></a></td>
    <td width="50%"><a href="docs/tutorials/02-a-petri-net.md"><img src="docs/tutorials/02-a-petri-net.png" alt="Two Petri nets on rounded panels joined by a snaked arrow captioned: replacement of the capacity by two places"></a></td>
  </tr>
  <tr>
    <td><b>Unit circle</b> · <code>as</code>, grid, wedge, formulas</td>
    <td><b>Petri net</b> · nodes, bent edges, tokens, <code>wave=[2.4,12]</code></td>
  </tr>
  <tr>
    <td><a href="docs/tutorials/03-euclids-elements.md"><img src="docs/tutorials/03-euclids-elements.png" alt="Euclid's Proposition I: an equilateral triangle built on two intersecting circles, beside the proposition text"></a></td>
    <td><a href="docs/tutorials/03b-euclids-second.md"><img src="docs/tutorials/03b-euclids-second.png" alt="Euclid's Proposition II: circles, extended lines and labelled points beside the full proof, with key words in colour"></a></td>
  </tr>
  <tr>
    <td><b>Euclid I</b> · circle intersections (<code>meet</code>)</td>
    <td><b>Euclid II</b> · a circle meeting a line, text in several inks</td>
  </tr>
  <tr>
    <td colspan="2"><a href="docs/tutorials/04-diagrams-as-simple-graphs.md"><img src="docs/tutorials/04-diagrams-as-simple-graphs.png" alt="A syntax diagram for an unsigned number: rounded and square boxes joined by bent arrows"></a></td>
  </tr>
  <tr>
    <td colspan="2"><b>Syntax diagram</b> · rounded boxes, bent paths, serif and mono faces</td>
  </tr>
</table>

## Find a function or an option

- [Functions by task](docs/FUNCTIONS.md) and [drawing options and defaults](docs/HELIXLANG.md#23-键).
- [Illustrated specification](docs/spec/README.md), [chart guides](docs/charts/README.md), [case studies](docs/topics/README.md) and [diagnostics](docs/spec/diagnostics.md).
- [Rust integration](docs/INTEGRATIONS.md#rust-调用入口), [versioning](docs/INTEGRATIONS.md#接口与版本) and [changes](CHANGELOG.md).
- [Architecture and source layout](docs/ARCHITECTURE.md) and [build and test instructions](docs/maintenance/README.md).

## Use the Rust library

Add this checkout as a path dependency for the examples on this branch.
Use `execute` to retrieve both outputs or `compile` for the figure alone.

```rust
let run = helixlang::execute("10 as @r; draw circle([0,0],@r); @r * 2").unwrap();
assert_eq!(run.result, Some(helixlang::expr::Value::Int(20)));
let svg = helixlang::svg::to_svg(&run.figure);
```

`run.bindings()` exposes the top-level bindings. Use [`execute_with_row`](docs/spec/programs.md#输入与宿主)
to supply table data. Set `default-features = false` for a library build without
the CLI. Enable `png` for raster or terminal output.

## Drawing with an agent

Download `helixlang-skill.zip` from a [release](https://github.com/wang-q/helixlang/releases)
that includes it. The archive bundles a WebAssembly compiler for offline use
with Node.js 22 or later. Screenshots also require Chrome, Edge or Chromium.

```console
$ unzip helixlang-skill.zip -d ~/.claude/skills/
$ node ~/.claude/skills/helixlang/tools/selftest.mjs
```

See [rendering and data commands](docs/INTEGRATIONS.md#离线作图工具) or
[build the skill from this checkout](https://github.com/wang-q/helixlang/blob/main/skills/helixlang/maintain/README.md)
to use the development syntax.

## License

[MIT](LICENSE). The [bundled fonts](https://github.com/wang-q/helixdraw/tree/v0.1.0/crates/helixdraw-ir/assets/fonts) are distributed under the SIL Open Font License 1.1.
The bundled [mhchem source](crates/helixlang-syntax/src/tex/compat/package/assets/README.md)
is distributed under the LaTeX Project Public License 1.3c.
