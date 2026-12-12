# src/compile.rs 拆分计划（待审）

## 现状

`src/compile.rs` 10,785 行，没有分节注释，全部在一条模块路径 `crate::compile` 下。下面按行分段量过，合计与文件相等：

| 行 | 段 | 行数 |
| --- | --- | --- |
| 1–160 | 入口与图组装：`compile*`、`remap`、`figure_of*`、`bounds_of` 与几个常量（`bounds_of` 第 5 步归 `bounds.rs`，`Phase`/`GRID_*`/`OVAL_GROW`/`CORNER_RAY` 第 9 步归 `shapes.rs`） | 160 |
| 161–577 | `Xf`、`Lines`、形状词表、`poly_*`、`span_shape`/`box_shape` | 417 |
| 578–651 | `Compiler` 结构与 `Carry`/`Trim`，18 个字段 | 74 |
| 652–6518 | `impl Compiler`，105 个方法 | 5,867 |
| 6519–7248 | 角、`At`、`BoxKeys`、`Mark*`、锚词、`item_bounds` 一族 | 730 |
| 7249–8050 | 文字排版：`Node`/`Part`/断行/`words_box`（`words_box` 第 5 步归 `bounds.rs`） | 802 |
| 8051–8280 | 框与区域：`framed`、`region_of_*`、`subpaths_of` | 230 |
| 8281–8551 | 坐标算子：`polar`、`arc_center`、`TurnMiss`、`turned_*`、`along`、`foot`、`bezier`、`mapped` | 271 |
| 8552–8712 | `KEY_NAMES` 与语句计数 | 161 |
| 8713–8894 | `bend_curve`、`spline_segs`、`Ink` | 182 |
| 8895–9763 | `Keys` 与颜色/图案/影/线宽/虚线的解析表 | 869 |
| 9764–10355 | `apply_style_keys` | 592 |
| 10356–10785 | `bend_on`/`corner_of`/`legs_said` 与路径装饰（影子、缩短、锯齿、拉伸、映射） | 430 |

对外只有 5 个 `pub fn`、1 个 `pub(crate) fn item_bounds` 与 1 个 `pub const KEY_NAMES`。

最大的十处：

| 函数 | 行数 |
| --- | --- |
| `emit_shape` | 1,610 |
| `apply_style_keys` | 585 |
| `push_marks` | 225 |
| `part_in` | 196 |
| `stroke_item` | 175 |
| `node_in` | 164 |
| `mark_opts` | 154 |
| `collect_pass` | 152 |
| `rect_corners` | 142 |
| `geometry_bounds` | 142 |

`emit_shape` 是一个 `match stmt`，18 条画图的臂：`Line`、`Curve`、`Spline`、`Bend`、`Parabola`、
`Brace`、`Arc`、`Wedge`、`Rect`、`Ellipse`、`Grid`、`Circle`、`Text`、`Math`、`Row`、`Tree`、
`Meet`、`Paths`。末尾还有一条空臂，`Group` 与 `Point`、`Style`、`Layer`、`Spacing`、`Bbox`、
`Trim`、`Clip` 都落在那里。每条画图的臂各自读键、算几何、发诊断、落 `Item`，互不共享局部变量；
`carry` 在进 `match` 之前按语句种类清一次，有几支臂中途还会再清。

## 目标

1. 拆成 `src/compile/` 目录，保留 `crate::compile` 路径与 `lib.rs` 的 `pub use`，对外 API 一字不改。
   `mod compile;` 是私有的，五个入口在 crate 根。
2. 单文件不超过 2,400 行；除 `emit_*` 家族与 `push_marks` 外，没有超过 200 行的函数。`push_marks`
   225 行是写明的例外：标注、钉、落框在同一趟 `for` 里走，拆它要动逻辑，另开一轮。
3. 行为不变：诊断的文字、行号、顺序不变，SVG 与金样逐字节不变。
4. 不新增依赖、不新增抽象类型、不改名。一条提交只搬不改，`git log -S <函数名>` 才找得回它是
   从哪儿搬来的。

## 不做的

- 不改成 visitor/ctx 架构，不合并 pass，不引入 trait。
- 不动 `src/ir.rs`、`src/svg.rs` 的接口；`item_bounds` 仍从 `crate::compile` 可达。
- 不在这几轮里顺手改逻辑、改文案、补功能。

## 目标布局

九份，行数按现文件逐个函数量过，合计 10,785：

