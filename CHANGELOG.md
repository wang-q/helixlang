# Change Log

## Unreleased - ReleaseDate

Charts accept axis titles, explicit tick positions and labels, fixed category
orders, and separate grid styling. Use `axes_only=true` with complete numeric
limits to draw axes for custom geometry. Bundled `scales.hxs` maps annotations
to these coordinates. New `panels.hxs` and `themes.hxs` provide wrapped facets,
shared legends, and paper and screen styles. The examples include diamond
prices and clarity counts, Anscombe's quartet, and the barley trial.

Risk tables now sort and scan observations and queries together. Label
placement reports gaps lost to rounding. Terminal previews support vertical
labels and skip a solid white page background.

Use `gaussian_kde(xs,gx,hx,ys,gy,hy)` for a joint density grid from paired
observations. Bundled libraries add simple linear regression with pointwise
confidence and prediction intervals, local linear smoothing, regression
diagnostics, hexagonal bins, rainclouds, agreement limits and Kaplan–Meier
estimates with risk tables.

Bundled HXS libraries now support point intervals on linear and log scales,
paired markers, beeswarms, ridgelines, volcano and Manhattan plots, QQ plots,
empirical distribution functions, and correlation and scatterplot matrices.
The data examples include a separate numeric-column workflow for a million sites.

Use `area(x=…,y=…)` to fill between a signed series and zero, or supply
`x`, `low` and `high` for a ribbon. Areas share interpolation, gaps and
legend rows with lines. Monotone interpolation reports any pair of rows
where the lower boundary crosses above the upper one.

Line series now support `interpolate="step-after"`, `"step-before"`,
`"step-mid"` and `"monotone"`. The default `"linear"` keeps input order.
Interpolation follows gap detection and axis mapping. Error bands require
linear interpolation. A line's `fading` applies separately to each run.

Terminal previews leave the initial full-page `bg` rectangle blank when
it has square corners, no stroke or fade, and other items follow it.
Faded strokes use dots. Terminal and PNG output skip fully transparent
text, including tick labels inside a clipped overlay.

Use `y_axis=options(categorical=true)` with `bar(x="value",y="category")`
to draw horizontal bars. Categories run from top to bottom in first-seen
order. Grouped bars keep empty slots, and stacks accumulate positive
and negative values separately. A categorical y-axis accepts only bars.

Native builds now allow 10,000,000 units per expression budget. WebAssembly
keeps 1,000,000. Set `hxs --work-limit N` or pass `WorkOptions` in Rust.
Libraries and the entry file share one budget when imports are present.

Use `hxs --profile` to report expression work by source location on stderr,
including charges before a failure. Rust hosts can use `execute_with_profile`
and `compile_with_loader_and_profile` with a `WorkProfile`.

The CLI accepts numeric scatter and area tables with `--columns`. Rust callers
can pass `Var::Columns` from `table::read_columns`. Update exhaustive
matches on `Var` and `Item` for the new variants. For `Item::Markers(batch)`,
read `batch.centers()` or iterate over `batch.paths()` in paint order.
Each batch has one source origin.

Desktop archives now contain only `hxs` or `hxs.exe`. The CLI, Rust library
and WASM compiler embed the same HXS sources. Use `import("marks.hxs") as @m;`
for `dot` and `barred`, and `import("groups.hxs") as @by;` for
`split(rows,styles,g)`. Use `import("table.hxs") as @table;` and
`@table:rows(columns,rows)` to build records from inline arrays, preserving
column order and cell types. Use
`import("lines.hxs") as @lines;` for `runs`, `trail` and `spread`.
Use `import("areas.hxs") as @areas;` for `stack` and `normalize` on aligned
nonnegative series. All five work without a project file table.

