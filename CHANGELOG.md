# Change Log

## Unreleased - ReleaseDate

- Use `helixdraw-render` 0.1.0 in native and WASM builds. The SVG, HTML,
  PDF, PNG and terminal writers keep their existing figure APIs.
  Write [borrowed drawings](docs/ARCHITECTURE.md#整图和绘制视图) directly
  without linking the compiler, HelixExpr or formula layout.
- Preserve small dash offsets in SVG and line junctions on a plain paper
  background in terminal previews. Reject non-finite SVG geometry and
  non-finite terminal label geometry.

- Use `helixdraw-typeset` 0.1.0 for text, formulas, lists and tables
  in native and WASM builds. Preserve the `helixlang::math` API.
  Keep binary operator spacing next to explicit spaces and position
  root indices relative to the start of the radical box. See the
  [known shift of integral subscripts](docs/PLAN.md#积分号右下标) in display math.
- Use `helixdraw-geometry` 0.1.0 for native and WASM builds. Preserve
  `helixlang::geom`, `helixlang::tips` and `helixlang::palette`. Generate
  the skill's palette with the same colors as SVG output.
- Fix sloped labels at collapsed curve handles, duplicate intersections
  at tangencies, incomplete circular harpoons and depth ordering for
  projected faces with a repeated first vertex.
- Move standalone drawing tests to HelixDraw. Keep HXS compilation,
  source locations, command-line behavior and compiled figure checks here.
- Add [LaTeX fragments](docs/spec/text.md#latex-片段) for captions, rows,
  labels, pins and split circles. `latex` combines styled text and inline
  formulas with paragraphs, boxes, tables and lists. Use `\[…\]` for a
  standalone display formula and `$…$` or `\(…\)` for inline math.
- Parse `math` and `latex` as [one fragment type](docs/ARCHITECTURE.md#latex-片段)
  with different initial modes in `helixlang-syntax`. Report invalid math
  at its position in the original HXS argument. Both forms share layout,
  anchors and rotation, including inside rows and annotations.
- Pass parsed nodes to `helixlang_engine::math::prepare` and call
  `typeset` on the result. The root `math::prepare` and `math::typeset`
  APIs still take strings.
- Handle internal line break hints in `\neq`, `\not`, `\colon` and modular
  arithmetic without adding space. Direct use of those hints remains disallowed.
- Measure shape text and captions incrementally in font units. Long lines
  keep their measured width without rescanning the whole prefix at each break.
- Keep diagnostic columns aligned with decoded strings, including literal
  backslashes in `q(…)` followed by non-ASCII text.
- Measure signed row gaps and single or repeated rules in mathematical
  arrays. Preserve short rows and charge repeated rules before placement.
  Include glyph and border overhangs in automatic bounds and SVG fragment
  viewports without shifting formula anchors.
- Prepare layout for [explicit columns and text boxes](docs/design/21-latex-fragments.md).
  The [migration plan](docs/PLAN.md#公式与图注) covers enabling `array` and
  `\mbox` in formulas with HelixTeX 0.1.2 and checking layout across formats.

- Expand [chemical notation](docs/ARCHITECTURE.md#公式与化学式) with
  the bundled mhchem 4.10 definitions. `chem("H2O")` is shorthand for
  `latex(q(\ce{H2O}))`. Both use the same formula tree and layout as
  `math(q(\ce{H2O}))`. Use `\cesplit` to separate multiple formulas.
  For `chem("H2O") as @v;` read `@v:chem`. Positioned values keep `@v:text`.
- Explain [how HelixTeX runs mhchem](docs/design/20-chemistry.md#宏包与宿主的分工)
  without loading `expl3.sty`.
- Preserve the source byte of each negative charge across `chem`, `latex`
  and `math`, including charges in reaction conditions.
- Follow mhchem's notation rules. Use `CuSO4.5H2O` for a hydrate and
  `A ->[\Delta] B` for an arrow label. TeX syntax, command and resource
  checks still apply. Include the package source, driver and LPPL 1.3c
  text with the native and WebAssembly distributions.
- Update the [Rust formula inputs](docs/INTEGRATIONS.md#读取化学式与构造排版节点).
  `Stmt::Math`, `RowPiece::Math` and formula options carry `ast::Formula`.
  Replace `chem::parse` and `chem::equation` with `Formula::command("ce", input)`.
  Layout nodes take typed font, arrow, overlap and length values and
  a dedicated word space. Center the contents of `\vcenter` on the math axis.
- Use the sans-serif italic face for `\mathsfit`. In TeX formulas,
  treat `1px` as `1bp` in fraction bars and matrix row gaps.

- Preserve Unicode math letters and digits in [PDF text](docs/spec/rendering.md#pdf-字体与文字),
  including characters that share a glyph across pages. Use their own faces
  for styled runs, operator names, accents and subscripts.
- Reuse parsed faces when building [PDF font subsets](docs/ARCHITECTURE.md#字体资源与数学度量).
  `MathLayout::projected(size)` exposes characters and font slots separately
  and borrows formula paths. The owned `pixels(size)` API remains available.

- Group [text and formula fonts](docs/ARCHITECTURE.md#字体资源与数学度量)
  under `helixdraw_ir::font`. Keep `math_font` as an alias and separate
  TeX layout constants and character metrics in `helixdraw-typeset`.

- Scan each scope once to plan [forward reference collection](docs/maintenance/README.md#前向引用快照).
  Skip passes without matching declarations and reuse ordered value
  buffers instead of cloning both name maps on every round.

- Reuse [named group measurements](docs/maintenance/README.md#命名组探测)
  when collected positions and paths settle. Skip subsequent drawing
  statements during measurement once every group output is available.

- Separate [compiler inputs and drawing budgets](docs/ARCHITECTURE.md#编译与布局)
  from group probes. Share named paths across collection passes and reuse
  arc lengths across glyphs. Split chart preparation, scales and placement
  into modules and derive the manual function index checks from parser signatures.

- Share [baseline measurements](docs/ARCHITECTURE.md#基线与字盒) across
  formula boxes, matrices and mixed text rows. Keep the existing
  `helixlang_figure::bounds::Measure` path available.

- Keep [line tables](docs/maintenance/README.md#测试构建的磁盘占用) in local test
  builds for backtraces. Share a temporary build directory across package
  tests and remove it when the check exits.

- Document the [workspace architecture](docs/ARCHITECTURE.md) and add it to the handbook.

- Reuse [validated drawing bounds](docs/ARCHITECTURE.md#正文与画框)
  for automatic page sizing and share arrow contours with fading masks.
  Assign SVG mask IDs in drawing order without rescanning definitions.

- Resolve [path effects](docs/ARCHITECTURE.md#路径和箭头) in the compiler.
  Rust callers building IR must replace `Style::zigzag`, `shadow` and
  `dashexpand` with final geometry, shadow items and dash spacing.
  Use `include_geometry` to retain an unpainted path in the bounds.

- Allocate [arrow tip stacks](docs/ARCHITECTURE.md#路径和箭头) only on written
  ends. Rust callers must borrow or clone `Style` and `Heads` where they
  previously relied on `Copy`. Use `.into()` to assign a fixed tip array
  to `Heads::start` or `Heads::end`. Indexing and the four-tip limit remain.

- Move [camera projection and clipping](docs/ARCHITECTURE.md#前端与求值)
  to geometry. Lower selected scatter groups in the front end and retain
  series diagnostic order. Exhaustive Rust matches on `ast::Value` need a
  new `Symbol` arm for the statements or their validation error.

- Prepare project inputs in the [HXS front end](docs/ARCHITECTURE.md#前端与求值)
  and share coordinate calculations through geometry. Clear the previous
  work report even when a project entry or input row fails validation.

- Build the [HXS front end](docs/ARCHITECTURE.md#工作区依赖) independently
  of `helixlang-figure`. Share linear axis calculations through
  `helixdraw-geometry` and preserve existing axis and binding APIs.

- Share [text placement](docs/ARCHITECTURE.md#正文与画框) across bounds,
  SVG, PDF and PNG. Keep long monospace runs aligned at the last glyph.
  Skip zero-size text in hand-built PNG and terminal drawings.

- Share [path paints, arrowheads and formula placement](docs/ARCHITECTURE.md#绘制与量算)
  across bounds, SVG, PDF and PNG. Keep zero-width strokes out of automatic
  bounds and suppress the core of a disabled double stroke. Preserve holes
  in compound formula paths and isolate their pen and opacity settings.
- Expose marker batch types in `helixlang::ir`. Report raster scatter
  errors consistently in vector exports, including source maps. For
  hand-built drawings use `svg::to_svg_with_options` to handle export errors.

- Use [drawing instructions and font resources](docs/ARCHITECTURE.md#工作区依赖)
  from `helixdraw-ir` 0.1.0 in native and WASM builds. Keep `helixlang::ir`
  and the existing figure APIs. Math layout builds without HelixExpr or
  the figure geometry package. Include the drawing and text font licenses
  in the CLI and skill archives.
- Render SVG, PDF and PNG from the same [formula IR](docs/ARCHITECTURE.md#公式与化学式).
  Writers no longer parse TeX. `Item::Math.parts` now holds `MathLayout`.
  Use `parts.pixels(size)` to iterate pixel geometry. `MathPart::Rule` now
  carries `dashed`. Align expanded formula boxes consistently across writers.
- Share raster drawing across vector exports, PNG and terminal previews.
  Keep the existing public PNG layer and chart APIs.
- Reuse one formula layout across sizes, drawing parts and SVG fragments
  with `helixlang::math::prepare`. Share parsed embedded math fonts between
  SVG and PNG, and avoid an intermediate font copy in PDF.

- Use `helixtex` 0.1.0 from crates.io for native and WASM builds.
  Remove the vendored parser. The compiler passes resolved nodes to
  `helixdraw-typeset`.
  Render symbols in operator names using their resolved characters,
  including `α` in `\operatorname{\alpha}`.
- Restrict `math` to an explicit list of mathematical commands. Remove
  document macros, verbatim text, TeX logos, character-code and expansion
  controls. Use `\leftscripts{i}{j}T` for left scripts. Chemical notation
  uses the same math commands without `\nuclide` or `\phasegap`.
  Use `row` for mixed text and `\mathrm` for upright math letters.
- Move [formula parsing and layout](docs/ARCHITECTURE.md#公式与化学式) into
  `helixtex` and `helixdraw-typeset`. Remove all RaTeX dependencies
  from native and WASM builds. The web extensions `\pu` and `\tripledash`
  are outside the supported command set.
- Move HXS parsing, evaluation, TSV input and bundled libraries to
  `helixlang-syntax`. Run `cargo test --locked -p helixlang-syntax` to
  check them independently of formula layout and the compiler.
- Split the compiler and figure types into separate [workspace packages](docs/ARCHITECTURE.md#工作区依赖). Keep the existing `helixlang` API and `hxs` CLI.
  Group 194 integration test targets into 78 so changes require fewer links.
  Run `cargo test --locked -p helixlang-engine` to check the compiler on its own.
- Draw [chemical formulas and reactions](docs/spec/text.md#化学式与反应方程式) with
  `chem` on their own or within a row or label. Report formula errors at
  their original byte offsets.
- Test shared formula parsing, branches, multiple bonds and fused rings in the
  [chemistry design experiment](docs/design/20-chemistry.md#共享解析实验).
- Share one navigation bar across the handbook, gallery, editor and comparisons.
  Switching views keeps the current edit. Existing gallery links still work.
- Draw a [DNA double helix](docs/tutorials/dna-double-helix.md) with cubic
  curves and use group depth to alternate which strand passes in front.
- Browse the [example collection](docs/examples/README.md) by tag, edit a
  drawing online or download its source bundle, SVG, PDF or PNG. The first
  example shares its source and transparent preview with the DNA double helix
  tutorial. Browser PNG exports preserve the SVG background transparency.
- Add a [DNA replication fork](docs/examples/README.md#dna-复制叉) showing
  continuous leading-strand synthesis and two Okazaki fragments.
- Show [how Okazaki fragments join](docs/examples/README.md#冈崎片段的连接)
  in four steps, from RNA primer synthesis to sealing the nick in the DNA backbone.
- Illustrate [whole-genome shotgun sequencing](docs/examples/README.md#全基因组鸟枪法测序)
  from overlapping reads to scaffold placement on a chromosome.
- Show [hierarchical shotgun sequencing](docs/examples/README.md#分层鸟枪法测序)
  from BAC selection on a physical map to draft assembly and finishing of one clone.
- Compare [genome sizes](docs/examples/README.md#不同生物的基因组大小) across 18 species
  of bacteria, fungi, land plants and animals on a logarithmic scale.
- Illustrate [Sanger sequencing](docs/examples/README.md#sanger-测序链终止法)
  by matching each terminated DNA fragment to its band on a four-lane gel.
- Use inline math for symbols in all three sequencing examples so PDF
  downloads render with the bundled fonts.
- Use `dist:` and `stat:` in HXS for probability distributions, seeded
  samples, statistics and hypothesis tests. The [QQ and histogram example](docs/charts/quantiles.md#直方图和-qq-图共用一份样本)
  draws both panels from the same sample. Regression examples now compute
  critical values from each fitted model's residual degrees of freedom.
- Render handbook and gallery examples in the browser as they scroll into
  view. Markdown keeps the HXS source and figure name, with no embedded SVG.
- Compare [expression work across gallery examples](docs/maintenance/hxs-libraries.md#复算画廊扣费)
  with `tools/profile_gallery.py`. The report separates changes in source
  or data from changes in evaluation cost for identical inputs.
- Use a numeric axis `window` to zoom without dropping observations. Grouped
  bars, points, intervals and labels can share a fixed order across panels.
- Keep crossings visible at high zoom. Clipped scatter plots skip offscreen
  markers during export while preserving every observation in the figure.
- Embed dense scatter series as transparent images in SVG, HTML and PDF with
  `raster=2` or `--raster-scatter 2`. Axes, legends and lines stay vector.
- Count and sum bins directly from arrays or numeric TSV columns. Use the
  same bins for means, weighted densities and cumulative shares.
- Keep boxplot whiskers outside the box for small samples. Preserve nearby
  integers in distribution and color calculations and very small density tails.
- Preserve small differences in mixed integer and floating-point data for
  linear regression, LOESS, correlations, paired comparisons and contour levels.
- Set a numeric position for each color in a gradient. Short log ranges
  gain automatic ticks and scientific labels gain precision when needed.
- Leave room for endpoint labels and large legend samples. Use `--show-bounds`
  to locate overlapping data labels and `--svg-alt` to describe SVG and HTML figures.
- Library authors can use `fail(message)` to report invalid arguments at
  the call site. Axis and statistical helpers now identify invalid inputs.

## 0.4.1 - 2026-12-28

### HXS programs

HXS now uses HelixExpr. A program can bind a drawing to a name, pass it to
a function or reuse it. This example draws a circle at three positions and
returns `3`.

```hxs
[10,20,30] as @xs;
circle([0,0],2, fill="accent") as @dot;
each @xs as @x {
    draw @dot | with(at=[@x,0]);
}
count(@xs)
```

- By default, `hxs` prints the result and skips file creation for pure
  calculations. In Rust, `execute` returns the value, bindings and figure.
- [Import](docs/spec/programs.md#静态导入) local functions with
  `import("./dot.hxs") as @dot;`. Use `import("plot.hxs") as @plot;` for
  the plotting library bundled with the CLI, Rust and WebAssembly builds.
- `--profile` reports work by source location, even when evaluation fails.
  `--work-limit` sets the [budget](docs/spec/output.md#求值工作量) shared
  by a program and its imports.

### Charts and data

- The [plotting library](docs/FUNCTIONS.md#绘图标准库) supports binning,
  density estimation, regression, survival analysis, contours and flow
  diagrams. Panels can share scales, legends and themes.
- Charts support horizontal bars, step and monotone lines, filled areas,
  ribbons and custom scatter marks. Set tick labels and category order,
  or use `axes_only=true` to draw custom layers against the same axes.
- `--columns` reads numeric TSV columns for scatter and area charts.
  Scatter plots batch markers for large datasets such as this
  [million-point Manhattan plot](docs/maintenance/large-data-graphics.md#百万位点).

### Drawing and layout

- [Groups](docs/spec/groups.md) can expose selected names through `ports`
  and arrange panels by their measured sizes with `columns` and `gap`.
  Text and formulas keep their font size and padding in scaled shapes.
- Select the second [intersection](docs/spec/paths.md#按顺序取交点) along
  the first path with `take=2` or mark every intersection with
  `group(crossings=["a","b"])`. Circles can intersect cubic paths and arcs.
- Inspect the bounds of pages, items and named objects in SVG and HTML with
  [`--show-bounds`](docs/spec/output.md#检查画框). Automatic bounds now
  include curve extrema, stroke joins, caps and overhanging glyphs.

### Online manual and editor

- Search the manual by heading, text, figure name or source code.
- Open examples from the [chart guides](docs/charts/README.md) and
  [case studies](docs/topics/README.md) in the editor with their data.
  The editor shows the return value alongside the preview.

### Fixes

- Corrected arrow direction on waves and short polylines.
- Preserved integer digits and corrected scientific notation on axis labels.
- Preserved closely spaced points in SVG and matched selectable text to
  its measured width.
- Fixed vertical labels and dotted fades in terminal previews. PNG and
  terminal output now omit fully transparent text.
- Preserved records in mixed JSON arrays in the web editor.

### Breaking changes for 0.4

- In [HXS](docs/HELIXLANG.md), write `10 as @x;` for `let x = 10;` and
  read `@x` in place of `$x`. Use `[x,y]` for points, `draw` for shapes
  and `each` for repetition.
- `sin`, `cos` and `tan` now take [radians](docs/spec/data.md#角度和弧度).
  For 30°, use `sin(rad(30))`. `rotate` and `polar` still take degrees.
- In [Rust](docs/INTEGRATIONS.md#rust-调用入口), pass typed inputs to
  `compile_with` and replace `Figure::lets` with `Figure::bindings`.
  Update exhaustive matches on the AST and [IR](docs/spec/ir.md).

## 0.3.2 - 2026-12-17

### Output and distribution

- Export PNG directly with `--png` and set the resolution with `--scale`.
- Preview in the terminal with `--terminal` or `--terminal --ascii`.
- SVG and HTML can embed full fonts or subsets, or convert text to paths.
  Print SVG and PDF can combine raster layers with vector labels and axes.
- Added PDF metadata, alternative text and multipage output from Rust.
- Added the WebAssembly compiler and standalone skill package to releases.
  The gallery and skill can load TSV data.

### Charts and trees

- Added scatter plots, grouped and stacked bars, histograms, logarithmic
  axes, error bars and bands, legends and gaps in sampled lines.
- Rust callers can plot borrowed series and trees. Terminal charts support
  point densities, grouped boxes, signed bars and fitted curves.
- Added tidy and elapsed-time tree layouts, clade collapse, branch styles
  and TSV annotations. Deep Newick trees use iterative traversal.

### Drawing and layout

- Added reusable pictures, group opacity, control over drawing order,
  3D projection, Boolean operations on regions and SVG path import.
- Added Bézier intersections, trimming to named borders, path marks,
  repeated decorations and text or symbols placed along paths.
- Added styled multiline rows, rotated formulas and support for matrices,
  `cases` and `aligned`.

### Fixes

- Corrected group placement, drawing order at equal depth and path
  shortening around marks and arrowheads.
- Corrected regular font weights in PNG and outlined SVG.
- Preserved dots in batch filenames and rejected malformed JSON numbers
  in WebAssembly inputs.

### Breaking changes

- Rust code that reads figures must handle opacity groups, nested source
  locations and changes to text and formula fields.

## 0.3.1 - 2026-12-16

- Linked shapes to source lines in the gallery's coordinates example.
- Documented versioning and added release checks for mismatched versions.

## 0.3.0 - 2026-12-16

- Introduced a grammar-based statement parser. Diagnostics track original
  source positions through substitutions and multiline `each` blocks.
- Batch exports check for conflicting destinations before writing and
  continue after individual input failures.
- Improved text spacing, rotation and PDF character mapping. Fixed compound
  clipping, path bounds and the layout of short tree branches.
- Added diagnostics for invalid geometry, numeric overflow and conflicting
  output options.

## 0.2.0 - 2026-12-13

- Added native PDF export with searchable text, embedded font subsets,
  patterns, gradients and transparency.
- Added `--bold-font` and `--italic-font` to select separate font files
  for bold and italic text.
- Fixed clockwise arcs and aligned PDF text rotation and spacing with SVG.

## 0.1.1 - 2026-12-12

- Exposed `tips::shortening` so custom renderers can recover the original
  endpoints of paths with arrowheads.

## 0.1.0 - 2026-12-12

- First release of the HXS language, Rust library and `hxs` command.
- Added shapes, paths, named anchors, groups, styles, rich text and
  formulas typeset with ratex.
- Added TSV input, Newick trees and SVG and HTML output.