```
src/compile/
  mod.rs       入口、Compiler 结构、四条 pass（declare/collect/emit/frame）、KEY_NAMES   ~1,249
  coords.rs    坐标算子与纯几何：Xf/run/point/along/turn/foot/polar/bezier/bend_curve/Corners  ~1,588
  style.rs     Keys、apply_style_keys、颜色/图案/影/线宽/虚线的表与解析                    ~1,645
  text.rs      Node/Part/断行/锚词/CJK 换行、span_shape、VAlign、`Keys` 的 anchor/valign   ~1,407
  bounds.rs    bounds/region/subpaths/framed/mask_style/words_box，item_bounds 在此导出     ~544
  marks.rs     标注与钉：Mark/MarkOpts/Seat/At/Crossable、push_marks/push_part/push_words  ~795
  decorate.rs  Item 级装饰：shadow_copy/shortened/zigzagged/stretched/mapped               ~474
  stroke.rs    描边、圆周与角的墨：stroke_*、rim_*、circle_at、corner、border_of           ~795
  shapes.rs    emit_shape 拆成的 18 个 emit_*、角的算法、grid、形状词表                     ~2,288
```

八份不够：把 `stroke.rs` 并回 `shapes.rs` 是 3,083 行，超过第 2 条的上限。

依赖只算自由函数。固有方法（`impl Compiler`）搬到哪个文件，`self.…` 的调用点都不用改：

- `mod` → 其余全部。
- `coords`、`style` → 互不引用，只向上用 `ir`/`geom`/`parse`。
- `text` → `coords`、`style`。
- `bounds` → `text`（`words_box` 用 `anchor_span`）、`coords`、`style`。
- `marks` → `text`（`toward`/`inward`/`inward_y`/`anchor_span`/`box_shape`/`box_keys`）、
  `bounds`（`words_box`/`framed`/`region_of_shape`）、`coords`、`style`。
- `decorate` → `bounds`（`shadow_copy` 用 `item_bounds`）、`coords`（`waved` 收 `&Corners`）、`style`。
- `stroke` → `coords`（`Corners`）、`style`。
- `shapes` → `text`（`node_in`/`span_shape`/`sep`）、`bounds`（`subpaths_of`）、`coords`、`style`。

跨模块的自由函数标 `pub(super)`（在 `compile::x` 里就是 `pub(in crate::compile)`，兄弟模块看得见）；
`item_bounds` 在 `mod.rs` 里 `pub(crate) use` 出去。

`radial_fading`/`split_alpha` 跟 `style`（`cut_*`、`turned_*`、`named_*`、`*_names` 已在各步里）。
其余落点没写死的小函数留 `mod.rs`：`fmt_num`、`keyed_name`、`carry_of`、`line_gap`、`outer_sep`、
`numbers_of`、`point_count`、`path_count`、`path_name`、`advances`、`shape_of`、`shape_word`、
`kind_word`、`poly_ink`、`corner_count`。第 9 步搬完若发现其中一个只被一个模块用，再跟着搬。

## 阶段

每一步一个提交，提交信息写清「搬了哪一组、行为不变」，每步都过下面「验收」节。

