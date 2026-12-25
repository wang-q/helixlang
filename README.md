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
  <a href="https://wang-q.github.io/helixlang/gallery/#gallery"><img src="https://img.shields.io/badge/gallery-online-blue" alt="Online gallery"></a>
</p>

<p align="center">
  <a href="docs/tutorials">Tutorials</a> ·
  <a href="docs/topics">Topics</a> ·
  <a href="docs/FUNCTIONS.md">Functions</a> ·
  <a href="docs/spec/README.md">Specification</a> ·
  <a href="docs/DESIGN.md">Design notes</a> ·
  <a href="docs/COMPATIBILITY.md">Compatibility</a> ·
  <a href="docs/INTEGRATIONS.md">Integrations</a> ·
  <a href="README.zh-CN.md">中文</a>
</p>

HelixLang is a small declarative figure language. A `.hxs` file lists
coordinates, shapes, text and formulas; `hxs` compiles it to SVG, HTML, PDF or PNG.
Formulas go through [ratex](https://crates.io/crates/ratex-layout) and become
paths, so the output has no TeX, KaTeX or web-font dependency.
Matrices, `cases` and `aligned` support multiple rows separated by `\\`.

The crate knows nothing about any application. It has no window, no GPU and no
application layer: geometry, text widths and line placement all come from the
file's own `as` bindings and from the data a caller passes in.

## Gallery

Each picture is a `.hxs` file in [`docs/tutorials/`](docs/tutorials), rendered
by `tools/svg2png.py`; `tests/tutorials.rs` keeps every one of them compiling.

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

## A first look

The unit circle uses the center, radius and angle to calculate the point
on its circumference. This example is adapted from
[`01-a-unit-circle.hxs`](docs/tutorials/01-a-unit-circle.hxs):

```hxs
250 as @cx;
270 as @cy;
130 as @r;
30 | rad() as @theta;
@cx + @r * cos(@theta) as @px;            // the point at 30° on the circle
@cy + @r * sin(@theta) as @py;

draw point([@cx, @cy],"o");
draw point([@px, @py],"p");
draw point([@px, @cy],"f");
draw circle("o",@r, stroke="text_secondary", width=1.2);
draw line("o","f", stroke="accent", width=3, cap="round");      // cosine
draw line("f","p", stroke="miss", width=3, cap="round");        // sine
draw math([526,386],q(\sin 30^\circ = \frac{1}{2}),
    size=18, color="miss", anchor="base_west");
```

`circle`, `line` and `math` construct values. Each `draw` places a value on
the page. Pass positional arguments first, then name the options.
For example, `width=3` sets the stroke width and `cap="round"` rounds the ends.
Use `with` to change a copy of a value and a pipeline to chain operations.

Four directives control a drawing. `draw` places a graphic, `each` repeats a
block, `layer` starts a layer and `page` applies paper settings. Use
`page options(bbox=[[0,0],[240,140]]);` before drawing for a fixed canvas.
See [page and group settings](docs/spec/groups.md#组的范围与纸张设置) for clipping,
spacing and page bounds.

Coordinates are logical pixels with y pointing up. `accent`, `miss` and
`text_secondary` are names from the built-in palette.

## How it works

| Source | Parse and evaluate | Compile | Write |
| --- | --- | --- | --- |
| `.hxs` + optional data | `parse` + HelixExpr → statements | `compile` → flat IR | SVG, HTML, PDF, PNG or terminal text |

This development branch uses the named argument API from
[HelixExpr](https://github.com/wang-q/helixexpr) with its `cli` feature disabled.
Native and WebAssembly builds currently require a sibling checkout at
`../helixexpr` containing commit `2b16f9c`. See the [build notes](docs/maintenance/README.md#依赖与发行).
Complete HelixExpr programs run unchanged. A final expression without a semicolon
returns a value, including in files that also draw a figure.
Rust applications can share values and closures through `helixlang::expr`.
Bind a value with `30 as @angle;` and use `@angle` in later expressions.
`sin`, `cos` and `tan` take radians. Convert degrees once with `rad`,
as in `60 | rad() | cos()`. The `rotate` option and `polar` function take degrees.
A point is an array such as `[10,20]`. Pass an array of points to `line`
or use `map` to place a shape at every point. Use `polar(30,60)` for a
polar offset and `on_path("s",0.5)` for the midpoint of a named path.

```hxs
[[10,10],[40,30],[70,20]] as @curve;
draw line(@curve, name="profile", stroke="accent");
circle([0,0],3, fill="warm") as @dot;
draw @curve | map(p => @dot | with(at=@p)) | group();
draw "profile"
    | on_path(0.5)
    | offset([0,12])
    | text("50%", anchor="base");
```

`map` places a copy of `@dot` at each of the three positions. `group`
combines the circles for one `draw`. Use `each` for a block of statements
or to track the source iteration of each item.
The last [pipeline](docs/HELIXLANG.md#绘图参数里的管道) finds the
midpoint of the path, moves up 12 pixels, creates a label and centers its
baseline on that point.

Bind [reusable styles and groups](docs/spec/groups.md) with `as`.
The [drawing examples](docs/spec/graphics.md) show how to combine
position, style and label options in a pipeline.

The compiler resolves styles, names and anchors before the writers read the IR.
Text is measured from the font's own tables, and
formulas are set by ratex while the figure compiles, so a formula's width,
ascent and descent are known when it is placed.

## Installation

Current release: 0.3.2, on crates.io. The examples in this branch use the
0.4 development syntax. Install from the checkout to run them before release.
The crate needs Rust 1.97.1 or newer.

```console
$ cargo install helixlang     # the `hxs` command
$ cargo add helixlang         # add it as a dependency
```

For the development version, place the two checkouts [side by side](docs/maintenance/README.md#依赖与发行) and run this command from HelixLang.

```console
$ cargo install --path .      # the `hxs` command
```

The binary is the default `cli` feature; a build that only wants the library
turns it off with `default-features = false`, and then does not link `clap`.

## Quick start

```console
$ hxs figures/tree.hxs                 # writes figures/tree.svg
$ hxs figures/coverage.hxs --data figures/coverage.tsv   # its points are a table
$ hxs figures/tree.hxs -o out/tree.html
$ hxs figures/tree.hxs -o out/tree.png --scale 2
$ hxs figures/tree.hxs figures/cube.hxs -o out/   # one file per input
$ hxs figures/tree.hxs --svg-embed           # keep selectable text and embed fonts
$ hxs figures/tree.hxs --svg-outline         # portable SVG with text drawn as paths
$ hxs figures/tree.hxs --font face.ttf       # measure text with another face
$ hxs figures/tree.hxs --font normal.otf --bold-font medium.otf   # a file per cut
$ hxs --help
```

The examples in `figures/` are the shortest way to see each feature.
When `-o` is set for a batch, use a directory. `hxs` refuses output paths that would overwrite another
input's result.

For a file containing `[10,20,30] as @radii; sum(@radii)`, `hxs` prints `60`
and creates no SVG by default. A program can also draw a figure and return a
value. In a batch with results, [figure summaries](docs/spec/output.md#标准输出与文件) go to stderr.
Use `-s` to write only the SVG or HTML to stdout for a single input. It conflicts with `-o`.

## Learn the language

The guides and reference pages are in Chinese.

- Start with the [unit circle](docs/tutorials/01-a-unit-circle.md). Each [tutorial](docs/tutorials/README.md) pairs a complete `.hxs` file with a PNG preview.
- Browse [short examples](docs/topics/README.md) to see how a coordinate, style, or data column changes the drawing.
- Read the [specification by topic](docs/spec/README.md) for evaluation, coordinates, drawing options and layout.
- Look up [constructors and directives](docs/HELIXLANG.md#22-语句) and [options](docs/HELIXLANG.md#23-键) in the language reference.
- For use in other projects, see [integration examples](docs/INTEGRATIONS.md) and [compatibility notes](docs/COMPATIBILITY.md).
- Read the [design notes](docs/DESIGN.md) for implementation details and comparisons with TikZ and CeTZ.

## Drawing with an agent

[The `skills/helixlang/` directory](https://github.com/wang-q/helixlang/tree/main/skills/helixlang) is a skill for Claude Code: a directory
with a `SKILL.md` that an agent loads when a request mentions HelixLang or
`.hxs`, or asks for a figure written in a text language. It tells the agent
how to write a `.hxs` file, compile it, look at the result and fix it. Like
`docs/`, its text is in Chinese.

Of the files under `skills/`, only the `.hxs` templates ship in the crates.io package.
The integration tests compile these templates.

Download `helixlang-skill.zip` from a [release](https://github.com/wang-q/helixlang/releases)
that includes it. The archive bundles the compiler as `bin/hxswasm.wasm`.
It runs offline with Node 22 or newer. Screenshots also require Chrome, Edge
or Chromium. The source tree omits the binary. To build the archive locally,
see the [maintenance guide](https://github.com/wang-q/helixlang/blob/main/skills/helixlang/maintain/README.md).

Extract the archive into `~/.claude/skills/` or a project's `.claude/skills/`
and run the self-test. For a user-wide installation, run

```console
$ unzip helixlang-skill.zip -d ~/.claude/skills/
$ node ~/.claude/skills/helixlang/tools/selftest.mjs
```

On Windows the user directory is `%USERPROFILE%\.claude\skills\`. The self-test
reports the Node version, loads the wasm, compiles every template, compares the
golden ones byte for byte and says whether it found a browser.

After that, ask in plain words: "draw a flowchart of the review process with
HelixLang", "this `.hxs` does not compile", "make the labels in fig.hxs stop
overlapping the arrows". The agent starts from the nearest template, writes
`fig.hxs` beside your files, compiles it to `fig.svg`, screenshots `fig.png`,
corrects what it sees, and reports which of those steps it ran.

The same tools run by hand, from any directory:

```console
$ node ~/.claude/skills/helixlang/tools/render.mjs fig.hxs   # → fig.svg, or line:col diagnostics
$ node ~/.claude/skills/helixlang/tools/shot.mjs fig.hxs     # → fig.svg and fig.png at 2×
$ node ~/.claude/skills/helixlang/tools/lint.mjs fig.hxs     # quick checks before compiling
```

The skill uses the same SVG writer as `hxs`. Pass a TSV file with
`node ~/.claude/skills/helixlang/tools/render.mjs fig.hxs --data samples.tsv`.
The figure can read the table as `@samples`. See the [coverage example](docs/topics/data.md)
and the [Newick tutorial](docs/tutorials/nwr-common.md).

<details>
<summary>What the skill contains, and keeping it in step with the crate</summary>

- `SKILL.md` — the workflow: pick a template, write, compile, read the numbers
  in the SVG, look at a screenshot, report honestly.
- `templates/` — examples of constructors and directives, with index pointers to a
  larger example or specification passage when there is no standalone one.
  Examples marked `golden` have a matching `.svg` from an illustrated topic
  or specification chapter. Examples marked `spec` are compile-checked only. The directory also holds
  the tutorials and whole example figures by kind: charts, heatmaps, flowcharts,
  state machines, Gantt charts, tables, pathways, trees.
- `references/` — syntax, diagnostics and their fixes, pitfalls found by
  drawing, the key table, the palette, and an offline copy of the [specification](docs/spec/README.md).
  Line numbers in the key table refer to the bundled `HELIXLANG.md`.
- `tools/` — `render.mjs`, `shot.mjs`, `lint.mjs`, `selftest.mjs`.
- `maintain/` — regenerating the skill from this repository, and the crate that
  builds the wasm. The agent never needs it.

After a change to `docs/`, the grammar or the compiler, from the repository root:

```console
$ python skills/helixlang/maintain/extract.py --check   # what drifted
$ python skills/helixlang/maintain/extract.py           # regenerate templates and references
$ rustup target add wasm32-unknown-unknown
$ python tools/package_wasm.py                         # build, verify and package
```

The archive is written to `target/wasm-dist/helixlang-skill.zip`.
`cargo test` does not cover the skill.

</details>

## Terminal preview

```console
$ hxs figures/cube.hxs --terminal --cols 80 --rows 24
```

Use `-o cube.txt` for plain text or `-o cube.ansi` for color. The [terminal renderer](docs/spec/output.md#终端预览) rejects formulas and overlapping labels.

## PNG

The default CLI in this checkout draws transparent PNG files directly from the compiled figure with tiny-skia.

```console
$ hxs figures/tree.hxs -o tree.png --scale 2
$ hxs figures/tree.hxs figures/cube.hxs --png -o out
```

The scale defaults to 2. Use `--font` for a font that covers your labels.
The renderer supports patterns, shading, fades and shadows. Missing glyphs produce an error.
Rust callers can [combine RGBA grids, point batches and ordinary items](docs/INTEGRATIONS.md#组合数据图层)
with `png::render`. See [image size limits](docs/spec/output.md#画框与单位)
and [PNG benchmarks](docs/maintenance/rendering.md#直接绘制与-svg-中转).

For an existing SVG or a browser preview, `tools/svg2png.py` runs headless Edge,
Chrome or Chromium at 2× by default.

```console
$ python tools/svg2png.py figures/tree.hxs        # → figures/tree.png, 2×
$ python tools/svg2png.py figures/tree.svg -o out/tree.png
$ python tools/svg2png.py a.hxs b.svg -o out/ --scale 3
$ python tools/svg2png.py figures/tree.hxs --engine resvg   # no browser
```

Both export scripts reject duplicate output paths and paths that overwrite an input before rendering.
Each exported file replaces its previous version only after rendering succeeds and produces a nonempty result; a failed export preserves the previous file.

It finds the browser itself (Edge on Windows, Chrome or Chromium elsewhere; pass
`--browser` if yours lives somewhere unusual).

<details>
<summary>Doing it by hand, and why the window size matters</summary>

By hand it is one call (the executable is `msedge` on Windows, `google-chrome`
or `chromium` elsewhere):

```console
$ msedge --headless=new --force-device-scale-factor=2 \
    --window-size=800,540 --screenshot=tree.png file:///…/tree.svg
```

The window must equal the SVG's `width` and `height`: a browser lays an SVG out as
a document, so a wider window leaves a margin and a narrower one crops. That is
also why the script reads the size from the SVG instead of asking you for it.

</details>

<details>
<summary>The resvg engine</summary>

`--engine resvg` does the same job with [resvg](https://github.com/linebender/resvg)
instead: no window, no desktop, which is what a build box has. It is not the better
picture. The two agree on geometry — a fill, a dash, a gradient, an arrow land
within a fraction of a pixel — and disagree on text, because resvg takes the first
face it finds walking `font-family` while a browser follows the CSS rules. On one
machine the difference is a pixel of antialiasing; on two machines it is two
typefaces. So a resvg PNG is for a pixel test, and the browser stays the way to
show a figure.

Sizes go to resvg as whole pixels: the script multiplies each canvas dimension
by `--scale` and rounds to the nearest integer (ties to even), with a minimum of
one pixel. A 319.6-unit width at 2× therefore requests 639 px. The browser route
truncates the canvas dimensions to whole CSS pixels before applying the device
scale factor; its success message reports the requested viewport and scale.

When resvg finds no face at all, it writes the picture with the labels missing, exits 0, and
says `No match for` on stderr only — `tools/resvg.py` treats that line as a
failure, since a diagram without its labels still looks like a diagram.

</details>

## PDF

A PDF is the same drawing in a container that a paper, a slide deck and a print
shop all accept, and it is where TikZ ends up. `hxs` writes one directly from the
IR, with its fonts subset to the glyphs the page uses and embedded, and its text
still selectable:

```console
$ hxs figures/tree.hxs --pdf --pdf-title "Species tree" --pdf-author "Ada" --pdf-subject "Phylogeny"
$ hxs figures/tree.hxs --pdf                       # → figures/tree.pdf
$ hxs figures/tree.hxs -o out/tree.pdf
```

The page is the figure, with no margin: a logical pixel is 1/60 cm, so a 640×400
figure becomes a 302×189 pt page and `\includegraphics` needs no scaling. One
figure, one page; several figures, several files, as with the PNG step.

`--font` supplies the regular face. `--bold-font` and `--italic-font` supply
the faces used to measure and embed runs styled with `cut="bold"` and
`cut="italic"`. A CJK family may provide one weight per file.

```console
$ hxs slides.hxs --pdf --font SourceHanSansSC-Normal.otf \
    --bold-font SourceHanSansSC-Medium.otf --italic-font LXGWWenKai-Regular.ttf
```

A bold-italic run leans in the italic file, or stands upright in the bold one
when no italic was given. The SVG writer puts each file's family name ahead of
its fallback stack, with the file's own weight and slant, so a browser that has
the face shows the cut the PDF embeds.

Direct PDF embedding currently supports TrueType `glyf` outlines and CFF
outlines. CFF2 and fonts without either outline format can still be used for
measurement and SVG output, but PDF export reports an error.

The built-in faces are ASCII subsets. Text outside them — an ideograph, a degree
sign — has no glyph to embed, and `--pdf` stops with the character and its code
point instead of writing a blank. A figure with such text needs a face that has
it: `--font` for the plain cut, `--bold-font` and `--italic-font` for the other
two. Default SVG keeps selectable text and allows browser fallback.

Use `--svg-embed` for SVG or HTML (`-H`) with selectable text in browsers
that support embedded web fonts. The Rust equivalents are
`svg::to_svg_with_fonts(&figure)` and `svg::to_html_with_fonts(&figure, title)`.
Each used TTF or OTF file is copied in full, including custom fonts.
Check redistribution rights and file size before sharing. Missing glyphs and
font collections are errors. Some SVG renderers ignore embedded fonts.

Use `--svg-subset` to embed only used TrueType glyphs at the requested weight.
This keeps text selectable but drops advanced shaping tables. For a tagged
PDF, pass `--pdf-alt "Description of the figure"` alongside `--pdf`.

For full font layout support or CFF outlines, run the optional
fontTools helper on the embedded SVG or HTML. Keep the original for edits
that introduce new characters.

```console
$ hxs figures/tree.hxs --svg-embed -o out/tree.svg
$ python tools/subset_svg.py out/tree.svg -o out/tree-small.svg
```

Use `--svg-outline` with SVG or `-H` for a file that needs no installed fonts.
In Rust, pass `svg::SvgOptions { outline_text: true }` to
`svg::to_svg_with_options` or `svg::to_html_with_options`. Missing glyphs
are errors. Outlined labels cannot be searched or selected as text.

`tools/svg2pdf.py` still prints an existing SVG with a browser, which is the way
to turn a card or any other SVG-only input into a page; that route measures a
unit as a CSS pixel, 0.75 pt, so its pages are larger than the direct writer's.

```console
$ python tools/svg2pdf.py figures/tree.hxs          # → figures/tree.pdf
$ python tools/svg2pdf.py figures/tree.svg -o out/tree.pdf
$ python tools/svg2pdf.py docs/topics/coordinates.md -o out/cards/
```

<details>
<summary>The krilla engine</summary>

`--engine krilla` writes the page without a browser, for a CI runner or a
container. It needs one build first, and then runs like the other engines:

```console
$ cargo build --manifest-path tools/svg-pdf/Cargo.toml
$ python tools/svg2pdf.py figures/tree.hxs --engine krilla
```

That route draws with the parser and font database resvg uses, so its picture is
the resvg picture, and it keeps two things the print dialog drops. The page is
the figure's size exactly: 190.99 units is 143.24 pt, where the browser answered
143.04. Chinese is embedded as a CID font and stays selectable, where the browser
writes those words as Type3 outlines. A face the machine does not have is named
on stderr and the figure is not written, as with the resvg PNG.

The browser stays the default because it is what a reader sees. Both routes are
vector and carry their type, and neither puts a picture in the file. A pixel
test stays on the PNG: two pages that differ in the second decimal of a point
are not what such a test compares.

</details>

## As a library

`hxs` is a thin `main`: the whole language is a crate call.

```rust
use helixlang::{compile, pdf::to_pdf, svg::to_svg};

let source = include_str!("../figures/tree.hxs");
let figure = compile(source).expect("the figure compiles");
let svg = to_svg(&figure);
let page = to_pdf(&figure).expect("the figure has a PDF");
```

Use `helixlang::execute("10 as @r; draw circle([0,0],@r); @r * 2")` to get both
the figure and a result of `Some(Value::Int(20))`. The returned `Execution`
exposes `figure`, `result` and `bindings()`. A trailing semicolon yields `None`.
For a [current row](docs/spec/programs.md#输入与宿主), pass the column names
and typed values to `execute_with_row(source, &vars, &headers, &row)`.
`@0` reads the original row and `@1` reads the first field.

Use `compile_with(source, &vars)` for typed inputs such as `@samples`. Use
`compile_with_font(source, &vars, &font)` for custom font metrics.
`Var::Value` passes any `helixlang::expr::Value` directly. Read top-level
bindings from `figure.bindings` or call `figure.number("angle")` for a number.
`compile` uses an empty input map and the built-in font. On failure the compiler
returns a list of diagnostics with source locations.

For source-linked viewers, `compile_with_source_map(source, &vars, &font)`
returns a `SourceMappedFigure`. Its `origins()` has one `SourceOrigin` per
top-level IR item. Each origin gives the one-based source line and the
innermost `each` iteration. A bound group traces its items to the `draw`
that places it. Clips and opacity groups also have one child origin per
enclosed item. For pictures registered with `Library::register_pic`,
`Library::compile_with_source_map` keeps the definition line and records
the invocation in `usepic`.

Use `svg::to_svg_with_source_map(mapped.figure(), mapped.origins())` to
write these locations as `data-hxs-line`, `data-hxs-each-copy`,
`data-hxs-usepic-line` and `data-hxs-usepic-each-copy` where applicable.
Ordinary `svg::to_svg` output omits the tracking attributes.

## Fonts

Text is measured from font bytes: `Font::from_bytes` reads `head` (units per
em), `hhea` (ascent and descent) and `cmap`/`hmtx` (advances). There is no
generated metrics table. Kerning is not modelled: a run is the sum of advances.
Its width can differ from a shaping renderer's result; the difference depends
on the font and text.

The built-in face is `assets/fonts/NotoSansSC-ascii.ttf`, a 95-glyph printable
ASCII subset of Noto Sans SC (SIL OFL 1.1, see `assets/fonts/OFL-Noto.txt`). A
character the face has no glyph for falls back to one em (0.55 em for ASCII),
which is what CJK ideographs measure anyway.

A caller can give a face per cut: `--font` for plain, `--bold-font` and
`--italic-font` for the other two, or `Font::with_bold` / `with_italic` on the
library side. The built-in faces stay the fallback when a file is not given.

<details>
<summary>Bold, italic and the twelve subsets</summary>

Twelve subsets in all, four cuts of three families; `tools/make_font_subset.py`
rebuilds them. Bold is the same family at weight 700. Italic is a different
family — `Arimo-ascii-italic.ttf` and `Tinos-ascii-italic.ttf` — because neither
CJK family has an italic face, and a renderer left to invent one differs from
the next renderer: the browser slants it, resvg sets it upright. Arimo and Tinos
are Arial Italic and Times New Roman Italic advance for advance, so a leaning
run measured from these files is drawn at that width wherever those faces exist;
Chinese characters in such a run stay in the upright family. Licences:
`OFL-Arimo.txt`, `OFL-Tinos.txt`.

Embedded and outlined SVG use Hxs Mono, an ASCII subset of Liberation Mono 2.1.5
(`OFL-Liberation.txt`). It shares PDF Courier’s 0.6 em advance. The glyph
shapes differ.

</details>

## What is in the box

<details>
<summary>Source, examples, tests and tools</summary>

- `src/syntax/parse/` for directives and drawing values, `src/syntax/ast.rs` for the AST and shared
  helpers, `helixlang::expr` for shared expressions and
  `src/syntax/vars/mod.rs` for typed inputs,
  `src/compile/` — IR building, `src/render/svg/mod.rs` — SVG and HTML,
  `src/render/pdf/mod.rs` — PDF and `src/render/png.rs` — PNG,
  with terminal output in `src/render/terminal.rs`.
- `src/text/math.rs` — formulas through ratex; `src/data/newick.rs` / `src/tree/mod.rs` —
  trees and their layout; `src/geometry/geom/mod.rs` — paths and arrows; `src/data/table.rs` —
  the TSV reader behind `--data`.
- `figures/*.hxs` — worked examples (`coverage.hxs` reads `coverage.tsv`);
  `tests/golden/*.svg` — byte-for-byte SVG baselines; `tests/golden/pdf/*.pdf`
  — byte-for-byte PDF baselines exercised by `tests/pdf.rs`.
- `tools/svg2png.py` — a figure as a PNG, through a headless browser;
  `tools/svg2pdf.py` — the same figure as a PDF; `tools/preview.py` — a topic
  page's figures on one sheet; `tools/manual.py` — one page of the TikZ manual,
  for comparison (it reads the manual under `ref/`, which this repository does
  not ship); `tools/figures.py`, `tools/shot.py`, `tools/resvg.py`,
  `tools/svgpdf.py` and `tools/paper.py` are what those share;
  `tools/make_font_subset.py` — rebuilds
  the built-in faces; `tools/svg-pdf/` — the krilla writer, a crate of its own.
- `assets/readme/` — the pictures on this page, and their Chinese versions
  for [`README.zh-CN.md`](README.zh-CN.md).
- `skills/helixlang/` — source for the agent skill and its wasm compiler; see
  [Drawing with an agent](#drawing-with-an-agent).

</details>

## Tests

```console
$ cargo test
$ python -m unittest discover -s tools -p "test_*.py"
```

`tests/golden/*.svg` and `tests/golden/pdf/*.pdf` are compared byte for byte.
Regenerate SVG baselines with `hxs`; PDF baselines use the fixed figures in
`tests/pdf.rs`. Record intentional baseline changes in the commit.

## License

MIT, see [`LICENSE`](LICENSE). The bundled fonts are under the SIL Open Font
License 1.1, see [`assets/fonts/`](assets/fonts).
