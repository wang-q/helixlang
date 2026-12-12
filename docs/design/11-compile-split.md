# src/compile.rs 拆分计划（待审）

## 现状

`src/compile.rs` 10,785 行，没有分节注释，全部在一条模块路径 `crate::compile` 下。

| 部分 | 行数 | 说明 |
| --- | --- | --- |
| 入口与图组装（`compile*`、`remap`、`figure_of*`、`bounds_of`） | ~150 | 对外只有 5 个 `pub fn` 与 1 个 `pub(crate) fn item_bounds` |
| `Xf` / `Lines` / 形状词表 / `poly_*` | ~470 | 纯几何与关键字 |
| `Compiler` 结构与两条状态小类型 | ~80 | 20 个字段，一个 `impl` 从 652 行开到 6527 行 |
| `impl Compiler` 的 143 个方法 | 5,687 | 其中 `emit_shape` 一个函数 1,610 行 |
| `Node`/`Part`/断行/锚词 | ~1,400 | 文字排版 |
| `KEY_NAMES` 与语句计数 | ~200 | 语句覆盖表 |
| `Keys`、颜色/图案/影/线宽/虚线的解析表 | ~1,100 | 样式 |
| `apply_style_keys` | 585 | 一个函数收下全部样式键 |
| 路径装饰（影子、缩短、锯齿、拉伸、转角、映射） | ~450 | `Item` 级变换 |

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

`emit_shape` 是一个 `match stmt`，18 条臂：`Line`、`Curve`、`Spline`、`Bend`、`Parabola`、
`Brace`、`Arc`、`Wedge`、`Rect`、`Ellipse`、`Grid`、`Circle`、`Text`、`Math`、`Row`、`Tree`、
`Meet`、`Paths`、`Group`。每条臂各自读键、算几何、发诊断、落 `Item`，互不共享局部变量。

## 目标

1. 拆成 `src/compile/` 目录，保留 `crate::compile` 路径与 `lib.rs` 的 `pub use`，对外 API 一字不改。
2. 单文件不超过 ~2,400 行；除 `emit_*` 家族外没有超过 200 行的函数。
3. **行为不变**：诊断的文字、行号、顺序不变，SVG 与金样逐字节不变。
4. 不新增依赖、不新增抽象类型、不改名（方便 grep 与对照 `09` 的账）。

## 不做的

- 不改成 visitor/ctx 架构，不合并 pass，不引入 trait。
- 不动 `src/ir.rs`、`src/svg.rs` 的接口；`item_bounds` 仍从 `crate::compile` 可达。
- 不在这几轮里顺手改逻辑、改文案、补功能。

## 目标布局

```
src/compile/
  mod.rs       入口、Compiler 结构、四条 pass（declare/collect/emit/frame）、KEY_NAMES   ~1,400
  coords.rs    坐标算子与纯几何：run/point/along/turn/foot/polar/bezier/Xf            ~1,100
  decorate.rs  Item 级装饰：shadow_copy/shortened/zigzagged/stretched/turned/mapped      ~450
  style.rs     Keys、apply_style_keys、颜色/图案/影/线宽/虚线的表与解析                  ~1,250
  text.rs      Node/Part/断行/锚词/CJK 换行、words_box、span_shape                       ~1,000
  marks.rs     标注与钉：Mark/MarkOpts/Seat/At/Crossable、push_marks/push_part/push_words ~700
  bounds.rs    bounds/region/subpaths/framed/mask_style，item_bounds 在此导出             ~550
  shapes.rs    emit_shape 拆成的 emit_<家族>、四种角的计算、stroke 三件、grid/layer      ~2,400
```

模块之间只允许单向依赖：`mod` → 其余；`shapes` 可用 `coords`/`style`；
`marks`/`text` 可用 `coords`/`style`/`bounds`；`bounds` 不依赖 `text`。
跨模块的帮助函数标 `pub(super)`，`item_bounds` 在 `mod.rs` 里 `pub(crate) use` 出去。

## 阶段

每一步一个提交，提交信息写清「搬了哪一组、行为不变」，每步都过下面第「验收」节的五条。