HXS files can import the final value of a local expression program with
`import("./dot.hxs") as @dot;`. When migrating from an earlier 0.4 development
build, add `./` to sibling imports, including local files named `marks.hxs`,
`groups.hxs`, `lines.hxs`, `areas.hxs` or `table.hxs`. Bare names select only
embedded libraries. Relative
paths such as `lib/dot.hxs` still resolve inside the project. Diagnostics and profiles
use names such as `std:marks.hxs` for embedded sources.

Scatter chart series accept an evaluated anonymous `group([...])` as
`mark`, placing its local circles and lines at each sample and legend
without re-evaluating the group per row. A custom mark may use `circle`
with an absolute numeric center and positive radius, and `line` with two
different absolute numeric endpoints; options are limited to solid
`fill`, `stroke` and `width`. Group transforms, names, clips, styles,
text, labels, anchors, shadows, gradients and path marks are rejected.
Legend columns measure visible marker bounds including strokes when a
custom mark has a legend. Built-in-only legends keep the old layout.
Fully transparent paint and zero-width strokes do not enlarge custom marks.
Each selected group counts once per series toward the drawing array limit.

Drawing text containing invalid XML 1.0 characters now fails compilation.
For unvalidated IR or HTML titles, use `to_svg_with_options` or
`to_html_with_options` to receive errors. The string-only wrappers panic
on invalid characters. SVG preserves small dimensions and nearby path
points. Numeric axis limits and tick intervals now accept finite data
values beyond the drawing coordinate range.


### Breaking changes for 0.4

Native and WebAssembly builds use HelixExpr 0.2.2 from crates.io.
HXS accepts complete expression programs. Only imports of project files
require a file source. The public `helixlang::expr` path
re-exports the crate so Rust hosts can pass values and closures directly.

- Write `range(0,@n)` with both endpoints and name optional arguments, as
  in `range(0,10,step=2)` and `slice(@xs,1,end=3)`.
- Use `str:upper`, `str:eq` and `str:concat` for text and `date:parse` and
  `date:format` for UTC dates. `len("上海")` counts one item, `str:len("上海")`
  counts two Unicode scalars and `str:byte_len("上海")` counts six bytes.
- Use `pow(@x,2)` for powers. Scalar math requires numbers. `default`
  evaluates its fallback only for `null`.
- Pass built-ins by qualified name with `map(@xs,std:abs)`. Lambdas can
  declare options with defaults, as in `(p,r=3)=>circle(@p,@r)`. A pipe
  can call a library field directly with `@p | @symbols:dot(r=5)`.

The following 0.3 drawing used a binding, a one-based counter and implicit
repetition.

```text
let x = 10 * $i for 3;
circle ($x,0) r=2 fill=accent;
```

The equivalent 0.4 drawing uses an explicit loop. Both draw three circles
at horizontal positions 10, 20 and 30.

```hxs
range(0,3) | map(i => 10 * (@i + 1)) as @xs;
each @xs as @x {
    draw circle([@x,0],2, fill="accent");
}
```

- Bind with `as @name`, read `@name` and write expressions directly. Use `fmt`
  for formatted text, `if` for selection and quoted color arguments in `mix`.
  Input text is literal. The compiler rejects the old variable syntax.
- Write points as `[x,y]`, including inside drawing statements. Parentheses
  group expressions and supply call arguments. Use `"a"` for a named point,
  `anchor("a","east")` for an anchor and `on_path("s",0.5)` for a path midpoint.
  Use `advance([10,0])` to move the reference point or `relative([10,0])`
  to keep it. Wrap a destination in `hv`, `vh`, `sine` or `cosine` to
  specify how a line reaches it. See the
  [coordinate examples](docs/spec/coordinates.md).
- All 26 drawing constructors return values. Put `draw` before the
  expression to emit a figure item. Old shape statements, bare flags and
  trailing `key=value` options are rejected. See the
  [drawing expressions](docs/spec/graphics.md).
- Pass options by name after positional arguments, as in
  `circle([0,0],8, fill="warm", shadow=true)`. Names must match exactly.
  Supplying an argument twice in one call is an error. Use
  `@node | with(fill="accent", shadow=false)` to change a copy.
  Direct settings override style defaults. The last of `fill` and `pattern` wins.