| # | 步骤 | 搬什么 | 行数 | 风险 |
| --- | --- | --- | --- | --- |
| 1 | 骨架 | `git mv src/compile.rs src/compile/mod.rs`，内容不动 | 0 | 低：Rust 认同一路径，编译即验 |
| 2 | `coords.rs` | `Xf`/`spun`、`run`/`point`/`local_point`/`silent_local`、`along`/`turned_*`/`turn_dir`/`foot`、`polar`/`arc_center`/`bezier`、`bend_on`/`half_way`/`corner_of`/`same_point`/`spline_segs`、`Corners` 与 `curve_item`/`spline_item` | ~1,588 | 低：`point`/`run`/`local_point` 收 `&mut self`，要在文件里另开一个 `impl Compiler`，签名一字不改 |
| 3 | `style.rs` | `Keys` 及 `impl`（`anchor`/`valign` 两个读键留到第 4 步，它们返回 `VAlign`）、`apply_style_keys`、`color_of`/`paint_of`/`shade_end`/`shading_of`/`tile_of`/`ink_named`/`ink`、`WIDTHS`/`RADIAL_NAMES`/`PT`/`SHADOW_*`/`ZIGZAG_*`/`SNAKE_*`、`named_*`/`*_names`/`width_of`、`no_*` 与 `only_colour`/`line_widths`/`key_in` 一族 | ~1,645 | 中：`apply_style_keys` 先照取键顺序原地拆段（见风险 4），再整体搬 |
| 4 | `text.rs` | `Node`/`Part`/`NodeBody`/`LabelLine`/`Justified`/`Align`/`TextLook`/`VAlign`、`node_in`/`part_in`/`box_side`、`wrap_line`/`stretches`/`may_break`/`is_cjk`/`NO_BREAK_*`/`half_ex`/`word_lines`、`span_shape`/`box_shape`/`sep`、`anchor_span`/`toward`/`inward*`/`edge`、`anchor_pair`/`ANCHORS_TEXT`/`BoxKeys`/`Hang`/`box_keys`、`Keys` 的 `anchor`/`valign` 两个读键 | ~1,407 | 中：结构先搬、函数后搬 |
| 5 | `bounds.rs` | `bounds_of`/`geometry_bounds`/`shape_bounds`/`arrow_bounds`/`tip_bounds`、`region_of_shape`/`region_of_path`/`subpaths_of`/`draws_one_path`、`framed`/`mask_style`/`words_box`、`item_bounds` | ~544 | 低：`svg.rs` 只认 `crate::compile::item_bounds`，保持导出即可 |
| 6 | `marks.rs` | `Mark`/`MarkOpts`/`MarkLook`/`Seat`/`At`/`Crossable`、`mark_value`/`mark_opts`/`push_marks`/`push_part`/`push_words`/`crossable_of`/`region_named`/`backdrop`、`seat_word`/`hang_word`/`face_away`/`text_dim`/`default_pin_gap` | ~795 | 中低：`push_marks` 原样搬 |
| 7 | `decorate.rs` | `shadow_copy`/`shortened`/`zigzagged`/`stretched`/`waved`/`mapped`/`cut_*`/`towards`/`seg_end` | ~474 | 低：只与 `Item`/`Seg` 打交道，影子那处读 `bounds::item_bounds` |
| 8 | `stroke.rs` | `stroke_item`/`stroked`/`stroke_stroke`、`rim_stroke`/`rim_rim`、`circle_at`/`oval_path`/`box_path`/`meet_at`、`corner`/`corner_num`/`curved`/`pick`/`edges_of`/`border_of` | ~795 | 低：全是固有方法，调用点不动 |
| 9 | `shapes.rs` | `emit_shape` 的 18 条臂各自成 `emit_line`/`emit_curve`/…/`emit_paths`；连同 `rect_corners`/`oval_corners`/`poly_corners`/`fit_corners`/`item_corners`/`grid_steps`/`grid_phase`、形状词表与 `poly_*` | ~2,288 | 最高：每条臂逐条对，`carry` 的清理顺序不能动 |
| 10 | 收尾 | 各文件行数、函数行数过一遍；`HANDOFF.md` 记一句；没有逻辑改动就只提交目录结构 | — | 低 |

第 1 步只搬文件：`compile.rs` 里没有 `#[cfg(test)] mod tests`，83 条单测都在别的文件，这一步不碰测试。

第 4 步要顺手打开 `Keys` 的可见性：`Keys` 与它的 `items`/`wrote_ink` 现在在 `style.rs` 里是私有的，
`text.rs` 要写 `impl Keys { fn anchor… fn valign… }`，得标 `pub(super) struct Keys` 与 `pub(super)`
字段，这两个方法也 `pub(super)`；否则第 9 步搬进 `shapes.rs` 的 `keys.anchor(…)` 调不到。

第 9 步的做法：一条臂原样搬成
`fn emit_line(&mut self, stmt: &Stmt, xf: Xf, font: &Font)`，臂内自己解构 `Stmt::Line { .. }`；
`match` 里只留 `Stmt::Line { .. } => self.emit_line(stmt, xf, font)`。签名统一成三样，是因为
每条臂都要 `stmt.line()` 或 `xf`，而参数超过七个会触 `clippy::too_many_arguments`（`compile.rs` 里
现在只有 `circle_at` 一处 `#[allow]`，`src/vars.rs` 另有一处，不在这份文件）。进 `match` 之前那段
`reads_it` 与第一次 `self.carry = None` 留在调度函数里，臂里中途清 `carry` 的语句原样带过去。
一个提交里搬 18 条臂，每搬一条编译一次。

臂里有 37 个裸 `return`，搬出去以后语义不变，靠的是 `match` 之后没有别的语句；调度函数以后也别在
`match` 后面加收尾。

## 验收（每一步都过）

