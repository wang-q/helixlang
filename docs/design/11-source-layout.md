# 源码组织

这份笔记记一次源码组织的拆分计划。`src/` 的阶段划分与 PGF、CeTZ 对得上；需要动的是
`ir.rs` 里的形状几何、`compile/shapes.rs` 里的三组职责，以及 `compile/` 里由 glob 导入隐去的
依赖。计划分三步，前两步各一个提交，第三步待定。三步都只搬代码，不改行为；搬出去的方法
按新位置的可见性补 `pub(super)`，这一项也不改行为。

计划类笔记，执行完并进 `DESIGN.md`，本篇删掉。行号按提交 `0470e1b` 记，执行时按函数名找。

第一、二步已落地（`89d5ca0` 与后一个提交）；第三步待定，`Tip` 也待定。下面记的是动手前的
样子，按函数名对照现在的位置。

## 一、现在是什么样

`src/` 有 25 个 rs 文件，27,561 行（含空行；下面的 2,400 行上限也按这个量）。较大的几份：

| 文件 | 行数 | 内容 |
| --- | --- | --- |
| `src/parse.rs` | 3,589 | 词法、AST、递归下降 |
| `src/vars.rs` | 3,317 | `$name`、`each`、`let` 与 `$( … )`；其中 656 行是单元测试 |
| `src/ir.rs` | 2,393 | IR 类型、`Item`、`Style`、形状几何、箭头 |
| `src/compile/shapes.rs` | 2,343 | 十八个 `emit_*`、box 求角、grid 相位 |
| `src/compile/coords.rs` | 1,626 | 坐标算子与路径构造 |
| `src/tips.rs` | 1,625 | 箭头规格、摆放与形状 |
| `src/compile/mod.rs` | 1,510 | 四 pass、`Compiler`、`impl Keys`、`KEY_NAMES` |
| `src/compile/style.rs` | 1,443 | 23 个样式键 |
| `src/compile/text.rs` | 1,239 | 字的行、盒与锚 |
| `src/svg.rs` | 1,184 | 写出端 |
| `src/geom.rs` | 1,148 | 路径的段、弧长、点与切线 |

数据流是 `parse → calc → compile → ir → svg`，`geom`、`tips`、`font`、`runs`、`math` 是编译与
写出共用的几何与排版，`svg` 只认 IR。

两个参考的分法，与这里的对应：

| 关注点 | PGF | CeTZ | 这里 |
| --- | --- | --- | --- |
| 图元数据 | `pgfcoreobjects` 101 行 | `drawable` 273 行 | `src/ir.rs` |
| 形状与锚点 | `pgfmoduleshapes` 1,334 行 | `anchor` 233 行、`draw/shapes` | `src/ir.rs` 的 `Shape` |
| 路径几何 | `pathconstruct`、`pathprocessing`、`pathusage` | `path-util` 469 行 | `src/geom.rs` |
| 名字与坐标 | `pgfcorepoints` 1,212 行 | `coordinate` 441 行 | `src/compile/coords.rs` |
| 箭头 | `pgfcorearrows` 1,255 行 | `mark` 425 行、`mark-shapes` 413 行 | `src/tips.rs` |
| 包围盒 | 无独立文件 | `aabb` 81 行 | `src/compile/bounds.rs` |

PGF 的 `basiclayer` 最大一份 1,477 行，CeTZ 最大的一份 2,380 行。这里的文件更大，但行数不构成
拆的理由；一份文件里有两件不相干的事，才是。

## 二、判断标准

1. 一份文件只做一件事，名字说得出这件事。
2. 依赖方向能从 `use` 读出来，不靠父模块的 glob 带下来。
3. 单一管线不按行数拆。`parse.rs` 的递归下降、`vars.rs` 的预处理各是一条线，拆开要增加大量
   `pub(super)` 交叉引用。
4. 不为没有第二个消费者的层付转发成本。PGF 把路径分成 construct、processing、usage 三层，
   是因为 TikZ 的路径要在构造后、使用前被修改；这里的 `compile` 在生成 IR 时已经算完弧长与
   切线，写出端只认 `PathCmd`。

## 三、姊妹项目的约束

`helixplay` 是这套图语言已知的第一个消费者，也是唯一一个把本 crate 当库用的仓库。它的
`crates/helixplay-app/Cargo.toml` 写的是 `helixlang = { path = "../../../helixlang" }`，中间
没有版本号：这里改完，下一次构建就进它的二进制。

