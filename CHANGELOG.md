# Change Log

## Unreleased - ReleaseDate

## 0.2.0 - 2026-12-13

### New Features
- **PDF output**: `hxs figure.hxs --pdf` writes the figure as a one-page PDF
  directly from the IR, with its fonts embedded and `/ToUnicode` maps so the text
  stays selectable and searchable. The page is the figure's bounds at 1/60 cm per
  logical pixel. Each embedded face is subset to the glyphs the page uses, so a
  CJK face adds a few KB instead of the whole file. TrueType outlines are
  embedded as a CIDFontType2; CFF outlines as a CIDFontType0 carrying the bare
  `CFF ` table. Fadings, shadows, ball
  shadings and gradients with translucent ends are written as Luminosity soft
  masks; when a fill carries a mask of its own and the item also has `fading=`,
  the two multiply through an isolated transparency group. `Pattern` paints
  become tiling patterns in the same five tiles the SVG writer draws. The
  built-in faces cover printable ASCII; text outside them needs `--font`, and
  `--bold-font` / `--italic-font` for the cuts it falls on, and otherwise stops
  at the first character the face lacks. `face=serif` and `face=mono` keep the
  built-in files.
- **A face per cut**: `Font::with_bold` / `Font::with_italic` and `hxs
  --bold-font` / `--italic-font` choose the files `cut=bold` and `cut=italic`
  are measured and embedded in, so a CJK family that publishes each weight as
  its own file sets normal and bold from the command line. `bold-italic` leans
  in the italic file, or stands upright in the bold one when no italic was
  given. Without these files the built-in ASCII faces still answer. The SVG and
  HTML writers put the file's family name ahead of their fallback stack, with
  the file's own weight and slant, so a browser that has the face shows the cut
  the PDF embeds; mono and serif runs keep their built-in stacks.

### Fixes
- **Clockwise arcs**: `arc` with `from` greater than `to`, and the same arc inside
  a `paths` block, no longer mirrors its cubic control points. `geom::arc_cubics`
  made the handle negative for a negative sweep and also applied the sweep's sign
  to the tangent, so the piece curved the wrong way while keeping its ends; the
  PDF writer drew the mirrored shape and `paths` did so in the SVG too.
- **Turned text in the PDF**: a `text … rotate=` run now lands where the SVG puts
  it. The text matrix turned about the baseline origin and then added that origin
  again, so the run was shifted by the origin's part of the rotation as well; the
  pivot also used the figure font's half height for every face. The pivot now
  follows the face, the way the SVG writer's does, so rotated `face=mono` and
  `face=serif` runs agree too.
- **PDF spacing**: a run with `text_length` spreads the difference over `/Tc`,
  one gap per pair of characters, `(target - natural) / (count - 1)`. That is the
  divisor the SVG writer's `lengthAdjust="spacing"` uses; a single character has
  no gap and no `/Tc`. A figure compiled from a `.hxs` file already has the
  natural width there, so its `/Tc` is 0; this shows on a caller-built IR that
  stretches a run.

## 0.1.1 - 2026-12-12

### Library
- `tips::shortening` is public. It reports how far each end of a path gave up to
  its arrow tips, so a renderer that draws the IR itself puts a tip back where the
  path used to end instead of copying the sum.

## 0.1.0 - 2026-12-12

### New Features
- **The language**: coordinates (cartesian, polar, relative, named), `key=value` options, `let` and `$( … )` arithmetic, `$variables`, and the `each` / `for` / `count` / `sort` / `item` forms over runs.
- **Shapes**: `rect`, `circle`, `ellipse`, `arc`, `wedge`, `line`, `curve`, `spline`, `bend`, `parabola`, `brace`, `row`, `grid`, `point` and `tree`, with one box model for `rect` / `circle` / `ellipse` / `text` / `grid`; `fit` boxes; `name=` plus fifteen anchors; `group`, `layer`, `style`, `paths`, `clip`, `trim` and `meet`.
- **Ink**: strokes and dashes, TikZ arrow tips (`arrow=`, `tips=`), patterns, shadings, fadings, shadows and opacity; named colours and `mix` / `lighten` / `darken` in `$( … )`.
- **Words**: runs with regular, bold, italic and mono faces, cuts, colours, wrapping (`textwidth=`), justification, split shapes, `label=` and `pin=`; formulas are set through `ratex`, so a figure needs neither TeX nor a web font.
- **Data**: Newick trees, TSV tables through `hxs --data`, and polylines.
- **Output**: SVG and HTML from one flat IR, sized to the drawing; the `hxs` command line.

### Notes
- First release. `docs/HELIXLANG.md` is the specification; the figures in `docs/topics/` and `docs/tutorials/` are compiled and compared byte for byte by the test suite.
