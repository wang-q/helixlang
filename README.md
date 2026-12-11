# HelixLang

A small declarative figure language. A `.hxs` file compiles to an IR and writes
SVG (or HTML); formulas go through [ratex](https://crates.io/crates/ratex-layout)
and become paths, so the output has no web-font or KaTeX dependency.

The crate knows nothing about any application. It has no window, no GPU and no
application layer: geometry, text widths and line placement all come from the
file's own `let`s and from the data a caller passes in.

## Quick start

```console
$ hxs figures/tree.hxs                 # writes figures/tree.svg
$ hxs figures/coverage.hxs --data figures/coverage.tsv   # its points are a table
$ hxs figures/tree.hxs -o out/tree.html -H
$ hxs figures/tree.hxs --font face.ttf # measure text in another face
$ hxs --help
```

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
```

It finds the browser itself (Edge on Windows, Chrome or Chromium elsewhere; pass
`--browser` if yours lives somewhere unusual). By hand it is one call (the
executable is `msedge` on Windows, `google-chrome` or `chromium` elsewhere):

```console
$ msedge --headless=new --force-device-scale-factor=2 \
    --window-size=800,540 --screenshot=tree.png file:///…/tree.svg
```

The window must equal the SVG's `width` and `height`: a browser lays an SVG out as
a document, so a wider window leaves a margin and a narrower one crops. That is
also why the script reads the size from the SVG instead of asking you for it.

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

```console
$ python tools/svg2png.py figures/tree.hxs --engine resvg
```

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

## Tutorials

[`docs/tutorials/`](docs/tutorials) walks the five tutorials of the TikZ manual in
the manual's order, one entry per chapter: a `.md` that explains, the `.hxs` it
talks about, a `.png` preview — same stem, three files. The first one builds a
single figure from a blank canvas to a compiled SVG: coordinates, styles, layers,
`let`, a grid whose step is the radius, a circle and a wedge, tick labels wearing
their own ground (`bg=`), text and formulas side by side. The second draws the
manual's whole Petri net: two nets on fitted, rounded panels, edges that stop on a
shape's border instead of its centre, tokens placed by the petri library's own
table, a snaked arrow (`wave=`) with a three-line caption whose two words wear
another ink (`[capacity]{color=miss}`).
[`docs/tutorials/README.md`](docs/tutorials/README.md) is the index, the status,
and the list of abilities each remaining chapter asks for. `tests/tutorials.rs`
keeps every tutorial compiling and every figure next to its prose.

## Topics

[`docs/topics/`](docs/topics) is the other format, for the chapters of the manual
that are reference rather than narrative. One page per subject, each example a few
lines of code and the picture those lines draw — `coordinates.md` is twenty
ways to say where a point is: a literal pair, a name, an anchor, an angle on that
anchor, a polar angle, a `t` along a path, a cross (`-|`), an offset, a shift on
one coordinate, `!…!` in its three moods, a foot of a perpendicular, a crossing of
two strokes, a step turned by the heading of the segment behind it or by the end
and heading of the stroke before it — each with a 240×180 card the reader can
check against the grid. `paths.md` opens the two
chapters on paths: where one statement ends, whether two ends join, and what
`close` adds to walking back — then the ink a statement carries: `width=` straddles
the path, `corner=` cuts each corner back by one number for all of them or by a
list with one number for each, a zero leaving that corner sharp, `cap=` closes an
end three ways, `join=` turns a corner three more, a spike past ten widths is cut
flat unless `miterlimit=` moves that ceiling, `width=` also answers to seven names
from `ultra-thin` to `ultra-thick`, `dash=` runs a pattern to the end — a list of
lengths, or one of thirteen names from `dotted` to `loosely-dash-dot-dot` —
`double=` draws one path twice so it can pass over another, `core=` says how wide
the second pass is while `centers=` says how far apart the two lines run, and
`arrow=` puts a head on the tangent. A `bend` takes its two ends one at a time,
`out=` and `in=`, so a curve can leave one way and arrive another, and each end
may be loosened on its own. A `parabola` is one `y = x²` between two points: its
bend sits at the start unless `bendpos=` and `height=` or `apex=` move it, and
each side of the bend is one quadratic arc. A `spline` runs one cubic between
each pair of the points it is given, so the curve passes through every one of
them and the control points are worked out from the neighbours instead of being
written. Writing `sin` or `cos` between two
points of a `line` makes that step a quarter turn of a sine or cosine, and
alternating the two makes a whole wave; writing `|-` or `-|` there makes it two
straight pieces meeting at a right angle, vertical or horizontal first, with the
corner worked out from the two ends. `spacing` sets how far a bare `(a below)`
walks, one number per axis, for every coordinate written after it. A `rect` or
an `ellipse` takes
`rotate=`, turning about the point it was placed at, and the compass anchors,
the angle anchors and the words turn with it, so a line still stops on its
turned edge. A `brace` spans two points with an
interval bracket, `amp=` and `aspect=` saying how high its tip stands and where
along the span it sits. `fillrule=` then decides how a fill counts the boundary
of a path that crosses itself, and `group clip=<name>` shows a group only inside
the face that name stands for, so what overflows is not written into the file
at all. A `clip (<name>)` on its own says the same for every statement below it.

`nodes.md` opens the chapter on nodes, where the language splits what TikZ keeps
together: a shape statement carries the words it holds, so `rect … text="abc"`
draws the frame and the label as one. The frame grows from its words — a circle
takes the half diagonal of that box, an ellipse `√2` times it, both so the corners
of the words stay inside — and `min=` puts a floor under the size, while a written
`size=` or `r=` stays exact and says what does not fit. `inset=` is the gap from
words to rim, `rect fit` and `circle fit` build a frame out of what is already
there, and `through=` takes a circle out to a named point. Inside, `cut=` picks a
cut of the face, `face=` picks the face, `font=` the size, and `math=` sets a
formula in text style. A `\n` in `text=` makes a second line, and `align=` says
which edge of the ink the lines stand on. `label=` and `pin=` hang a caption on
the frame's border with the caption's own box turned away from it, and `pin` adds
the hairline out to the words; `labeldistance=` and `pindistance=` set how far.
A caption that needs two lines, its own colour or a name of its own is a `text`
statement placed by a compass word instead, and `bg=` puts a patch under it where
a grid line would otherwise cross the letters.

The picture is not pasted: it is written into the page from
the code above it, and `tests/topics.rs` fails when the two drift apart, so a stale
figure cannot survive a `cargo test`. `tools/preview.py` lays a page's figures out
side by side, and screenshots them, when the point is to compare them at once.

As a library:

```rust
let figure = helixlang::compile(source)?;
let svg = helixlang::svg::to_svg(&figure);
```

With `$variables` to fill in, call `compile_with(source, &vars)`; to measure in
your own face as well, `compile_with_font(source, &vars, &font)`. Those are the
whole ladder — `compile` is `compile_with(source, &Vars::new())` and
`compile_with` is `compile_with_font(…, Font::builtin())` — so a caller that
never touches variables or faces does not have to mention them.

## What is in the box

- `src/parse.rs` — the DSL parser, `src/vars.rs` — `$( … )` arithmetic and
  sentence holes, `src/compile.rs` — IR building, `src/svg.rs` — the writer.
- `src/math.rs` — formulas through ratex; `src/newick.rs` / `src/tree.rs` —
  trees and their layout; `src/geom.rs` — paths and arrows; `src/table.rs` —
  the TSV reader behind `--data`.
- `figures/*.hxs` — worked examples (`coverage.hxs` reads `coverage.tsv`);
  `tests/golden/*.svg` — byte-for-byte baselines for the layout and for the
  writer.
- `tools/svg2png.py` — a figure as a PNG, through a headless browser;
  `tools/preview.py` — a topic page's figures on one sheet;
  `tools/figures.py` and `tools/shot.py` are what those two share;
  `tools/make_font_subset.py` — rebuilds the built-in faces.

The grammar and the rules are in [`docs/HELIXLANG.md`](docs/HELIXLANG.md); the
decisions behind them — why a rule is what it is, and what TikZ does instead —
are in [`docs/DESIGN.md`](docs/DESIGN.md). The examples in `figures/` are the
shortest way to see each feature.

## Fonts

Text is measured from font bytes: `Font::from_bytes` reads `head` (units per
em), `hhea` (ascent and descent) and `cmap`/`hmtx` (advances). There is no
generated metrics table.

The built-in face is `assets/fonts/NotoSansSC-ascii.ttf`, a 95-glyph printable
ASCII subset of Noto Sans SC (SIL OFL 1.1, see `assets/fonts/OFL-Noto.txt`). A
character the face has no glyph for falls back to one em (0.55 em for ASCII),
which is what CJK ideographs measure anyway.

Eight subsets in all, four cuts of two families; `tools/make_font_subset.py`
rebuilds them. Bold is the same family at weight 700. Italic is a different
family — `Arimo-ascii-italic.ttf` and `Tinos-ascii-italic.ttf` — because neither
CJK family has an italic face, and a renderer left to invent one differs from
the next renderer: the browser slants it, resvg sets it upright. Arimo and Tinos
are Arial Italic and Times New Roman Italic advance for advance, so a leaning
run measured from these files is drawn at that width wherever those faces exist;
Chinese characters in such a run stay in the upright family. Licences:
`OFL-Arimo.txt`, `OFL-Tinos.txt`.

Kerning is not modelled: a run is the sum of advances, which is a few
thousandths of an em wider than a shaping renderer draws.

## Tests

```console
$ cargo test
```

`tests/golden` compares the rendered SVG byte for byte. If a change is meant to
move a baseline, regenerate it with `hxs` and say why in the commit.

## License

MIT. The bundled font is under the SIL Open Font License 1.1.