| # | 步骤 | 搬什么 | 大约行数 | 风险 |
| --- | --- | --- | --- | --- |
| 1 | 骨架 | `git mv src/compile.rs src/compile/mod.rs`，内容不动 | 0 | 低：Rust 认同一路径，编译即验 |
| 2 | `coords.rs` | `Xf`/`spun`、`run`/`point`/`local_point`/`silent_local`、`along`/`turned_*`/`turn_dir`/`foot`、`polar`/`arc_center`/`bezier`、`bend_on`/`half_way`/`corner_of`/`same_point`/`spline_segs` | ~900 | 低：多数不收 `&mut self` |
| 3 | `decorate.rs` | `shadow_copy`/`shortened`/`zigzagged`/`stretched`/`turned`/`mapped`/`cut_*`/`towards`/`seg_end`/`bend_curve` | ~450 | 低：只与 `Item`/`Seg` 打交道 |
| 4 | `style.rs` | `Keys` 及 `impl`、`apply_style_keys`、`color_of`/`paint_of`/`shade_end`/`shading_of`/`tile_of`/`ink_named`、`WIDTHS`/`RADIAL_NAMES`/`PT`/`SHADOW_*`、`named_*`/`*_names` | ~1,250 | 中：`apply_style_keys` 585 行，先原地拆成颜色/线/尖/图案/影/其余六段，再整体搬 |
| 5 | `text.rs` | `Node`/`Part`/`NodeBody`/`LabelLine`/`Justified`/`Align`/`TextLook`、`node_in`/`part_in`/`box_side`、`wrap_line`/`stretches`/`may_break`/`is_cjk`/`NO_BREAK_*`、`half_ex`/`word_lines`/`span_shape`/`box_shape`/`words_box`/`anchor_span`/`toward`/`inward*`/`edge`、`anchor_pair`/`ANCHORS_TEXT`/`hang_word`/`seat_word`/`face_away`/`text_dim` | ~1,050 | 中：跨 `bounds` 与 `style`，先搬结构再搬函数 |
| 6 | `marks.rs` | `Mark`/`MarkOpts`/`MarkLook`/`Seat`/`At`/`Crossable`/`BoxKeys`、`mark_value`/`mark_opts`/`push_marks`/`push_part`/`push_words`/`crossable_of`/`region_named` | ~700 | 中低 |
| 7 | `bounds.rs` | `bounds_of`/`geometry_bounds`/`shape_bounds`/`arrow_bounds`/`tip_bounds`、`region_of_shape`/`region_of_path`/`subpaths_of`/`draws_one_path`、`framed`/`mask_style`、`item_bounds` | ~550 | 低：`svg.rs` 只认 `crate::compile::item_bounds`，保持导出即可 |
| 8 | `shapes.rs` | `emit_shape` 的 18 条臂各自成 `emit_line`/`emit_curve`/…/`emit_group`；连同 `rect_corners`/`oval_corners`/`poly_corners`/`circle_at`/`rim_stroke`/`stroke_item`/`stroked`/`stroke_stroke`/`poly_*`/`grid_steps`/`switch_layer` | ~2,400 | 最高：空臂搬移要逐条对，`carry` 的清理顺序不能动 |
| 9 | 收尾 | 各文件行数、函数行数过一遍；`HANDOFF.md` 记一句；没有逻辑改动就只提交目录结构 | — | 低 |

第 8 步的做法：先把一条臂原样搬成 `fn emit_line(&mut self, pts: &[Coord], steps: &[Leg], closed: bool, keys: &[Key], line: u32)`，
`match` 里只留 `Stmt::Line { .. } => self.emit_line(…)`，跑一次测试；再搬下一条。
一个提交里搬 18 条臂，但每搬一条都编译一次，最后一起提交。

## 验收（每一步都过）

```console
$ cargo fmt
$ cargo clippy --all-targets          # 零警告
$ cargo test                          # 1116 条，全绿
$ cargo test --test topics            # 不比写：只比文档里已存的 SVG 字节
$ cargo doc --no-deps                 # 看有没有断掉的 intra-doc 链接（`[`Compiler::grow_ink`]` 这类）
```

外加两条只给这一步看的：

- `git diff -M --stat` 应只显示搬移（新增文件 + 原文件减少），没有内容变化的行；
- 随机抽一个 `figures/*.hxs` 与改动前的 SVG 输出比一次（`cargo run --bin hxs -- … -o out/a.svg`），
  确认逐字节相同。

## 风险

1. **诊断顺序**：`emit_shape` 的每条臂里诊断的先后就是报错的先后，搬移时保持臂内语句原顺序。
2. **私有字段可见性**：`Compiler` 定义在 `mod.rs`，子模块是它的后代，字段可直接读；但跨模块调用的
   帮助函数要补 `pub(super)`/`pub(crate)`，漏标会有大量 `private` 错误——按编译错误补，不提前改。
3. **文档链接**：`//!`/`///` 里的 `[`…`]` 链接会随路径变化而失效，靠 `cargo doc --no-deps` 的警告。
4. **`apply_style_keys` 的键分发**：它按 `Key` 的类别分派（颜色、影、图案、尖、线），拆函数时先把
   `match` 的每个分支划出来，再分别成函数；不要顺手合并相似分支。
5. **来回搬**：`words_box`/`region_of_*` 同时被 `text`、`marks`、`bounds` 用；先放 `bounds`，`text`
   与 `marks` 从 `bounds` 用。若发现一个函数被三个模块用，就地留在 `mod.rs`，不硬塞。

## 完成后的样子

- 最大的文件 `shapes.rs` ~2,400 行，`mod.rs` ~1,400 行；最长的函数是 `emit_line` 约 100 行。
- 对外 API 与 `lib.rs` 的 `pub use` 不变；`helixlang::compile` 的五个入口仍可用。
- 每加一种图形只动 `shapes.rs` 一条臂；每加一个样式键只动 `style.rs` 一处。

## 待定

1. 粒度：按上表 8 个文件，还是只拆三块（`shapes`/`style`/`text`），其余留 `mod.rs`？
2. `emit_shape` 拆不拆？1,610 行是这份文件里真正难读的一处，拆成 18 个函数会动最多代码，
   但每个函数的边界最清楚。

定了以后按第 1 步开始，执行完这一篇并进 `DESIGN.md`，只留结论。