它读 IR 的方式与 `svg.rs` 不同。`crates/helixplay-app/src/ink.rs` 把 `Item` 逐项匹配成一张表：
`Line`、`Curve`、`Arc`、`Wedge`、`Rect`、`Circle`、`Point`、`Text`、`Math`；几何交给
`geom::resolve`、`geom::arrow_ends` 与 `geom::Seg`。`Figure` 由它自己构造，`names` 留空；
`Style`、`P`、`Rgba`、`Bounds`、`Anchor`、`MathBox` 是它读写的字段。`tests/` 与
`docs/topics/` 看不到这些用法，本仓的 `cargo test` 也看不到：`ir::Shape` 改路径这类错误只会
出现在它的编译里。

由此加三条：

1. 三步都只搬代码，不改 `Item` 的分支与字段、`Figure` 的字段、`geom::Seg` 的层号。这些是
   姊妹仓的渲染契约。
2. 姊妹仓现在编不过。它最后一次提交在 2026-12-09；之后 IR 加了 `Paint`、`Dash`、`Item::Text`
   的 `cut` 与 `text_length`、`Face::Serif`，`cargo check -p helixplay-app` 报 17 条错误：
   `Paint` 与 `Rgba` 互不匹配、`Dash` 不再是元组、`Item` 少两个字段、`Face` 少一个分支。
   这些错误在重构之前就有，不能拿“姊妹仓绿”当本计划的验收。
3. 每一步之后在 `../helixplay` 跑一次 `cargo check -p helixplay-app`，记下错误集合；重构
   不得增加一条。本轮不同步姊妹仓，那 17 条错误保持原样；清零留到以后单独一轮，不混进
   这三个提交。

`ir::Shape`、`ir::ShapeKind`、`ir::ANCHORS` 在 `helixplay-app` 里没有被引用（2026-12-12 用
grep 查过），第一步改路径对它没有影响，不必为兼容在 `ir` 里留二次导出。`Item` 与 `Figure`
是它真读的东西，计划不碰。

## 四、第一步：`ir.rs` 里的形状

`src/ir.rs:1565-2202` 是 `Shape` 与 `ShapeKind`：结构体、`ShapeKind` 的七个分支、`poly`、
`reach`、`leave`、`border`、`border_at`、`dir_at`、`step_edge`、`anchor`、`sign`、`extent`、
`outline` 等方法，只被它们用的 `unit` 与两个角度常量（`DART_TAIL_HALF`、`TRAPEZIUM_ANGLE`），
以及列锚点词的 `ANCHORS`。
共 638 行，占 `ir.rs` 的四分之一。

`Shape` 的边界与锚点是几何，`ir.rs` 的其余部分是数据与图元。PGF 把节点对象放在
`pgfcoreobjects`（101 行），把形状放在 `pgfmoduleshapes`（1,334 行）；CeTZ 把 `drawable`
（273 行）与 `anchor`（233 行）分开。

改动：

- 新建 `src/shape.rs`，搬 `1565-2202`，文件头写 `//! Named closed shapes and their anchors.`。
- `src/ir.rs` 留下 `Place`（1551-1563）与 `impl Place`（2204-2213），`Place::Shape(Shape)`
  改为引用新模块。搬完约 1,755 行。
- `src/lib.rs` 的 `pub mod` 清单加 `pub mod shape;`，`pub use ir::{…}` 里的 `ANCHORS`、
  `Shape`、`ShapeKind` 移到 `pub use shape::{…}`。`poly` 不在 lib 的 re-export 里，只给
  `compile` 用。
- `src/compile/mod.rs` 的 `use crate::ir::{…}` 删去 `ANCHORS`、`Shape`、`ShapeKind`、`poly`，
  新增 `use crate::shape::{ANCHORS, poly, Shape, ShapeKind};`。
- `ANCHORS` 跟着搬。它列的是形状锚点的词，不是通用关键字。
- 其余调用点不动。inherent impl 在其他模块仍可调用，路径不变。

模块互相引用：`shape.rs` 用 `crate::ir::{Bounds, P}`，`ir.rs` 用 `crate::shape::Shape`。Rust
允许同层模块互引，`Shape` 不包含 `Place`，没有类型环。`Bounds::grow` 等仍在 `ir.rs`。

验收：

```console
$ cargo fmt
$ cargo clippy --all-targets
$ cargo test
$ cd ../helixplay
$ cargo check -p helixplay-app  # 预期仍报 17 条，见第三节
```