```console
$ cargo fmt
$ cargo clippy --all-targets          # 零警告
$ cargo test                          # 全绿；系统 temp 不可写时前面加 TMP=$PWD/target/tmp TEMP=$PWD/target/tmp
$ cargo test --test topics            # 只比文档里已存的 SVG 字节，不重出
$ cargo doc --no-deps --document-private-items   # 警告数与改动前相同
```

`cargo test` 现在是 1,199 条，条数会随改动变，判据是零失败。`cargo doc --no-deps` 不给私有模块
出文档，查 `compile` 的链接要加 `--document-private-items`；改动前的基线是 5 条警告：4 条是
public 文档链到私有项（`font` 的 `ASCII_ADVANCE`、`Cut` 的 `BUILTIN_ITALIC`、`placed` 的
`BEND_STEPS`、`font_vars` 的 `bind`），`bin/hxs.rs` 一条代码块解析不了，不多不少才算过。

外加两条只给这一步看的：

- `git diff -M --stat` 应只显示搬移（新增文件 + 原文件减少），没有内容变化的行；
- 随机抽一个 `figures/*.hxs` 与改动前的 SVG 输出比一次（`cargo run --bin hxs -- … -o out/a.svg`），
  确认逐字节相同。

## 风险

1. **诊断顺序**：`emit_shape` 每条臂里诊断的先后就是报错的先后，搬移时保持臂内语句原顺序。
2. **私有字段可见性**：`Compiler` 定义在 `mod.rs`，子模块是它的后代，字段可直接读；但跨模块调用的
   自由函数要补 `pub(super)`/`pub(crate)`，漏标会有大量 `private` 错误——按编译错误补，不提前改。
   固有方法不受影响，`self.…` 无论搬到哪个文件都照旧。
3. **文档链接**：`cargo doc --no-deps` 不给私有模块出文档，查这里的链接要加
   `--document-private-items`。裸名链接全文只有三处：`compile_with`、`figure_of` 留在 `mod.rs`，
   `poly_grow` 跟着 `shapes` 走。
4. **`apply_style_keys` 的取键顺序**：它不是按类别分派的 `match`，是 21 处连续的取键（`keys.take`
   与 `fill`/`pattern` 那一处 `keys.marks`），顺序就是报错顺序；`bare` 从 `fill`/`pattern` 流进
   `shading_of`，`core`/`centers` 在 `width` 之前取、之后才用，`shadowscale`/`fadingangle` 同理。
   拆函数时这几处跨段的值要当参数传，各段的调用顺序照 1–21 原序，不合并相似段。
5. **来回搬**：`words_box` 只被 `push_marks` 与 `geometry_bounds` 用，放 `bounds`，这两处从那里用；
   `region_of_*` 只被 `region_named` 与 `emit` 用，同样放 `bounds`。若发现一个自由函数被三个以上
   模块用，就地留在 `mod.rs`。
6. **裸 `return`**：`emit_shape` 的臂里有 37 个，靠「`match` 之后没有语句」成立。
7. **`push_marks`**：225 行原样搬进 `marks.rs`，是第 2 条上限写明的例外。

## 完成后的样子

- 最大的是 `shapes.rs` 2,288 行，`style.rs` 1,645，`coords.rs` 1,588；最长的函数是 `emit_rect`
  约 240 行（`Rect` 臂 242 行），`push_marks` 225 行保持原样。
- 对外 API 与 `lib.rs` 的 `pub use` 不变；`helixlang::{compile, compile_with, compile_with_font,
  figure_of, figure_of_with}` 仍在 crate 根，`crate::compile::item_bounds` 仍可达。
- 每加一种图形只动 `shapes.rs` 一条臂（语法在 `parse.rs`、图元在 `ir.rs`，按现有规矩同批改）；
  每加一个样式键只动 `style.rs` 一处。

## 已定的四件

1. 九份，不取三份：只拆 `shapes`/`style`/`text` 时，`mod.rs` 要留 5,445 行（实测），没有意义。
2. `emit_shape` 要拆：1,610 行是全文件唯一必拆处，18 条臂的边界也最清楚。
3. 名字用 `stroke.rs`：它装的是墨（`stroke_*`/`rim_*`/`corner`/`border_of`）与圆、盒的路径
   （`circle_at`/`box_path`/`oval_path`），不管坐标；`pen.rs` 会让人以为它管笔的画法。
4. 顺序照 1–10，不先做 3、9：第 9 步的臂要调 `node_in`/`span_shape`/`subpaths_of`，先做 9 得
   临时写 `super::node_in`，第 4、5 步再改回来，多一轮机械改动；且 9 在 8 之后，依赖都就位。
