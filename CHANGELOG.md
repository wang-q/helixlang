# Change Log

## Unreleased - ReleaseDate

## 0.1.0 - 2026-12-12

### New Features
- **The language**: coordinates (cartesian, polar, relative, named), `key=value` options, `let` and `$( … )` arithmetic, `$variables`, and the `each` / `for` / `count` / `sort` / `item` forms over runs.
- **Shapes**: `rect`, `circle`, `ellipse`, `arc`, `wedge`, `line`, `curve`, `spline`, `bend`, `parabola`, `brace`, `row`, `grid`, `point` and `tree`, with one box model for `rect` / `circle` / `ellipse` / `text` / `grid`; `fit` boxes; `name=` plus fifteen anchors; `group`, `layer`, `style`, `paths`, `clip`, `trim` and `meet`.
- **Ink**: strokes and dashes, TikZ arrow tips (`arrow=`, `tips=`), patterns, shadings, fadings, shadows and opacity; named colours and `mix` / `lighten` / `darken` in `$( … )`.
- **Words**: runs with regular, bold, italic and mono faces, cuts, colours, wrapping (`textwidth=`), justification, split shapes, `label=` and `pin=`; formulas are set through `ratex`, so a figure needs neither TeX nor a web font.
- **Data**: Newick trees, TSV tables through `hxs --data`, and polylines.
- **Output**: SVG and HTML from one flat IR, sized to the drawing; the `hxs` command line.

### Library
- `compile(source)`, `compile_with(source, &vars)` and
  `compile_with_font(source, &vars, &font)` return a `Figure` or every `Diag` that
  stopped it; `svg::to_svg` writes that figure. The IR is public, so a program that
  wants to draw the figure itself reads the same items the writer reads.
- `tips::shortening` says how far each end of a path gave up to its arrow tips, so a
  renderer can put a tip back where the path used to end.

### Notes
- First release; Rust 1.97.1 or newer (edition 2024).
- `docs/HELIXLANG.md` is the specification; the figures in `docs/topics/` and
  `docs/tutorials/` are compiled and compared byte for byte by the test suite.