姊妹仓现在有 17 条基线错误（见上节）；这一步只要求错误集合不变，不跑它的测试。本仓的测试
看不到 `ir::Shape` 的路径。

`git diff --stat` 应显示 `ir.rs` 减少约 640 行、`shape.rs` 新增约 640 行。源码里不再有
`ir::Shape` 与 `ir::ShapeKind` 的引用；`docs/DESIGN.md:679` 的 `ir::ShapeKind::reach` 与
`:717` 的 `ir::poly` 改成 `shape::`。测试文件不改，金样与 `docs/topics/` 不动。

## 五、第二步：`compile/shapes.rs` 拆 `corners.rs` 与 `grid.rs`

`src/compile/shapes.rs` 2,343 行，上限 2,400 行，只剩 57 行。里面有三组职责：

- 十八个 `emit_*`（`emit_shape` 分派，`emit_line` 到 `emit_paths`）；
- box 求角：`rect_corners`（1853）、`oval_corners`（2009）、`poly_corners`（2077）、
  `fit_corners`（2161）、`item_corners`（2209）；
- grid：`GRID_TOL`、`GRID_MAX`、`Phase`（10-24），`emit_grid`（955-1068），
  `grid_phase`（2260）、`grid_steps`（2295）。

接下来的 `text`/`math`/`row` 笔键与 17 章的 `halign header` 都落在 `emit_text`、`emit_math`、
`emit_row` 这几支上，落进来会撞线；外部图片按 `HANDOFF.md` 要的是一个读图的一端，落点未必
在 `shapes.rs`。PGF 把 `pathconstruct`、`pathprocessing`、`arrows` 分开，CeTZ 把 `shapes`、
`path-util`、`mark` 分开，方向相同。

改动：

- 新建 `src/compile/corners.rs`，搬 `1847-2252` 的五个求角方法与 `OVAL_GROW`、`CORNER_RAY`，
  约 420 行。两个常量只被 `oval_corners` 用（2026、2037、2055、2056），留在这边是死的。
  文件名叫 `corners.rs`，`box` 是 Rust 保留字，不能作模块名。
- 新建 `src/compile/grid.rs`，搬 `GRID_TOL`、`GRID_MAX`、`Phase`、`emit_grid`、`grid_phase`、
  `grid_steps`，约 218 行（常量 15、`emit_grid` 114、两个方法 89）。
- `shapes.rs` 留 `emit_*`、`shape_of`、`poly_ink`，约 1,710 行。
- `src/compile/mod.rs` 的模块清单加 `mod corners;` 与 `mod grid;`。
- 五个求角方法已是 `pub(super)`，`emit_rect` 等跨文件调用不变；`item_corners` 递归调用另外
  四个，同文件。
- `grid.rs` 的 `emit_grid` 仍是 `pub(super)`，因为 `emit_shape` 在 `shapes.rs` 调它；
  `Phase` 与两个常量只给 `grid.rs` 用，可以收成私有。

验收与第一步相同：本仓三项全绿，姊妹仓的错误集合仍为那 17 条。`git diff --stat` 里
`shapes.rs` 的减少与两份新文件之和大致相等，差额来自 `use`、`impl` 外壳与空行；`cargo test`
不应出现新的 ignored。

## 六、第三步：依赖可见与 `keys.rs`

这一步分两件，可以分开提交，也可以只做第二件。

第一件，把每个 `compile/*.rs`（`mod.rs` 除外）顶部的 `use super::*` 换成精确清单。现在八个
文件都从父模块 glob 导入，`style.rs` 直接用 `tips::read`，`text.rs` 直接用 `math::typeset`，
`bounds.rs` 直接写 `tips::shortening`、`tips::seats` 等；`docs/DESIGN.md:2684` 写的依赖方向
（`coords/style → text → bounds → marks/decorate/stroke → shapes`）因此只是约定，读代码看不
出来。这八个文件加上第二步新增的 `corners.rs`、`grid.rs`，一共十个；按编译器报错补 import。
Rust 没有模块级的方向检查，换完只做到读得出来，不做到拦住。

第二件，把 `impl Keys`（`src/compile/mod.rs:476-687`，13 个方法）与 `KEY_NAMES`（`316-414`）
搬到 `src/compile/keys.rs`，共 311 行，`mod.rs` 降到约 1,200。`KEY_NAMES` 到 414 行收尾，
415-475 是 `point_count`、`path_count`、`path_name`、`keyed_name`、`line_gap`：名字链的计数、
名字的读取与行距，不跟这两个键共事，留 `mod.rs`（`line_gap` 还供 `marks.rs`、`shapes.rs`、
`text.rs` 用）。

