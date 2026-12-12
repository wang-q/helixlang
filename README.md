<p align="center">
  <img src="assets/readme/hero.svg" width="100%" alt="HelixLang: describe a figure in a few lines of text and get an SVG with typeset math, no TeX. Beside the title, five lines of .hxs source and the unit-circle figure they draw.">
</p>

<p align="center">
  <a href="https://github.com/wang-q/helixlang/actions/workflows/build.yml"><img src="https://github.com/wang-q/helixlang/actions/workflows/build.yml/badge.svg" alt="Build"></a>
  <a href="https://github.com/wang-q/helixlang/actions/workflows/publish.yml"><img src="https://github.com/wang-q/helixlang/actions/workflows/publish.yml/badge.svg" alt="Publish"></a>
  <a href="https://codecov.io/gh/wang-q/helixlang"><img src="https://codecov.io/gh/wang-q/helixlang/branch/main/graph/badge.svg" alt="codecov"></a>
</p>

<p align="center">
  <a href="docs/tutorials">Tutorials</a> ·
  <a href="docs/topics">Topics</a> ·
  <a href="docs/HELIXLANG.md">Specification</a> ·
  <a href="docs/DESIGN.md">Design notes</a> ·
  <a href="README.zh-CN.md">中文</a>
</p>

HelixLang is a small declarative figure language. A `.hxs` file lists
coordinates, shapes, text and formulas; `hxs` compiles it to SVG (or HTML).
Formulas go through [ratex](https://crates.io/crates/ratex-layout) and become
paths, so the output has no TeX, KaTeX or web-font dependency.

The crate knows nothing about any application. It has no window, no GPU and no
application layer: geometry, text widths and line placement all come from the
file's own `let`s and from the data a caller passes in.

## Gallery

Each picture is a `.hxs` file in [`docs/tutorials/`](docs/tutorials), rendered
by `tools/svg2png.py`; `tests/tutorials.rs` keeps every one of them compiling.

<table>
  <tr>
    <td width="50%"><a href="docs/tutorials/01-a-unit-circle.md"><img src="docs/tutorials/01-a-unit-circle.png" alt="A unit circle on a grid with the sine, cosine and tangent of 30 degrees drawn in three colours, and a card of the three formulas"></a></td>
    <td width="50%"><a href="docs/tutorials/02-a-petri-net.md"><img src="docs/tutorials/02-a-petri-net.png" alt="Two Petri nets on rounded panels joined by a snaked arrow captioned: replacement of the capacity by two places"></a></td>
  </tr>
  <tr>
    <td><b>Unit circle</b> · <code>let</code>, grid, wedge, formulas</td>
    <td><b>Petri net</b> · nodes, bent edges, tokens, <code>wave=</code></td>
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

The unit circle starts from two numbers; every coordinate after them is a
`$( … )` expression over the file's own `let`s. An excerpt of
[`01-a-unit-circle.hxs`](docs/tutorials/01-a-unit-circle.hxs):

```text
let cx = 250;
let cy = 270;
let r = 130;
let deg = 30;
let c = $( cos($deg) );
let s = $( sin($deg) );
let px = $( $cx + $r * $c );            // the point at 30° on the circle
let py = $( $cy + $r * $s );

point ($cx, $cy) name=o;
point ($px, $py) name=p;
point ($px, $cy) name=f;
circle (o) r=$r stroke=text_secondary width=1.2;
line (o) (f) stroke=accent width=3 cap=round;      // cosine
line (f) (p) stroke=miss width=3 cap=round;        // sine
math (526, 386) "\sin 30^\circ = \frac{1}{2}" size=18 color=miss anchor=base_west;
```

Coordinates are logical pixels with y pointing up. `accent`, `miss` and
`text_secondary` are names from the built-in palette.

## How it works

<p align="center">
  <img src="assets/readme/pipeline.svg" width="100%" alt="A .hxs file goes through parse, calc and compile into one flat IR, written out as SVG or HTML. Compile measures text from font tables and sets formulas with ratex. tools/svg2png.py and tools/svg2pdf.py turn the SVG into PNG or PDF.">
</p>

`parse` reads the statements, `calc` folds `let` and `$( … )` into numbers, and
`compile` resolves styles, names and anchors into one flat IR. The SVG and the
HTML writer both read that IR. Text is measured from the font's own tables, and
formulas are set by ratex while the figure compiles, so a formula's width,
ascent and descent are known when it is placed.

## Installation

Current release: 0.1.0

> [!NOTE]
> 0.1.0 is being prepared and is not on crates.io yet. Until it is, build from
> a clone of the repository. The crate needs Rust 1.97.1 or newer.

```console
$ cargo install --path .      # from a clone: the `hxs` command
```

Once the release is published:

```console
$ cargo install helixlang     # the `hxs` command
$ cargo add helixlang         # or the library only
```

The binary is the default `cli` feature; a build that only wants the library
turns it off with `default-features = false`, and then does not link `clap`.

## Quick start

```console
$ hxs figures/tree.hxs                 # writes figures/tree.svg
$ hxs figures/coverage.hxs --data figures/coverage.tsv   # its points are a table
$ hxs figures/tree.hxs -o out/tree.html -H
$ hxs figures/tree.hxs --font face.ttf # measure text in another face
$ hxs --help
```

The examples in `figures/` are the shortest way to see each feature.

## Learn the language

The documentation under `docs/` is written in Chinese.

- **[Tutorials](docs/tutorials)** walk four of the TikZ manual's five tutorials
  in the manual's order; chapter 3 gets two entries, one per proposition. Each
  entry is three files with one stem: a `.md` that explains, the `.hxs` it talks
  about, and a `.png` preview. The fifth, a mind map with a calendar and a
  gradient background, is judged not worth drawing.
  [`docs/tutorials/README.md`](docs/tutorials/README.md) is the index: the status
  of each, the abilities it asked for, and the reason the fifth is not drawn.
- **[Topics](docs/topics)** cover the chapters of the manual that are reference
  rather than narrative: coordinates, paths, arrows, nodes. One page per subject;
  each example is a few lines of code and the picture they draw, with a grid
  behind it to be counted. The picture is written into the page from the code
  above it, and `tests/topics.rs` fails when the two drift apart.
  `tools/preview.py` lays a page's figures out side by side.
- **[`docs/HELIXLANG.md`](docs/HELIXLANG.md)** is the grammar and the rules.
- **[`docs/DESIGN.md`](docs/DESIGN.md)** holds the decisions behind them: why a
  rule is what it is, and what TikZ does instead.

## PNG

`hxs` writes SVG and HTML, not PNG. A PNG is a rasterisation of the SVG, and the
thing that rasterises it is whatever will show the picture — in practice a
browser. So the crate has no image library and this repository gains no
dependency: `tools/svg2png.py` asks a headless Edge or Chrome to render the SVG at
2× and writes the PNG where you point it.

```console
$ python tools/svg2png.py figures/tree.hxs        # → figures/tree.png, 2×
$ python tools/svg2png.py figures/tree.svg -o out/tree.png
$ python tools/svg2png.py a.hxs b.svg -o out/ --scale 3
$ python tools/svg2png.py figures/tree.hxs --engine resvg   # no browser
```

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

Two details of that path are not obvious. Sizes go to resvg as whole pixels rather
than a zoom factor: it rounds a fractional canvas up, the browser truncates it, and
a 319.6-unit figure came out 640 px wide one way against 638 the other. And resvg,
finding no face at all, writes the picture with the labels missing, exits 0, and
says `No match for` on stderr only — `tools/resvg.py` treats that line as a
failure, since a diagram without its labels still looks like a diagram.

</details>

## PDF

A PDF is the same drawing in a container that a paper, a slide deck and a print
shop all accept, and it is where TikZ ends up. `tools/svg2pdf.py` prints the SVG
with the same browser, so nothing new is installed:

```console
$ python tools/svg2pdf.py figures/tree.hxs          # → figures/tree.pdf
$ python tools/svg2pdf.py figures/tree.svg -o out/tree.pdf
$ python tools/svg2pdf.py docs/topics/coordinates.md -o out/cards/
```

The page is the figure: one unit is one pixel is 0.75 pt, no margin, so a 640×400
figure becomes a 480×300 pt page and `\includegraphics` needs no scaling. One
figure, one page; several figures, several files, as with the PNG step.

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
use helixlang::{compile, svg::to_svg};

let source = include_str!("../figures/tree.hxs");
let figure = compile(source).expect("the figure compiles");
let svg = to_svg(&figure);
```

With `$variables` to fill in, call `compile_with(source, &vars)`; to measure in
your own face as well, `compile_with_font(source, &vars, &font)`. Those are the
whole ladder — `compile` is `compile_with(source, &Vars::new())` and
`compile_with` is `compile_with_font(…, Font::builtin())` — so a caller that
never touches variables or faces does not have to mention them. `compile`
returns `Result<Figure, Vec<Diag>>`: a figure or every diagnostic that
stopped it.

## Fonts

Text is measured from font bytes: `Font::from_bytes` reads `head` (units per
em), `hhea` (ascent and descent) and `cmap`/`hmtx` (advances). There is no
generated metrics table. Kerning is not modelled: a run is the sum of advances,
which is a few thousandths of an em wider than a shaping renderer draws.

The built-in face is `assets/fonts/NotoSansSC-ascii.ttf`, a 95-glyph printable
ASCII subset of Noto Sans SC (SIL OFL 1.1, see `assets/fonts/OFL-Noto.txt`). A
character the face has no glyph for falls back to one em (0.55 em for ASCII),
which is what CJK ideographs measure anyway.

<details>
<summary>Bold, italic and the eight subsets</summary>

Eight subsets in all, four cuts of two families; `tools/make_font_subset.py`
rebuilds them. Bold is the same family at weight 700. Italic is a different
family — `Arimo-ascii-italic.ttf` and `Tinos-ascii-italic.ttf` — because neither
CJK family has an italic face, and a renderer left to invent one differs from
the next renderer: the browser slants it, resvg sets it upright. Arimo and Tinos
are Arial Italic and Times New Roman Italic advance for advance, so a leaning
run measured from these files is drawn at that width wherever those faces exist;
Chinese characters in such a run stay in the upright family. Licences:
`OFL-Arimo.txt`, `OFL-Tinos.txt`.

</details>

## What is in the box

<details>
<summary>Source, examples, tests and tools</summary>

- `src/parse.rs` — the DSL parser, `src/vars.rs` — `$( … )` arithmetic and
  sentence holes, `src/compile/` — IR building, `src/svg.rs` — the writer.
- `src/math.rs` — formulas through ratex; `src/newick.rs` / `src/tree.rs` —
  trees and their layout; `src/geom.rs` — paths and arrows; `src/table.rs` —
  the TSV reader behind `--data`.
- `figures/*.hxs` — worked examples (`coverage.hxs` reads `coverage.tsv`);
  `tests/golden/*.svg` — byte-for-byte baselines for the layout and for the
  writer.
- `tools/svg2png.py` — a figure as a PNG, through a headless browser;
  `tools/svg2pdf.py` — the same figure as a PDF; `tools/preview.py` — a topic
  page's figures on one sheet; `tools/manual.py` — one page of the TikZ manual,
  for comparison (it reads the manual under `ref/`, which this repository does
  not ship); `tools/figures.py`, `tools/shot.py`, `tools/resvg.py` and
  `tools/svgpdf.py` are what those share; `tools/make_font_subset.py` — rebuilds
  the built-in faces; `tools/svg-pdf/` — the krilla writer, a crate of its own.
- `assets/readme/` — the pictures on this page, and their Chinese versions
  for [`README.zh-CN.md`](README.zh-CN.md).

</details>

## Tests

```console
$ cargo test
```

`tests/golden` compares the rendered SVG byte for byte. If a change is meant to
move a baseline, regenerate it with `hxs` and say why in the commit.

## License

MIT, see [`LICENSE`](LICENSE). The bundled fonts are under the SIL Open Font
License 1.1, see [`assets/fonts/`](assets/fonts).