- Construct arrowheads with `tip("Stealth", angle=60, side=10)`. Pass one
  value or an array to `arrow`. Use `at="start"` or `at="both"` to change
  placement. Each end lists the outermost head first. The four default
  placements still accept strings. Quoted TikZ specifications are rejected.
  [Arrowhead examples](docs/spec/arrows.md) show sizing, stacks and stroke stops.
- Pass pairs as arrays, including `angle=[a,b]`, `pattern=["dots","warm"]`
  and `support=[12,0.5]`. A replacement updates the whole pair.
  In Rust, `ast::Value::Args` stores paired options and
  `ast::Value::Disabled` records an explicit switch set to false.
- Construct a path mark with `mark("circle", at=0.5)` or
  `mark("bar", distance=20)`. Pass one value or an ordered array to the
  path's `mark` option. `with(mark=[])` clears inherited marks. Quoted mark
  specifications and piped appends have been removed. Chart series still
  select shapes by name. See [path marks](docs/spec/arrows.md#路径上的记号).
- Append labels, pins, chart series, projected objects and tree
  annotations in order. For example, `chart([0,0],[160,80]) | line(x=[0,1], y=[2,3])`
  adds a series. Option names such as `join` and `min` are local to the call.
  HelixExpr functions keep their meanings.
- Use `options()` to start a style or nested option list. For example,
  `options(stroke="warm") as @edge;` binds a value.
  Apply it with `draw line([0,0],hv([20,30]), style=@edge);`.
  Nested defaults capture the value at binding time. The `style name = ...`
  declaration, string lookup and `ast::Stmt::Style` have been removed.
- Pass arrays to `edges` and `row`. Use `arm` for a styled edge. In a row,
  use `text("A")` for styled text, `math("x")` for a formula and `"\n"` for
  a line break. Labels, pins and `split` accept the same fragments.
  `group` and `paths` also accept arrays or a block of drawing statements.
- Replace inline `pic` declarations with bound groups or functions. For
  example, `group([circle([0,0],3)]) as @dot; draw @dot | with(at=[20,30]);`
  places a reusable mark. Use `map` and `group` to draw an array, or `each`
  for per-iteration statements. See the [style and group examples](docs/spec/groups.md).
  `usepic` now looks up pictures registered by a Rust `Library`.
- Supply arrays for pairs, lists, gradients and positioned labels. Examples
  include `size=[20,40]`, `fill=["warm","accent"]` and `label(["north","A"])`.
  Use `alpha("warm",0.5)` for opacity and
  `label(text("A", color="warm"))` for label options.
  In Rust, replace `ast::Value::Pair` with `ast::Value::Coord(Coord::Abs(x,y))`
  and `ast::Value::Opts` with `ast::Value::Keys`. `STATEMENTS` lists the four
  drawing directives `draw`, `each`, `layer` and `page`.
- Clip a group with `draw group(@items, clip="window");`. The old
  top-level `clip` directive and `Stmt::Clip` are removed. Nest clipped
  groups to intersect windows, or reuse a window in different layers.
- Set the default `beside` distance with `draw group(spacing=[90,30]) { … }`.
  A group origin uses its parent's spacing. Bound groups and registered
  pictures inherit distances at each placement. Replace `Stmt::Spacing`
  with the group option `ast::Value::Walk`.
- Apply paper settings with `page options(bbox=[[0,0],[120,80]], left=5);`
  or bind options and write `page @paper;`. The frame includes prior ink.
  Later `page` statements can update each side independently. The old
  `bbox` and `trim` directives are removed. Use `str:trim(@s)` to trim text. In Rust, match `Stmt::Page` in place of `Stmt::Bbox` and
  `Stmt::Trim`. The `bbox` option uses `ast::Value::Corners`.
- Supply nonempty text for `name`, `through` and `clip`. Pass the operation
  and both region names as text in `draw boolean("difference","a","b");`.
- Opacity outside the inclusive range 0 to 1 is an error, including in
  styles and inline colors. Use `opacity=@a | clamp(0,1)` to cap values
  explicitly.
- Chart inputs follow lexical scope. Use `data=@rows, x="time"` for a
  table, or `x=@xs, y=@ys` for separate columns. Bind an input to
  another name before shadowing it if the original table is still needed.
- End ordinary statements, including `layer` and `page`, with a semicolon.
  A drawing block accepts one optional trailing semicolon. Remove empty
  statements. Separate arguments with commas, as in `draw text([0,0],-1);`.
- Quoted strings follow HelixExpr escape rules. For TeX commands beginning
  with `\n`, `\r` or `\t`, use `q(\tan\theta)` or `"\\tan\\theta"`. Write
  `\\\\` inside a string for a matrix row separator. The Rust markup parser
  `runs::parse` now splits decoded lines on newline characters.
- Use `map` to construct point arrays and `each` to repeat statements.
  `line`, `spline` and `curve` accept point arrays alongside individual points.
  `zip` stops at the shortest input. `zip_strict` checks all lengths first.
  Use `row_by_key` for the first matching text key.
- Empty `each` loops check expression syntax and known function arities.
  They skip input reads, point list expansion and layout checks such as
  required drawing options and nonempty rows.
- The WebAssembly adapter keeps objects in JSON arrays as records, even
  alongside nulls or scalars. Fields named `word`, `point` or `polyline`
  remain accessible. Write a point in an array as `[x,y]`.
- Use `rad` to convert degrees for HelixExpr's `sin`, `cos` and `tan`.
  For example, `60 | rad() | cos()` gives the cosine of 60 degrees.
  `atan2_deg(y,x)` returns degrees. Drawing calls such as `rotate` and
  `polar` also take degrees.
- Comparisons return booleans. Logical operators short-circuit. Coordinate
  arguments reject non-finite values and nonzero numbers that would become
  zero at drawing precision. Ordinary HelixExpr calculations retain their
  original precision.
- Block operands such as `not {false} | if(2,3)` work in drawing headers.
  Use `name="not"` to name a drawing with the same word.
- In Rust, replace `calc` and `calc_syntax` with `helixlang::expr`. The
  `substitute*` functions are removed. Pass typed inputs to `parse::parse_with`,
  `compile_with`, `compile_with_font` or `Library::register_pic_with`.
  `Var::Value` accepts an expression value. `Figure::bindings` replaces `lets`.
  `Figure::number` is still available. `vars::interpolate` remains an explicit
  Rust helper for standalone templates.
- Integer labels keep all digits, including values outside the exact range
  of a double. Scientific labels retain trailing zeros in whole numbers
  and handle subnormal inputs.
- Items in a bound group trace to the `draw` that places it.
  `Library::compile_with_source_map` preserves the definition line and
  iteration for registered pictures. `SourceOrigin::usepic` records the
  corresponding call and its iteration. Use `SourceOrigin::leaf` or set
  `usepic: None` for ordinary statements.
- The [data guide](docs/spec/data.md) covers table rows, array
  lengths, numeric precision and array-to-path conversion.

### Program execution

- Bind a drawing with `as`, pass it to a function, return it from a program
  or reuse it with `draw`. Constructing a value alone emits no items.
  A single expression covers the constructor, named options and pipeline. Bindings
  introduced within a `draw` expression stay local to that expression.
- HXS accepts complete HelixExpr programs with an optional final expression.
  Expression statements in one scope share binding checks and an evaluation
  budget across intervening drawings. Each drawing sees the bindings in
  effect at its position.
  Use `execute` to retrieve the typed result, bindings and figure together.
  The existing `compile` APIs still return a figure and check the final expression.
- Drawing arguments use the public expression reader. Trigonometric calls
  can start point pipelines. Polar coordinates and labels accept computed
  angles alongside record fields, as in `polar(@row:angle,@row:radius)`
  and `label([@row:angle,@row:name])`.
- The running picture bounds now work when the name `"ink"` comes from an
  expression, an external input or a registered picture. Bind an anchor
  once and reuse it to read the bounds at each drawing statement.
- `execute_with_row` supplies one typed row to expressions and drawings.
  Column numbers, quoted headers and the original row follow HelixExpr.
- `hxs` prints return values and skips implicit SVG files for calculations.
  Figure summaries move to stderr in batches with values. `--stdout` and
  `--terminal` keep stdout dedicated to the drawing.
- The web editor shows the return type and text separately from the preview.
  WASM responses include `result` and `has_drawing`. The bundled renderer and
  linter accept standalone programs.

## 0.3.2 - 2026-12-17

### Output formats
- Write PNG directly from the default `hxs` executable with
  `hxs figure.hxs -o figure.png --scale 2`. Batch exports accept `--png`.
  Rust callers can combine RGBA grids, point batches and vector items with
  `png::render`. Enable the `png` feature when disabling default features.
- Preview a figure with `--terminal` or `--ascii`. Set `--cols` and `--rows`
  to fixed dimensions or fractions of the terminal size. Unicode previews
  use Braille dots, connected box lines and display-width-aware labels.
- Embed positioned raster layers in print SVG and PDF while keeping vector
  labels and axes. Print SVG can embed subset fonts. PDF compresses image
  data and alpha masks separately.
- Write ordered PDF pages with `pdf::to_pdf_pages` or use `pdf::to_pdf_document`
  for per-page images and descriptions. Pages share font subsets.

### Charts and trees
- Draw grouped bars, stack positive and negative values on opposite sides
  of zero, and rotate crowded category labels. Histograms preserve the
  widths of explicit bin intervals.
- Pass borrowed point and line series to `chart::Chart`. Use `figure()` for
  SVG, PDF and PNG or `terminal()` for a character grid. Both paths share
  numeric scales, tick candidates, series order and legend labels.
- Stream point densities into a fixed terminal grid or display precomputed
  bins. Terminal charts also support grouped boxes with outliers, signed
  bars, fitted curves and axis titles.
- Draw trees from borrowed node IDs, child lists, labels and branch lengths
  with `tree::draw_indexed`. Deep Newick trees use iterative parsing,
  traversal, layout and cleanup.

### Drawing and layout
- Compose groups with isolated opacity and control their drawing order.
  Project paths and named anchors onto coordinate planes, interpolate
  samples, merge paths and draw regular symbols.
- Measure borrowed items with `bounds_of` before composing labels and panels.
  See `examples/grouped.rs` and `examples/hybrid.rs` for direct Rust drawing.

- Break chart lines and error bands at gaps in sampled data with `gap=`.
- Preserve the default center stroke of error bands and report overflowing error endpoints by row.
- Plot positive data on logarithmic axes and use a filled line series for error bands.
- Trim straight and right-angle polylines, cubic curves and open splines to
  named closed paths with `startborder` and `endborder`.
- Split two intersecting convex faces with explicit `stroke=none` during projection.
- Compress embedded fonts offline with `tools/subset_svg.py --woff2`.
- Space sloped groups and pictures by arc length with `step`, `stop` and normal offsets.
- Orient groups and reusable marks along paths with `sloped` and `upsidedown`.
- Align multiline rows with `matrix` and `rowsep`. Exhaustive matches need
  `RowPiece::Break` and `Stmt::Boolean`.
- Add elapsed-time trees, clade collapse, label placement and branch styling.
- Combine named regions with `boolean`, project 3D geometry with `project`,
  and reuse local drawings with `pic`, `usepic` or a Rust `Library`.
- Embed selectable TrueType subsets with `--svg-subset` and tag a single
  PDF figure with `--pdf-alt`.
- Draw springs with `decorate={coil segments=8 amplitude=12}`. Adjacent turns
  share a return curve, and both SVG and PDF preserve the cubic segments.
- Draw square waves along paths with `decorate={square segments=8 amplitude=12}`.
  Each level spans half a cycle, and amplitude measures the offset from the path.
- Place single-line text along a named path with `text (p, 0.5) "Blue River" along anchor=base;`.
  Each character follows its own tangent. Labels extending past either end are rejected.
- Set PDF document information with `--pdf-title`, `--pdf-author` and
  `--pdf-subject` or Rust's `pdf::to_pdf_with_metadata`.
- Import SVG path data with `svg "M0 0 H40 V20 Z" fill=accent;`. Exhaustive
  Rust matches on `Stmt` need a `SvgPath` arm. The IR still uses `Item::Path`.
- Keep SVG and HTML labels selectable with `--svg-embed`, `svg::to_svg_with_fonts`
  and `svg::to_html_with_fonts`. Each used TTF or OTF is embedded in full.
  Use `tools/subset_svg.py` with fontTools to shrink a finished SVG or HTML file.
- Export SVG and HTML text as reusable glyph paths with `--svg-outline` or
  `svg::SvgOptions`. Missing glyphs produce an error in this mode.
- Intersect cubic Bézier paths with straight segments or other cubics using
  `meet`. Exact quarter turns preserve tangencies in rotated groups.
- Plot sampled columns with linear axes, ticks, grid lines, scatter marks,
  error bars and legends. Exhaustive Rust matches on `Stmt` need a `Chart` arm.
- Pack measured Newick labels with `tree ... mode=tidy`. Named frames support
  border anchors and `fit`. Exhaustive Rust matches on `tree::Mode` need a `Tidy` arm.
- Style individual row pieces and rotate rows and formulas in SVG and PDF.
  Rust callers constructing `Item::Math` must supply `rotate` (use `0.0` for upright formulas).
  The `Text` and `Math` variants of `RowPiece` now take a second argument, a vector of local keys.
- Repeat waves and zigzags along paths with `decorate=`, using a cycle count or length.
- Align TSV annotations with named Newick nodes using `tree name=` and text keys.
- Clip with arcs, rotated ellipses and named compound paths. Allow `each` inside groups.
- Rotate multiline and styled text, and use `outersep=auto` for half the stroke width.
- Typeset multiple rows in matrices, `cases` and `aligned`.
- Pair two computed numeric columns with `points($xs, $ys)`. The original
  three-argument form still reads two fields directly from a table.
- Add a TSV-backed gallery example and a tutorial using Newick from `nwr common`.
- Add path marks and nested clip source tracking. The gallery and skill now
  accept TSV data through the WebAssembly compiler.

### Distribution
- Generate gallery data from the topic examples during Pages packaging.
  CI checks feature combinations, rendered output and packaged executables.
- Releases now include `hxswasm.wasm` and a standalone `helixlang-skill.zip`.
  Source checkouts can build both and the Pages site with
  `python tools/package_wasm.py` after installing the `wasm32-unknown-unknown` target.

### Breaking changes
- Add an `Item::Opacity` arm to exhaustive IR matches. Handle the group's
  contents together so overlapping items receive opacity once.
- `SourceOrigin` now stores the origins of items inside a clip in
  `children: Vec<SourceOrigin>` and no longer implements `Copy`. Replace
  `SourceOrigin { line, each_copy }` with `SourceOrigin::leaf(line, each_copy)`
  for ordinary items. For clips, supply one child per item in drawing order,
  including nested clips. Borrow `&origins[i]` or use `origins[i].clone()`
  when an owned value is required.

### Fixes
- Preserve dotted input names in batch exports.
- Correct anchor-dependent group placement, local coordinate precision
  and drawing order at zero depth.
- Use regular-weight bundled glyphs for regular text in PNG and outlined SVG.
- Keep the WebAssembly lockfile in sync when bumping the crate version.
- Store positions in kb and depths in fold coverage in the coverage example.
  Label the peak with its depth (235.0) instead of its pixel coordinate (248).
  Use ASCII labels so the built-in PDF fonts can render the figure.
- Measure path marks before arrowheads shorten the path. When a mark shortens
  either end, stop at the edge facing the retained part of the path.
- Reject malformed JSON numbers in the WebAssembly data interface.

## 0.3.1 - 2026-12-16

### Improvements
- **Source links in the topic gallery**: the coordinates example supports
  line-level links between the figure and its source. Selecting a shape moves
  to its source line, and selecting a source line highlights the shapes drawn
  there.

### Documentation
- Define the pre-1.0 compatibility expectations for the Rust API, CLI and language, and document the internal wasm boundary and 1.0+ versioning policy.

### CI
- Reject release tags that do not match the crate, README and changelog versions before building release assets.

## 0.3.0 - 2026-12-16

### Improvements
- **Chumsky-based statement parser**: the default compiler path now parses
  expanded source with the grammar in `parse`, building the same statement
  AST as before. Parse diagnostics are in English and keep source line and
  column positions through variable and `each` expansion; arithmetic syntax is
  checked by `calc_syntax` before evaluation.
- **Source-aware expansion diagnostics**: errors in multiline `each` blocks now map
  back to the original source lines and columns, including values whose lengths
  or line breaks differ after substitution. Loop-local `let` definitions stay
  within their copy, and loop headers inside strings or comments are left alone.
- **Safer batch exports**: `hxs` checks output collisions across normalized and
  symlinked paths before writing, names PDF failures by input, and continues with
  other inputs after an individual failure. The PNG and PDF tools reject output
  collisions and preserve an existing file unless a nonempty render succeeds.
- **More consistent text and PDF output**: adjusted text widths now govern
  anchoring and rotation, measured spaces survive SVG writing, and PDF text keeps
  distinct characters that share a glyph. Rotated text blocks use a shared
  center, and zero-size text does not add page bounds or PDF font subsets.

### Fixes
- **Reject invalid numeric and geometric results**: non-finite or overflowing
  transforms, strokes, path lengths, bounds, and table values now fail instead
  of producing unusable geometry. Tiny nonzero TSV numbers and Newick branch
  lengths cannot silently become zero; negative dimensions and invalid radii
  are rejected.
- **Correct path, clipping and tree edge cases**: compound paths retain their
  subpath boundaries and fill rules in PDF and SVG clips; arrowheads are not
  added to clip regions; pending clips and named group paths keep correct bounds
  and lookup behavior. Small positive phylogram branch lengths retain their
  proportions, and group scaling does not change tree annotation spacing.
- **Validate output formats and options**: batch path collisions, conflicting
  HTML/PDF destinations, unsupported style keys, invalid arrow combinations,
  and unsupported tree or grid fills now produce diagnostics before misleading
  output is written.

## 0.2.0 - 2026-12-13

### New Features
- **PDF output**: `hxs figure.hxs --pdf` writes the figure as a one-page PDF
  directly from the IR, with its fonts embedded and `/ToUnicode` maps so the text
  stays selectable and searchable. The page is the figure's bounds at 1/60 cm per
  logical pixel. Each embedded face is subset to the glyphs the page uses, so a
  CJK face adds a few KB instead of the whole file. TrueType outlines are
  embedded as a CIDFontType2; CFF outlines as a CIDFontType0 carrying the bare
  `CFF ` table. Fadings, shadows and gradients with translucent ends are written
  as Luminosity soft masks; ball shadings are five-stop radial shadings with
  alpha in `/ca`. When a fill carries a mask of its own and the item also has
  `fading=`, the two multiply through an isolated transparency group. `Pattern`
  paints become tiling patterns in the same five tiles the SVG writer draws. The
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