`Keys` 这个类型在 `style.rs:34`，字段已是 `pub(super)`，留在原处；`text.rs:1101` 已经有一个
`impl Keys`，同一类型的 impl 分散在两处是现成的做法。13 个方法现在都是裸 `fn`，搬过去要全部
加 `pub(super)`，否则 `mod.rs` 与其余 `compile/*.rs` 都调不到（`DESIGN.md:2694` 的规矩）。
`mod.rs` 的模块清单加 `mod keys;`，再留一句 `pub use self::keys::KEY_NAMES;`，`lib.rs:29`
从 `compile::` 取它。这一件做完，`mod.rs` 回到入口与四条 pass，与 `DESIGN.md` 的说法一致。

建议先做第二件，第一件等下一次改 `compile` 时顺手做。第一件改动面大，收益在阅读。

## 七、不做的

- 不照搬 PGF 的 `pathconstruct`、`pathprocessing`、`pathusage`。IR 已烘焙几何，没有第二个
  消费者。
- 不为行数拆 `parse.rs` 与 `vars.rs`。两条单一管线，拆开增加交叉引用，减少的是文件长度，
  不是理解成本。
- 不照 CeTZ 把 `coords` 拆成 `coordinate`、`vector`、`matrix`。那是几何库的分层，这里的
  `coords.rs` 是语言自己的坐标算子。
- 不改名。crate 根仍导出 `Shape`、`ANCHORS`；`ir::Shape` 这一模块内路径改为 `shape::Shape`，
  仓库里只有 `docs/DESIGN.md:679`、`:717` 两处散文引用，同批改。没有为兼容保留 `ir` 的
  二次导出。
- 不加依赖，不用 `unsafe`。

## 八、提交与文档

两个确定的提交，英文信息，一条只做一件事：

1. `Move named shapes into a shape module`
2. `Split corner construction and grid helpers out of shapes.rs`

第三步的第二件事（`keys.rs`）定下来后另起一个提交：`Move key parsing into its own module`。

每个提交前跑 `cargo fmt`、`cargo clippy --all-targets`、`cargo test`。纯移动不动画面，
不需要 `HXS_FILL=1 cargo test --test topics`，也不需要重出 PNG / PDF。

文档同步放在第一步与第二步的提交里：

- `docs/DESIGN.md` 的「源码的分工」：`compile/` 从九份改为十一份，补 `corners.rs`、
  `grid.rs` 的位置与依赖方向；`shapes.rs` 的说法从十八个 `emit_*` 改为十七个，`grid` 的那
  一支归 `grid.rs`；`:2690` 的「现在最大的是 `shapes.rs` 2,343 行」跟着换数。`shape.rs` 在
  crate 根，不在 `compile/`，另记一句它挨着 `ir`。
- `AGENTS.md:106` 的「九份」改为十一份；架构清单在 `src/ir.rs` 后加 `src/shape.rs`。第三步若
  做 `keys.rs`，在 `compile/` 那一条里提一句即可，不另起顶层条目。
- `docs/design/README.md:8` 的「九份」同样要改。这份 README 在本篇加入时已从两份记录改为
  三份；执行完把本篇的结论并进 `DESIGN.md`，删掉本篇，再改回两份。
- `HANDOFF.md` 每轮重写，这一步做完一并改写：停在哪、`compile/` 十一份、下一步。

工作区里 `docs/design/10-against-tikz-and-cetz.md` 有一处未提交的修订，与本计划无关，
不要混进这三个提交；`docs/design/README.md` 的改动是把本篇算进三份，随本篇一起走。

## 九、未决

- 第一步之后是否把 `Tip`（`src/ir.rs:266-572`，约 307 行）也搬去 `tips.rs`。搬了 `ir.rs`
  约 1,450 行，`tips.rs` 约 1,930 行。尖不挂在 `Item` 的分支上，而在 `Style.heads`
  （`ir.rs:1091`）的 `Heads`（`:573`）里。搬它要 `ir::Heads` 反过来 `use tips::Tip`，
  数据留 `ir` 还是整体搬，要先定。这一步收益小于第一步，可以不做。
- 第三步第一件（把 `use super::*` 换成精确清单）是否现在做。
- `src/shape.rs` 与 `tests/shape.rs` 同名，两个 crate 的命名空间互不影响；如果觉得混淆，
  可以叫 `named_shape.rs`，代价是名字更长。
